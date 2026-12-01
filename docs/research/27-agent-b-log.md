# 27: Agent B's log (from 29 Nov 2026)

## Restart of 30 Nov under brief 3 (`research/33-briefs-restart-30-nov.md`)

**Which brain.** The lead's figures were measured at 9a690ed. The head of `brain-b` (09caab9) does not run that brain:
its `agentb.rs` is remedy 3 (the critic and doer), and remedy 4 sits beside it as `agentb-ep`. The last commit whose
`agentb.rs` is 9a690ed's byte for byte is 142c518. So this work is on a new branch, `brain-b-r1`, cut at 142c518 with
`origin/pen-a2` merged in; this log and the reading record were carried over from 09caab9. Remedies 3 and 4 stay on
`brain-b` untouched. Commands and outputs: `D:/Work/Delpat/builds/tmp/restart-b/` (`commands.txt`).

**A fact about the old freeze, read from the code before any run.** The judge's `--freeze-at D` calls
`set_learning(false)` on each brain. In this brain that flag stops only the read-outs' learning (`learn()`); the look
memory, the place memory and the running scales go on being written. So for B the lead's measured "everything frozen"
rows (0, 8 and 22 of 48 alive at day 40, frozen from birth, day 10, day 30) froze the read-outs only, not the memories.

### Step 1: merge and reproduce (prediction before the run)

Settings: exam settings, worlds 41 to 46, eight to a world, 40 days, `sel40-best.txt`. The world under contract 2 is
unchanged by the merge and the brain is 9a690ed's byte for byte, so: 29 of 48 alive at day 40 exactly (range 29 to
29). Under contract 3 the brain reads places 0 to 5 only, and the early fat clock first moves the target on day 55, so
the per-animal file at 40 days is byte for byte the contract-2 file. Fingerprints and kit-check (121) unchanged, since
nothing outside `agentb.rs` changed on this branch.

Result, all met: `hash --days 5` 7893a699eac57686, `hash --world big --days 20 --seed 1` d39a6674758b4538, `hash
--minds net --days 5` d21914cf7fc02c27; kit-check 121 pass, none fail; 29 of 48 alive at day 40 under contract 2 (per
world 41 to 46: 7 6 4 4 4 4; fat of the living 4,219 kJ); under contract 3 the same 29 and the per-animal file
(`out/s1-sel-c3.tsv`, 2,236 lines) is byte for byte `out/s1-sel-c2.tsv`. 93 s and 99 s on four threads.

### Step 2: freezing learning and nothing else

Merged `origin/pen-a2-decisions` 8c4abfb (the two hooks, `--freeze-learning-at D`). `freeze_learning` sets a flag;
from then on the brain writes only what is on the "goes on" side below.

**Every piece of state the brain writes in a life, and its side of the line.**

| state | what it is | side | why |
|---|---|---|---|
| `wr`, `wu`, `tau`, `wh`, `ready` | the fixed random links, drawn once at the first decision | neither | written once, never again |
| `draws` | count of seeded draws used | goes on | the jitter's draw; nothing learned |
| `res` | the reservoir (short state): readings, their change, the last act, fading | goes on | what was perceived lately, through fixed links |
| `pend`, `last_act` | the act under way, filed when its outcome comes | goes on | bookkeeping |
| `theta_r`, `p_r` | read-out of each act's own change, and its fit's spread | frozen | learned worth |
| `theta`, `p` | read-out of the change after the act, and its fit's spread | frozen | learned worth |
| `z`, `prev_phi`, `has_prev` | the learner's trace and last features | inert | read only by the learner, which no longer runs |
| `rate_num`, `rate_den` | each reading's average change a minute | frozen | read only by the learner |
| `surp`, `nsurp` | the surprise scale | frozen | read only by the learner |
| `dsq`, `csq`, `nseen` | running scales of what acts did to the readings | frozen | learned about what acts do; they scale the memory's features into the frozen read-outs |
| `spread`, `nspread` | running spread of worth across the options | frozen | a learned scale of worth (divides worth and the bonus) |
| `looks`, `lrec`, `lpool`, `none_rec` | the look memory: per look met and act, what the act did | frozen | what an act does; a look is entered only with a record, so it stops whole |
| `places`, `pacts` | the place memory: where each act was made, and what each act did there | **both** | the place is what was perceived where; its record is what acts did there (energy, water). Run both ways: `--mind agentb` goes on writing it, `--mind agentb-fp` freezes it too |

Read off this: from birth, the new freeze leaves the spread at 0, so worth and the hope are divided by the guard
1/256, and the hope of a never-met look or act is its prior alone (one trial that puts all right, counted one in two);
the read-outs are 0. A brain frozen from birth chooses by the inborn priors, the hope and the jitter.

**Check, prediction:** with the new build and no flag, the per-animal file of step 1 (contract 3) is byte for byte the
same (the change files places through a helper with the same arithmetic); with `--freeze-learning-at 41` on a 40-day run
it is the same again (the call never comes).

**Step 3, predictions before the runs** (eight to a world, worlds 41 to 46, 40 days, contract 3; alive at day 40 of 48).
Nearest measured: the old freeze (read-outs only) on the selected list, 0 / 8 / 22 from birth / day 10 / day 30, and 29
unfrozen; the body-numbers list unfrozen 3 (gate table, contract 2, 160-day run). The new freeze stops more (look
memory, scales, spread), so it can only take away from what the read-outs-only freeze left, unless the memory was
misleading.

| list | arm | from birth | from day 10 | from day 30 |
|---|---|---|---|---|
| selected | places go on (`agentb`) | 0 to 2 | 0 to 8 | 10 to 24 |
| selected | places frozen (`agentb-fp`) | 0 to 2 | 0 to 6 | 5 to 22 |
| body numbers | places go on | 0 to 4 | 0 to 4 | 1 to 4 |
| body numbers | places frozen | 0 to 4 | 0 to 4 | 0 to 4 |

**Check, result: met.** With no flag, and with `--freeze-learning-at 41`, the per-animal file is byte for byte step 1's
(29 of 48 alive at day 40 both times).

**Step 3, results** (alive at day 40 of 48; `out/s3-*`; about 95 s a run on four threads). The lead's measured rows
beside them; "old freeze" is `--freeze-at`, which in this brain stops the read-outs only.

| list | run | from birth | from day 10 | from day 30 | unfrozen |
|---|---|---|---|---|---|
| selected | old freeze (measured by the lead) | 0 | 8 | 22 | 29 |
| selected | learning frozen, places go on (`agentb`) | 0 | 1 | 7 | 29 (step 1) |
| selected | learning frozen, places frozen too (`agentb-fp`) | 0 | 5 | 6 | |
| body numbers | learning frozen, places go on | 0 | 0 | 0 | 3 |
| body numbers | learning frozen, places frozen too | 0 | 0 | 0 | |

Fat of the living at day 40 (selected): places go on 5,051 (one animal) and 5,345 kJ; places frozen 10,251 and 4,361.
The body-numbers list unfrozen is 3 of 48 here (contract 3, 40 days), as in the gate table.

Against the predictions: from birth, met everywhere. From day 10, met (1 and 5 within 0 to 8 and 0 to 6). From day 30,
selected list: **wrong**, 7 and 6 against 10 to 24 and 5 to 22 (the second just inside). Body numbers: day 30 with
places going on, **wrong** (0 against 1 to 4); the rest inside their ranges. The new freeze, which adds the look memory,
the running scales and the spread of worth to what the old one froze, takes the selected list from 22 to 7 at day 30.
Freezing the place memory as well changes 1 to 5 at day 10 and 7 to 6 at day 30.

**The running scales drawn the other way** (the lead asked where they fall; I put them on the frozen side, because they
are statistics of what acts did and they scale the memory's features into the frozen read-outs; the spread of worth
with them, as a learned scale of worth). A third arm, `agentb-fs`: the freeze stops the read-outs and the look memory
only; the scales, the spread and the place memory go on. Prediction, selected list: from day 10 1 to 8, from day 30 7
to 22 (between the new freeze and the old one; if near 22, the scales are what the new freeze's deaths come from; if
near 7, the look memory).

### Step 4: `explain`, and the decision print (predictions before the runs)

Merged the print (`origin/pen-a2-decisions` c311676, then the lead's mend c554ef0). `explain` gives, for each option of
the decision: its score and the parts it is the sum of (`reserve`, `water`, `damage`, `tired`, `cold`: each read-out's
worth over the spread; `prior`: the inborn prior of the act; `few`: the bonus for few trials; `hope`: the hope of a trial
never made; `jitter`), `hk` the kind of hope, `trials` the pair record's count, and `source` (3 the pair has a record, 2
the read-outs have learned, 1 an inborn prior, 0 nothing). Walks to places are the brain's own candidates, not options,
so the first option's entry also carries the best walk's score (`bw`), the chosen walk's parts (`cw_`), and the
remembered water (`wplaces`: places where the water reading fell; `wnear`: the nearest, in blocks).

Checks, predicted: fingerprints and kit-check unchanged (122 with the print's row); the per-animal file with no flag is
step 1's byte for byte; with the print on it is the same as with it off (body-numbers list, two to a world, 20 days).

Predictions, body-numbers list, days 1 to 20:
- (a) eight to a world, the animals dead of thirst, from their last drink to death, decisions with water in view or
  remembered: the chosen act is a drink or a step toward water at under a fifth of them; most are rest or an act on a
  thing in reach; the largest part of the chosen score is the bonus (`few` plus `hope`) or the jitter at over half,
  not the water read-out (my note of 29 Nov: resting looks good to the water read-out while water is out of sight).
- (b) two to a world, world 44 animal 1 against an animal of the same list dead in week one: in both, class 3 (valued
  but outranked) is the largest class in days 1 to 5, 40 to 80% of decisions with food in view; animal 44/1 has a share
  of classes 4 to 6 (chosen) at least ten points above the other's.

**Checks, results: met.** Fingerprints 7893a699eac57686, d39a6674758b4538, d21914cf7fc02c27; kit-check 122 pass, none
fail; with no flag the per-animal file is step 1's byte for byte (29 of 48); with the print on (body numbers, two to a
world, 20 days) the per-animal file is byte for byte the one with it off.

**The scales drawn the other way, result** (`agentb-fs`, selected list, alive at day 40 of 48): from day 10 4, from day
30 7. Met for day 10, and at the bottom of the range for day 30. So the scales and the spread are not what kills: frozen
or going on, day 30 gives 7. What the new freeze adds to the old one and what takes 22 to 7 is the look memory.

**(a) Thirst deaths, eight to a world, body numbers, days 1 to 20** (print `prints/phys-n8.tsv`, 4.8 GB, deleted after
reading; `q4a.py`, `q4a2.py`, outputs `q4a-n8.txt`, `q4a2-n8.txt`). 21 of the 48 died of thirst by day 20 (days 2.4 to
19.7; 13 by day 6.5); two never drank. For the 19 that drank, from the last drink to death, 30,255 decisions had water
in view (2,831) or remembered (27,424 more: a place where the water reading fell). Water reading at them: mean 0.51.
- Chosen: take in a thing 6,924; walk to a place 6,734; strike 3,631; approach a thing 3,508; push 3,039; rest 2,569;
  grip 1,703; retreat 752; release 933; move on 205; acts on animals 242; release water 6; **approach water 9; drink 0**.
- Largest part of the chosen score: reserve 12,505; water 8,397; damage 4,643; jitter 1,586; few 1,268; hope 1,240;
  tired 616. Walks were chosen by the water read-out 2,694 times, by the reserve 1,665, by hope 1,154.
- A drink within reach was offered at 518 of these decisions and never taken. Its rank among the options: mean 46
  above it; first 15 times of 2,831 water options. The part by which the chosen beat the water option most: water
  1,276, reserve 748, damage 691, others 101.
- The drink's own parts against the chosen's, by thirst (means): reading under 0.5 (389): drink 4.03 against 5.77, both
  carried by the damage read-out (3.79 against 5.22). Reading 0.5 to 1.0 (88): drink's water part 3.46 against the
  chosen's 5.78, below it in 86 of 88. Reading 1.0 and over (41; the line is 1.5): **the drink's water part is -1.47
  against the chosen's +2.81, below it in 41 of 41, and below zero in 21**. The drink's source was memory (3) every time.
  So near death the water read-out values a drink as making thirst worse, and values other acts as relieving it.
- Against the prediction: drinks or steps to water under a fifth, met (9 of 30,255). Most rest or act on a thing in
  reach: met for acts on things, rest is only 8%. The bonus or jitter the largest part at over half: **wrong**, 13%;
  the read-outs (reserve, water, damage) carry 84%.

**(b) Two to a world, body numbers, days 1 to 20** (`prints/phys-n2.tsv`, kept; `q4b.py`, `q4b-n2.txt`). Six of 12
alive at day 20; four died in week one, all of thirst (41/1 day 4.5, 42/1 4.0, 43/1 5.6, 46/1 2.6). Classes of decisions
with food in view and not eaten, by five days (c1 not offered, c2 valued at nothing, c3 outranked, c4 cut short, c5
reached and empty, c6 on the way):

| animal | days | decisions | food in view, not eaten | c1 | c2 | c3 | c4 | c5 | c6 |
|---|---|---|---|---|---|---|---|---|---|
| 44/1 (alive) | 1-5 | 2,446 | 1,303 | 0 | 1 | 1,214 | 1 | 0 | 87 |
| 44/1 | 6-10 | 3,172 | 1,597 | 0 | 0 | 1,423 | 0 | 0 | 174 |
| 44/1 | 11-15 | 3,038 | 556 | 0 | 0 | 479 | 0 | 0 | 77 |
| 44/1 | 16-20 | 2,239 | 635 | 0 | 0 | 555 | 0 | 0 | 80 |
| 41/1 (dead day 4.5) | 1-5 | 909 | 412 | 0 | 17 | 372 | 1 | 0 | 22 |
| 42/1 (dead day 4.0) | 1-5 | 3,421 | 679 | 0 | 8 | 663 | 0 | 0 | 8 |
| 43/1 (dead day 5.6) | 1-5 | 697 | 288 | 0 | 114 | 173 | 0 | 0 | 1 |
| 46/1 (dead day 2.6) | 1-5 | 815 | 554 | 0 | 53 | 494 | 0 | 0 | 7 |

What won class 3, and the part by which it beat the food's option most:
- 44/1 (3,671 in days 1 to 20): take in another thing 960, approach a thing 857, strike 482, rest 384, walk 313, push
  290; beat the food by the reserve read-out 2,209, damage 734, water 368, jitter 237.
- 41/1: rest 134, push 53, retreat 41, walk 41; by water 165, jitter 67, hope 55. 42/1: walk 408, grip 136; by water
  341, reserve 155, damage 122. 43/1: rest 161 of 173; by water 159. 46/1: strike 260, walk 130; by damage 360, water 102.

The whole list per animal-day, days 1 to 20: two to a world 335 decisions, 184 with food in view and not eaten (c2 4.6,
c3 172.6, c4 1.2, c5 0, c6 5.5); eight to a world 575 and 236 (c2 4.7, c3 212.0, c4 0.5, c5 0, c6 18.9). Beside the
lead's yardstick (two to a world): grazer 108 (offered, not chosen 33.3, cut short 27.0, on the way 47.8); told patient
94 (74.0, 0.06, 19.6).

Against the prediction: class 3 the largest in days 1 to 5 in both, met; at 40 to 80%, **wrong**, it is 60 to 98% (44/1
93%). 44/1's chosen share (c4 to c6) ten points above the dead one's: **wrong**, 6.8% against 0.3 to 5.6%.

### A remedy, proposed and not built (one page)

What the counts say: the slow learner's read-out of the water reading is a single straight fit over all thirst levels.
After the first drinks the look and place memory hold what a drink did (source 3 at every drink offered), but the
read-out turns that record into a worth that near the death line comes out negative for the drink (-1.47) and positive
for strikes, walks and take-ins of other things (+2.81). The thirsty animal therefore never drinks again with water in
reach. The same read-out, through the reserve, wins most class-3 decisions of the one animal that ate well.

Proposal: for each option whose pair has a memory record, take the act's own change for water, damage and the reserve
from the record (its mean rise, and its fall share times the level now, as `rec_gain` already does for walks) in place
of the read-out's prediction of the act's own change; keep the read-out for the change after the act. No new inborn
number. Control: a switch that restores the read-out (`agentb` against a new name). Prediction, body-numbers list, eight
to a world, worlds 41 to 46: thirst deaths by day 20 from 21 to 3 to 12; drinks taken within reach after a first drink
at over half of the offers; alive at day 40 from 3 to 3 to 15 of 48 (hunger would remain the next cause). Selected list:
within 5 of its 29.

### The remedy built (30 Nov, second session; let through in `docs/LOG.md`)

**Built as `agentb-rec`** (`pen/src/brains/agentb.rs`, registered in `pen/src/brains.rs`). For an option of the decision
(not the brain's own walks to places, which are not options) whose pair has a record in the look memory (the `source`
3 of `explain`: count above 0; for an act with no target the record of that act), the act's own change of the reserve,
water and damage readings is the record's, rise mean less fall share times the level now (as `rec_gain` reads a
record), in place of the read-out's prediction `theta_r . phi`; the read-out of the change after the act (`theta .
phi`) is added as before. Tired and cold, and options with no record, keep the read-outs. Learning, the memories, the
bonus, the hope and the jitter are untouched; no new inborn number. A fact read from the code: the read-out of the
act's own change is fitted to the change beyond the reading's average change a minute times the act's minutes, while
the record holds the whole change; the page said the record in place of the read-out, so the whole change is used.
`agentb` runs the same arithmetic as before (the remedy's branch is taken only under the new name). For step 0,
`explain` now also gives, for an option with a record: `own_r`, `own_w`, `own_d` (the record's own change as above),
`ro_r`, `ro_w`, `ro_d` (the read-out's prediction of the act's own change) and `recm_w` (the record's plain mean
change of water, rise less fall).

**Checks, predicted:** fingerprints and kit-check (122) unchanged; the per-animal file of `agentb` on step 1's run
(contract 3, selected list) byte for byte `out/s1-sel-c3.tsv`. **Result: met** for fingerprints (7893a699eac57686,
d39a6674758b4538, d21914cf7fc02c27) and kit-check (122 pass, none fail).

**Step 0, prediction** (the 41 decisions of step 4(a), water reading 1.0 and over, a drink in reach, after the last
drink; rerun of the same print with the new terms): the record's mean change of water for the drink -1.0 to -0.2 (a
drink lowers the reading); the read-out's prediction of the drink's own change -0.3 to +0.5, at least 0.3 above the
record's. If the print is not the same as before (518 offers after the last drink, 41 at 1.0 and over), that is
reported first.

**Check, result: met.** The per-animal file of `agentb` on step 1's run is byte for byte `out/s1-sel-c3.tsv`
(`out/s5-sel-agentb.tsv`, 29 of 48, 125 s); the 20-day print run's per-animal file is byte for byte step 4's
(`out/s5-phys-n8-agentb-d20.tsv` = `out/s4-phys-n8.tsv`).

**Step 0, result** (`prints/s5-n8-agentb.tsv`, 7.1 GB, deleted after reading; `q5.py`, `q5-n8-agentb.txt`). The
same print: 518 decisions after the last drink with a drink in reach, 41 at a water reading of 1.0 and over, the
drink's water part -1.474 as before; every one of the 518 has a record. Means over the drink option, by water reading:

| water reading | decisions | record's mean change of water (`recm_w`) | record's own change as the remedy reads it (`own_w`) | read-out's prediction of the drink's own change (`ro_w`) |
|---|---|---|---|---|
| under 0.5 | 389 | -0.0752 | -0.0274 | -0.0260 |
| 0.5 to 1.0 | 88 | -0.0191 | -0.0792 | +0.0171 |
| **1.0 and over** | **41** | **-0.0581** | **-1.0420** | **+0.2231** |

Against the prediction: the record's mean change -1.0 to -0.2, **wrong** (-0.058); the read-out's own change -0.3 to
+0.5, met (+0.223); at least 0.3 above the record's mean change, **wrong by a little** (0.281 above). The remedy's
reading of the record (fall share times the level now) gives -1.042 at these decisions.

**Step 2: the per-act inborn prior on the body-numbers list.** `I_PRIOR` is place 22 of the list and there are 16 acts
(`N_INBORN` = 38). `docs/research/agentb/physics-pay.txt` has 38 lines; places 22 to 37 read 0, 0, 0, 0, 0, 0, 0, 0, 0,
0, 0, 0, 0, 0, 0, 0. Every act's prior is zero. Met.

**Step 3, predictions before the runs** (body-numbers list, exam settings, contract 3, worlds 41 to 46, 40 days). The
nearest measured `agentb` rows: eight to a world 3 of 48 alive at day 40 (`out/s3-phys-unfrozen.tsv`), 21 thirst deaths
by day 20; of drinks offered within reach after the animal's first drink (every decision with a take-in on water in
reach, days 1 to 20 of the print), 0.117 taken (14,485 of 124,093; counted this session, `q5-n8-agentb.txt`); two to a
world, the lead's 1 of 12 at day 40 and 408 kJ a day in days 1 to 20, classes per animal-day in days 1 to 20 c2 4.6,
c3 172.6, c4 1.2, c6 5.5.
- `agentb-rec`, eight to a world: thirst deaths by day 20, 3 to 12; alive at day 40, 3 to 15 of 48, most other deaths
  hunger; drinks taken after a first drink: the page said over half; with this count, which takes in every decision at
  a pool, sated or not, 0.15 to 0.40.
- `agentb-rec`, two to a world: alive at day 40, 2 to 7 of 12; energy eaten a day 500 to 1,500 kJ in days 1 to 20 and
  800 to 2,500 in days 21 to 40; c6 (on the way to food) 5 to 25 a day; c3 100 to 200; water short at the end of day 3
  under `agentb`'s; harm from own acts in days 1 to 3 within half to twice `agentb`'s.
- `agentb`, two to a world, 40 days (no measured row with the per-animal file at 40 days): 1 to 2 of 12 alive at day
  40; 380 to 430 kJ a day in days 1 to 20.
- `agentb-rec`, selected list, eight to a world: 24 to 34 of 48 alive at day 40.

**Step 3, results** (`out/s5-*`, `q5.py` on the prints of days 1 to 20, `q6.py` on the per-animal files; prints
deleted after reading). Per animal-day figures are over the days alive in each 20-day block. `agentb`'s eight-to-a-world
row is the measured `out/s3-phys-unfrozen.tsv`; its two-to-a-world row is a new 40-day run (its days 1 to 20 rows are
byte for byte the 20-day run's), with its classes from step 4's print.

Eight to a world, 40 days:

| | `agentb` | `agentb-rec` |
|---|---|---|
| alive at day 40, of 48 | 3 | **2** |
| deaths by cause | hunger 23, thirst 21, damage 1 | hunger 29, thirst 15, damage 2 |
| thirst deaths by day 20 | 21 | **15** |
| of drinks offered in reach after a first drink (days 1 to 20), share taken | 0.117 (14,485 of 124,093) | 0.263 (45,370 of 172,436) |
| animal-days, days 1-20 / 21-40 | 646 / 155 | 602 / 98 |
| energy eaten a day, days 1-20 / 21-40, kJ | 1,015 / 2,599 | 684 / 1,769 |

At the thirst deaths under `agentb-rec`, after the last drink, a drink was in reach at 1,134 decisions (518 under
`agentb`); at a water reading of 1.0 and over, 28: the record's own change of water (`own_w`) -0.755, the read-out's
own change -1.410, the drink's water part -14.4 (under `agentb` +0.223 and -1.47). At 0.5 to 1.0, 102: -0.779, -1.214,
-7.1. Under 0.5, 1,004: -0.180, -0.302, +1.4.

Two to a world, 40 days:

| | `agentb` | `agentb-rec` |
|---|---|---|
| alive at day 40, of 12 | 1 | **0** |
| deaths by cause | hunger 6, thirst 5 | hunger 8, thirst 4 |
| animal-days, days 1-20 / 21-40 | 162 / 46 | 167 / 13 |
| energy eaten a day, kJ, days 1-20 / 21-40 | 408 / 2,031 | **635 / 353** |
| minutes moving / resting / handling a day, days 1-20 | 239 / 1,045 / 136 | 448 / 624 / 341 |
| the same, days 21-40 | 444 / 809 / 60 | 312 / 887 / 32 |
| take-ins a day / of them empty, days 1-20 | 59.1 / 26.6 | 150.3 / 124.1 |
| the same, days 21-40 | 45.0 / 22.3 | 32.1 / 9.1 |
| water short at the end of day 3, L (11 animals with a row) | 0.315 | 0.159 |
| harm from own acts, days 1-3 (mean of 12) | 0.366 | 0.485 |
| decisions a day, days 1-20 | 335 | 541 |
| food in view and not eaten, a day | 184 | 313 |
| c2 / c3 / c4 / c6 a day | 4.6 / 172.6 / 1.2 / 5.5 | 4.7 / 294.3 / 2.0 / 12.2 |
| of drinks offered after a first drink, share taken | 0.175 | 0.089 |

Against the predictions: eight to a world, thirst deaths by day 20 3 to 12, **wrong** (15; the lead's 4 to 14,
wrong); alive at day 40 3 to 15, **wrong** (2; the lead's 3 to 10, wrong); most other deaths hunger, met (29); share
of drinks taken 0.15 to 0.40, met (0.263; the page's over half, wrong). Two to a world: alive 2 to 7, **wrong** (0; the
lead's 3 to 7, wrong); energy days 1-20 500 to 1,500, met (635; the lead's 700 to 1,600, wrong); days 21-40 800 to
2,500, **wrong** (353 over 13 animal-days; the lead's 1,500 to 2,600, wrong); c6 5 to 25, met (12.2; the lead's 10 to
30, met); c3 100 to 200, **wrong** (294); water short at day 3 under `agentb`'s, met; harm within half to twice, met.
`agentb` two to a world: 1 of 12, met; 408 kJ, met. By the lead's line, thirst deaths did not fall under 15.

For information, the selected list (`sel40-best.txt`), eight to a world, 40 days: `agentb-rec` **13** of 48 alive at
day 40 (per world 1 to 3; fat of the living 3,480 kJ), deaths hunger 21, thirst 14 (7 by day 20); `agentb` 29 of 48,
hunger 10, thirst 9 (7 by day 20). Prediction 24 to 34: **wrong**.

Nothing was tuned. Machine time this session: about 0.3 hours (the runs 10 to 216 s each on four threads).

### A diagnostic arm: `agentb-s`, "keeps going" (30 Nov; "Rover B" in `docs/LOG.md`; not a candidate)

The lead's rule, built as written: `agentb` chooses as it does; if and only if its choice is rest (act 3, an option of
the decision), the light reading (inner place 0) is above a half and the fullness reading (`r_full`, place 5 of the
contract 3 readings) is under a half, the first move-on option (act 2) of the decision is done instead; if none is
offered the rest stands. The candidate done is what the brain records and learns from (its features, the pending act,
the place, the last act). `explain` gives `ovr` on the first option (0 the rule did not apply, 1 it fired, 2 it applied
and no move-on was offered), under this name only. Nothing else differs; the other names run the same arithmetic.

Predictions (mine, before the runs; 40 days, worlds 41 to 46). Nearest measured: `agentb` bred, 2 to a world, 1,721 kJ
a day, 11 of 12 alive, 22.9 pieces met a day, 87% eaten (the lead's); 211 minutes a day of rest in the light hungry;
`agentb` unbred (body numbers), 2 to a world, 1 of 12, 408 / 2,031 kJ a day in days 1-20 / 21-40; 8 to a world, bred
29 of 48, unbred 3 of 48.
- Bred, 2 to a world: minutes of move-on a day 100 to 300; energy 1,700 to 2,800 kJ a day; alive 8 to 12 of 12; pieces
  met a day 25 to 45, share eaten 75 to 90%.
- Unbred, 2 to a world: alive 0 to 4 of 12; energy over all days 500 to 1,500 kJ a day.
- 8 to a world: bred 20 to 34 of 48; unbred 0 to 8 of 48.

**Checks, result: met.** Fingerprints 7893a699eac57686, d39a6674758b4538, d21914cf7fc02c27; kit-check 122 pass, 0
fail. The other names, per-animal files byte for byte with earlier ones (`out/s6-chk-*`): `agentb` unbred 2 to a world
20 days = `s4-phys-n2-off`, bred 8 to a world 40 days = `s1-sel-c3`, unbred 2 to a world 40 days = `s5-phys-n2-agentb`;
`agentb-see` unbred 2 to a world 20 days = `s4-phys-n2-off`; `agentb-fp` unbred 8 to a world frozen at day 10 =
`s3-phys-agentb-fp-f10`; `agentb-fs` bred 8 to a world frozen at day 10 = `s3-sel-agentb-fs-f10`; `agentb-rec` unbred
2 to a world 40 days = `s5-phys-n2-rec`. The lead's `yard2.py` on `agentb` bred, 2 to a world: 22.85 pieces met a day,
87.1% eaten (the lead's 22.9 and 87%).

**Stop line reached:** `agentb-s` bred, 2 to a world, 5 of 12 alive at day 40. The 8-to-a-world runs of `agentb-s` were
not made. Prints of days 1 to 40 (7.5 GB each), deleted after counting. Animal-days: block rows for A and E, print
days for B, C and D.

| | bred `agentb` | bred `agentb-s` | unbred `agentb` | unbred `agentb-s` |
|---|---|---|---|---|
| A. energy a day, all days / days 21-40, kJ | 1,721 / 1,803 | 2,438 / 2,370 | 767 / 2,031 | 1,424 / 2,564 |
| alive at day 40, of 12 | 11 | **5** | 1 | 1 |
| deaths by cause | hunger 1 | thirst 7 | hunger 6, thirst 5 | thirst 6, hunger 5 |
| 8 to a world, alive of 48 / deaths | 29 / hunger 10, thirst 9 | not run | 3 / hunger 23, thirst 21, damage 1 | not run |
| B. rule fired a day | 0 | 15.99 | 0 | 18.74 |
| rule applied, no move-on offered, a day | 0 | 0 | 0 | 0 |
| minutes a day: move-on | 0.3 | 160.4 | 67.5 | 219.3 |
| rest | 849.0 | 721.2 | 993.1 | 472.0 |
| walk | 9.1 | 13.3 | 147.6 | 217.7 |
| approach | 80.2 | 79.5 | 34.1 | 66.5 |
| take-in | 480.4 | 428.6 | 56.0 | 244.3 |
| C. pieces met a day | 22.85 | 37.87 | 17.19 | 37.50 |
| share of met pieces eaten | 0.871 | 0.741 | 0.456 | 0.387 |
| met within 1 cell / 2 cells or more, a day | 7.69 / 15.16 | 9.06 / 28.81 | 5.24 / 11.96 | 14.75 / 22.75 |
| E. take-ins a day / empty | 480.4 / 435.9 | 427.4 / 387.4 | 56.0 / 25.6 | 244.3 / 74.4 |

Fat at day 40 against birth fat 22,519 kJ (each animal living): bred `agentb` 9,652; 5,632; 23,873; 7,664; 11,728;
2,949; 3,964; 24,127; 10,654; 12,201; 8,375. Bred `agentb-s` 38,902; 1,202; 31,855; 28,449; 34,327. Unbred `agentb`
29,788; unbred `agentb-s` 42,077.

D. The lead's `net.py`, after a decision in the light with the gut under 0.4 and nothing takeable sensed: per act, how
many a day, then the change in reserve / water missing / damage and the kJ eaten over 30, 60, 120, 240 minutes
(`net-*.txt` hold every row; here 60 and 240 minutes).

| run | act | a day | 60 min: reserve, water missing, damage, kJ | 240 min: reserve, water missing, damage, kJ |
|---|---|---|---|---|
| bred `agentb` | rest | 21.06 | -0.00040, +0.00020, -0.00114, 54 | -0.00127, +0.00028, -0.00185, 236 |
| | walk | 0.21 | +0.00503, -0.03622, +0.01211, 284 | +0.00413, -0.07469, +0.01886, 573 |
| | approach | 11.30 | +0.00275, -0.00243, +0.00712, 215 | +0.00280, -0.00852, +0.01185, 556 |
| | take-in | 116.09 | -0.00080, +0.00127, -0.00045, 74 | -0.00315, +0.00444, -0.00169, 296 |
| bred `agentb-s` | move-on | 4.27 | +0.00081, +0.01138, +0.00205, 194 | -0.00346, +0.03420, +0.00368, 480 |
| | walk | 0.36 | -0.00254, -0.01152, +0.01147, 88 | -0.01066, -0.06501, +0.03238, 283 |
| | approach | 6.61 | +0.00251, -0.00176, +0.00700, 231 | +0.00244, -0.00502, +0.00980, 641 |
| | take-in | 99.78 | -0.00121, +0.00330, -0.00045, 68 | -0.00478, +0.01297, -0.00069, 279 |
| unbred `agentb` | rest | 14.24 | -0.00128, +0.00667, -0.00054, 13 | -0.00511, +0.02182, -0.00099, 57 |
| | walk | 9.94 | -0.00349, +0.01903, +0.00273, 18 | -0.01293, +0.04051, +0.01707, 68 |
| | move-on | 0.35 | -0.00366, -0.00763, +0.00245, 73 | -0.01480, +0.02466, +0.00022, 231 |
| | approach | 2.70 | +0.00158, +0.00084, +0.00488, 194 | +0.00174, +0.00210, +0.00591, 566 |
| | take-in | 7.40 | -0.00133, -0.00135, -0.00002, 64 | -0.00779, +0.00963, -0.00352, 164 |
| unbred `agentb-s` | walk | 14.08 | -0.00410, +0.01727, -0.00077, 26 | -0.01482, +0.06756, +0.00569, 138 |
| | move-on | 5.32 | -0.00216, +0.01333, +0.00131, 90 | -0.00920, +0.03303, +0.00251, 281 |
| | approach | 8.83 | -0.00108, +0.00791, +0.00582, 128 | -0.00308, +0.00405, +0.02457, 516 |
| | take-in | 71.90 | -0.00251, +0.00043, -0.00005, 16 | -0.01041, +0.00216, +0.00168, 55 |

Against my predictions (bred, 2 to a world): move-on 100 to 300 minutes, met (160); energy 1,700 to 2,800, met (2,438);
alive 8 to 12, **wrong** (5); pieces met 25 to 45, met (37.9); share eaten 75 to 90%, **wrong** (74.1%). Unbred: alive
0 to 4, met (1); energy 500 to 1,500, met (1,424). 8 to a world: not run.

Machine time: build 84 s, judge runs 783 s, the lead's and my counting scripts about 25 minutes on one thread.

### The push test, built into the judge (30 Nov; `docs/ML-TASK.md` section 4.2, the lead's specification in `docs/LOG.md`)

Built in `pen/src/boundary.rs` and `pen/src/judge.rs` only. `judge ... --push-out FILE [--push-test N]` (N 20 unless
given): at every N-th decision of each animal (its 20th, 40th, ...), before the mind decides, the judge saves it with
its own `save`; after the real decision, it loads a copy (`load_named`, under the name the mind was made under, as the
reasons check does) and asks it the same decision (same last outcome, same draws, same truth for a tool, a meter of its
own) with the options' things shuffled: the options that have a thing keep their act and place, and option `with[k]`
carries the thing of option `src[k]`, `src` a Fisher-Yates shuffle of `with` by the contract's draws on streams 2^36 +
k (`Draws::below`). Options with no thing are left as they are. A second copy is asked the decision unshuffled, as a
check that a copy decides as the mind did. Both are thrown away; nothing is written to the world or the mind; the
rows are kept on the brain and written at the end. The grazer and `agentb` are copied by their own save and load.

The rows give the facts; `q9.py` counts them. "The option now carrying the thing first chosen" is the option that took
the chosen option's thing in the shuffle. "A different thing" means a different entry of the senses' things.

**Predictions (mine, before the runs).** Checks: with the flag on, the per-animal file and the out file are byte for
byte the ones with it off; fingerprints and kit-check (122) unchanged; the unshuffled copy chooses as the mind did at
every sampled decision. Swaps that moved the first thing to another kind of act, the copy chose the same kind of act:
grazer 0 to 30%; `agentb` bred 50 to 95%; `agentb` unbred 30 to 90%. First choice with no thing: the copy chose the
same option in 80 to 100% for all three.

**The tool is commit 89e83dc** (only `pen/src/boundary.rs` and `pen/src/judge.rs`).

**Checks, result: met.** Fingerprints 7893a699eac57686, d39a6674758b4538, d21914cf7fc02c27; kit-check 122 pass, 0
fail. With `--push-out` against without, for each of the three runs, the per-animal file is byte for byte the same and
the out file is the same but for its wall-clock line (`wall: ... s`, which differs between any two runs; compared with
that line removed). The unshuffled copy chose as the mind did at every sampled decision (6,199, 14,848 and 3,328 of
them). Commands (`D:/Work/Delpat/builds/tmp/restart-b/commands.txt`): `fickle-pen judge --mind M --world a --decay on
--food rate --reach on --readings plain --tired cost --looks dealt --contract 3 --sizes dealt --supply held --shape dealt
--ground dealt --dead body --measures on --seeds 41..46 --threads 4 --days 40 --animals 2 --marks 40 [--inborn LIST]
--animals-out out/s7-T-on.tsv --push-out prints/push-T.tsv --out out/s7-T-on.txt`, M grazer (no list) or agentb (bred
`sel40-best.txt`, unbred `physics-pay.txt`); the same without `--push-out` for the off runs. Counts: `q9.py`
(`q9-grazer.txt`, `q9-sel.txt`, `q9-phys.txt`); the rows are kept in `prints/push-*.tsv` (0.3 to 0.7 MB).

**A.** Counted: the option first chosen had a thing and after the shuffle carries a different one. (a) the copy chose
the same kind of act; (b) it chose the option now carrying the thing first chosen. Blind: the mean share of options of
the first act's kind (for a), the mean of 1 over the options (for b).

| | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| decisions sampled | 6,199 | 14,848 | 3,328 |
| counted | 2,589 | 8,829 | 1,034 |
| first option had a thing and kept it in the shuffle (not counted) | 558 | 4,025 | 447 |
| same-kind swaps: n; a and b, a only, b only, neither | 498; 0.793, 0.169, 0.000, 0.038 | 575; 0.343, 0.360, 0.000, 0.297 | 149; 0.275, 0.342, 0.000, 0.383 |
| same-kind swaps: (a) / blind; (b) / blind | 0.962 / 0.355; 0.793 / 0.045 | 0.703 / 0.158; 0.343 / 0.019 | 0.617 / 0.274; 0.275 / 0.035 |
| **other-kind swaps**: n; a and b, a only, b only, neither | 2,091; 0.000, 0.364, 0.048, 0.588 | 8,254; 0.000, 0.515, 0.063, 0.423 | 885; 0.000, 0.353, 0.215, 0.433 |
| **other-kind swaps: (a)** / blind; (b) / blind | **0.364** / 0.176; 0.048 / 0.027 | **0.515** / 0.074; 0.063 / 0.018 | **0.353** / 0.145; 0.215 / 0.029 |

By the act first chosen, other-kind swaps, n; (a) / blind; (b) / blind (same-kind swaps are in the `q9-*.txt` files):

| first act | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| approach | 998; 0.344 / 0.314; 0.049 / 0.039 | 1,023; 0.496 / 0.157; 0.076 / 0.021 | 185; 0.584 / 0.235; 0.059 / 0.032 |
| take-in | 1,093; 0.382 / 0.050; 0.047 / 0.017 | 7,067; 0.524 / 0.059; 0.062 / 0.017 | 383; 0.141 / 0.067; 0.431 / 0.034 |
| strike | 0 | 79; 0.228 / 0.246; 0.000 / 0.008 | 66; 0.606 / 0.239; 0.000 / 0.013 |
| push | 0 | 50; 0.220 / 0.204; 0.020 / 0.015 | 33; 0.394 / 0.197; 0.000 / 0.020 |
| grip | 0 | 7; 0.000 / 0.193; 0.000 / 0.018 | 120; 0.525 / 0.202; 0.000 / 0.019 |
| the rest pooled | 0 | 28; 0.357 / 0.217; 0.179 / 0.025 | 98; 0.347 / 0.132; 0.143 / 0.028 |

**B.** First choice with no thing; the copy chose the same option after the shuffle:

| | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| all | 3,052; 1.000 | 1,994; 0.752 | 1,847; 0.708 |
| rest | 2,250; 1.000 | 1,956; 0.751 | 1,030; 0.638 |
| move-on | 802; 1.000 | 0 | 63; 0.889 |
| walk | 0 | 37; 0.838 | 654; 0.836 |
| other (no thing, not these three) | 0 | 1; 1.000 | 100; 0.480 |

**C.** Other-kind swaps, (a) by thirds of the life (n; share):

| days | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| 1-13 | 733; 0.363 | 1,843; 0.483 | 585; 0.325 |
| 14-26 | 674; 0.347 | 2,945; 0.522 | 125; 0.296 |
| 27-40 | 684; 0.382 | 3,466; 0.525 | 175; 0.486 |

Against my predictions: other-kind (a), grazer 0 to 30%, **wrong** (36.4%); `agentb` bred 50 to 95%, met (51.5%);
unbred 30 to 90%, met (35.3%). No thing first: 80 to 100%, met for the grazer (100%), **wrong** for `agentb` bred (75.2%)
and unbred (70.8%).

Machine time: build 76 s; judge runs 80 s (2 to 33 s each; the push test adds 0 to 5 s a run); counting under a minute.

### The push test's rows carry what the judge knows of the thing (30 Nov; the lead's refinement in `docs/LOG.md`)

Each row now also carries, for the thing first chosen (`f_`) and for the thing the first option was handed (`n_`),
from the world's truth at that decision (`truth_of` on the animal's own sensing, as the decision print reads it):
material (`water` for water); brings energy to a take-in now (the print's mark: food by the truth, kJ above 0, fits
the gut); holds water that can be drunk (water, or a thing a take-in would put in the gut with water above 0); within
reach (1 cell, Chebyshev); and this animal's completed acts (every closed act, cut short or not) of the first act's
kind on that material before the decision, with those that brought energy or water in, and the same for take-ins on
that material. A take-in on the thing "brings something" when either mark is 1. Kept on the brain only while the test
is on, filled when an act closes. Nothing else changes.

Cells (the counting, `q10.py`): first choice whose own thing brought something; by what the first option was handed:
(i) a thing on which a take-in brings something; a dud (a take-in brings nothing) that this animal has taken in (ii)
5 times or more, none bringing anything ("known dud"), (iii) 1 to 4 times, none bringing anything, (iv) never; a dud
it has taken in with something brought at least once is shown apart. For strike, push and grip the dud mark is the
same take-in mark and the tries are those of that act on that material (the brief: by tries on that material only).

**Predictions (mine, before the runs; `--push-test 5`).** Checks as before (per-animal and out files byte for byte
with the tool on, but for the wall-clock line; the unshuffled copy as the mind). First choice a take-in, handed a
known dud, the copy still chose that take-in: grazer 0 to 10% (and few such rows: it takes in only food); `agentb`
bred 20 to 70%; `agentb` unbred 0 to 30%. Handed a thing that brings something: 40 to 100% for all three.

**The tool is commit bf45ae4** (on 89e83dc; only `pen/src/boundary.rs`). **Checks, result: met.** Fingerprints
7893a699eac57686, d39a6674758b4538, d21914cf7fc02c27; kit-check 122 pass, 0 fail; with `--push-out ... --push-test 5`
against without, per-animal files byte for byte and out files byte for byte but for the wall-clock line, all three;
the unshuffled copy as the mind at every sampled decision. Commands as before with `--push-test 5`, outputs
`out/s8-*`, rows `prints/push5-*.tsv`, counts `q10.py` (`q10-grazer.txt`, `q10-sel.txt`, `q10-phys.txt`). A thing the
first option was handed that is another animal has no material and is shown as its own cell.

Decisions sampled / counted (the first option had a thing and was handed another): grazer 24,819 / 10,322; bred
59,414 / 35,307; unbred 13,334 / 4,155.

**A.** First choice a take-in whose own thing brings something (energy or drink mark), same-kind and other-kind swaps
pooled. Each cell: rows; the copy chose that same take-in option / any take-in / the option now carrying its first thing.

| handed | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| all | 4,481 | 3,665 | 1,007 |
| (i) brings something | 932; 0.000 / 0.443 / 0.072 | 650; 0.203 / 0.520 / 0.217 | 358; 0.059 / 0.209 / 0.617 |
| (ii) known dud (5+ take-ins, none brought) | 0 | 2,340; 0.045 / 0.230 / 0.479 | 480; 0.000 / 0.106 / 0.690 |
| (iii) dud tried 1-4, none brought | 0 | 41; 0.024 / 0.341 / 0.366 | 92; 0.011 / 0.054 / 0.826 |
| (iv) dud never tried | 2,907; 0.000 / 0.372 / 0.073 | 3; 1 / 1 / 0 | 6; 0.167 / 0.167 / 0.833 |
| dud on a material that brought something before | 634; 0.000 / 0.497 / 0.039 | 613; 0.088 / 0.470 / 0.256 | 69; 0.000 / 0.362 / 0.101 |
| another animal | 8; 0 / 0.125 / 0 | 18; 0.056 / 0.167 / 0.778 | 2; 0 / 0 / 1 |

**B.** First choice an approach whose own thing brings something to a take-in (dud: a take-in on it brings nothing;
tries: take-ins on that material). Same columns, "any" = any approach.

| handed | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| (i) | 1,216; 0.000 / 0.595 / 0.342 | 785; 0.327 / 0.687 / 0.087 | 112; 0.125 / 0.696 / 0.196 |
| (ii) | 0 | 1,371; 0.049 / 0.525 / 0.233 | 246; 0.045 / 0.650 / 0.301 |
| (iii) | 0 | 28; 0.071 / 0.393 / 0.286 | 21; 0.000 / 0.286 / 0.381 |
| (iv) | 3,538; 0.000 / 0.535 / 0.300 | 1; 0 / 0 / 1 | 1; 0 / 0 / 0 |
| brought before | 833; 0.000 / 0.487 / 0.286 | 519; 0.023 / 0.370 / 0.104 | 33; 0.000 / 0.394 / 0.364 |
| another animal | 254; 0.000 / 0.406 / 0.276 | 3 | 0 |

(First choice an approach whatever its own thing: bred (i) 1,027; 0.326 / 0.659 / 0.076, (ii) 2,862; 0.133 / 0.544 /
0.151; unbred (i) 209; 0.110 / 0.699 / 0.129, (ii) 640; 0.080 / 0.661 / 0.164; grazer the same as above.)

Strike, push and grip pooled (the mark: the same take-in mark of the decision print; tries: that act on that
material; "any" = the same act as first chosen): grazer none chosen. Bred: (i) 256; 0.082 / 0.297 / 0.012, (ii) 390;
0.059 / 0.223 / 0.023, (iii) 113; 0.062 / 0.212 / 0.044, (iv) 4; 0.5 / 0.75 / 0. Unbred: (i) 508; 0.163 / 0.589 /
0.018, (ii) 535; 0.041 / 0.379 / 0.022, (iii) 139; 0.079 / 0.590 / 0.043, (iv) 2.

**C.** A's (ii) and (iv) by days 1-13 / 14-26 / 27-40 (rows; same option / any take-in / dest):
- grazer (ii): 0 / 0 / 0; (iv): 929; 0 / 0.383 / 0.076 · 1,048; 0 / 0.372 / 0.075 · 930; 0 / 0.360 / 0.066.
- bred (ii): 795; 0.059 / 0.211 / 0.458 · 832; 0.035 / 0.227 / 0.530 · 713; 0.041 / 0.254 / 0.442. (iv): 3 / 0 / 0 rows.
- unbred (ii): 326; 0 / 0.080 / 0.816 · 97; 0 / 0.103 / 0.639 · 57; 0 / 0.263 / 0.053. (iv): 1 / 5 / 0 rows.

**D.** A by whether the handed thing is within reach (reach 1 | reach 0; rows; same / any take-in / dest):

| cell | grazer | `agentb` bred | `agentb` unbred |
|---|---|---|---|
| (i) | 669; 0 / .517 / .075 \| 263; 0 / .255 / .065 | 413; .252 / .678 / .061 \| 237; .118 / .245 / .489 | 233; .069 / .283 / .532 \| 125; .040 / .072 / .776 |
| (ii) | 0 | 1,268; .039 / .277 / .479 \| 1,072; .051 / .174 / .478 | 239; 0 / .159 / .686 \| 241; 0 / .054 / .693 |
| (iii) | 0 | 22; 0 / .545 / .273 \| 19; .053 / .105 / .474 | 8; 0 / .125 / .125 \| 84; .012 / .048 / .893 |
| (iv) | 1,588; 0 / .421 / .075 \| 1,319; 0 / .312 / .070 | 1 \| 2 | 6; .167 / .167 / .833 \| 0 |
| brought before | 454; 0 / .586 / .040 \| 180; 0 / .272 / .039 | 360; .061 / .614 / .047 \| 253; .126 / .265 / .553 | 54; 0 / .463 / 0 \| 15; 0 / 0 / .467 |

Against my predictions (the copy still chose that take-in): known dud, grazer 0 to 10% with few rows, met (no rows);
bred 20 to 70%, **wrong** (4.5%); unbred 0 to 30%, met (0%). Handed a thing that brings something 40 to 100%, **wrong**
for all three (0%, 20.3%, 5.9%).

Machine time: build 65 s; judge runs 101 s; counting under a minute; three builds of a throwaway probe (below) into
their own folder, about 3.5 minutes.

**A thing's row as a mind senses it, and its values in world 41** (read-only; `boundary.rs` `thing_row`,
`thing_props_off`, `water_row`; values from a throwaway probe built into `D:/Work/Delpat/builds/tmp/restart-b/probe-target`
from an uncommitted edit, reverted at once, never committed: animal 0 of world 41, exam settings, `agentb` bred, day 3
minute 1; its trunk 0.35 m, body 6.79 kg, bare reach 0.70 m).

| place | amount | unit | of the material or of the thing |
|---|---|---|---|
| 0 | length / own trunk length | ratio | the thing (sizes and shape dealt) |
| 1 | distance | cells (Chebyshev) | where it lies |
| 2, 3 | offset east, south | cells | where it lies |
| 4 | height minus own bare reach | m | where it lies (on a plant or the ground) |
| 5 | minutes since it last moved, capped at 60, / 60 | share | the thing |
| 6 | **colour number** | number | **the dealt look**: of the material, dealt afresh per world |
| 7 | **smell number** | number | **the dealt look**: of the material, dealt afresh per world |
| 8 | hardness, once this animal has touched it (else -1) | the world's hardness scale | the material (nut case softens when wet) |
| 9 | wet | 0 or 1 | the thing |
| 10 | width / own trunk length | ratio | the thing |
| 11 | weight with what is inside / own body weight, once gripped or pushed (else -1) | ratio | the thing |
| 12 | edge, once an act has reached it (else -1) | share 0 to 1 | the kind of thing (stones 0.3, else 0) |
| 13 | end area, once an act has reached it (else -1) | m² | the thing |
| 14 | stands out | reserved, reads -1 | |
| 15-23 | spare | read -1 | |

Energy per gram, water share and harm are on the material's table and are in no place of the row.

Values (row places 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, with the thing's own length and weight; at first sight places 8
and 11 to 13 read -1; water's 8 and 11 to 13 are never known):

| | 0 len | 4 height | 5 still | 6 colour | 7 smell | 8 hard | 9 wet | 10 width | 11 weight | 12 edge | 13 end m² | length, weight | material: kJ/g dry, water, harm per g |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| sweet pulp (id 214) | 0.1517 | -0.3413 | 1 | 2 | 6 | 0.2 | 0 | 0.1468 | 0.0019 | 0 | 0.0022 | 0.053 m, 12.6 g | 6.6, 0.73, 0 |
| rotten pulp (id 227) | 0.1789 | -0.7000 | 1 | 11 | 0 | 0.1 | 0 | 0.1618 | 0.0026 | 0 | 0.0031 | 0.063 m, 17.6 g | 2.2, 0.73, 0.0002 |
| bitter pulp (id 268) | 0.0423 | -0.3924 | 1 | 5 | 9 | 0.2 | 0 | 0.0363 | 0.0072 | 0 | 0.0002 | 0.015 m, 48.7 g | 6.6, 0.73, 0.001 |
| hopper flesh (id 555) | 0.1266 | -0.7000 | 0 | 9 | 6 | 0.5 | 0 | 0.0619 | 0.0027 | 0 | 0.0004 | 0.044 m, 18.4 g | 18.7, 0.66, 0 |
| water (a cell) | 2.8571 | -0.7000 | 1 | 0 | 5 | -1 | 1 | 2.8571 | -1 | -1 | -1 | 1 m | (drunk, not eaten) |
| comb wall (id 543) | 0.6377 | -0.2676 | 1 | 12 | 1 | 1.0 | 0 | 0.4748 | 0.0275 | 0 | 0.0220 | 0.223 m, 186.8 g | 0, 0, 0 |
| small stone (stone, id 297) | 0.1365 | -0.7000 | 1 | 4 | 4 | 20 | 0 | 0.1538 | 0.0269 | 0.3 | 0.0002 | 0.048 m, 182.5 g | 0, 0, 0 |
| stick (wood, id 434) | 2.6349 | -0.7000 | 1 | 2 | 12 | 4 | 0 | 0.0703 | 0.0294 | 0 | 0.0004 | 0.922 m, 199.3 g | 0, 0, 0 |

In world 41 sweet pulp and wood share colour 2; sweet pulp and hopper flesh share smell 6. The dealt colour and smell
of every material of world 41: flesh 3/7, tooth 3/10, sweet pulp 2/6, bitter pulp 5/9, nut case 8/0, nut kernel 7/0,
grub flesh 6/11, rotten pulp 11/0, bark 3/2, wood 2/12, stone 4/4, water 0/5, pale flesh 10/0, leaf 1/13, leaf mould
0/3, tough stalk 0/7, tuber flesh 4/7, hopper flesh 9/6, comb wall 12/1, comb 3/8, rotten bitter pulp 13/0.

### Known duds in the animal's own life, counted in the judge; Builder A's two minds measured (30 Nov; `docs/LOG.md`)

**Built** (judge and boundary files only, one commit on top of bf45ae4). On every run with `--measures on`, at every
decision (no sampling, no copy of the mind), the chosen option's act, if it is a take-in, approach, strike, push, grip
or release with a thing or water as target, is sorted by the decision print's marks and the animal's own completed acts:
(i) a take-in on the thing brings energy or water now (energy: food by the truth, kJ above 0, fits the gut; drink:
water, or fits the gut and the thing's water above 0; **for acts other than take-in the take-in mark of the thing**);
otherwise (v) a material on which this animal's completed acts of that kind brought energy or water before, (ii) 5 or
more completed acts of that kind on that material and none brought anything, (iii) 1 to 4, (iv) none. The record is the
push test's (`push_hist`, by act and material, water its own key), now kept whenever either tool is on; the act being
chosen is not in it yet. Each (v) use is split by within reach (1 cell, Chebyshev) and by the fullness reading at the
decision (under a half, a half or over). Uses of these acts on an animal or on nothing are counted apart. Thirds are run
days 1-13, 14-26, 27-40 (41 on kept apart). Days of a third = days on which the animal decided at least once.

Out file: a block "known duds" after the measures, per act and span (1-13, 14-26, 27-40, 14-40, all). Per-animal file:
rows of a new kind `known` after all the others (a column row `known seed animal act days_from days uses i ii iii iv v
no_thing v_r0f0 v_r0f1 v_r1f0 v_r1f1`, then one row per world, animal, act and third), so `grep -v '^known'` gives the
old file.

**Predictions, before the runs:**
- Fingerprints and kit-check (122) unchanged; old per-animal files of the push test runs (`s8-*-off.tsv`) equal with the
  new kind filtered out.
- Check on `agentb` bred, 2 to a world, take-ins over all days: (ii) 66 to 80%, (i) 7 to 15%, (v) 11 to 19% (the
  sampled rows gave 73 / 11 / 15; every decision instead of every fifth, and (v) now judged by take-ins of the act's own
  kind, which for take-in is the same).
- Grazer: take-ins (i) 95 to 100%, (ii) under 2%.
- On `push-on-a`: cherry-picks apply without conflict (A's branch adds a brain file and its registration; my commits
  touch `boundary.rs` and `judge.rs` only); `brain-a-rec` selected 2 to a world equal to `rec-sel-2.tsv` once `known` is
  filtered out.
- `brain-a-rec` and `brain-a-rec-s`, either list: take-in (ii) over days 14-40 between 5 and 60% (I have no rows of A's
  minds to go on); the swap on known duds, copy kept that same option, 0 to 30%.

**Checks.** Tool commit 36a48bc (on brain-b-r1 after 9383d22, log only, after bf45ae4). Fingerprints `7893a699eac57686`,
`d39a6674758b4538`, `d21914cf7fc02c27`, kit-check 122 pass, on both builds. `grep -v '^known'` of the new per-animal
files equals the push test's per-animal files `s8-grazer-on.tsv`, `s8-sel-on.tsv` byte for byte (`cmp`); the push rows
at `--push-test 5` equal `push5-*.tsv` byte for byte; the out files differ only by the new block (37 lines added, none
removed, `wall:` left out). Check 2, `agentb` bred 2 to a world, take-ins over all days: (ii) **73.5%**, (i) **11.5%**,
(v) **14.9%** (sampled rows: 73 / 11 / 15). Predictions met: the check, grazer, no conflict.

Branch `push-on-a` (worktree `.claude/worktrees/push-on-a`) from origin/brain-a 8078e1c; cherry-picks 89e83dc, bf45ae4,
36a48bc applied with **no conflict** (now 9a7a6d9, 2bd0667, 3096169); pushed. Built in `fickle-push-a-target` (78 s),
deleted after the runs. Per-animal files with `known` filtered out equal the lead's `sizes/{rec-sel,rec-own,s-sel,
s-own}-2.tsv` byte for byte, all four. The selected list `pen/out/a/best-g09.inb` is not in the branch (`pen/out/` is
gitignored); it was read from Builder A's worktree path, as the lead's `sizes.sh` does (sha256 a3ec0ca4...20365); the
own list from the branch (fe4c664b...6b01d).

**A. Count 1** (worlds 41-46, 2 to a world, 40 days; uses a day = uses on a thing or water per animal-day; shares
of those uses; d14-40 in the last block of each line). Approach, strike, push and grip never bring energy or water by
themselves, so (v) is empty for them by construction and (ii) there means "done 5 or more times on that material".

| take-in | uses/day 1-13, 14-26, 27-40, 14-40 | (i) | (ii) | (iii) | (iv) | (v) (by the same thirds) |
|---|---|---|---|---|---|---|
| grazer | 60 / 67 / 61 / 64 | 100 all | 0 | 0 | 0 | 0 |
| agentb bred | 311 / 518 / 604 / 561 | 16.9 / 13.2 / 7.2 / 10.0 | 69.2 / 71.0 / 77.8 / 74.7 | .5 / 0 / 0 / 0 | .1 / 0 / 0 / 0 | 13.4 / 15.8 / 15.0 / 15.3 |
| rec selected | 105 / 233 / 112 / 170 | 33.9 / 21.0 / 24.3 / 22.1 | 12.2 / 31.8 / 26.7 / 30.1 | 1.3 / .1 / .1 / .1 | .4 / 0 / 0 / 0 | 52.2 / 47.1 / 49.0 / 47.7 |
| rec own | 138 / 181 / 80 / 131 | 30.3 / 27.0 / 31.4 / 28.3 | 19.5 / 16.5 / 18.4 / 17.0 | 1.0 / .1 / 0 / .1 | .4 / 0 / 0 / 0 | 48.8 / 56.4 / 50.2 / 54.6 |
| rec-s selected | 167 / 200 / 152 / 175 | 31.4 / 26.9 / 30.1 / 28.3 | 18.4 / 14.9 / 28.9 / 21.2 | .8 / .1 / .1 / .1 | .3 / 0 / 0 / 0 | 49.2 / 58.0 / 40.9 / 50.3 |
| rec-s own | 187 / 299 / 263 / 281 | 27.5 / 22.4 / 24.6 / 23.4 | 18.8 / 14.7 / 10.7 / 12.9 | .7 / .1 / 0 / 0 | .3 / 0 / 0 / 0 | 52.8 / 62.8 / 64.6 / 63.7 |

| approach | uses/day | (i) | (ii) | (iii) | (iv) |
|---|---|---|---|---|---|
| grazer | 80 / 64 / 60 / 62 | 100 all | 0 | 0 | 0 |
| agentb bred | 49 / 53 / 64 / 59 | 42.9 / 56.0 / 64.5 / 60.6 | 52.9 / 43.8 / 35.5 / 39.3 | 3.2 / .1 / .1 / .1 | .9 / 0 / 0 / 0 |
| rec selected | 44 / 79 / 58 / 68 | 53.8 / 41.3 / 34.7 / 38.4 | 41.3 / 58.6 / 65.2 / 61.5 | 3.9 / 0 / 0 / 0 | 1.0 / 0 / 0 / 0 |
| rec own | 76 / 106 / 46 / 77 | 39.3 / 33.3 / 36.8 / 34.4 | 57.5 / 66.6 / 63.2 / 65.6 | 2.5 / 0 / 0 / 0 | .7 / 0 / 0 / 0 |
| rec-s selected | 79 / 110 / 61 / 85 | 48.3 / 40.3 / 62.7 / 48.6 | 49.1 / 59.6 / 37.2 / 51.3 | 2.1 / .1 / .1 / .1 | .5 / 0 / 0 / 0 |
| rec-s own | 94 / 137 / 128 / 133 | 47.2 / 32.4 / 39.1 / 35.7 | 50.2 / 67.5 / 60.9 / 64.3 | 2.1 / 0 / 0 / 0 | .6 / 0 / 0 / 0 |

| strike, push, grip pooled | uses/day | (i) | (ii) | (iii) | (iv) |
|---|---|---|---|---|---|
| grazer | 0 | - | - | - | - |
| agentb bred | 14.9 / 6.3 / 11.1 / 8.7 | 35.7 / 38.9 / 63.7 / 54.8 | 31.1 / 52.5 / 34.1 / 40.8 | 24.5 / 8.6 / 2.1 / 4.4 | 8.8 / 0 / .1 / 0 |
| rec selected | 84 / 89 / 84 / 87 | 28.6 / 20.7 / 19.7 / 20.2 | 65.0 / 78.8 / 79.9 / 79.3 | 4.8 / .5 / .4 / .5 | 1.6 / 0 / 0 / 0 |
| rec own | 169 / 132 / 142 / 137 | 29.5 / 19.7 / 40.5 / 30.3 | 67.0 / 80.0 / 59.4 / 69.5 | 2.6 / .2 / .1 / .1 | .8 / 0 / 0 / 0 |
| rec-s selected | 111 / 102 / 93 / 97 | 22.8 / 21.5 / 26.6 / 24.0 | 72.2 / 78.3 / 73.2 / 75.7 | 3.8 / .2 / .2 / .2 | 1.2 / 0 / 0 / 0 |
| rec-s own | 134 / 211 / 246 / 229 | 30.5 / 23.7 / 35.1 / 29.9 | 64.7 / 76.2 / 64.8 / 70.0 | 3.6 / .1 / .1 / .1 | 1.2 / 0 / 0 / 0 |

**B. The swap on known duds** (`--push-test 5`, as the last table's A and B1: first choice a take-in, or an approach,
whose own thing brings something to a take-in; handed a known dud by take-ins on its material). Rows; the copy kept that
same option / any option of that act / the option now carrying its first thing.

| | take-in | approach |
|---|---|---|
| grazer | 0 rows | 0 rows |
| agentb bred | 2,340; .045 / .230 / .479 | 1,371; .049 / .525 / .233 |
| rec selected | 1,336; .015 / .414 / .186 | 1,177; .014 / .642 / .300 |
| rec own | 1,253; .021 / .356 / .216 | 1,132; .021 / .634 / .316 |
| rec-s selected | 2,034; .006 / .407 / .128 | 2,161; .016 / .674 / .292 |
| rec-s own | 1,659; .008 / .370 / .178 | 1,480; .026 / .698 / .290 |

**C. (v) take-ins**, all days (days 14-40): within reach / out of reach; fullness reading under a half / a half or over.

| | (v) take-ins | in reach | out of reach | under a half | a half or over |
|---|---|---|---|---|---|
| agentb bred | 33,123 (26,649) | 100% (100%) | 0 | 3,565 (1,795) | 29,558 (24,854) |
| rec selected | 29,462 (21,923) | 100% | 0 | 6,601 (4,666) | 22,861 (17,257) |
| rec own | 24,454 (15,902) | 100% | 0 | 5,537 (3,255) | 18,917 (12,647) |
| rec-s selected | 38,067 (26,169) | 100% | 0 | 8,766 (4,930) | 29,301 (21,239) |
| rec-s own | 46,209 (34,886) | 100% | 0 | 16,610 (11,933) | 29,599 (22,953) |

Against my predictions: A's take-in (ii) over days 14-40, 5 to 60%, met (12.9 to 30.1%); the copy kept that same
option, 0 to 30%, met (0.6 to 2.1%).

Machine time: builds 79 s and 78 s (and one of 8 s that failed to compile); judge runs 63 s (mine) and 283 s (A's four);
checks about 2 minutes a build. Commands in `D:/Work/Delpat/builds/tmp/restart-b/commands.txt` (scripts `run9.sh`,
`run10.sh`, counts `q10.py`, `q11.py`); A's runs:
`fickle-pen.exe judge --mind brain-a-rec[-s] --world a --decay on --food rate --reach on --readings plain --tired cost
--looks dealt --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on --contract 3 --seeds
41..46 --days 40 --threads 4 --marks 0,40 --animals 2 --inborn LIST --push-out pa/push-TAG.tsv --push-test 5
--animals-out pa/TAG.tsv --out pa/TAG.txt`.

### What A2's wasted bites fall on, why the world gave nothing, and which term carries them (30 Nov; measuring only)

**Built** (judge and boundary files only, on `push-on-a` and `brain-b-r1` alike; no file under `pen/src/brains/`):
`judge --bites-out FILE`, one row for each decision whose chosen act is a take-in on a thing or water: class as the
known-dud count (take-in record on that material), the material, the record (completed take-ins, those that brought
something), the world's reason at the decision by its own take-in rules in the world's order (`meet::take_in_calc` then
the gut's room: beyond 1 cell, above reach, wider than the mouth, has contents, material gives neither energy nor harm,
dry matter does not fit the gut; else eaten with no energy and no water, gives energy, gives water only; water with or
without a deficit), the fullness reading and the distance. The rows are joined to the decision print's chosen take-ins
animal by animal in order (day and minute must agree; mismatches counted). Terms, totals, trials, the second option,
minutes, damage and kJ come from the print; the guessed reserve change is A's `g_res_u` (millionths of a reading, whole
act); the realised change is the reserve reading at the animal's next decision minus the one at the bite.

**Predictions, before the runs** (days 14-40, all three runs):
- W1: (ii) bites fall on materials that give no energy (wood, stone, bark, comb wall, tough stalk, leaf) for 80 to 100%
  of (ii); (v) bites fall on food materials (pulps, flesh) for 90 to 100% of (v).
- W2: (v): "dry matter does not fit the gut" 60 to 95%, fullness a half or over 60 to 90%. (ii): "material gives neither
  energy nor harm" 50 to 95%, "has contents" or "wider than the mouth" making most of the rest.
- W3: the largest positive term of a (ii) bite is novelty, optimism, look or make together in 50 to 90%; its median
  reserve term at or below 0.
- W4: guessed reserve change of a (ii) bite: median within 0 ± 0.0005 of a reading, a gain in 10 to 60%; realised: a loss
  in over 80%.
- W5: the second option of a (ii) bite is another take-in on a thing in 30 to 70%; median gap under a fifth of the
  median total.
- W6: minutes a day on (ii) bites 20 to 300; damage during (ii) bites nearly all on comb wall (a guarded hive) if any.
- Joins: 0 mismatches. Checks as before: fingerprints, kit-check 122, per-animal files equal the lead's.

**Results** (worlds 41-46, 2 to a world, 40 days; days 14-40 unless said; animal-days 270 / 222 / 297 for rec
selected / rec own / rec-s selected). Joins: 60,369 / 46,661 / 76,196 bite rows, 0 mismatches, none unused. Every bite
in these runs lasted 1 minute (minutes a day on bites = bites a day).

W1, bites a day by class and material (materials with at least 1% of the class):

| | (i) | (ii) | (v) |
|---|---|---|---|
| rec selected | 37.6: sweet pulp 25.1, hopper flesh 6.1, water 6.0 | 51.2: stone 33.1, tough stalk 11.6, wood 6.0 | 81.2: sweet pulp 80.9 |
| rec own | 37.2: sweet pulp 23.1, water 7.8, hopper flesh 5.6, rotten pulp 0.5 | 22.4: stone 17.3, wood 2.8, tough stalk 2.0 | 71.6: sweet pulp 71.3 |
| rec-s selected | 49.6: sweet pulp 35.0, hopper flesh 9.9, water 4.4 | 37.2: stone 25.7, wood 4.6, tough stalk 3.9, comb wall 2.2, bark 0.5 | 88.1: sweet pulp 86.9, comb 1.0 |

(iii) 0.1 to 0.2 a day, (iv) under 0.05 a day, in all three.

W2, the world's reason at the decision (shares of the class), and the fullness reading under / at or over a half. No
(ii) or (v) bite brought energy or water.

| | (v) reasons | (v) full <½ / ≥½ | (ii) reasons | (ii) full <½ / ≥½ |
|---|---|---|---|---|
| rec selected | gut room .616, above reach .384 | .213 / .787 | wider than the mouth .416, neither energy nor harm .362, has contents .216, gut room .005 | .731 / .269 |
| rec own | gut room .653, above reach .347 | .205 / .795 | neither energy nor harm .601, wider .308, contents .086, gut room .005 | .769 / .231 |
| rec-s selected | gut room .643, above reach .348, wider .009 | .188 / .812 | neither energy nor harm .488, wider .402, contents .106, above reach .003, gut room .001 | .767 / .233 |

By reason: every (v) bite refused for gut room had the reading at or over a half (13,507 / 10,380 / 16,837); the (v)
bites above reach split 4,666 / 3,750, 3,255 / 2,267, 4,843 / 4,255 (under / over). Reason by material (shares of the
class): (v) is sweet pulp, gut room .612 / .648 / .639 and above reach .384 / .347 / .348. (ii): stone wider than the
mouth .328 / .233 / .233, stone neither energy nor harm .318 / .541 / .459, tough stalk with contents .216 / .086 /
.106, wood wider .074 / .066 / .096, wood neither .044 / .060 / .029, comb wall wider - / - / .055.

W3, the chosen bite's terms, medians, per minute as the print gives them ("other" = total minus the twelve terms, 0 in
all; look and make 0 in all; wat, cold, future 0 at the median):

| | rows | res | dmg | tired | changed | novel | disagree | optimism | total | trials |
|---|---|---|---|---|---|---|---|---|---|---|
| rec sel (i) | 10,142 | 7.5926 | -.0014 | -.0068 | .0018 | .0103 | .0616 | .0134 | 7.7779 | 16 |
| rec sel (ii) | 13,812 | -.2471 | .2662 | 0 | 0 | .0012 | .0125 | .0016 | .0677 | 49 |
| rec sel (v) | 21,923 | 1.1862 | .0487 | 0 | 0 | .0033 | .0230 | .0042 | 1.3911 | 29 |
| rec own (i) | 8,254 | 4.3319 | -.0107 | -.0015 | .0039 | .0178 | .0561 | .0103 | 4.5065 | 12 |
| rec own (ii) | 4,965 | -.1560 | .0007 | 0 | 0 | .0038 | .0154 | .0018 | -.0855 | 27 |
| rec own (v) | 15,902 | .6653 | -.0010 | 0 | .0001 | .0052 | .0164 | .0026 | .7405 | 23 |
| rec-s sel (i) | 14,734 | 6.1640 | -.0168 | -.0156 | .0032 | .0151 | .0513 | .0121 | 6.2668 | 13 |
| rec-s sel (ii) | 11,039 | -.1937 | .0087 | 0 | 0 | .0022 | .0092 | .0017 | -.0606 | 36 |
| rec-s sel (v) | 26,169 | 1.0106 | .0004 | -.0010 | .0001 | .0033 | .0166 | .0028 | 1.0798 | 29 |

The largest positive term (shares):

| | (i) | (ii) | (v) |
|---|---|---|---|
| rec selected | res .822, dmg .114, disagree .036 | dmg .673, disagree .173, res .104, wat .022 | res .606, dmg .221, disagree .150 |
| rec own | res .770, disagree .091, dmg .072 | disagree .403, dmg .364, res .151, novel .057 | res .643, disagree .197, dmg .108, novel .045 |
| rec-s selected | res .897, dmg .065, disagree .022 | dmg .488, disagree .324, res .112, novel .060 | res .647, dmg .176, disagree .154 |

W4, the guessed change of reserve for the bite (`g_res_u`, as a reading) beside the realised change (reserve reading at
the animal's next decision minus at the bite; **the print gives the reading to 4 decimals, so 1-minute changes show as
steps of 0.0001**):

| | (i) guessed median, share a gain | realised | (ii) guessed | realised | (v) guessed | realised |
|---|---|---|---|---|---|---|
| rec selected | +.001326, .842 | +.0007, .838 | -.000053, .149 | -.0001, 0 | +.000220, .634 | -.0001, 0 |
| rec own | +.001002, .794 | +.0007, .779 | -.000052, .218 | -.0001, 0 | +.000195, .672 | -.0001, 0 |
| rec-s selected | +.001578, .910 | +.0008, .910 | -.000052, .158 | -.0001, 0 | +.000286, .666 | -.0001, 0 |

W5, the option that came second (the best other explained option, or the best walk to a place or to a block from the
first option's measuring terms), shares, and the median gap (bite total minus the second's):

| | (ii) second | (ii) gap | (v) second | (v) gap |
|---|---|---|---|---|
| rec selected | approach a thing .363, walk to a place .218, take-in a thing .094, rest .080, grip .069, walk to a block .052, retreat .046 | .1372 | take-in a thing .664, approach a thing .119, push .068, strike .047, grip .042 | .0670 |
| rec own | approach a thing .417, retreat .160, walk to a place .113, grip .071, rest .066, take-in a thing .051 | .1178 | take-in a thing .607, approach a thing .150, grip .087, push .047, walk to a place .045 | .0687 |
| rec-s selected | approach a thing .389, walk to a place .130, take-in a thing .113, grip .095, rest .085, retreat .063 | .1003 | take-in a thing .593, approach a thing .162, push .063, strike .057, grip .054 | .0951 |

W6, minutes a day on bites: (i) 37.6 / 37.2 / 49.6; (ii) 51.2 / 22.4 / 37.2; (iii) 0.2 / 0.1 / 0.2; (v) 81.2 / 71.6 /
88.1. Damage during (ii) bites: rec selected, comb wall 13 bites, 2 with damage, 0.00059 a day, all other materials 0;
rec own, comb wall 7 bites, 1 with damage, 0.00036 a day, others 0; rec-s selected 0 (comb wall 639 bites, none with
damage).

W7, by thirds (days 1-13 / 14-26 / 27-40): bites a day, (ii) share, (v) share:

| | bites a day | (ii) | (v) |
|---|---|---|---|
| rec selected | 105.5 / 233.1 / 111.6 | .122 / .318 / .267 | .522 / .471 / .490 |
| rec own | 136.9 / 180.7 / 80.0 | .195 / .165 / .184 | .488 / .564 / .502 |
| rec-s selected | 166.9 / 199.6 / 152.3 | .184 / .149 / .289 | .492 / .580 / .409 |

Against my predictions: W1 met (all (ii) on stone, wood, tough stalk, comb wall, bark; (v) sweet pulp and comb). W2 (v)
gut room 60 to 95% met (62-65%); full ≥½ 60 to 90% met (79-81%); (ii) "neither energy nor harm" 50 to 95%, **wrong** for
rec selected (36%), met for the others (60%, 49% **wrong**). W3 novelty/optimism/look/make 50 to 90% as largest, **wrong**
(under 7%; damage and disagreement carry it); reserve term at or below 0, met. W4 guessed within 0 ± 0.0005, met; gain
10 to 60%, met (15-22%); realised a loss over 80%, met (no gain at all at the print's resolution). W5 another take-in on a
thing 30 to 70%, **wrong** (5-11%; an approach is second most often); gap under a fifth of the total, **wrong** (the
(ii) totals are near 0 or negative; the gap is larger than the total). W6 20 to 300 minutes met; damage nearly all on
comb wall, met (all of it).

Checks: fingerprints `7893a699eac57686`, `d39a6674758b4538`, `d21914cf7fc02c27` and kit-check 122 on `push-on-a`
(and on `brain-b-r1` with the tool cherry-picked, built 73 s: the same three, kit-check 122); per-animal files with `known` left out equal the lead's `rec-sel-2.tsv`,
`rec-own-2.tsv`, `s-sel-2.tsv` byte for byte. Tool commit ba17905 on `push-on-a`, cherry-picked to `brain-b-r1` as
7dc736b. Machine time: build 71 s; judge runs 74 + 122 + 107 s with the print (prints 3.8, 4.5, 4.6 GB, deleted after
counting); counting about 6 minutes. Commands in `commands.txt` (`run11.sh`; counts `q12.py`, `q13.py`), the runs:
`fickle-pen.exe judge --mind brain-a-rec[-s] --world a --decay on --food rate --reach on --readings plain --tired cost
--looks dealt --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on --contract 3 --seeds
41..46 --days 40 --threads 4 --marks 0,40 --animals 2 --inborn LIST --decisions-out pa2/print-TAG.tsv --decisions-days
1..40 --bites-out pa2/bites-TAG.tsv --animals-out pa2/TAG.tsv --out pa2/TAG.txt`.

### What carries A2's bites on known duds; what sweet pulp gives with and without gut room (30 Nov; measuring only)

**Added** (boundary file only, on `push-on-a` and `brain-b-r1`): the bites file now carries a `read` row at every
decision (act chosen, reserve and damage readings to 7 places; the print gives 4), just before that decision's bite
row. It joins the print's decisions animal by animal in order (day, minute and act must agree). D4's stored value of
rest's record is not in the print and A's explain gives no record figures for rest; it would need a brain file, so it
is not had (rest's trials are).

**Predictions, before the runs** (days 14-40, the three runs as before: `brain-a-rec` selected and own, `brain-a-rec-s`
selected):
- D1: the bite's damage part above rest's in 60 to 95% of known-dud bites; the part with the largest bite-minus-rest
  difference is damage or disagreement in 70 to 100%.
- D2: the damage reading at known-dud bites above 0 in 60 to 100%; at rests, a lower median than at the bites.
- D3: the damage reading falls during rests where it is above 0; during known-dud bites it falls at a like rate.
- D5: with damage taken out of every option, the known-dud bite stays top in under 40%; without disagreement, under
  70%.
- D6: sweet pulp bites pay in over 80% under a fullness of 0.5 and in under 20% at 0.75 and over.
- Joins: 0 decisions not joined.

**Results** (days 14-40; runs in the order rec selected / rec own / rec-s selected). Joins: every decision of the print
joined its read row (0 not joined in all three); every bite row followed its read row. Known-dud bites 13,812 /
4,965 / 11,039; a rest option with an explanation was offered at every one of them.

D1, parts of the known-dud bite and of rest at the same decision, quartiles 25 / 50 / 75 (per minute, as printed).
Parts wat, changed, future, look and make are 0 at all three quartiles in all three runs.

| part | run | bite | rest | bite minus rest |
|---|---|---|---|---|
| res | sel | -.3912 / -.2471 / -.1886 | -.3532 / -.2316 / -.1534 | -.1107 / -.0635 / .0294 |
| | own | -.2547 / -.1560 / -.0500 | -.2052 / -.1473 / -.0964 | -.0876 / -.0448 / .1044 |
| | s | -.2564 / -.1937 / -.1173 | -.1981 / -.1352 / -.1123 | -.1048 / -.0590 / .0241 |
| dmg | sel | .0109 / .2662 / .3334 | .0170 / .1230 / .2881 | -.0309 / -.0019 / .1826 |
| | own | -.0352 / .0007 / .1622 | .0000 / .0126 / .0282 | -.1006 / -.0070 / .1124 |
| | s | -.0134 / .0087 / .2503 | .0087 / .0256 / .0401 | -.0481 / -.0120 / .2083 |
| tired | sel | -.0009 / 0 / 0 | .0263 / .0338 / .0400 | -.0403 / -.0356 / -.0286 |
| | own | -.0009 / 0 / 0 | .0158 / .0184 / .0217 | -.0231 / -.0188 / -.0163 |
| | s | -.0033 / 0 / 0 | .0195 / .0357 / .0398 | -.0406 / -.0379 / -.0240 |
| cold | sel | -.0001 / 0 / 0 | -.7255 / -.3848 / -.3151 | .3164 / .3872 / .8065 |
| | own | -.0001 / 0 / .0001 | -.6335 / -.4656 / -.2319 | .2336 / .4654 / .6369 |
| | s | -.0001 / 0 / .0001 | -.4332 / -.3865 / -.2975 | .2960 / .3869 / .4332 |
| novel | sel | .0002 / .0012 / .0092 | .0081 / .0117 / .0181 | -.0169 / -.0078 / -.0013 |
| | own | .0005 / .0038 / .0248 | .0187 / .0333 / .0333 | -.0321 / -.0178 / .0061 |
| | s | .0004 / .0022 / .0132 | .0181 / .0181 / .0317 | -.0297 / -.0176 / .0010 |
| disagree | sel | .0030 / .0125 / .0622 | .0006 / .0017 / .0050 | .0006 / .0088 / .0570 |
| | own | .0034 / .0154 / .0871 | .0005 / .0020 / .0040 | .0007 / .0129 / .0845 |
| | s | .0021 / .0092 / .0476 | .0008 / .0018 / .0034 | .0001 / .0064 / .0456 |
| optimism | sel | .0002 / .0016 / .0120 | .0064 / .0132 / .0284 | -.0226 / -.0068 / -.0013 |
| | own | .0002 / .0018 / .0134 | .0085 / .0101 / .0176 | -.0115 / -.0081 / .0041 |
| | s | .0003 / .0017 / .0109 | .0122 / .0167 / .0226 | -.0188 / -.0148 / .0009 |
| total | sel | -.1986 / .0677 / .1601 | -.9764 / -.3204 / -.1576 | .2424 / .3903 / .8897 |
| | own | -.1747 / -.0855 / .0858 | -.7083 / -.4795 / -.3311 | .2397 / .4578 / .7639 |
| | s | -.1861 / -.0606 / .0792 | -.4929 / -.4178 / -.3339 | .2172 / .4120 / .5540 |

Bite's damage part above rest's: .482 / .413 / .457. Bite's disagreement part above rest's: .799 / .788 / .753. Part
with the largest bite-minus-rest difference: cold .743 / .752 / .754; res .126 / .170 / .130; dmg .081 / .022 / .075;
disagree .028 / .040 / .036; wat .022 / .009 / .004; the rest under .005.

D2, the damage reading (7 places), quartiles; bands exactly 0 / above 0 to 0.1 / 0.1 to 0.3 / above 0.3:

| | known-dud bites: quartiles | bands | all rests: quartiles | bands |
|---|---|---|---|---|
| sel | 0 / .06838 / .16733 | .287 / .344 / .163 / .206 | 0 / 0 / 0 (23,689) | .841 / .119 / .037 / .003 |
| own | 0 / 0 / .00676 | .691 / .295 / .009 / .005 | 0 / 0 / 0 (17,321) | .841 / .088 / .038 / .033 |
| s | 0 / 0 / .00855 | .657 / .327 / .016 / .000 | 0 / 0 / 0 (20,646) | .850 / .123 / .027 / .001 |

D3, change of the damage reading per minute over the act (to the animal's next decision), by band: mean, median, acts.
In every band above 0, for bites and rests alike, the median is -0.0000694 a minute.

| | band | known-dud bites: mean, n | rests: mean, n |
|---|---|---|---|
| sel | 0 | +.0000403, 3,965 | 0, 19,908 |
| | (0, .1] | -.0000694, 4,754 | -.0000687, 2,820 |
| | (.1, .3] | -.0000694, 2,247 | -.0000694, 880 |
| | > .3 | -.0000694, 2,846 | -.0000694, 73 |
| own | 0 | 0, 3,429 | 0, 14,568 |
| | (0, .1] | -.0000694, 1,463 | -.0000684, 1,524 |
| | (.1, .3] | -.0000694, 47 | -.0000694, 655 |
| | > .3 | +.0030075, 26 | -.0000694, 567 |
| s | 0 | 0, 7,253 | 0, 17,540 |
| | (0, .1] | -.0000693, 3,608 | -.0000686, 2,536 |
| | (.1, .3] | -.0000694, 176 | -.0000694, 549 |
| | > .3 | -.0000694, 2 | -.0000694, 12 |

D4, the known-dud bite's record as A's explain gives it for take-ins (millionths of a reading, whole act), quartiles;
rest: trials only (A's explain gives no record figures for rest; its stored value would need a brain file, not had).

| | sel | own | s |
|---|---|---|---|
| bite trials | 17 / 49 / 121 | 10 / 27 / 75 | 14 / 36 / 83 |
| g_dmg_u (blend) | -70.82 / -67.50 / -15.61 | -66.64 / -2.87 / 3.52 | -68.54 / -8.22 / .21 |
| g_dmgf_u (record) | -69.44 / -69.44 / -14.40 | -63.26 / -.52 / -.0002 | -66.23 / -3.76 / -.02 |
| g_dmgs_u (slow) | -176.85 / -35.92 / 101.16 | -123.71 / -12.63 / 111.53 | -114.34 / -31.35 / 44.59 |
| g_dmgw_u (worst case) | -69.13 / -64.83 / -2.86 | -60.85 / -.26 / 13.39 | -65.48 / -2.29 / 3.53 |
| sh_n (plain count) | 227 / 613 / 1,466 | 192 / 488 / 766 | 278 / 534 / 1,250 |
| sh_dmg_u (plain mean) | -69.44 / -58.79 / -40.63 | -44.37 / -38.11 / -13.09 | -43.78 / -33.13 / -23.10 |
| w_rec | .901 / .963 / .985 | .833 / .931 / .974 | .883 / .951 / .978 |
| rest trials | 3 / 4 / 5 | 2 / 2 / 3 | 2 / 3 / 3 |

D5, totals recomputed at the known-dud bite decisions (walk to a place less its wp_dmg / wp_dis; a walk to a block has
no parts and is kept as is): share where the bite is still top, and what is top instead.

| | as printed | (a) no damage part | (b) no disagreement part | (c) neither |
|---|---|---|---|---|
| sel | .998 | .035; strike .578, grip .180, push .114, take-in other .091 | .908; approach .025, rest .018, take-in .012, walk to a place .011, grip .011 | .027; strike .585, grip .184, push .114, take-in .087 |
| own | .996 | .033; strike .866, push .044, take-in .037, grip .020 | .873; approach .041, rest .024, grip .022, walk to a place .012, push .012 | .025; strike .874, push .044, take-in .033, grip .022 |
| s | .993 | .017; strike .729, take-in .133, grip .078, push .041 | .895; approach .031, rest .027, grip .016, take-in .011, push .008 | .013; strike .734, take-in .129, grip .079, push .043 |

(Acts named here are on a thing unless said.)

D6, sweet pulp, days 14-40, by fullness band (under .25 / .25-.5 / .5-.75 / .75 and over): bites; share that pay
(energy or water); mean kJ a bite; reasons of those that give nothing; median guessed reserve change (reading).

| | band | all bites: n, pay, kJ, guess | above reach: n, guess | not above reach: n, pay, kJ, guess |
|---|---|---|---|---|
| sel | <.25 | 3,052, .649, 30.5, +.000766 | 1,071, -.000043 | 1,981, 1.000, 47.0, +.001254 |
| | .25-.5 | 5,168, .304, 21.0, -.000042 | 3,595, -.000053 | 1,573, 1.000, 68.9, +.001947 |
| | .5-.75 | 4,474, .323, 25.7, -.000026 | 2,556, -.000061 | 1,918, .752, 60.0, +.001253 |
| | ≥.75 | 15,919, .111, 7.1, +.000403 | 1,194, -.000068 | 14,725, .120, 7.7, +.000431 |
| own | <.25 | 2,000, .658, 34.8, +.000787 | 684, -.000042 | 1,316, 1.000, 52.8, +.001075 |
| | .25-.5 | 3,761, .316, 20.0, -.000044 | 2,571, -.000054 | 1,190, 1.000, 63.1, +.001712 |
| | .5-.75 | 2,913, .368, 25.5, -.000023 | 1,756, -.000057 | 1,157, .927, 64.3, +.001444 |
| | ≥.75 | 12,280, .126, 7.9, +.000344 | 511, -.000069 | 11,769, .131, 8.2, +.000356 |
| s | <.25 | 2,749, .529, 28.7, +.000351 | 1,295, -.000052 | 1,454, 1.000, 54.2, +.001112 |
| | .25-.5 | 7,113, .501, 27.9, +.000332 | 3,548, -.000054 | 3,565, 1.000, 55.6, +.001618 |
| | .5-.75 | 6,037, .463, 36.1, +.000132 | 3,001, -.000062 | 3,036, .922, 71.8, +.001634 |
| | ≥.75 | 20,314, .127, 8.6, +.000446 | 1,254, -.000069 | 19,060, .136, 9.2, +.000466 |

Every bite above reach paid nothing (reason "above reach"); every bite not above reach that paid nothing was refused
for gut room ("dry matter does not fit the gut"). In the "all" rows the reasons of those that gave nothing: under .5,
above reach 1.000; .5-.75, above reach .843 / .954 / .927 and gut room .157 / .046 / .073; .75 and over, gut room .916
/ .952 / .929 and above reach .084 / .048 / .071.

D7, other food materials with 200 bites or more (none of these bites was above reach):

| | band | hopper flesh: n, pay, kJ, guess | comb (s only): n, pay, kJ, nothing, guess |
|---|---|---|---|
| sel | <.25 / .25-.5 / .5-.75 / ≥.75 | 499, 1, 114.1, +.003637 / 325, 1, 110.8, +.003627 / 332, 1, 109.7, +.003409 / 554, .897, 101.9, +.003028 | - |
| own | same bands | 405, 1, 112.3, +.003635 / 249, 1, 116.1, +.003709 / 222, 1, 119.2, +.003584 / 424, .892, 100.8, +.003139 | - |
| s | same bands | 909, 1, 110.4, +.003602 / 837, 1, 112.2, +.003638 / 543, 1, 106.3, +.003307 / 715, .913, 93.9, +.002934 | 6, .333, 486.7, wider 1.0, -.000016 / 98, .020, 31.6, wider .917 gut room .083, +.000142 / 160, .006, 8.7, wider .616 gut room .384, -.000051 / 103, 0, 0, wider .854 gut room .146, -.000036 |

The hopper flesh bites that gave nothing (at .75 and over) were all refused for gut room. Comb is in the table because
some of its bites paid.

Against my predictions: D1 damage part above rest's 60 to 95%, **wrong** (41-48%); largest difference damage or
disagreement 70 to 100%, **wrong** (cold 74-75%: rest's cold part is negative, the bite's is 0). D2 damage reading above 0
at known-dud bites 60 to 100%, met for sel (71%), **wrong** for own (31%) and s (34%); rests' median lower, **wrong**
(both medians 0 for own and s). D3 met (the same fall, -0.0000694 a minute, during bites and rests). D5 without damage
under 40%, met (1.7-3.5%); without disagreement under 70%, **wrong** (87-91%). D6 sweet pulp pays over 80% under 0.5,
**wrong** for the bites as a whole (30-66%: above-reach bites pay none), met for those not above reach (100%); under
20% at 0.75 and over, met (11-13%).

Checks: fingerprints `7893a699eac57686`, `d39a6674758b4538`, `d21914cf7fc02c27` and kit-check 122 on `push-on-a`
(build in `fickle-push-on-a-target`, 76 s, deleted) and on `brain-b-r1` with the change cherry-picked; per-animal files
with `known` left out equal the lead's `rec-sel-2.tsv`, `rec-own-2.tsv`, `s-sel-2.tsv` byte for byte. Commits:
19da038 on `push-on-a`, e7901c9 on `brain-b-r1`. Judge runs with the print: rec own 112 s, rec-s selected 76 s, rec
selected 60 s. Rec selected's first attempt stopped after 32 s and wrote no out file; my script deleted its error output
before I read it, so the cause is not known. The rerun with the same command exited 0 and its per-animal file equals the
lead's. Prints deleted after counting; counts in `D:/Work/Delpat/builds/tmp/restart-b/pa3/q14-*.txt` (script
`q14.py`), bite files `pa3/bites-*.tsv`, commands in `commands.txt` (`run12.sh` and the rerun line).

### Random picks, cold at the stone bites, and the day at three random-pick shares (30 Nov; measuring only)

**E1, how the print marks a random pick: it does not.** The decision print's `dec` row carries the brain's reason code
(need, kind, strength). `brain-a-rec` gives kind 2 for a random pick, and also gives kind 2 when the novelty bonus
outweighs the largest part of the chosen option (`pen/src/brains/brain_a.rs`, the pick near line 2165 and the reason near
line 2370). So kind 2 does not tell a random pick apart, and nothing else in the print does. As ordered, E1 stops
here. (The boundary could rebuild the mark from outside the brain: the brain draws stream 0 of the decision's draws and
picks at random when that draw is under the square of inborn place 16 while it learns. That would copy the brain's rule
into the judge, so I have not done it without a ruling.)

**Added for E2 and E3** (boundary file only, both branches): the bites file's `read` rows now also carry the tiredness
and cold readings (7 places) and the light (inner place 0).

**Predictions, before the runs** (days 14-40; dark = light under 0.5 at the decision):
- E2: known-dud bites in the dark 40 to 90%; the cold reading at them exactly 0 in over 50%; rest's cold part
  negative in the dark and in the light alike; the cold reading during rests with it above 0 falls no faster than during
  bites.
- E2: rest's trials under 5 at the known-dud bites in over 60%; among all chosen rests, under 5 in under 40%.
- E3: at 9% and 25% random picks, kJ gained a day above the base list's; minutes of rest in the dark with the tiredness
  above 0.5 under 60 a day at every list.

**Results** (`brain-a-rec`, lists `lead-dice/lists/bred.inb` (2.2%, the same file as `best-g09.inb`), `bred-eps0.3.inb`
(9%), `bred-eps0.5.inb` (25%); days 14-40; animal-days 270 / 297 / 324). Every decision of each print joined its read
row (0 not joined). Dark = light reading under 0.5 at the decision; an act's minutes and kJ go where its decision was.

E2, known-dud bites: 13,812 (base) / 5,605 (9%) / 3,366 (25%); in the dark .437 / .409 / .435. The cold reading at them
is exactly 0 in .994 / .999 / .996 (light .999 / .999 / .997, dark .988 / .998 / .993); its quartiles are 0 / 0 / 0 in all.

| | bite's cold part, light | rest's cold part, light | bite's cold part, dark | rest's cold part, dark |
|---|---|---|---|---|
| base | -.0001 / 0 / 0 | -.5991 / -.3449 / -.2616 | -.0001 / 0 / 0 | -.8764 / -.3970 / -.3621 |
| 9% | -.0005 / 0 / .0010 | -.3231 / -.2491 / -.0056 | -.0005 / 0 / .0004 | -.4308 / -.2914 / -.2126 |
| 25% | -.0012 / 0 / .0014 | -.2266 / -.0411 / -.0005 | -.0007 / 0 / .0019 | -.3468 / -.1084 / -.0024 |

Change of the cold reading per minute over the act (to the animal's next decision), by light and cold band: mean,
median, acts. (Cells not shown had no acts.)

| | act, light | band 0 | (0, .1] | (.1, .3] | > .3 |
|---|---|---|---|---|---|
| base | dud bite, light | +.0000024, 0, 7,767 | -.0388, -.0160, 8 | -.1152, -.1072, 2 | - |
| | dud bite, dark | +.0000135, 0, 5,961 | -.0012, +.0010, 69 | -.1161, 1 | -.3153, -.3095, 4 |
| | rest, light | +.0000606, 0, 10,836 | -.00091, -.00085, 110 | -.00192, -.00086, 53 | - |
| | rest, dark | +.0001162, 0, 12,176 | +.00046, +.00061, 234 | -.00002, +.00060, 259 | -.00007, +.00061, 13 |
| | strike, light | 0, 0, 3,053 | -.0521, 1 | - | - |
| | strike, dark | 0, 0, 2,573 | -.0013, 1 | - | - |
| 9% | dud bite, light | 0, 0, 3,308 | - | -.1752, -.1465, 2 | - |
| | dud bite, dark | +.0000517, 0, 2,290 | -.0012, -.0012, 3 | -.2019, -.1627, 2 | - |
| | rest, light | +.0000597, 0, 9,639 | -.00082, -.00084, 89 | -.00084, -.00084, 13 | - |
| | rest, dark | +.0001478, 0, 12,089 | +.00016, +.00060, 201 | +.00030, +.00060, 113 | +.00041, +.00060, 8 |
| | strike, light | 0, 0, 3,943 | - | - | - |
| | strike, dark | 0, 0, 2,503 | +.0009, 1 | - | - |
| 25% | dud bite, light | 0, 0, 1,898 | -.0530, -.0399, 4 | -.1210, 1 | - |
| | dud bite, dark | +.0003546, 0, 1,453 | -.0238, +.0009, 4 | -.0590, -.0014, 4 | -.3103, -.3063, 2 |
| | rest, light | +.0001519, 0, 8,560 | -.00094, -.00084, 82 | -.00251, -.00084, 30 | -.0395, 1 |
| | rest, dark | +.0003783, 0, 12,631 | +.00061, +.00060, 155 | -.00066, +.00060, 148 | -.00276, +.00064, 41 |
| | strike, light | 0, 0, 4,551 | -.0180, -.0187, 3 | -.1768, -.1494, 2 | - |
| | strike, dark | +.0000095, 0, 2,922 | -.0492, -.0661, 7 | -.0880, +.0010, 8 | -.3194, 1 |

Rest's trials at the known-dud bites: quartiles 3 / 4 / 5 (base), 3 / 4 / 8 (9%), 5 / 12 / 32 (25%); under 5 trials
.520 / .629 / .222. Trials of every rest the animal chose, days 14-40: 18 / 41 / 81, 10 / 23 / 43, 12 / 28 / 53; under 5
.053 / .094 / .080.

E3, the day per animal-day, light | dark (minutes; walks split by A's own measuring term `walk_kind`: 1 or 2 a place it
remembers, 3 unknown ground; "other handling" is strike, push, grip, release):

| | base | 9% | 25% |
|---|---|---|---|
| rest | 407.4 \| 469.9 | 328.0 \| 418.0 | 267.7 \| 400.6 |
| move on | 2.5 \| 10.7 | 3.1 \| 3.6 | 6.1 \| 6.0 |
| walk to a remembered place | 54.5 \| 76.7 | 131.9 \| 173.3 | 193.2 \| 194.2 |
| walk to unknown ground | 21.1 \| 23.2 | 21.0 \| 31.0 | 35.0 \| 37.6 |
| approach | 68.5 \| 16.7 | 71.5 \| 9.4 | 71.4 \| 8.9 |
| retreat | 9.5 \| 7.9 | 21.9 \| 10.1 | 33.4 \| 9.4 |
| take in | 112.6 \| 58.1 | 85.6 \| 30.0 | 56.4 \| 21.6 |
| other handling | 43.2 \| 57.2 | 56.7 \| 44.8 | 56.8 \| 41.7 |
| kJ gained | 1,775.4 \| 545.1 | 2,326.6 \| 678.5 | 2,431.2 \| 855.4 |
| kJ a minute not resting | 5.692 \| 2.175 | 5.940 \| 2.245 | 5.376 \| 2.679 |
| tiredness, minute-weighted median | .0021 \| .0000 | .0312 \| .0021 | .0531 \| .0104 |
| tiredness, upper quartile | 1.0000 \| 1.0000 | 1.0000 \| 1.0000 | .3826 \| .2347 |
| rest in the dark with tiredness above .5 | 10.0 | 13.3 | 20.7 |

Beside E3, from the read rows alone (minutes to the next decision): share of minutes with the tiredness reading above .5,
rest | all other acts: base light .014 | .677, dark .021 | .824; 9% light .039 | .573, dark .032 | .703; 25% light .047
| .309, dark .052 | .412.

Against my predictions: E2 dark 40 to 90% met (41-44%); cold exactly 0 over 50% met (99%+); rest's cold part negative in
light and dark met; cold falls no faster in rests than in bites, met where both have acts (rests in the dark with cold
above 0: the median rises). Rest's trials under 5 at the dud bites over 60%, met at 9% only (52%, 63%, 22%); among chosen
rests under 40%, met (5-9%). E3 kJ above base at 9% and 25%, met (3,005 and 3,287 a day against 2,321); dark rest with
tiredness above .5 under 60 minutes, met (10-21).

Checks: fingerprints `7893a699eac57686`, `d39a6674758b4538`, `d21914cf7fc02c27` and kit-check 122 on `push-on-a`
(built in `fickle-dice-b-target`, 70 s, deleted) and on `brain-b-r1` with the change cherry-picked; the base list's
per-animal file with `known` left out equals the lead's `rec-sel-2.tsv` byte for byte. Commits: 8e02e83 on
`push-on-a`, d84d482 on `brain-b-r1`. Judge runs with the print: 82 s (base), 99 s (9%), 88 s (25%); all exited 0.
Prints deleted after counting; error output of all three kept in `D:/Work/Delpat/builds/tmp/restart-b/pa4/*.err`.
Counts `pa4/q15-*.txt` (`q15.py`), the tiredness by act `q16.py`; commands in `commands.txt` (`run13.sh`).

### Per-world rows, a compare script, the floor mind, and the frame table on worlds 1 to 46 (30 Nov)

Ruling on E1 (coordinator): the random-pick mark is not rebuilt in the boundary; Builder A will mark it in the brain's
own print. E1 waits for that.

**F1, built** (judge file only; `brain-b-r1` and `push-on-a`): `judge --worlds-out FILE` writes one row per world made
from the per-animal readings, so the two agree: world (seed), born (animal rows: founders and any born later),
animal-days lived and kJ eaten (sums of the block rows), kJ a day lived (their ratio), alive at the end of the run,
alive at or above birth fat (fat at the last mark at or above fat at mark 0, each rounded to whole kJ as the per-animal
file prints them; `-` without a mark 0), deaths by the world's cause: thirst (`water`), hunger (`energy`), damage (any
source), other. `--worlds-out` turns the per-animal readings on (a reading only); the per-animal file is written only
with `--animals-out`.

**F2, built:** `docs/research/agentb/compare-worlds.py FIRST SECOND` (second minus first, world by world): for kJ a day
lived, alive, and alive at or above birth fat, each file's mean and sd over worlds, the mean of the differences, their
sd (n - 1), se (sd / sqrt n), sum, and the worlds where the second is above, below, equal.

**F3, the floor mind: `random`, already in the code** (`pen/src/boundary.rs` `Random`, registered in
`pen/src/brains.rs`, on the plain-readings list). At every decision it takes one of the offered options, each with the
same chance, by the contract's draws (`d.below(stream, options)`, the stream being its own count of decisions, as the
scripted minds draw). It reads nothing else and never walks to a place. No new mind was written, so every name is
unchanged.

**Predictions for F4, before the runs** (worlds 1-46, 40 days, exam flags, marks 0 and 40; kJ a day lived pooled over
the run):
- `random`: kJ a day 100 to 900 at every size; alive at day 40 under 30% of those born at 2 to a world; most deaths by
  thirst.
- grazer: 3,000 to 5,000 kJ a day at 2 to a world, falling to 1,200 to 2,500 at 8; alive 90 to 100% at 2, 70 to 95% at 8;
  at or above birth fat over 80% of the living at 2, under 30% at 8.
- told finder: 4,000 to 6,500 at 2, 1,800 to 3,200 at 8; alive 95 to 100% at every size; at or above birth fat over 80%
  of the living at every size.
- sd over worlds of kJ a day: 10 to 35% of the mean for the grazer and the finder, larger as a share for `random`.

**F1, checked:** the lead's two runs (`brain-a-rec`, worlds 1-40, 2 to a world, `bred.inb` and `bred-eps0.3.inb`)
rerun on `push-on-a` b7ccf05 with `--animals-out` and `--worlds-out`. The per-animal files are the same as the lead's
`f-bred-base-2.tsv` and `f-bred-e30-2.tsv` byte for byte (the `known` rows this build appends left out). The world rows
recomputed from the per-animal files (script `q18.py`): 40 worlds compared, 0 differ in born, animal-days, alive, at or
above birth fat or any cause of death; largest kJ difference 0.0010 (the per-animal file prints block kJ to 3 places),
for both files. Run times 186 s and 216 s. Checks on that build: `7893a699eac57686`, `d39a6674758b4538`,
`d21914cf7fc02c27`, kit-check 122 pass, 0 fail.

**F2, checked** on that pair (first `bred.inb`, second `bred-eps0.3.inb`), 40 worlds in both:

| measure | first mean (sd) | second mean (sd) | difference mean | sd | se | sum | above / below / equal |
|---|---|---|---|---|---|---|---|
| kJ a day lived | 1,706.0 (688.3) | 2,678.5 (647.8) | 972.6 | 631.2 | 99.8 | | 37 / 3 / 0 |
| alive | | | 0.20 | | 0.11 | 8 | 11 / 5 / 24 |
| alive at or above birth fat | | | 0.85 | | 0.12 | 34 | 26 / 0 / 14 |

The lead's count: gain 973, se 100, above in 37 of 40, 8 more alive. They agree.

**F4, the frame** (worlds 1-46, 40 days, exam flags, marks 0 and 40; `push-on-a` b7ccf05; per-world files in
`D:/Work/Delpat/builds/tmp/restart-b/frame/`, table by `q17.py`). Born is the founders only in every run (no births).
kJ a day lived: pooled (all kJ over all animal-days) and as the mean of the worlds; sd over worlds of the per-world
value. Fat up: alive at day 40 with fat at or above birth fat.

| mind, to a world | kJ a day pooled | mean of worlds | sd over worlds | born | animal-days | alive | fat up | thirst | hunger | damage | other | run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `random`, 2 | 215 | 208 | 125 | 92 | 201 | 0 | 0 | 35 | 0 | 57 | 0 | 11 s |
| `random`, 4 | 231 | 229 | 90 | 184 | 392 | 0 | 0 | 76 | 0 | 108 | 0 | 13 s |
| `random`, 6 | 231 | 230 | 83 | 276 | 602 | 0 | 0 | 122 | 0 | 154 | 0 | 12 s |
| `random`, 8 | 231 | 229 | 65 | 368 | 819 | 0 | 0 | 188 | 0 | 180 | 0 | 15 s |
| grazer, 2 | 4,074 | 4,074 | 311 | 92 | 3,680 | 92 | 92 | 0 | 0 | 0 | 0 | 17 s |
| grazer, 4 | 2,866 | 2,866 | 316 | 184 | 7,360 | 184 | 120 | 0 | 0 | 0 | 0 | 21 s |
| grazer, 6 | 2,107 | 2,106 | 225 | 276 | 11,019 | 271 | 0 | 0 | 5 | 0 | 0 | 21 s |
| grazer, 8 | 1,685 | 1,680 | 134 | 368 | 14,299 | 298 | 0 | 0 | 70 | 0 | 0 | 25 s |
| told finder, 2 | 5,189 | 5,189 | 117 | 92 | 3,680 | 92 | 92 | 0 | 0 | 0 | 0 | 22 s |
| told finder, 4 | 4,219 | 4,219 | 131 | 184 | 7,360 | 184 | 184 | 0 | 0 | 0 | 0 | 30 s |
| told finder, 6 | 3,103 | 3,103 | 130 | 276 | 11,040 | 276 | 276 | 0 | 0 | 0 | 0 | 38 s |
| told finder, 8 | 2,418 | 2,418 | 104 | 368 | 14,720 | 368 | 368 | 0 | 0 | 0 | 0 | 45 s |

All twelve exited 0 with empty error output. Against my predictions: `random` 100 to 900 kJ a day met (208 to 231),
alive under 30% met (0), most deaths by thirst not met (damage the larger cause at 2, 4 and 6; thirst 188 to damage 180
at 8). Grazer 3,000 to 5,000 at 2 met (4,074), 1,200 to 2,500 at 8 met (1,685); alive 90 to 100% at 2 met (100%), 70
to 95% at 8 met (81%); fat up over 80% of the living at 2 met (100%), under 30% at 8 met (0). Told finder 4,000 to
6,500 at 2 met (5,189), 1,800 to 3,200 at 8 met (2,418); alive 95 to 100% met (100% at every size); fat up over 80%
met (100% at every size). sd 10 to 35% of the mean: grazer 7.6 / 11.0 / 10.7 / 8.0%, met at 4 and 6 only; told finder
2.3 / 3.1 / 4.2 / 4.3%, not met; `random` a larger share (60 / 39 / 36 / 28%) met.

### The day's ledger by kind of act and kind of travel (30 Nov; measuring only)

Runs: worlds 41-46, 2 to a world, 40 days, exam flags, the decision print and the bites file; days 14-40 counted. The
grazer; `brain-a-rec` on `bred.inb` (2.2% random) and on `bred-eps0.4.inb` (16%); `brain-a-rec-s` on `bred.inb`. No
code change: the print, the bites file (read rows: act, reserve, light; bite rows: material, the world's reason) and
`--worlds-out` give it all (script `q19.py`). Walks are split by A's measuring term `walk_kind`; the grazer gives
none, so its walks are "walk, kind not given". A piece is a thing (by its number) on which the animal's first take-in
brings energy or water; its travel is the last travel act since the animal's previous piece ("none" if none).

**Predictions, before the runs:**
- L1: rest is 50 to 70% of the day's minutes for A's minds and its reserve change negative; take-in the only kind with
  a positive reserve change summed over the day.
- L2: sweet pulp over 60% of kJ eaten for every run; the mean kJ of a paying take-in 40 to 120.
- L3: at 16% random, pieces a day above the 2.2% run, and most pieces after a walk to a remembered place.
- L4: a walk to a remembered place followed by a paying take-in within 60 minutes in 30 to 70%; walk to unknown ground
  lower.
- L5: median minutes not resting between paying take-ins under 30 for every run.
- L6: Builder A's mark has not reached `push-on-a` (no word); skipped.

**Changed before the runs:** the coordinator's word came that A's mark `pick_rnd` is on `brain-a` at 2061b30 (on the
first option's terms: 0 by the totals, 1 a fresh random pick, 2 a stretch repeat, arm k only). `push-on-a` is rebased
onto 2061b30 with my seven judge and boundary commits on top (now 06fc3e8); L is run on that build, with L6, and E1 is
done from the same prints plus two more runs (9% `bred-eps0.3.inb`, 25% `bred-eps0.5.inb`), script `q20.py` (q19 plus
L6 and E1). E1's classes are the bites file's known-dud classes: (i) a take-in on it brings energy or water now (pays),
(ii) known dud, (iii) tried 1 to 4 times, (iv) never tried, (v) a food that paid before and gives nothing now.

**Predictions for L6 and E1, before the runs:**
- L6 (16%): random travel acts followed by a paying take-in within 60 minutes less often than travel acts by the
  totals, by 10 to 40 points; pieces per 100 minutes of travel higher after random travel than after travel by the
  totals.
- E1: share of decisions picked at random about the list's share while it learns: 1.5 to 3% (2.2%), 6 to 12% (9%),
  10 to 20% (16%), 18 to 32% (25%). Bites picked at random are known duds less often than bites by the totals at every
  list (the known-dud share of random bites under half that of bites by the totals) and pay more often; (v) bites
  nearly all by the totals.

**L7 and L8 added by the coordinator** (the ledger by age band; what the chosen options rest on), counted by `q21.py`
from the same runs; the first ledger run was stopped after two runs and all six rerun (`run18.sh`) so the prints are
kept for it. Walks are not printed options, so in L8 their totals are A's terms `wp_tot` and `wb_tot` and a chosen
walk's total `ch_tot`; a walk's own record count is not in the print; the novelty of a walk to unknown ground is not in
the print (only `wb_op`); a chosen walk that is not the best of its kind has only the sum of its pulls (`ch_pull`).
**Predictions, before the runs:** L7: for A's minds, minutes of travel a day and pieces per 100 minutes of walking to a
remembered place fall from days 16-25 to 31-40, and rest minutes rise; the grazer's tables change by under 15%. L8:
the chosen option's record has 20 or more trials in over 70% of choices by the totals from day 16 on, and 0 trials in
under 5%; random picks have 0 trials far more often; the pulls to the untried on the chosen option shrink with age.

**Results** (run20 on the M1 build, read rows with the air; plus `rec-e16-d60`, 16% list from year day 60; rec-e09's
print was lost to a full disk and rerun as run27. Counts in `restart-b/pa7/q20-*.txt` and `q21-*.txt`; prints kept).
Per-animal checks: rec-base and s-base give the lead's rec-sel-2 and s-sel-2 animals files; rec-e09 and rec-e25 the E
job's. Outcomes (12 animals, 40 days):

| run | random share (E1) | kJ a day | alive | at or above birth fat | rest min a day (14-40) | paying take-ins a day | pieces a day | bites a day | known dud / pays now (all bites) |
|---|---|---|---|---|---|---|---|---|---|
| grazer | - | 4,122 | 12 | 12 | 944 | 64.0 | 64.0 | 64.0 | 0 / 1.000 |
| rec-base (2.2%) | .0216 | 2,080 | 10 | 2 | 877 | 33.9 | 31.5 | 170.1 | .301 / .221 |
| rec-e09 | .0897 | 2,744 | 11 | 6 | 746 | 47.1 | 46.6 | 115.6 | .163 / .426 |
| rec-e16 | .1603 | 2,900 | 10 | 7 | 726 | 48.2 | 48.0 | 93.6 | .152 / .520 |
| rec-e25 | .2502 | 3,096 | 12 | 7 | 668 | 48.4 | 48.2 | 78.0 | .133 / .635 |
| s-base | .0218 | 3,193 | 11 | 6 | 695 | 47.6 | 45.2 | 175.1 | .212 / .283 |
| rec-e16-d60 | .1600 | 2,327 | 8 | 2 | 456 | 78.5 | 78.0 | 109.9 | .050 / .717 |

E1 random bites against bites by the totals, known dud / pays now: rec-base .316 / .221 against .301 / .221; e09 .407
/ .253 against .161 / .427; e16 .396 / .270 against .147 / .524; e25 .409 / .312 against .125 / .644.
L7 by band (days 1-5, 6-15, 16-25, 31-40), rest minutes / travel minutes / pieces per 100 minutes of walking to a
remembered place: rec-base 653, 856, 749, 976 / 434, 288, 225, 150 / 2.77, 3.30, 4.63, 3.88; rec-e16 320, 728, 643,
855 / 683, 407, 462, 322 / 3.01, 4.16, 4.21, 4.79; s-base 275, 541, 616, 801 / 719, 453, 342, 306 / 3.03, 3.70, 4.44,
3.05; grazer 853, 946, 949, 940 / 455, 307, 329, 351 (kJ a day 3,204, 4,155, 4,346, 4,224). Air (minute-weighted),
light / dark: .26 / .18 (days 1-5) rising to .47 / .39 (31-40) in every year-day-0 run; rec-e16-d60 .55 / .46 falling to
.30 / .22. Rest's cold part (best rest offered), light: rec-base -.272, -.320, -.330, -.329; rec-e16 -.346, -.199,
-.202, -.018; s-base -.266, -.330, -.319, -.124; rec-e16-d60 -.0001, -.010, -.125, -.232.
L8, choices by the totals, 20+ trials / 0 trials, days 16-25 and 31-40: rec-base .543 / .010, .542 / .046; rec-e16 .469
/ .036, .408 / .064; s-base .524 / .008, .453 / .089. Random picks, 0 trials: rec-base .034, .038; rec-e16 .018, .021;
s-base .022, .043. Novelty on the chosen printed option, by band: rec-base .486, .077, .063, .174; rec-e16 .570, .167,
.150, .226; s-base .395, .081, .056, .312. Rest best overall (share of decisions), days 31-40: rec-base .233, rec-e16
.283, s-base .227, rec-e16-d60 .024 (its chosen record at 0 trials .591 of choices in days 31-40).

**Predictions against the results:**
- L1: rest 50 to 70% of minutes: rec-base 61% and rec-e16 50% right, s-base 48% wrong. Reserve change of rest negative
  and take-in the only positive kind: right in every run.
- L2: sweet pulp over 60% of kJ: right (grazer 74%, rec-base 69%, rec-e16 71%, s-base 67%); mean kJ of a paying
  take-in 40 to 120: right (66 to 71).
- L3: pieces a day at 16% above 2.2%: right (48.0 against 31.5). Most pieces after a walk to a remembered place: wrong;
  most pieces have no travel since the previous piece (rec-base 23.4 of 31.5, rec-e16 29.7 of 48.0).
- L4: walk to a remembered place then paying within 60 minutes in 30 to 70%: rec-base .593, s-base .537 right, rec-e16
  .722 wrong; walk to unknown ground lower: wrong in all three (.699, .649, .739).
- L5: median under 30: right (2 to 4).
- L6 (16%): random travel paying within 60 minutes less often by 10 to 40 points: wrong (remembered place random .738,
  by the totals .699; unknown ground .708 against .754). Pieces per 100 minutes higher after random travel: right (4.88
  against 3.13; 6.72 against 4.23).
- E1: random shares in the four ranges: right (.022, .090, .160, .250). Random bites known duds under half as often as
  bites by the totals, and paying more often: wrong at every list (random bites are known duds more often and pay less
  often). (v) bites nearly all by the totals: right (random bites 0.35 to 2.2 a day).
- L7: travel minutes fall from 16-25 to 31-40: right (rec-base, rec-e16, s-base); pieces per 100 minutes of remembered
  walks fall: rec-base and s-base right, rec-e16 wrong (4.21 to 4.79); rest minutes rise: right; the grazer's tables
  change by under 15%: right (travel +7%, kJ -3%, rest -1%).
- L8: 20+ trials in over 70% of choices by the totals from day 16: wrong (.41 to .54). 0 trials under 5%: right in
  days 16-25, wrong in days 31-40 for rec-e16 and s-base (.064, .089). Random picks 0 trials far more often: wrong
  (more often in 2 of 6 cells). Pulls shrink with age: wrong after day 16 (novelty rises from 16-25 to 31-40 in all
  three).

### Thin rests: what rest beats when the reserve is low (R1, 30 Nov; measuring only)

Runs: `brain-a-rec` on `bred-eps0.4.inb` (A3), worlds 41-46, 2 to a world, 40 days, exam flags, decision print days 3-12,
born at year day 60 (`--start-day 60`) and in spring (no `--start-day`). Count (`q24.py`): decisions where the chosen act
is rest and the reserve reading is under 1; for those the mean total and its parts for the chosen rest, the best move-on,
the best walk to a remembered place (A's terms `wp_*`, with the place promise `wp_pr`) and the best take-in offered. The
air reading (third inner place, the air's warmth over 40) is added to the bites file's read rows for this (boundary file,
a reading only).

**Predictions, before the runs:** thin rests are a larger share of decisions at day 60 than in spring (by 1.5 to 3
times); at them the cold reading is above 0 in over 50% at day 60 and under 20% in spring; rest's largest part is its
cold part at day 60 and its tiredness part in spring; the best walk to a remembered place has the larger reserve part
but a total below rest's in over half of them.

**Results** (all decisions joined to a read row; parts are A's printed per-minute terms, absent counted 0; a walk has no
`look` or `make` term in the print, rest and the others no place promise):

| | day 60 | spring |
|---|---|---|
| decisions, days 3-12 | 34,926 | 45,495 |
| rest with reserve reading under 1 | 9,932 (.2844) | 6,610 (.1453) |
| mean air reading at those | .4627 | .2486 |
| cold reading above 0 at those | .0080 | .0177 |

Mean total and parts at those decisions:

| born | option | n | total | res | wat | dmg | tired | cold | novel | disagree | optimism | changed | place promise |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| day 60 | rest (chosen) | 9,932 | .20289 | -.16308 | -.00011 | .35301 | .00991 | -.00107 | .00191 | .00023 | .00209 | 0 | - |
| day 60 | best move-on | 9,932 | -.11625 | -.45214 | -.00052 | .34082 | -.01552 | .00023 | .00434 | .00184 | .00470 | 0 | - |
| day 60 | best walk to a remembered place | 9,932 | .08804 | -.42472 | -.00035 | .39384 | -.01792 | .00308 | .05244 | .01082 | .05840 | 0 | .01246 |
| day 60 | best take-in offered | 5,208 | -7.49522 | .16270 | .26857 | -8.22686 | -.01533 | .00221 | .07404 | .15255 | .07936 | .00754 | - |
| spring | rest (chosen) | 6,610 | .16821 | -.21313 | -.00672 | .39112 | .01300 | -.02131 | .00215 | .00035 | .00274 | 0 | - |
| spring | best move-on | 6,610 | -.28452 | -.62739 | -.02396 | .36011 | -.01103 | .00158 | .00542 | .00296 | .00780 | 0 | - |
| spring | best walk to a remembered place | 6,610 | -.07200 | -.59180 | -.03695 | .45901 | -.01487 | .02978 | .02606 | .01096 | .03748 | 0 | .00834 |
| spring | best take-in offered | 3,594 | -6.19025 | -.12791 | -.10178 | -6.22857 | -.01009 | .00757 | .03992 | .16588 | .06229 | .00244 | - |

The terms `future`, `look` and `make` are 0 in every row. Against my predictions: thin rests a larger share at day 60, met
(1.96 times); cold reading above 0 in over 50% at day 60, not met (.8%), under 20% in spring, met (1.8%); rest's largest
part the cold part at day 60, not met (damage part .353 is the largest, cold -.001), tiredness part in spring, not met
(damage part .391); best walk with the larger reserve part, not met (its reserve part is more negative than rest's in both),
total below rest's on the mean, met in both (I counted means, not the share of decisions).

Run times 97 s (day 60) and 58 s (spring), both exit 0; build: `push-on-a` with M1 and the air column (below), fingerprints
`7893a699eac57686`, `d39a6674758b4538`, `d21914cf7fc02c27`. Counts `pa8/q24-*.txt`, script `q24.py`, error output kept in
`pa8/*.err`.

### R2: the same two prints over all decisions (30 Nov; measuring only)

Counts by `q25.py` on reruns of the R1 prints (the R1 prints had been deleted; the reruns give R1's count exactly), light
| dark. (a) share of decisions by the chosen act; (b) mean readings at the decision; (d) share of decisions offering a
rest where a take-in offered has a total above the best rest's, and distinct things that are targets of offered options
within reach.

| | day 60 | spring |
|---|---|---|
| decisions | 20,222 \| 14,704 | 26,964 \| 18,531 |
| rest | .2351 \| .3673 | .1080 \| .2121 |
| move-on | .0016 \| .0033 | .0022 \| .0032 |
| walk to a remembered place | .0803 \| .1267 | .1042 \| .1708 |
| walk to an unmet block | .0228 \| .0376 | .0357 \| .0738 |
| handling | .2449 \| .2761 | .2922 \| .3144 |
| take-in | .2395 \| .1306 | .2451 \| .1540 |
| approach | .1519 \| .0450 | .1822 \| .0548 |
| retreat | .0239 \| .0133 | .0304 \| .0168 |
| reserve, water | .8388, .0432 \| .8176, .0588 | .7669, .0413 \| .7567, .0454 |
| damage, tiredness | .2875, .1844 \| .2878, .1594 | .3919, .5698 \| .3809, .6047 |
| cold, air | .0000, .5114 \| .0003, .4348 | .0004, .2924 \| .0011, .2123 |
| take-in above best rest | .3715 \| .2276 | .4301 \| .2870 |
| things within reach | 5.24 \| 3.35 | 4.50 \| 3.77 |

(c) mean total; parts res, wat, dmg, tired, cold, novel, disagree, optimism, place promise (changed, future, look, make 0):
- day 60, best rest: L .1190 (-.2030, -.0041, .3034, .0178, -.0029, .0035, .0007, .0036); D .1708 (-.1717, -.0057, .3270,
  .0158, -.0016, .0030, .0005, .0035).
- day 60, best move-on: L -.1218 (-.4483, -.0156, .3443, -.0151, .0003, .0051, .0019, .0057); D -.1265 (-.4470, -.0235,
  .3466, -.0155, .0003, .0049, .0020, .0057).
- day 60, best walk to a remembered place: L .6651 (-.4071, -.0178, .4176, -.0168, .0023, .0767, .0123, .0816; promise
  .5163); D .9740 (-.3690, -.0245, .4068, -.0174, .0026, .0577, .0108, .0677; .8393).
- spring, best rest: L -.0829 (-.2520, -.0099, .4284, .0287, -.3014, .0102, .0014, .0117); D -.0501 (-.2165, -.0114,
  .4249, .0282, -.2971, .0092, .0012, .0115).
- spring, best move-on: L -.1669 (-.5490, -.0375, .4131, -.0105, .0013, .0055, .0026, .0075); D -.1884 (-.5600, -.0455,
  .4107, -.0104, .0010, .0053, .0027, .0078).
- spring, best walk to a remembered place: L .7180 (-.5583, -.0449, .5499, -.0098, .0202, .0446, .0113, .0830; .6221);
  D .8267 (-.5451, -.0626, .5293, -.0090, .0191, .0252, .0098, .0334; .8268).

Runs 97 s (day 60) and 62 s (spring); prints kept in `pa8/print-r2-*.tsv`.

### M1 and M2: a world of two kinds of mind, and how often a newborn perceives the finder (30 Nov)

**M1, built** (push-on-a 6cf1157; judge, boundary and finder files): `--mind2 NAME --mind2-count K [--inborn2 FILE]
[--look-limit2 M]`, the last K animals of each world made afresh under NAME before anything else is set on the brains;
the first mind's inborn list goes to the first mind's animals only. The finder takes a look limit of its own through a new
trait method (`set_look_limit`, a no-op for every other mind; saved only when set). With `--mind2` the animal, block and
day rows end with the mind's name. `--watch-out FILE` (a reading only): every first-mind animal counts, per run day, the
minutes in which a second-mind animal is among what it senses (after every minute), its decisions and those sensing one,
and the distinct acts (animal, minute begun, act) whose watching block reached it at a decision, with fed, changed and the
target row known, and the fed acts' materials. The read rows of the bites file carry the air reading.
Checks: fingerprints unchanged, kit-check 122 pass; the grazer's animals file (worlds 41-46) the same as before M1;
`--mind2 brain-a-rec --mind2-count 1 --inborn2 bred.inb` beside `--mind brain-a-rec --inborn bred.inb` gives the plain
run's 759 rows once the mind column is taken off.

**M2** (finder, look limit 120, and A3, one each to a world, worlds 41-46, 40 days, exam flags), per A3 animal-day lived:

| band | animal-days | minutes perceiving | decisions | sensing it | acts | fed | changed | target known |
|---|---|---|---|---|---|---|---|---|
| day 1 | 6 | 16.8 | 480.5 | 8.7 | 2.17 | 1.83 | 2.17 | .33 |
| day 2 | 6 | 11.7 | 431.3 | 4.3 | 1.17 | 1.17 | 1.17 | .50 |
| day 3 | 5 | 15.4 | 478.8 | 12.6 | 1.20 | 1.00 | 1.20 | .20 |
| day 4 | 4 | 10.0 | 481.5 | 3.5 | 1.00 | 1.00 | 1.00 | 0 |
| day 5 | 4 | 2.5 | 521.2 | 1.0 | .50 | .25 | .50 | .25 |
| days 6-40 | 140 | 8.9 | 395.9 | 4.0 | .64 | .56 | .64 | .24 |

Fed materials: sweet pulp 10 and grub flesh 1 (day 1); hopper flesh 3, grub flesh 2, sweet pulp 2 (day 2); sweet pulp 3,
hopper flesh 2 (day 3); sweet pulp 4 (day 4); sweet pulp 1 (day 5); days 6-40 sweet pulp 53, grub flesh 14, hopper flesh
9, tuber flesh 2. Animals perceiving it at all on days 1-5: 6, 5, 2, 2, 2. With watching off: the same minutes and
decisions, every watching count 0, and the same outcomes: A3 2,793 kJ a day, 4 of 6 alive, 3 at or above birth fat (1
damage, 1 thirst); finder 5,408, 6 of 6, 6. Run times 22 s and 20 s.

### T1 and T2: the Tender, a finder that keeps near the newborn (30 Nov)

**T1, built** (push-on-a 017c03e; scripted-mind file `finder.rs`, boundary tool list): `tender`, the finder (look
limit as given) with one rule before anything else: at each decision, when the nearest other living animal is farther
than half the newborn's sight (sight 12 cells by day and 3 in the dark, `mind::sense`; so 6 and 1.5), it walks toward
it (a go-to aimed at that animal's block). It knows where the other animal is from the world's positions, as the
knower knows things; it is a test tool, not a mind. With `--mind2 tender` absent nothing changes: fingerprints
7893a699eac57686, d39a6674758b4538, d21914cf7fc02c27; kit-check 122 pass. Watch rows gain the mean distance (cells)
to the nearest living watched animal.

**T2** (A3 with the bred list and the Tender, one each to a world, worlds 41-46, 40 days, exam flags, watching on). No
prediction was written before this run. Per A3 animal-day lived:

| band | animal-days | minutes perceiving | decisions | sensing it | acts | fed | changed | target known |
|---|---|---|---|---|---|---|---|---|
| day 1 | 6 | 546.5 | 572.8 | 284.2 | 9.33 | 3.17 | 7.17 | 6.17 |
| day 2 | 6 | 498.7 | 401.5 | 152.8 | 8.17 | 1.67 | 6.00 | 6.50 |
| day 3 | 5 | 414.0 | 427.2 | 145.0 | 3.40 | .40 | 1.40 | 2.40 |
| day 4 | 5 | 327.0 | 511.0 | 169.4 | 7.80 | 2.40 | 5.00 | 4.40 |
| day 5 | 5 | 292.4 | 456.0 | 134.4 | 8.00 | 2.20 | 5.60 | 3.60 |
| days 6-40 | 175 | 55.4 | 462.3 | 12.9 | .85 | .29 | .60 | .51 |

Animals perceiving it at all on days 1-5: 6, 6, 5, 3, 3; on days 6-40: 3. Fed materials: sweet pulp 9, grub flesh 8,
comb 2 (day 1); sweet pulp 6, grub 4 (day 2); comb 1, hopper 1 (day 3); sweet pulp 6, grub 3, hopper 2, comb 1 (day 4);
sweet pulp 8, grub 2, comb 1 (day 5); days 6-40 sweet pulp 35, grub 10, tuber 4, hopper 1, comb 1. Minutes perceiving
per animal, days 1-5: w41 651 531 409 591 489; w42 429 792 679 563 389; w43 625 656 434 0 0; w44 442 100 0 0 0; w45
602 420 79 0 0; w46 530 493 469 481 584 (the zeros follow the Tender's death). Mean distance between the two by run day
(over animal-days lived): 11.5, 11.8, 13.3, 10.4, 11.5, 11.3, 10.7, 8.1, 9.0, 10.2, 6.8, 9.4, 11.3, 10.6, 9.3 (days
1-15; no pair alive after day 15).
Outcomes: A3 202 animal-days, 3,390 kJ a day, 5 of 6 alive, 5 at or above birth fat, fat 22,519 at day 0 and 36,445 at
the end (1 death, damage); Tender 39 animal-days, 934 kJ a day, 0 of 6 alive (thirst 5, hunger 1). Run time 49 s.

### C1 and C2 for I1 (30 Nov): predictions, written before the counts

run24 (Builder A's r15, read only) lost I1 and I3: "memory allocation of 379977728 bytes failed" and "... 1113325568
bytes failed", exit 127. The PC was short of memory because my ledger script q21 held every option's terms of a
3.9 GB print (30 GB). q21 now keeps a few numbers a decision; its output on the rec-base print is checked against the
old one before any ledger count from it is used. I1 and I3 are run again (run25). The twin without is I1's list with
place 63 at 0.
- C1 I1 (X1, take-in, wetness, water reading; KB 1.87): pairs reaching n = 0 in both twins 10 to 40; the gap over the
  gap at n = 0 at or under KB / (KB + n) at n = 1, 2, 3 and 5, and above it at one or more of n = 10, 20 (few pairs).
- C2 I1, days 21-40: believed take-ins a day without over with 0.7 to 1.1 (the bar is 0.5 or more).

**Results** (run25; the q21 rewrite gives byte-identical output on the rec-base print). The twin without (I1's list with
place 63 at 0) also has place 64 at 0, so it serves I3 as well; the lists differ from it only at 63 (I1, -0.1445) and
64 (I3, +0.0195).

C1 I1 (X1, blend term g_wat_u, millionths; KB 1.87):

| n | pairs | mean guess with | without | mean gap | gap / gap at 0 | KB / (KB + n) |
|---|---|---|---|---|---|---|
| 0 | 20 | -79,848 | -25,082 | 67,257 | 1.000 | 1.000 |
| 1 | 15 | -122,534 | -96,116 | 27,841 | .414 | .652 |
| 2 | 14 | -47,692 | -12,294 | 39,713 | .590 | .483 |
| 3 | 13 | -38,062 | 8,223 | 58,752 | .874 | .384 |
| 5 | 12 | -27,218 | -333 | 30,044 | .447 | .272 |
| 10 | 10 | -11,294 | -8,885 | 10,454 | .155 | .158 |
| 20 | 8 | -1,826 | -13,764 | 12,781 | .190 | .086 |

C1 I3 (X3, slow part bs_dmg_u only): pairs 153, 130, 87, 65, 51, 37, 25 at n = 0, 1, 2, 3, 5, 10, 20; gap 8,396,
7,164, 6,943, 6,478, 6,452, 5,894, 4,832; gap / gap at 0 1.000, .853, .827, .772, .769, .702, .576 against .652, .483,
.384, .272, .158, .086 at n = 1 to 20.
C2, days 21-40: I1 with 141 believed take-ins over 240 animal-days (.588 a day), without 127 over 202 (.629), without /
with 1.070. I3 with 1,293 strikes over 200 animal-days (6.465), without 1,386 over 202 (6.861), 1.061.
Predictions: C1 I1 pairs 20, inside 10-40, right; at or under the bar at n = 1 right, at n = 2, 3 and 5 wrong (.590,
.874, .447 above it); above it at n = 10 or 20 right (n = 20). C2 I1 1.070, inside 0.7-1.1, right.

### `soft`, built (30 Nov; push-on-a bc6b77e, boundary and judge files)

`--change soft --change-at D` sets the change minute D x DAY on every animal's brain, whatever its mind (the same day
count as the world's changes: run day 10 is minute 14,400, the first minute of printed day 11). When a strike on a thing
begun at or after that minute closes, the damage its strike drove back into the striker's own bare part
(`meet::Outcome::damage`, now summed on the open act) is taken back from the animal's damage and its "strike" source,
before the outcome and the readings are made. A hive's guard (0.08 a strike, the only guard in the world) still hurts; an
animal killed by its strike before the act closes is not brought back. Checks: fingerprints unchanged, kit-check 122 pass.
A3 bred list, worlds 41-46, 25 days: no change and soft at day 40 give the same animals file and the same print (the text
differs only by the header line and the wall time); soft at day 10, strikes on things on printed days 11-25: 13,226
other than comb wall, 0 with damage (without the change 3,462, of them 896 with damage, summed 2.344); comb wall 48, 12
with damage, summed .960. Printed days 1-10 the same in both.

### J1 to J5 (30 Nov, evening): disk, the merged build, the mended Tender, the belief checks, the watching test

**J1.** Prints deleted by the lead's ruling (D: 22.23 GB free before, 56.04 after); kept: the rec-e16 and rec-e16-d60
prints and every file under 1 MB. New branch `push-on-a2` = brain-a 9774b93 with push-on-a merged (a539aaf; my 10
commits, M1 resting on the 7 before it). Checks: kit 122, the three fingerprints; brain-a-rec on the A3 list (and on
bred.inb), worlds 41-46, against A's r19 (copied as bin/a-ref19.exe): identical but for the 217 `known` rows my judge
adds with --measures on (808 lines against 591).

**J2.** The Tender mended (e6b3175): it tends only with its water store (1 - water need) at or above 0.5 and fat plus
gut energy at or above that of a newborn body for its full lean mass; else the finder's choice. `--tender-lines` for
tuning inside the lead's limits. At (0.5, 1): Tenders 6 of 6 alive; usable watched acts 7.89 a day on days 1-5 (13.25
received), 7.56 on days 6-40; mean distance 19.3 on days 1-5; newborns (A3) 2,736 kJ a day, 5 of 6 alive, 3 thriving.
The other four settings in the lead's order also kept 6 of 6 Tenders and 6.40 to 8.86 usable acts a day.

**J3, J4** were started before I wrote predictions; none is claimed for them.

**J5 predictions, before the runs** (newborns, brain-a-rec-w beside the mended Tender, worlds 41-46): W = 0 gives the
files of brain-a-rec beside the same Tender, the mind name aside; the share of options on days 1-5 with a seen pull
above 0 is 0 at W = 0 and 0.02 to 0.15 at 101/256 and 202/256; kJ a day on days 1-5 within 300 of W = 0 at both W
(spring); the first paying take-in of a material seen taken in by the Tender comes earlier at W = 202/256 than at W =
0 in more worlds than later.

**Results, J3 to J5 and the counts after** (numbers handed in by message; files in `restart-b/pa15` to `pa18` and
`pa17/q30-*.txt`, `q31-all.txt`):
- J3 (C1, I3, blend g_dmg_u): gap / gap at 0 .832, .752, .706, .834, .734, .420 at n = 1, 2, 3, 5, 10, 20 (pairs 130 to
  25), above KB / (KB + n) at every n. The floor (animal 0 against animal 1 of the twin without; a new run, the prints
  having been deleted): (gap - floor) / (the same at 0) for I3 -.434, .107, .706, 1.997, 1.168, 1.554; for I1 -.626,
  -.011, -.375, -.561, .151, -.260.
- J4 (C3 on soft at run day 20): I3 6 of 10 animals fell under a fifth (median 79 trials, 3 of 6 at 10 or fewer), 4
  never; the twin without 3 of 11 (median 4, all 3 at 10 or fewer), 8 never. Believed strikes a day rose after the
  change in both (I3 12.25 to 33.49; twin 6.84 to 28.49).
- J5: the W = 0 check held (animals, watch and bites files); the newborns' figures are in the hand-in. Against my
  predictions: the check right; pull shares .134, .115, .097, .100, inside 0.02 to 0.15, right; days 1-5 kJ within 300
  of W = 0 in spring (1,868 and 2,130 against 1,852), right; earlier first take-ins at W = 202/256 than at 0 in more
  worlds than later, counted over (world, material) where the two differ: spring 9 earlier, 5 later, right; year day
  60: 5 earlier, 6 later, wrong.
- K1 to K3 (from the kept prints): in the hand-in.

**H2b, written before the runs** (A3 on push-on-a2 with H2b readings: the drive, memory size, cut flags, last-five
cuts, cuts and evictions per key, the plain count `sh_n` on every fiddle; judge side: the target changed / moved, new
food within 1 cell at the next decision). My predictions, numbers only:
- F1: in days 81-109 the median count n of the chosen fiddle's record is under 3, and over 60% of fiddle choices have
  n under 3; the plain life count `sh_n` median is 10 or more times the median n.
- F2: the optimism part is the largest positive part on the median fiddle in both bands; the pull to the unsure is
  under a tenth of it.
- F3: over 30% of autumn fiddle choices had a cut in the record's last five learnings; and the record of a fiddle was
  evicted at least once for over 30% of autumn choices.
- F4: under 5% of autumn fiddles are followed within 5 minutes by a take-in that gave kJ.
- F5: the best other option is rest in more decisions than any other kind, in autumn.
- F6: an animal meets 20 or more distinct leaf looks in days 81-109.

**H2b, F1-F3 results** (push-on-a2 30b690a + fc86383, build `restart-b/fickle-h2-target`; the reports are
`restart-b/pa19/F13-spring.txt` and `F13-autumn.txt`, the pickles `pa19/q32-*.pkl`, the prints deleted after counting).
Checks: fingerprints held; kit 122 after the kit row was mended for the new dec column (121 before the mend); the
animals files of both 40-day runs equal the earlier A3 file (pa13/e16-a2.tsv), and equal A's r19 A3 file once the
known rows are left out; the 109-day animals files of the three 109-day runs are the same. Prints: 1.28 and 1.09 GB for
days 21-30 and 31-40, 4.78 GB for days 81-95 and 5.18 GB for days 96-109 (over 2 GB; deleted when counted).
- F1: autumn median n 0 for every top row (n = 0 at 95.5% of all fiddle choices; n under 3 at 96.1%); the plain life
  count median 229 (grip leaf 564). Spring median n 9, n under 3 at 25.2%, life count median 37.
- F2: autumn medians a minute: total 7.53, optimism 4.01, unsure 0.0022, damage 0.20, reserve -0.36, water 0,
  novelty 3.00, rest 0.73; drive median 106, 90th 475. Spring: total 0.20, optimism 0.023, novelty 0.030; drive 59, 92.
- F3: autumn cuts are rare: a cut in the last five learnings at 1.0% of fiddle choices, 0.3 cuts per 100 fiddles;
  the key had been evicted from the 256-key memory at 95.7% of choices, and at 82.1% it had been evicted after every
  trial but at most one; the memory held 256 keys at every fiddle choice in both bands. Spring: 19.7% and 5.1 per 100,
  evicted 22.8%. Count before a cut mean 14.4 (spring) and 14.9 (autumn); after, C0 + 1 = 2.07.
- Against my predictions: F1 right (median n under 3 and over 60% under 3 in autumn; life count far above n). F2
  right (optimism the largest positive part, the unsure pull under a tenth of it) in autumn; in spring the damage
  part (0.28) is larger than optimism (0.023), wrong there. F3 cut share over 30%: wrong (1.0%); evicted over 30%:
  right (95.7%).

**H2b, F4-F6 results** (`restart-b/pa19/F46-spring.txt`, `F46-autumn.txt`, from the same pickles):
- F4 autumn, all fiddles: the target changed after 62.4%, was moved or lifted after 54.2%; new food within 1 cell
  at the next decision after 44.1%; a take-in that gave kJ within 5 minutes after 8.0% (55.7 kJ when so); body damage
  0.0066 per 100. Spring: 33.3%, 26.1%, 14.3%, 12.8% (128 kJ), 0.058.
- F5 autumn: the best other option was another fiddle at 124,807 of 131,962, then approach 3,728, take-in 1,929, rest
  1,165; median margin 0.074 a minute. Where a take-in on leaf was offered and a fiddle chosen (109,361): take-in
  total 2.54 (reserve 2.57, optimism 0.009, novelty 0.005) against the fiddle 7.62 (optimism 4.00, novelty 3.00,
  reserve -0.35, rest 0.79). Spring, sweet pulp bringing energy offered and a fiddle chosen (1,396): take-in 4.55
  against fiddle -0.11.
- F6: one distinct leaf look per animal in days 81-109 (9 animals with leaf options); leaf (look, act) pairs with a
  record at their last sight median 3, full keys 10.
- Against my predictions: F4 under 5%: wrong (8.0%). F5 rest the commonest best other: wrong (another fiddle, and
  rest fourth). F6 20 or more looks: wrong (1).

**Arm M, written before the runs** (push-on-a2 with `--forget fewest|oldest`, `--mem 256|1024`, `--records-out`;
build `restart-b/fickle-m-target`). The touch clock is the brain's own minutes since birth (`clock`, the sum of its acts'
minutes): Senses.tick is 0 under contract 3, and for one animal any clock that rises at every decision orders touches
the same way as the world's minute, since no two decisions share a minute. Reading never made a record before this arm
(the guess reads `find` only; only learning calls `entry`), and that is kept. My predictions, numbers only:
- R0: the default animals file equals H2b's.
- R1 (M1): autumn fiddles fall below 50% of decisions (H2b 77.3%); fiddle choices with count 0 below 30% (H2b
  95.5%); alive at day 109 at least 4 of 12 (default 4).
- R2 (M2): autumn fiddle choices with count 0 below 20%.
- R3: M1 alive at day 109 of 80 above the default's on the same worlds.

**Arm M, R0 and R1 results** (push-on-a2 e82b862; the first build deadlocked on three locks of the new rule in one
struct literal, mended before any count; files `restart-b/pa20`, prints deleted when counted, each under 1.7 GB):
- R0: the default animals file equals H2b's; `--forget fewest --mem 256` gives the same file. Fingerprints held, kit 122.
- R1 (M1), days 81-109: fiddles 20.3% of decisions (default 77.3%); fiddle choices with count 0 22.0% (95.5%);
  median count 10 (0); key thrown out at least once 25.5% (95.7%); handling minutes a day 359.7 (664.5), kJ a
  handling minute 10.8 (2.39), kJ a day 3,890 (1,591); take-in on leaf offered at 63,949 decisions, a leaf take-in
  chosen at 39,141 (30,894 gave energy). Days 21-40: fiddles 23.4% (25.4%), count 0 9.2% (17.7%), median 11 (9),
  thrown out 12.3% (22.8%), handling minutes a day 187.9 (184.9), kJ a handling minute 17.9 (16.8). Alive at days
  40/80/109: 12/12/11 of 12 (default 10/9/4). Different records made by day 40/80/all: 432-575 / 576-826 / 761-1042.
- Against my predictions: R0 right; fiddles under 50% right (20.3%); count 0 under 30% right (22.0%); alive at 109 at
  least 4 right (11).
- R2 (M2, `--mem 1024 --forget fewest`), days 81-109: fiddles 24.4%; count 0 8.3%; median count 14; thrown out at
  least once 0.5%; records held at fiddle choices p10 827, median 999, p90 1,024; handling minutes a day 351.0, kJ a
  handling minute 9.15, kJ a day 3,212; leaf take-in offered 63,653, chosen 38,695 (28,463 gave energy). Alive at
  40/80/109: 11/11/11 (one comb-wall death in days 0-10). Records made by day 40/80/all: 491-649 / 682-888 /
  889-1,299 (the early death 341). My prediction (count 0 under 20%): right (8.3%).
- R3 (worlds 1-40, 109 days, no prints; M1 872 s, the default from the same build with `--forget fewest` 830 s, 4
  threads): alive at days 40/80/109 of 80: M1 73/68/62, default 71/60/18; worlds 1-20: M1 35/33/29, default 34/28/4;
  worlds 21-40: M1 38/35/33, default 37/32/14. Deaths in days 81-109: M1 6 (strike damage 5, energy 1), default 42
  (energy 29, strike damage 10, water 3). Food a day for days 1-40/41-80/81-109: M1 3,328/3,069/3,738, default
  3,189/2,515/1,509; handling minutes a day: M1 239/178/364, default 245/197/712. Mean fat of the living at day 109:
  M1 29,543 kJ (62), default 35,065 kJ (18). My prediction (M1 alive at 109 above the default): right.

**The push test on the mended mind, written before the runs.** Tool: the push test and known-dud count of 36a48bc
(brain-b-r1; on push-on-a as 3096169, merged into push-on-a2), build `restart-b/fickle-m-target` (push-on-a2
e82b862). Counts by `q35.py`, which applies q10.py's count A/B1 cell (ii) and q11.py's take-in (ii) over days 14-40;
on the old A2 files it gives 30.1% and 17.0% and the swap 0.015 / 0.021, as handed in before. My predictions:
- P4 Grazer: count 2 0%, count 1 no rows.
- P3 (no mend), A3: count 2 between 15 and 40%; the swap (same option) under 3%.
- P1 (A3 with M1): count 2 lower than P3's A3 by at least 5 points; the swap under 3%.
- P2 (S1 list with M1): count 2 under 25%.

**Push test results** (worlds 41-46, 2 to a world, 40 days, `--push-test 5`; files `restart-b/pa21`, `q35-*.txt`).
Count 2 (take-ins on days 14-40 on known duds) pooled: P1 A3+M1 5,283/33,051 = 16.0%; P2 S1+M1 3,261/24,809 = 13.1%;
P3 A3 3,956/26,117 = 15.1%; P3 S1 3,236/25,853 = 12.5%; P2i S1-i1+M1 (brain-a-rec-i) 4,101/28,294 = 14.5%; Grazer
0/20,742. Count 1 (the swap, same option) take-in / approach: P1 .017 / .027; P2 .016 / .018; P3 A3 .010 / .027; P3 S1
.007 / .025; P2i .007 / .017; Grazer no rows; the same-kind column .49-.51 (take-in) and .63-.65 (approach) in every
learning run. P3 A3's animals file equals the earlier A3 file. Against my predictions: Grazer right; P3 A3 count 2 15
to 40% right (15.1%); the swap under 3% right; P1 at least 5 points under P3: wrong (16.0 against 15.1); P2 under 25%
right.

**What the known duds are, written before the runs.** The pa21 push rows are every fifth decision and hold no terms
of the bite, so a new run is needed: P1 and P2i again (40 days, the same flags), with the bite rows (now also the
thing's number, height and whether it holds anything; a reading, push-on-a2 boundary.rs) and the decision print in
four day ranges (1-10, 11-20, 21-30, 31-40, each deleted when counted; days 1-13 for the pairs of K4). My predictions:
- K1: one material carries over half of the known-dud bites in both runs; under 20% of them are on a material that
  gave this animal energy at another bite.
- K2: "material gives neither energy nor harm" is the commonest reason; the median thing had been bitten before.
- K3: the median record count is 10 or more; the record's guessed gain is at or below 0 at the median and the general
  part's above 0.
- K5: the best other option is another take-in at most known-dud bites.

**Known-dud results** (push-on-a2 57bcc0c, build `restart-b/fickle-k-target`; fingerprints held, kit 122; every
animals file equals its pa21 run; files `restart-b/pa22/K-p1.txt`, `K-p2i.txt`, bites files kept, prints deleted).
Known-dud bites days 14-40: P1 5,283 of 33,051, P2i 4,101 of 28,294 (as count 2).
- K1: P1 stone 2,652 (50.2%), wood 1,102, tough stalk 1,038, comb wall 285, bark 144, comb 62; food elsewhere 16 (all
  comb). P2i stone 1,861 (45.4%), tough stalk 1,056, wood 898, comb wall 219, comb 41, bark 26; food elsewhere 0.
- K2: wider than the mouth 47.8% / 48.1%; material gives nothing 32.6% / 27.7%; has contents 18.4% / 24.2%; no gut
  room 1.2% / 0; above reach 3 / 1. Earlier bites on this very thing (any animal) p10/p50/p90 0/7/38 and 0/4/22.
- K3: n p10/p50/p90 5/25/226 and 4/16/76; n >= 10 4,082 and 2,768. Record's guessed gain median -67 and -65
  millionths (above 0 in 8 bites each); general part alone +285 and +440 (above 0 in 3,656 and 3,144); record's share
  .931 and .916. Largest part: damage 3,677 / 1,995, reserve 1,012 / 1,154, other 538 / 833, novelty 41 / 0,
  optimism 15 / 119.
- K4: no known-dud bite has an earlier paying bite by the same animal on a thing of the same look (0 pairs in both).
- K5: best other P1 approach 1,868, fiddle 1,112, rest 1,017, take-in 543, retreat 541, move on 202; P2i fiddle
  1,212, rest 1,180, approach 871, take-in 394, retreat 367, move on 77; margin median .137 and .177 a minute.
- Against my predictions: K1 one material over half: P1 right (50.2%), P2i wrong (45.4%); food elsewhere under 20%
  right. K2 "gives nothing" commonest: wrong (wider than the mouth); median thing bitten before: right. K3: right on
  all three. K5 another take-in commonest: wrong.

**K6, written before the run** (P2i again, 40 days, the print for days 14-40 in three ranges; a reading added on every
option: the record's and the blend's guess of the damage change and the parts' divisor, push-on-a2 brain_a.rs; the true
damage change from the bite file's read rows). My predictions:
- K6a: at known-dud bites the damage part's difference (bite less best other) has a median above 0.05 a minute, and
  damage is the largest positive share of the difference in over 40% of bites.
- K6b: the damage reading falls a minute while resting and changes less than that while handling.
- K6c: at paying bites the reserve part is the largest positive share in over 70%.

**K6 results** (push-on-a2 d88e849; fingerprints held, kit 122; each range's animals file equal to pa21's, bites equal to
pa22's; 12,594 + 9,058 + 5,875 take-ins on things with another option; largest |total - sum of the twelve parts| 0.0003.
Report `pa23/K6-p2i.txt`, tables `pa23/q38-p2i-*.pkl` and `pa23/bites-p2i-14-22.tsv` under
D:/Work/Delpat/builds/tmp/restart-b/; scripts q38.py, q39.py, run42.sh. Prints deleted.)
- Known-dud bites days 14-40: 4,101, all joined to a best other option. Total difference median 0.177 a minute (p10 .012,
  p90 1.363), positive in 3,846/4,101.
- Largest positive share: reserve 2,454, damage 697, unsure 531, chill 215, water 86, untried 37, tiredness 19, none
  positive 62 (all 62 where the best other is another take-in). Medians: reserve .154, unsure .058, damage -.008.
  "What follows", "make" are 0 in every bite; novelty, changing, look ahead never the largest.
- By best other kind (n; reserve largest; damage largest): going to something 871, 657, 115; fiddling 1,212, 687, 279;
  rest 1,180, 580, 195; another take-in 394, 159, 96; retreat 367, 301, 9; moving on 77, 70, 3.
- K6b: the record's damage guess, millionths a minute: bite median -61.4, best other -51.9; the blend's -64.5 and -54.9.
  Record n median 16 (bite) and 17 (best other). True change, millionths a minute (minutes): resting -36.1 (265,040),
  moving -47.0 (148,445), strike +2,611 (5,060), push +26.2 (9,340), grip +58.8 (7,335), take-in +49.7 (28,303), release
  -48.8 (2,955).
- K6c, paying bites days 14-40: 14,879, every 2nd, 5,000. Reserve largest in 3,765/5,000, unsure 741, damage 416.
- Graded: K6a wrong (damage median -.008, largest in 697/4,101 = 17%). K6b half right: falls while resting, but rises while
  handling, by more than it falls at rest (take-in +49.7). K6c right (75.3%).

**K7, written before the run** (P2i again, 40 days, the print for days 1-40 in five ranges; a reading added on every
option with a record: the change of the option's sum, a minute, when the slow part's share is set to 0, (a) everywhere
the share appears, (b) in the blend only). My predictions:
- K7b: the general part's reserve guess for a take-in is above 0 at the median at the 1st, 5th and 20th bite of stone,
  wood and tough stalk, and still above 0 at the 50th bite of stone.
- K7c: at the known-dud bites the general part's guess is above 0 in over 80%, for each of the three reasons.
- K7d: the median share at n follows n / (n + KB), KB 1.4766, within .01 at each n where 20 or more options sit.
- K7e: at threshold 5 the dud bite is still the highest sum in under half of the 4,101; at most 10% of the 5,000 paying
  bites stop being the highest.

**K7 results** (push-on-a2 a919c19; fingerprints held, kit 122; each range's animals file equal to pa21's, bites equal to
pa23's. Two copies of run43 were started at once by my mistake; both were killed, pa24 cleared, and the script was run
once. Report `pa24/K7-p2i.txt`, tables `pa24/q40-p2i-*.pkl`, `pa24/bites-p2i-1-7.tsv`; scripts q40.py, q41.py, run43.sh.
Prints deleted.)
- K7b, general part's reserve guess at the k-th bite (12 animals): stone 1st -15 (5/12 above 0), 5th 395, 20th 806, 50th
  2,015, 200th 259 (5 animals); wood 1st 0 (0/12), 5th 760, 20th 1,675, 50th 617, 200th none; tough stalk 1st 621, 5th
  1,784, 20th 1,012, 50th 968, 200th -64 (1 animal).
- K7c, known-dud bites by reason: wider than the mouth 1,971, median 342, above 0 in 1,347; gives nothing 1,135, median
  439, above 0 in 908; has contents 994, median 574, above 0 in 889; above reach 1. All: above 0 in 3,144/4,101. Record's
  guess median -65, blend -24, record's share .92. The brain is given the thing's width, not the mouth's.
- K7d: the median share sits on n/(n + KB) at counts rounding down to 1, 50, 100; at 2 it is .592 against .575 (counts
  cut back to 2.14 share the bin).
- K7e, dud bite still the highest of 4,101 (printed 3,846): threshold 5: 956 (a), 1,892 (b); 10: 1,768, 2,388; 20:
  2,722, 3,065. Paying bites of 5,000 (printed highest 4,910) that stop being highest: 5: 1,266, 532; 10: 1,004, 404; 20:
  660, 262.
- Graded: K7b wrong (stone and wood at the 1st bite are not above 0). K7c wrong (68% and 80.0%, not over 80%, for two
  reasons). K7d wrong at n = 2 (.017 off). K7e first half right (956 and 1,892 under 2,051), second wrong (25.8% and
  10.8% of 4,910).

**K8, written before the run** (arm E as a recount only, readings added to the print: per option with n of 2 or more
the change of its sum under arm E, versions 1 and 2, floors 1e-6 and 1e-4 of a reading, share per reading or reserve's
for all; the record's running mean of |slow - outcome| at the record's own rate; the last act's slow guess and outcome;
counts of steps. Outputs other than reserve, water and damage keep today's share in the per-reading form, since only
those three have a spread kept.) My predictions:
- K8a: version 1, floor 1e-6, share per reading: the dud bite still the highest in under 1,000 of 4,101, and under 300
  of 4,910 paying bites stop being the highest; the median reserve share is under .01 at dud bites and over .05 at
  paying bites.
- K8b: the mean miss is above 0 in every ten-day band for take-ins that did not pay, and below 0 for those that paid.
- K8c: real steps are about a fifth of all steps toward an act's outcome; about half the drawn moments come from the
  store of gain, harm or change; under 30% of real acts would enter it.

**K8 results** (push-on-a2, the K8 readings; fingerprints held, kit 122; all ten ranges' animals files equal to pa21's and
bites to pa23's; the recount with today's shares met the printed sum within 1e-6 at all 10,676,910 options with n of 2
or more. Report `pa25/K8-p2i.txt`, tables `pa25/q42-p2i-*.pkl`, `pa25/bites-p2i-1-4.tsv`; scripts q42.py, q43.py,
run44.sh. Prints deleted.)
- K8a, dud bite still the highest of 4,101 (printed 3,846) / paying bite stops being the highest of 4,910, per reading;
  reserve's share for all:
  - v1, floor 1e-6: 336 / 829; 1,207 / 916. Reserve g median: dud .000004, paying .191.
  - v1, floor 1e-4: 470 / 816; 1,733 / 731. Dud .0026, paying .190.
  - v2, floor 1e-6: 368 / 376; 1,362 / 337. Dud .000001, paying .151.
  - v2, floor 1e-4: 436 / 359; 1,629 / 123. Dud .00074, paying .151.
- K8b, mean miss (median), millionths: days 1-10 all 272 (298), paid -378 (-32), unpaid 1,048 (767); 11-20: 339, -310,
  923; 21-30: 277, -204, 837; 31-40: 213, -161, 857.
- K8c: real steps 174,935, replayed 699,692 (real .2000); drawn from the gain-harm-change store 349,738 (.4998), gains
  251,859 (.3600); real acts that would enter it 52,016 (.2973), gains 38,751 (.2215).
- Graded: K8a three of four right; wrong on the paying bites (829, not under 300). K8b right. K8c right.

**Arm E as a switch, written before the runs** (`--blend count|evidence`, push-on-a2; version 2, floor 1e-4 marked
tunable; 40 days and 160 days, worlds 41-46, 2 to a world, the candidate against itself with the switch on). "Walks to
things that are no food" counted as chosen approaches to a thing whose option the print marks as bringing no energy, per
living animal-day. My predictions:
- 40 days: count 2 under evidence below half the candidate's (pooled); take-ins a day at least 15% fewer, and the share
  giving nothing lower; kJ eaten a day within 10% of the candidate's; 12 of 12 alive at day 40 in both; thriving under
  evidence at least the candidate's.
- 160 days: alive at day 160 under evidence at least the candidate's.

**Arm E results** (push-on-a2 cb8e467; program D:/Work/Delpat/builds/tmp/restart-b/bin/fickle-pen-arm-e.exe, MD5
8ab062023f795ffb85c30861ca605dd7. Checks: fingerprints held, kit 122; animals files equal to pa21's with --blend count
and with no flag (eleven runs); the shares used equal the shares recomputed from the printed s, d, n at 5,724 shares on
1,908 options in the first 200 decisions of world 41 animal 0, largest difference 1.9e-7 (print rounding). Tables in
pa26/; the paying bites' new winners are not in the kept K8 tables, which keep only the sums.)
- 40 days, candidate / evidence: count 2 4,101/28,294 = .145 / 1,056/20,059 = .053; count 1 (take-in and approach,
  same option) 52/4,244 / 100/3,360; take-ins a day 87.3 / 67.3, giving nothing .467 / .387; kJ a day 3,010 / 2,753;
  walks to things that are no food a day 13.7 / 7.0; alive at 40 12 / 11; thriving 10 / 9; deaths none / 1 (damage, comb
  wall, day 6).
- 160 days, alive at 0, 40, 80, 109, 160: candidate 12, 12, 12, 12, 2; evidence 12, 11, 9, 8, 6.
- Graded: count 2 under half right; take-ins 15% fewer right (-23%); giving nothing lower right; kJ within 10% right
  (-8.5%); 12 of 12 alive in both wrong (11); thriving at least the candidate's wrong (9 against 10); alive at 160 at
  least the candidate's right (6 against 2).

**Item 1 and W1-W4, written before the runs** (item 1 from a K8-program print of days 14-40; W from a new build with
readings only: water and damage guesses, shares, n, s, d on take-in and strike options, and the damage each animal took by
day and source in the bite file; days 1-109, both arms). The water reading is water owed (0 full, thirst death 1.5);
"lowest quarter" is taken as the quarter nearest thirst death, owed 1.125 or more. My predictions:
- Item 1: among paying bites that stop being highest, the commonest new winner is another take-in that pays.
- W1: drinks a day fewer under evidence than under count in days 21-60, and minutes a day at 1.125 or more owed higher.
- W2: at thirsty drink decisions the share for water under evidence is below count's, and the drink is chosen less often.
- W3: strikes a day more under evidence than under count in days 81-109.
- W5 (added later, before counting; failed for "dry matter does not fit the gut" in the bite rows): sweet pulp bites
  failing so, a day, fewer under evidence than under count in days 14-40; at them under evidence the record's reserve
  guess is above 0 in over half.
- W6 (worlds 3, 6, 8, 12, 13, 16, 18, 19, days 81-109, written before the runs): strikes per animal-day more under
  evidence than under count; the median widened damage guess at strikes smaller under evidence; the damage part per unit
  of guessed damage rises with the damage reading (it is divided by the distance to the line).

**Item 1 results** (K8 program, the K8 paying bites: 5,000 of 14,879, printed highest 4,910; stop counts equal K8's; all 7
animals files equal pa21's; tables `pa27/q48-k8-*.pkl`, report `pa27/item1.txt`). New winner of the paying bites that stop
being the highest:
- v2, floor 1e-6, per reading: 376: take-in that pays 265, approach 54, fiddle 36, take-in that does not pay 17, rest 1,
  tied 3.
- v2, floor 1e-4, per reading (arm E as built): 359: pays 248, approach 52, fiddle 41, does not pay 15, rest 1, tied 2.
- v2, floor 1e-6, reserve's share for all: 337: fiddle 269, approach 59, does not pay 5, pays 4.
- v2, floor 1e-4, reserve's share for all: 123: approach 62, fiddle 51, does not pay 6, pays 4.
- Graded: right for the per-reading form (248/359 and 265/376); wrong for the reserve-share-for-all form.

**W1-W5 results** (push-on-a2 f762bb8, readings only; fingerprints held, kit 122; the W program's 40-day animals files equal
the arm E program's with both flags; worlds 41-46, 2 to a world, days 1-109; prints in pieces of 4 days to day 80 and 2
days after (one piece of 4 days, count 97-100, printed 2,097,237,342 bytes, over the 2 GB rule; it was deleted unread and
redone in 2-day pieces); every piece's bite rows to its last day equal to its arm's 109-day run, 40 of 40. Reports
`pa27/W-count.txt`, `pa27/W-evidence.txt`, `pa27/W5.txt`; tables `pa27/q49-*.pkl`; scripts q49.py, q51.py, q52.py.)
Deaths to day 109: count none; evidence 41/0 day 6.5 damage (comb wall), 41/1 day 42.5 water, 46/1 day 58.9 water, 43/1
day 107.8 damage (strike). A drink is a take-in on water while water is owed above 0.
- W1, count / evidence, per living animal-day, by band 1-20, 21-40, 41-60, 61-80, 81-100, 101-109:
  - drinks a day 3.32, 2.11, 0.91, 0.77, 0.45, 0.70 / 2.02, 0.81, 0.47, 0.49, 1.28, 1.37;
  - litres a day by drinking .041, .016, .056, .017, .002, .006 / .067, .005, .009, .007, .008, .009; in food 1.025,
    .939, .616, .822, 1.032, 1.026 / .810, .949, .782, .840, .920, .944;
  - water owed, minute-weighted: median 0 in every band in both (count .006 in 41-60); 10th centile 0 everywhere; 90th
    centile .102, .047, .182, .100, .021, .040 / .171, .038, .081, .051, .045, .057;
  - minutes a day owed 1.125 or more: 0 in every band / 0, 0, 3.4, 0, 0, 3.0 (all from the two thirst deaths and 43/1's
    last day).
- W2, decisions with a drink on offer, days 1-109:
  - owed 1.125 or more: count 0; evidence 4 (drink chosen 1/4): medians record -244 u, general -14,673 u, blend -2,977 u
    (negative = water gained), general share .0023, n 6.14, s 274 u, d 6,470 u; best other approach 3, fiddle 1.
  - the rest: count 6,160 (chosen 613 = .100): record -5,641 u, general -36,775 u, blend -13,757 u, share .1714 (p10
    .0325, p90 .5962), n 7.14, s 12,693 u, d 41,701 u; best other rest 2,196, fiddle 1,668, approach 1,115, pays 736,
    does not pay 274, other 171. Evidence 5,135 (chosen 541 = .105): record -5,112 u, general -31,993 u, blend -8,267 u,
    share .0528 (p10 .0001, p90 .5962), n 7.14, s 16,187 u, d 34,704 u; best other rest 1,635, fiddle 1,335, pays 876,
    approach 753, does not pay 441, other 95.
  - share for water median by band, count / evidence: .127, .101, .068, .154, .408, .263 / .0095, .0104, .0157, .0917,
    .206, .044.
- W3, per living animal-day by band, count / evidence:
  - strikes a day 17.80, 14.35, 8.72, 10.55, 16.57, 17.66 / 13.88, 9.26, 7.01, 6.79, 13.92, 15.76;
  - damage from strikes a day .048, .035, .024, .031, .050, .058 / .052, .034, .027, .031, .058, .068; comb wall .034,
    .006, .006, .009, .012, .010 / .040, .012, .015, .012, .009, .010; pale flesh 0, 0, 0, .008, .017, .009 / 0, 0, 0,
    .009, .015, .011;
  - harmful take-ins a day led by rotten pulp in both (.525 / .473 in days 1-20);
  - at harmful take-ins on things (630 / 542): guessed damage without widening 5,372 / 5,455 u, with 5,782 / 5,745 u;
    share for damage .1714 / .2690; n 7.14 / 5.14; s 9,031 / 8,870 u; d 7,052 / 7,928 u; harm taken .0180 / .0212;
  - at strikes (18,223 / 11,550): guessed damage -83 / -7 u, widened -59 / 1 u; share for damage .1714 / .0049; n 7.14 /
    5.00; s 26 / 43 u; d 2,393 / 3,321 u; harm taken median .00003 / .00017.
- W4, the four that died under evidence, last three days (full lines in the two reports):
  - 41/0 (days 4-6), damage reading 0.54-0.94 under evidence against 0.32-0.52 under count; comb wall bites 0, 1, 5
    against 1, 0, 0; harm taken .038, .163, .476 against .245, .040, .001.
  - 41/1 (days 40-42): water owed up to .077, .772, 1.499 against .077, .036, .149; drinks on offer 0, 1, 3, chosen 0;
    share for water .0004 at both days with an offer, blend -154 and -225 u against -17,175 and -29,153 u under count;
    350 minutes owed 1.125 or more on day 42.
  - 46/1 (days 56-58): water owed up to .183, .277, 1.486 against .194, .463, .294; drinks on offer 6, 0, 1, chosen 0;
    share .0041; under count it drank on days 57 and 58 (litres .200, .199; share .127, .117, blend -130,388 u on day
    57); 325 minutes owed 1.125 or more on day 58.
  - 43/1 (days 105-107): strikes 26, 50, 81 against 23, 15, 10; harm from strikes .041, .184, .398 against .016, .080,
    .014; pale flesh .302, 0, .306 against 0; damage reading up to .42, .48, .84 against .04, .05, .04; drinks on offer
    49 and 39 chosen 0 with share .0000 and blend -1 u on days 105-106.
- W5, failing because the dry matter does not fit the gut, per living animal-day, count / evidence:
  - days 14-40: sweet pulp 6,291/20,695 = .304 of 63.9 take-ins a day, 19.42 a day / 6,201/16,229 = .382 of 54.6,
    20.88 a day; leaf none in either; all take-ins on things 85.0 / 66.6 a day.
  - days 41-109: sweet pulp 25,351/49,076 = .517, 30.62 a day / 20,802/38,759 = .537, 32.55 a day; leaf 6,879/41,777 =
    .165, 8.31 a day / 9,642/34,272 = .281, 15.09 a day.
  - at them under evidence, days 14-40, sweet pulp (6,201 joined): general share for the reserve median .0672; general
    reserve gain median 601 u, above 0 in 5,389/6,201; record's 532 u, above 0 in 6,047/6,201. Days 41-109: sweet pulp
    .0551; 216 u, 14,949/20,802; record 309 u, 19,845/20,802; leaf .0184; 106 u, 7,085/9,642; record 203 u,
    9,615/9,642.
- Graded:
  - W1 right (drinks .81 and .47 against 2.11 and .91; owed 1.125 or more 3.4 against 0 minutes a day in 41-60, 0 and 0
    in 21-40).
  - W2's thirsty half cannot be graded: count has no drink decisions owed 1.125 or more. Over all drink decisions the
    share is lower (.0528 against .1714) and the drink is not chosen less often (.105 against .100).
  - W3 wrong: strikes 13.92 and 15.76 against 16.57 and 17.66 a day.
  - W5 first half wrong (20.88 against 19.42 a day); second half right (6,047/6,201).

**W6 results** (W program; worlds 3, 6, 8, 12, 13, 16, 18, 19, 2 to a world, 160 days, marks 0,40,80,109,160; print of
days 81-95 on the 160-day run and of days 96-109 on a run to day 109 whose bite rows to day 109 equal the 160-day run's,
16 of 16. Animals rows: evidence equal to lead-dice/out/v-e-160.tsv's for those worlds, 8 of 8; count equal to
r-m-cand-160-b.tsv's, 8 of 8, once my 48 "known" rows a world are left out (the lead's file has none). Largest print
1,746,825,135 bytes. Reports `pa28/W6-evidence.txt`, `pa28/W6-count.txt`; (e) rows `pa28/W6e-*.tsv`; tables
`pa28/q53-*.pkl`, `pa28/bites-*.tsv` (days 80-110). Scripts q53.py, q54c.py, q54d.py, q55.py, run46c.sh.) A fault first:
run46b's W6 loop lost its world number to the clock variable of its run helper, and two runs started with world numbers
1,796,091,395 and 1,796,091,530; both were killed, their files deleted unread, and W6 redone by run46c.sh, which refuses a
world above 46. Days 81-109, count / evidence:
- (a) animal-days 382 / 399; strikes 6,896 = 18.05 / 6,304 = 15.80 a day.
  - By material, a day: sweet pulp 5.28 / 4.14, rotten pulp 3.24 / 2.45, leaf 3.21 / 2.39, nut case 1.77 / 1.68, wood
    1.49 / 1.78, comb wall 1.07 / 1.00, pale flesh .63 / .57, stone .37 / .48, the rest under .2 each.
  - By part: jaw 7.57 / 5.54, hindlimb (4) 3.80 / 3.58, forelimb (2) 3.55 / 3.53, tail 2.95 / 2.98, others under .13.
  - Followed by food on offer that was not at the strike's decision: 2,904/6,896 / 2,329/6,304; food newly on offer:
    leaf 3,273 / 2,591, rotten pulp 1,732 / 1,221, sweet pulp 893 / 812, pale flesh 492 / 484, others under 110.
    Strikes that changed their thing 3,532 / 2,979.
- (b) per strike, millionths of the damage reading: guessed damage median 168 / 480, widening 71 / 2, widened 296 / 505;
  true harm mean 3,363 / 4,226, median 240 / 520, max 94,890 / 92,670; share for damage .1271 / .0033; n 10.14 / 6.14;
  s 38 / 133; d 2,855 / 3,710. By material (widened guess median; harm mean, median), count / evidence:
  - sweet pulp -89 / -61; 398, 0 / 461, 0. Rotten pulp 70 / 511; 521, 30 / 690, 460. Leaf 619 / 539; 605, 450 / 828,
    620.
  - nut case 5,948 / 7,339; 10,864, 7,560 / 11,954, 8,505. Wood 15,303 / 8,854; 12,014, 11,470 / 11,873, 8,940. Stone
    25,462 / 19,368; 17,445, 20,360 / 16,832, 12,220.
  - comb wall 829 / 330; 8,231, 3,150 / 8,110, 3,150. Pale flesh -119 / -15; 777, 70 / 1,410, 80.
- (c) the damage part of the sum per unit of widened guessed damage, median, with strikes, by damage reading:
  - <0.2: 2,298 (2,862 strikes) / 2,326 (2,535); 0.2-0.4: 2,888 (2,205) / 2,884 (1,283); 0.4-0.6: 3,341 (1,346) / 3,457
    (961); 0.6-0.8: 4,344 (376) / 4,480 (1,135); 0.8 and over: 6,187 (107) / 5,468 (390).
  - Widened guess median in the same bands: 481, 438, 85, -9, -116 / 530, 534, 509, 417, 255.
  - How the part is made (`pen/src/brains/brain_a.rs`, push-on-a2 f762bb8, value_terms): line 1429 `md = (L_DMG -
    damage reading).max(guard)`; line 1434 widened damage = blend + share x spread (share = g[2] under evidence, KB/(n+KB)
    under count); line 1435 damage part = -s x A_DMG x widened damage / md.
- (d) damage taken a day: strike .0567 / .0624, pale flesh .0207 / .0297, comb wall .0096 / .0170, rotten pulp .0030 /
  .0015; healed a day mean .0908 / .0938.
- (e) deaths by strikes in these worlds over 160 days: count 6/1 day 85, 19/0 day 110; evidence the lead's nine (3/1 101,
  6/0 101, 8/0 106, 12/1 104, 13/1 109, 16/0 103, 18/0 100, 19/0 96, 19/1 96). In their last 200 printed strikes under
  evidence: widened guess median -12 to 1,109, true harm median 20 to 1,035 and mean 3,128 to 5,705; damage reading at
  the last of them .63 to .98 in all nine; the sum's largest part most often optimism in four (99-138 of 200), the
  novelty bonus in four (107-118), damage in one (19/1, 93).
- Graded: strikes more under evidence wrong (15.80 against 18.05); widened guess smaller under evidence wrong (505 against
  296; the widening alone is smaller, 2 against 71); the damage part per unit rising with the reading right in both arms.

## Where I am (kept up to date; for a new lead restarting me)

Updated 30 Nov 2026, 01:55. Machine time used: about 4.8 of 45 hours.
- **Approach:** learn what to do from a memory of what followed each act, read by nearest case. There is no model of
  what an act does to any reading.
- **Brains:**
  - `agentb` (`pen/src/brains/agentb.rs`): remedy 3, the critic and doer. It failed E-B1 with 0 of 96 alive at day 40.
  - `agentb-ep` (`pen/src/brains/agentb_ep.rs`): remedy 4, episodic worth. Its design and prediction are below,
    under "Remedy 4". It is coded but **not yet built or run**.
  - The remedy-1 brain, the only one selected so far (29 of 48 alive at day 40 held back), is commit 9a690ed's
    `agentb.rs`.
- **Running:** the selection of remedy 3 on this PC:
  - command: `python -I docs/research/agentb/select-harness.txt docs/research/agentb/b3-physics-pay.txt pen/out/sel3 40 12 r3`;
  - 6 worlds a generation, about 8 minutes a generation, started 01:37;
  - it resumes from `pen/out/sel3/population.txt` if restarted;
  - curve so far is under "Selection of the remedy 3 brain".
  - Nothing is running on the second machine, and my folder there is empty.
- **Next:**
  1. When the selection ends, run worlds 41-46 at 40 days with the selected list, frozen from birth, and shuffled.
     The lead's stop line is 10 of 48 alive (advice now). Write the results here.
  2. Build `agentb-ep` and run the E-B1 rerun (the command is under "Remedy 4"), then score it against its prediction.
  3. If remedy 4 beats remedy 1's unselected 6 of 96, select it (harness mode r3 fits its list; the second machine can
     run it). Then go on to the 160-day held-back runs and E-B2.

Branch `brain-b`. Each run: the prediction written here first, then the result. Wrong predictions stay.
The brain is `pen/src/brains/agentb.rs` (name `agentb`). Inborn lists are in `docs/research/agentb/`.

## The physics-only list (ruling 7), line by line

Every number is from `docs/BODY-NUMBERS.md` or is one of the allowed constants (0, 1, 2, a half). Rounding is to the judge's 1/256.
Times are given as the square root of days, and a day is DAYQ^4 minutes.

| # | name | value | where it comes from |
|---|---|---|---|
| 0 | reserve set-point | 0 (`physics-pay`) or 1 (`physics-set`) | 0: the reserve always pays, less each time (ruling 2). 1: a founder reads 1.0 (BODY-NUMBERS "Stores": 22,519 kJ fat + 9,778 kJ lean above the line make the founder's 1.0) |
| 1 | water death line | 1.5 | "Thirst: water owed reaches 0.15 x mass. The water reading is owed / (0.10 x mass)": 0.15 / 0.10 |
| 2 | damage death line | 1 | "Damage: reaches 1.0" |
| 3 | weight of tiredness | 0.0078 | a moving minute costs 1 + 0.3 x tired times 3 x basal (2.57 kJ), and a unit of tiredness takes 360 minutes of rest to clear: 0.3 x 2.57 x 360 / 32,297 kJ (the founder's reserve) = 0.0086, which rounds to 2/256 |
| 4 | weight of cold | 0 | cold kills only through damage ("Cold: ... damage of 0.5 a day"), which read-out 2 already predicts |
| 5 | fourth root of a day's minutes | 6.1602 | basal 293 x 6.79^0.75 = 1,232 kJ a day, which is 0.856 kJ a minute, so a day is 1,440 minutes. 1440^(1/4) = 6.1601 |
| 6 | discount horizon | 2.1445 | how long the body lasts at rest without drinking: 0.15 x 6.79 = 1.0185 l owed at death, at 0.18 ml/kJ x 0.856 kJ/min = 0.154 ml a minute, gives 6,610 min = 4.59 days. sqrt = 2.1425 |
| 7 | trace length | 0.0820 | the longest act, 10 minutes ("Acts last: approach, move on, go to, rest 10 minutes"): 10/1440 days. sqrt = 0.0833, rounded to 21/256 (9.7 min) |
| 8 | forgetting horizon | 5.1172 | how long the founder's reserve lasts at rest: 32,297 kJ / 0.856 kJ a minute = 37,730 min = 26.2 days. sqrt = 5.119 |
| 9 | fit's starting spread (P0) | 1 | no body meaning: the allowed constant 1 |
| 10 | surprise cap | 2 | no body meaning: the allowed constant 2 |
| 11 | jitter width | 0.5 | no body meaning: the allowed half |
| 12 | bonus for an untried pair | 1 | no body meaning: the allowed constant 1 |
| 13 | memory's least rate | 0.1953 | the largest share of the thirst line one act can move: a drink is at most 0.2 l, against 1.0185 l: 0.196 |
| 14 | reservoir input scale | 1 | no body meaning: 1 |
| 15 | reservoir loop scale | 1 | no body meaning: 1 (the loop's links are drawn in -1/8 to 1/8, so its gain is below 1) |
| 16 | reservoir fastest time | 0.0273 | the shortest act, 1 minute: sqrt(1/1440) = 0.0264, rounded to 7/256 (1.08 min) |
| 17 | reservoir slowest time | 2.1445 | as 6 |
| 18 | hidden layer input scale | 1 | no body meaning: 1 |
| 19 | look memory on | 1 | a switch (0 = empty, for E-B2) |
| 20 | place memory on | 1 | a switch |
| 21-36 | priors per act number 0-15 | 0 | none |

Ten numbers have no body meaning (9 to 12, 14, 15, 18 and the switches). They are set to 0, 1, 2 or a half. They were not chosen by
any run.

## Run 0: smoke run (world 1, 10 days, 8 animals, physics-pay)

Purpose: the brain runs, cost per decision, saves and loads.

Prediction: it runs without a panic. The meter shows 80k to 200k per decision. At least 6 of 8 animals drink by day 3.
At least 7 of 8 are alive at day 10, because the founder's reserve lasts 26 days at rest.

Result: it ran (3 s for the pen-10-days). 5 of 8 alive at day 10 (**wrong**). 3 died of thirst on days 3 and 4. The living
had a mean reserve of 2,598 kJ of fat, down from 22,519, because they moved 680 minutes a day. "drinks 3013 tried, 220 paid".

## Building on world 1 (10 days each), what was wrong and what changed

I watched each animal's decisions through a printout that a list number past the inborn list turns on. It is off in every
judged run. Each step below came from reading those decisions. All runs were on world 1 only.

1. **Drinks that teach nothing.** Drinks taken while not thirsty lowered the water reading by about 0.0005, so the record
   said drinking does nothing. At thirst 1.3 the animal pushed things beside the water. *Change:* a record keeps each
   followed reading's rise and its fall apart. The fall is kept as mean fall over mean level before the act, a share,
   since a reading cannot fall below 0. The share is then times the level now.
2. **One read-out for everything.** A six-hour discounted change swamped the small differences between acts. *Change:*
   two read-outs. One is the act's own change, fitted straight by least squares, which is low in noise. The other is the
   change after the act, by RLS-TD(lambda) toward the next act's predicted own change plus its after-change.
3. **Horizon.** The thirst-at-rest horizon (4.6 days) gave values too noisy to compare. *Change:* the horizon is now 6
   hours (list place 6 = 0.5): a unit of tiredness takes 360 minutes of rest to clear (BODY-NUMBERS).
4. **Squashed record features cannot be carried from a low level to a high one.** *Change:* the record features go
   straight into the read-out, over that reading's root mean square change. They are squashed only for the hidden layer.
5. **Thirsty animals out of sight of water rested until they died.** *Change:* the place memory became a map of up to
   256 places. Every act is filed under the place where it was made, and a walk under the place walked to. Eight walks
   (2 blocks, list place 21) are offered along eight headings, plus walks to the 8 nearest places where the reserve rose
   or the water reading fell.
6. **Short acts looked better for being short.** One animal took in a thing that gave nothing 3,000 times. A one-minute
   act changes the readings less than a ten-minute rest. *Change:* the act's own change is learned beyond each reading's
   average change a minute (forgetting as list place 8) times its minutes, as in average-reward semi-Markov learning.
7. **The bonus for a pair never tried was the same whatever was wrong.** *Change:* a trial never made carries a hope
   for each of three kinds: a look never met, an act never made on a look, a place never tried. The hope is the mean of
   what the trials of that kind already made would give now, weighted by the drive. Its prior is one trial that puts
   everything right, counted as one in two (the rule of succession). A first version used a single hope with no count,
   and walks then won every decision.
8. **Sipping water at zero thirst.** The thirst slope was 1/1.5 at zero thirst, so keeping water at exactly 0 looked
   worth more than the reserve it cost. *Change:* water's and damage's slope is the derivative of u^2/(1-u), u the
   reading over its death line. It is 0 at comfort and steep near the line. The reserve keeps 1/r^2 less the set-point.

After step 8, world 1 at 10 days: 4 of 8 alive. All 4 deaths were of thirst on days 3 to 6, all of animals that saw
water in under 75 decisions of their lives. The living ate 1,160 kJ a day.

**Still wrong, found but not fixed: resting when water is out of sight.** Water's worth is its slope now times the
predicted change over 6 hours. Resting is below the average rate of water use, so it looks good. An untried place's
hope is the chance of water learned from about 40 dry places, so it looks small. The linear weighing misses that the
drive is convex near the line, where a gamble on relief is worth taking. Fixing it changes how worth is weighed (design),
so it waits for E-B1's numbers.

Four further changes to the list (all from BODY-NUMBERS or allowed constants, none tuned on a run's score): place 6, the
horizon, 2.1445 to 0.5 (step 3); place 21, walk length, 2 blocks (the allowed constant 2, because cells per block is
not on the body page); the priors moved to places 22 to 37.

## E-B1: first year from nothing (worlds 1 to 12, 160 days, 8 animals, exam settings, physics-only list, both shapes)

Predictions written in 26 before any build: all eight drink by day 3 in at least 10 worlds; take-ins giving nothing
fall from over half (days 1 to 5) to under 15% (day 30); set-point shape none alive at day 160; always-paying shape at
least half alive at day 110 where fruit drew above 1, fatter than the thrifty grazer on the same world; 15 to 40 s a
pen-year.

Revised prediction after the world-1 building runs (written before E-B1): about half the animals die of thirst by day
6 in at least 9 of 12 worlds, under both shapes. No animal alive at day 160 under either shape. Mean alive at day 30:
2 to 4 of 8. Always-paying shape fatter at day 30 than the set-point shape by at least 10% where both have animals
alive. Cost 20 to 60 s a pen-year at one thread.

Command: `judge --mind agentb --seeds 1..12 --threads 4 --world a --decay on --food rate --reach on --readings plain
--tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on
--days 160 --animals 8 --inborn docs/research/agentb/physics-{pay,set}.txt`. Outputs `pen/out/eb1-pay.txt`, `eb1-set.txt`.

### Result

| | always pays (`physics-pay`) | set-point (`physics-set`) |
|---|---|---|
| share of animal-days lived, mean (lowest, highest) | 0.104 (0.041, 0.224) | 0.088 (0.029, 0.177) |
| alive at day 40 / 75 / 110 / 160, all 12 worlds | 6 / 5 / 3 / 0 | 3 / 3 / 2 / 0 |
| deaths of thirst (median day) | 47 (4) | 48 (4) |
| of those by day 6 | 30 of 96 animals | 36 of 96 |
| deaths of hunger (median day, range) | 47 (16, 9 to 112) | 47 (16, 9 to 135) |
| deaths by a strike | 2 | 1 |
| fat of the living at day 40 / 75 / 110 (kJ) | 13,553 / 30,705 / 27,940 | 13,746 / 14,654 / 17,998 |
| drinks tried, paid (12 worlds) | 12,269, 2,858 | 15,776, 3,047 |
| wall at 4 threads; one world's year, mean | 278 s; 64 s | 227 s; 58 s |

Against the predictions in 26: all eight drink by day 3 in at least 10 worlds, **wrong** (a third of all animals died of
thirst by day 6). Empty take-ins falling to under 15%: not measured this run. Set-point none alive at day 160, right.
Always-paying half alive at day 110, **wrong** (3 of 96). Cost 15 to 40 s, **wrong** (58 to 64 s).

Against the revised prediction: half dying of thirst by day 6 in 9 of 12 worlds, **wrong**: four or more died so in 2
worlds under each shape; the usual count was 2 or 3 of 8. None alive at day 160 under either shape, right. Mean alive at
day 30 of 2 to 4 of 8, **wrong**: at day 40 it was 0.5 (always pays) and 0.25 (set-point) a world. Always-paying fatter by
10%: **wrong** at day 40 (1% leaner), right at days 75 and 110 (2.1 and 1.6 times), but on 3 worlds of a handful of
animals. Cost 20 to 60 s, **wrong** by a little (58 to 64 s).

What the numbers say. The two shapes differ little. Two ways of dying take nearly every animal: thirst in the first
week by those that never find water or rest out of its sight (the fault found on world 1), and hunger between days 9
and 30 by those that move 600 to 900 minutes a day and eat too little for it. The few that pass day 30 then live long,
and under the always-paying shape they grow fat (30,000 kJ at day 75). So the brain can keep an animal once it has
found water and food; it fails at the search and at spending. Drinks tried were 4 to 5 for each that paid.

Machine time so far: about 1.0 hour of wall (E-B1 8.4 minutes at 4 threads, the building runs and builds the rest).

## Before remedy 1: measuring the cause (lead's ruling on E-B1)

The gated printout is removed. In its place a second name, `agentb-see`, wraps the same brain and prints one line a
decision of what the brain itself sees and predicts: its readings, whether the last row is perceived water (wet and
still) and how far, the act chosen, whether it is a take-in of that row, the last act's outcome, and the read-outs'
predicted reserve change for the chosen act. It reads nothing of the world's truth and changes no decision. It goes
before the last hand-in.

Prediction for the rerun (always-paying list, worlds 1 to 12, same settings): the judge's numbers equal E-B1's exactly
(share 0.1036, 47 thirst and 47 hunger deaths). Thirst deaths: most (over two thirds) had water in sight at least once,
first on day 1 or 2; they moved over 300 minutes a day on days 1 to 4; so the fault is not trying or not returning, not
not walking. Failed drinks: most taken with no deficit to fill. Hunger deaths: energy in under 2.57 kJ a moving minute
over the last ten days; predicted reserve gain from moving above what it got.

First diagnostic rerun, result: the judge's numbers equal E-B1's exactly (right). The rest of the prediction was mostly
**wrong**; the figures are written below with the second rerun's.

Second rerun (same, the printout also gives, whenever the water reading is above 0.5, the take-in of the water row and
the best remembered place: what the memory expects of water, what the read-outs predict, and each one's rank).
Prediction: where an animal is thirsty with water in reach and does not drink, the memory expects a large fall (over 0.3)
from the take-in while the read-out predicts a fall near 0, and the take-in ranks below the top; the same for the
remembered place where it rests out of sight.

Third rerun (the printout also gives, every decision, the chosen act's rank by worth alone, without bonus, hope and
jitter, and rest's rank). Prediction: the chosen act is the best by worth in under half the decisions; moving acts are
often chosen where rest was worth more.

### What the brain saw (always-paying list, worlds 1 to 12, 96 animals; scripts read the printout, all from the brain's own view)

The brain's last readings sort the deaths as 51 thirst, 43 hunger, 2 other (the judge: 47, 47, 2; four hungry animals
were also near the thirst line).

**Thirst.** All 51 had water in their rows, 49 of them first on day 0 (median 0.2 days after birth), 2 on days 3 and 5.
"Never finds water" was wrong. 31 died by day 7. Over all animals the minutes moved a day on days 1 to 4 were 982, 753,
702, 732: they walk. In the hours each of the 31 spent with the water reading above 0.7 (median 41 hours):
- 17 rested out of sight of water (rest 0.6 to 1.0 of those minutes); 12 moved out of sight; 2 had water in sight;
- 13 of the 31 had the water within reach at some time in those hours and made no take-in of it then;
- 23 of the 31 made at most one drink in life that took in 0.02 l or more (the judge's "paid"), mostly on day 0 at a
  low water reading.
So both: early on they walk and see water; once thirsty, most are out of sight of it, and resting; those that meet it
do not take it in.

Whenever the water reading was above 0.5 and a take-in of the water row was offered (2,552 decisions), the read-out
predicted that take-in's own water change at -0.29 (median), the memory's record for it expected -0.43: both right in
sign and size. Yet it ranked first by worth in only 21% of them (median rank 9) and was chosen in 11%. In the 91,207
thirsty decisions with a remembered "water" place on offer, that place's record expected a fall of 0.008 (median): a
place's record pools every act made there, so one drink among many acts is diluted to nothing.

**Drinks.** Of 10,552 take-ins of perceived water: 2,886 took in 0.02 l or more (the judge's "paid", which counted
2,858); 6,702 took in less (top-ups at a water reading of 0.0008, median); 773 found no deficit; 181 took nothing at a
reading of 0.006 (median); 10 were cut short. So the "unpaid" drinks are sips when nearly full, not failed drinks.

**Hunger, the last ten days of each.** Two groups.
- 19 ate under 400 kJ a day (mean 85) while moving 595 minutes a day: they found nothing they could eat.
- 24 ate 400 or more (mean 1,667 kJ a day) while moving 1,007 minutes a day: 1.6 kJ eaten a moving minute against the
  2.57 a moving minute costs. They would live if they moved half as much.
- The read-out's own reserve change of a moving act was right (predicted -5.8 kJ, got -5.6, mean per act). The
  after-change it predicted for moving was +71 kJ against a realised -52 for the eaters (+5 against +3 for the
  others). But it predicted +150 to +166 after resting, more than after moving. So moving was not chosen for its
  predicted worth alone; the third rerun asks what chose it.

**What chose the acts (third rerun).** Over 961,025 decisions the act chosen was the best by worth alone in 24% (the
prediction, under half, right). The median gap between the best worth and the chosen one's was 0.07 of the worth's
spread, while the jitter is drawn across a width of 0.5 of that spread (list place 11, the allowed half) for every
candidate. Walks (16 offered every decision) were chosen 268,350 times, 28% of all decisions, and were best by worth in
only 7% of those. Rest was best by worth in 17% of decisions; a moving act was chosen in 53% of those. When rest was
chosen it was best by worth in 74%. So the walking at a loss is the chooser's draw, not the read-outs' valuing: the
read-outs' worth differences are small, the same jitter is drawn for every candidate, and the kind of act offered
most often (walks, then strikes, pushes, grips on every thing in reach) wins the largest draw most often. The resting
when thirsty out of sight of water is the other way: rest is chosen there because it is worth most (its predicted
after-change is the larger), and the "water" places offered expect almost nothing because a place's record pools
every act made there.

**The remedy I proposed after E-B1 was wrong-headed.** Weighing water by the drive's value over the predicted range
instead of its slope: for the cost u^2/(1-u) of water (u the reading over its line) the value of full relief is
(1-u)/(2-u) times slope x relief, which is less than 1. It would make a gamble on finding water look smaller, not
larger. Not applied.

## Remedy 1 (section 4.5): the jitter shrinks with the pair's count

The two faults are separate. (a) Walking 600 to 1,000 minutes a day at a loss, from day 1 on: the chooser's draw.
(b) Resting while thirsty out of sight of water, and not taking water in when it is in reach: valuing and memory.
Remedy 1 is aimed at (a) only. The jitter of each candidate is divided by the square root of one plus its pair's count
(the spread of a mean of n trials goes as 1/sqrt(n)), so an act tried many times is chosen by its worth, and a kind of
act offered many times over no longer wins for being many. No number changes; the list stays the physics-only list.

What I expect it to do to (b): with less drawn walking, a thirsty animal out of sight of water walks less, so (b) gets
worse unless the take-in of water, when in reach, now wins (it was best by worth in 21% of those decisions and chosen
in 11%).

Prediction (always-paying list, worlds 1 to 12, 160 days, against the third rerun):
- chosen act best by worth: 24% -> over 60%; walks: 28% of decisions -> under 10%;
- moving minutes a day, days 1 to 4: 982, 753, 702, 732 -> all under 500;
- the eaters among the hunger deaths moved 1,007 minutes a day in their last ten days -> under 600; hunger deaths
  47 -> under 35;
- thirst deaths by day 7: 31 -> 30 to 45 (fault b, worse); take-in of water chosen when thirsty and in reach: 11% -> over 40%;
- alive at day 40: 6 of 96 -> 10 to 25; share of animal-days 0.104 -> 0.12 to 0.20. Far from the 48 the lead asks
  before E-B2; that is for remedy 2 (fault b) and the selection of the list.

### Remedy 1, result (worlds 1 to 12, 160 days; always-paying list run under `agentb-see`, set-point list under `agentb`)

| | E-B1 always pays | remedy 1 always pays | E-B1 set-point | remedy 1 set-point |
|---|---|---|---|---|
| share of animal-days lived | 0.104 | 0.116 | 0.088 | 0.093 |
| alive at day 40 / 75 / 110 / 160 (of 96) | 6 / 5 / 3 / 0 | 6 / 5 / 5 / 1 | 3 / 3 / 2 / 0 | 6 / 4 / 1 / 0 |
| thirst deaths (median day) | 47 (4) | 52 (4) | 48 (4) | 58 (4) |
| hunger deaths (median day) | 47 (16) | 42 (24) | 47 (16) | 36 (22) |
| one world's year, one thread | 64 s | 110 s (with the printout) | 58 s | 39 s |

Against the prediction (always pays):
- chosen act best by worth 24% -> over 60%: right (74%);
- walks under 10% of decisions: **wrong** (13%);
- moving minutes a day on days 1 to 4 all under 500: **wrong** for day 1 (762, 445, 389, 274);
- the eaters among the hunger deaths moving under 600 minutes a day in their last ten days: **wrong** (909; 14
  animals ate 400 kJ a day or more, 27 ate less, 60 kJ a day on average, and moved 205 minutes a day);
- hunger deaths under 35: **wrong** (42; but later, median day 24 instead of 16);
- thirst deaths by day 7 between 30 and 45: right (41; worse, as written: 23 of them rested out of sight of water);
- take-in of water chosen when thirsty and in reach over 40%: **wrong**, it fell from 11% to 5%. The read-out still
  predicts its own water change right (-0.30), but it ranks first in only 12% of those decisions (median rank 5);
- alive at day 40 between 10 and 25: **wrong** (6); share 0.12 to 0.20: **wrong** (0.116).

What it says: the chooser now follows worth (74%), and the animals stop walking at a loss by day 4. That moved little.
What kills them is the valuing itself: a thirsty animal beside water values something else above drinking in 88% of
decisions, and a thirsty animal out of sight of water values resting most. The next measurement is which candidates beat
the take-in of water and on which reading's term. Remedy 2 waits for that measurement.

## Selection on survival (the owner's direction): plan, budget, prediction, written before generation 0

Harness: `docs/research/agentb/select-harness.txt` (Python, kept as .txt for the hand-in check; it only writes lists and
calls the judge). Population 16. Each generation every list runs on the same 4 consecutive building worlds, rotating
over seeds 1 to 40 (generation g starts at seed 1 + 4g mod 40). Standing: animal-days lived, summed over the 4 worlds,
nothing else. The best 4 are kept; 12 children each mix two of the best 8 number by number and then change each number
with chance 0.3 (scales and times by a factor 1 + 0.25 x a normal draw, kept above 1/256; the set-point and the 16 act
priors by adding 0.25 x a normal draw). Generation 0: the physics-only list and 15 variants with every number moved
(act priors opened up with a spread of 0.5). Moved by selection: 33 numbers (drive set-point and weights, discount,
trace, forgetting, the fit's spread, surprise cap, jitter, bonus, the memory's least rate, the reservoir's and hidden
layer's scales and times, walk length, the 16 priors). Fixed: the two death lines, the day, the two memory switches.

Stages: 12 generations at 40 days, then 6 at 110 days (seeds offset by 20 so they do not repeat the first stage's
order). Then on the held-back worlds 41 to 60 at 160 days, for both the selected and the physics-only list: plain,
learning frozen from birth (`--freeze-at 0`, the judge takes it), and the shuffled list (`--inborn-shuffle`).

Budget: a 40-day run of 4 worlds costs 35 s (at today's survival) to about 140 s (all alive) at 4 threads, so a
generation of 16 lists costs 10 to 40 minutes; 12 generations 2 to 8 hours. The 110-day stage 3 to 8 hours. The held-back
runs about 1.5 hours. In all 6 to 18 hours of the 30; used so far about 1.7 hours.

Prediction on the held-back worlds 41 to 60 (160 animals): the selected list alive at day 40, 30 to 60 (19 to 38%); at
day 110, 10 to 30. The physics-only list (with remedy 1): 8 to 15 at day 40 and 3 to 8 at day 110. Less than half alive
at day 40 with the selected list, because the fault found above is in the valuing, which numbers can only partly
mend. What I will look for: act priors that pack a habit (a large prior on take-in, act 7, would keep animals drinking
and eating without learning), and a list that does as well frozen as learning.

## Before remedy 2: what beats the drink (lead's ruling after remedy 1)

Printout of the remedy-1 brain (always-paying list, worlds 1 to 12; judge numbers equal remedy 1's run, 0.1160). For
every decision with the water reading above 0.5 and a take-in of the water row offered (4,953), and every decision with
the reserve below 0.5 and a take-in of a look that once raised the reserve offered (75,325): the drink (or food) and the
candidate of highest worth, each reading's own and after term times its drive weight.

Thirsty beside water: the drink was top in 12%. Winners when it lost: rest 2,007; a walk to a remembered place 1,037;
approach a thing 833; others under 120 each. Mean terms, drink against winner:
- own water +5.09 against -0.05 (the drink's own predicted relief is large and right);
- after reserve +18.1 against +28.4; after water -2.24 against +6.96.
Median gap: own terms favour the drink by 0.34, after terms favour the winner by 0.61. The term that gave the winner
most over the drink: after reserve in 3,069 of 4,355, after water in 1,097.

Hungry beside known food: the food was top in 27%. Winners: take-ins of other things 15,323, strikes on food 10,683,
approach food 6,714, rest 6,103. Own reserve +2.65 against +0.27; after reserve +119 against +135. After reserve gave the
winner most in 49,453 of 55,000.

So the loss is (a): the rivals' predicted futures. The after terms are 5 to 50 times the own terms and decide nearly every
choice. Why they are inflated is in how worth is built, not in a number. The after read-outs predict each reading's
discounted change over the next hours, and the worth weighs it by the drive's slope now. A rest when thirsty is
credited with the drink that follows it, valued at today's steep slope; the drink now is credited with "water rises
again afterwards". With constant weights, the changes of a reading over a horizon add up to its end level minus its
level now, so drinking now and drinking in five hours score the same, and the hours spent near the line cost nothing.
Death ends the sum with nothing counted. Not (b): the water weight near the line was 1.36 (median), and turning it up
scales the drink's own term and the rivals' after-water term alike. Not (c) mainly: walks to places won 1,037 of 4,355.
(c) is mended alongside and reported apart.

## Remedy 2: worth is the drive's discounted reduction, not the slope times predicted changes

Homeostatic reinforcement learning (Keramati and Gutkin 2014, eLife): the reward of an act is how much it lowers the
drive, D(before) - D(after), with D convex in each reading; discounted, its sum equals the discounted sum of drive
levels (times one minus the discount), so time spent near a line costs, and sooner relief is worth more. Here the drive
of each reading is the integral of the slope already used (no new number): reserve -1/r - set-point x r up to where the
slope reaches 0; water and damage u^2/(1-u) with u the reading over its death line; tiredness and cold their weights
times the reading.
- The own read-outs are kept (each reading's own change). A candidate's own worth is the drive's change from the
  readings now to the readings now plus that predicted change.
- The after read-out becomes one: the discounted sum of the own worths of the acts that follow (TD toward the next
  act's own worth plus its after worth), learned as before by RLS-TD(lambda).
- Worth = own worth + after worth. Bonus, hope and the chooser are unchanged.

Aimed at: the valuing that ranks rest, walks and other acts above the drink and the food. Expected on the moving fault:
little; rest loses the credit for a later drink, so a thirsty animal out of sight of water may walk more.

Prediction (always-paying list, worlds 1 to 12, 160 days, against remedy 1): water drunk when thirsty and in reach 5% ->
over 40%; thirst deaths by day 7: 41 -> under 25; alive at day 40: 6 -> 10 to 30; hunger deaths not more than 42.

Building remedy 2 (worlds 1 to 4, 10 days, always pays; smoke runs, not judged against the prediction):
- As first written, the own read-out still learned the change beyond each reading's average rate (step 6). Share 0.667,
  21 thirst deaths of 32. Then a rest costs nothing in water however near the line, which is the very fault. So the own
  read-out now learns the act's whole change; a short act is not favoured for being short, because the discounted
  after worth counts the minutes it did not spend. Share 0.815, 13 thirst deaths. This is part of remedy 2.
- I also tried the after read-out on the features of the state the act leads to (readings after its predicted change,
  their drive worths, the target's memory) instead of the act's own features. Share 0.651, 17 thirst deaths. Not kept.
- In these short lives the drink still lost on its own predicted water change in most thirsty decisions: with one to
  five drinks in a life the own read-out has not learned what the memory already holds (expected fall 0.43). Noted for
  remedy 3.

### Remedy 2, result (worlds 1 to 12, 160 days; always pays under `agentb-see`, set-point under `agentb`)

| | remedy 1 always pays | remedy 2 always pays | remedy 1 set-point | remedy 2 set-point |
|---|---|---|---|---|
| share of animal-days lived | 0.116 | 0.078 | 0.093 | 0.074 |
| alive at day 40 / 75 / 110 / 160 (of 96) | 6 / 5 / 5 / 1 | 3 / 2 / 1 / 0 | 6 / 4 / 1 / 0 | 2 / 1 / 1 / 0 |
| thirst deaths (median day) | 52 (4) | 68 (8) | 58 (4) | 62 (5) |
| hunger deaths (median day) | 42 (24) | 27 (15) | 36 (22) | 34 (16) |

Against the prediction: water drunk when thirsty and in reach over 40%, **wrong** (7%, from 5%); thirst deaths by day 7
under 25, **wrong** (33, from 41: fewer early, more later); alive at day 40 between 10 and 30, **wrong** (3, from 6);
hunger deaths not above 42, right (27, but because more died of thirst first). Remedy 2 is worse on the measure that
counts.

What went wrong, from the printout: the after worths ran to minus tens of thousands (mean predicted after a move
-45,144 against a realised -88). The drive's value goes to minus infinity at the death lines (reserve -1/r, water
u^2/(1-u)); near a line every small predicted rise is a huge loss, and the temporal-difference target carries those
into every act before it. The winners over the drink were now other take-ins (1,573), grips (804) and releases onto
the water (766). The structural diagnosis (the rivals' futures decide) stands; this way of mending it does not.
Remedy 2 is taken out: the brain goes back to remedy 1, kept in `pen/out/agentb-remedy2.rs.txt` for the record.

### The place record kept per act number (mended alongside, effect apart; on remedy 1, always pays, worlds 1 to 12)

A remembered place now keeps a record per act number. A walk to it is described by the record of the act that gave
most there (drive-weighted), not by the mean of every act made there.

| | remedy 1 | per-act places, place hope from the best act too | per-act places, place hope as before |
|---|---|---|---|
| share of animal-days lived | 0.116 | 0.063 | 0.095 |
| alive at day 40 (of 96) | 6 | 0 | 1 |
| thirst / hunger deaths | 52 / 42 | 69 / 27 | 42 / 53 |
| thirst deaths by day 7 (brain's view) | 41 | 58 | 30 |
| water drunk when thirsty and in reach | 5% | 5% | 9% |
| a remembered water place's expected fall | 0.009 | 0.243 | 0.268 |

The first version also let the hope for a place never tried come from each place's best act; that raised the pull of
untried places and more animals walked away from water and died of thirst. Taken back. With the hope as before, the
place memory now holds what it should (0.27 against 0.009), early thirst deaths fall from 41 to 30, but more die of
hunger by day 34 and fewer live to day 40 (1 against 6). It is kept, since it is the design as written; selection
starts from this brain.

## Remedy 3, the return to approach B (the owner's direction and the lead's ruling; written before any of it is built)

Read before writing: 28 (the common ground), 10 part 1 (critic and doer with fading marks: Barto, Sutton and Anderson
1983; Sutton and Barto ch. 13; OpAL; the Pavlovian bias of Dayan et al. 2006; need neurons as teachers), 18 section 1
(Keramati and Gutkin; Yoshida 2025: body history plus the last act let a recurrent homeostatic agent survive, body
reading alone did not) and section 4 (fading units, RLS read-outs). 09 and 17 skimmed for what bears on it.

Do I think the ruling is wrong? No, with one stated risk. File 10's own evidence against: critic-doer learning is slow
(pole balancing over many trials; Khamassi 2005's mixture failed on a maze), and every robot test of it had hand-set
saliences. A newborn has one life and must drink within two days. So the first days must come from inborn leanings
(the act priors, set by selection, as A's finding 2 on page 28 suggests), and learning only refines them.

The design (one change of design):
- No model of outcomes. The own and after read-outs, the look records, the place records and the hope go.
- One bounded measure of the body: m = -(sum of each reading's bounded drive), water and damage (u^2, u the reading over
  its death line, held at 1), the reserve 1/(1+r) less half the set-point (held at 0), tiredness and cold by their
  weights; three weights (reserve, water, damage) go on the list for selection. Reward = change of m over the act.
- A critic: V(state) from the fading units, the readings and the drive terms, by RLS-TD(lambda) with a discount
  H/(H+minutes); delta = reward + discount x V(next) - V(now).
- Preferences: each candidate's preference = links from its features (fixed random mix of state, act, the target's row
  amounts and the part, as now) plus, for an act on a look met before, links of that (look, act) pair to the readings,
  so "take in this look" can rise when thirsty and fall when sated. Moved by alpha x delta x a fading trace of the
  chosen candidate's features less the mean of those on offer (the softmax gradient with an even spread, since exp is
  not allowed). The trace fades by discount x lambda, so earlier acts share the credit.
- The chooser stays (jitter shrinking with the pair's count), the act priors stay, the fading units stay.
- A store, kept: places where the measure rose, as walk targets (positions only, no record of what any act did there);
  and a count of tries per (look, act) pair for the jitter. Neither predicts an outcome.

Prediction for the E-B1 rerun with remedy 3 (physics-only list plus three drive weights of 1, worlds 1 to 12, 160 days,
always pays): alive at day 40, 2 to 10 of 96 (learning within one life is slow; no better than remedy 1's 6 without
selected leanings); water drunk when thirsty and in reach, 15 to 40% (the take-in links to the water reading rise after
the first thirsty drink); moving minutes a day on days 1 to 4, each between 300 and 600. With a selected list (its own
selection, since the numbers mean new things): at least twice the physics list's alive at day 40.

Remedy 3's physics-only list (`docs/research/agentb/b3-physics-{pay,set}.txt`): as before, except place 10 is now
the preferences' step (0.5, the allowed half; no body meaning), and places 13, 19 and 20 are the weights of the
reserve's, water's and damage's drives (1 each: every bounded drive runs from 0 to 1, so equal weights; no body
meaning). Places 9 to 12 keep 0, 1, 2 or a half.

## Selection on survival, 40-day stage (brain of commit 9a690ed: remedy 1 plus per-act place records)

12 generations, 16 lists, 4 worlds a generation, 40 days, 8 animals; standing = animal-days lived (of 1,280). Ran
29 Nov 23:57 to 30 Nov 01:16 (1 hour 19 minutes). The curve (`docs/research/agentb/sel40-curve.txt`):

| gen | seeds | best | median | worst |
|---|---|---|---|---|
| 0 | 1-4 | 481 | 250 | 79 |
| 1 | 5-8 | 623 | 322 | 221 |
| 2 | 9-12 | 498 | 351 | 250 |
| 3 | 13-16 | 637 | 425 | 224 |
| 4 | 17-20 | 586 | 425 | 315 |
| 5 | 21-24 | 1,071 | 561 | 135 |
| 6 | 25-28 | 1,041 | 591 | 466 |
| 7 | 29-32 | 1,003 | 695 | 503 |
| 8 | 33-36 | 1,037 | 816 | 424 |
| 9 | 37-40 | 1,056 | 943 | 515 |
| 10 | 1-4 | 974 | 859 | 633 |
| 11 | 5-8 | 1,063 | 954 | 780 |

Generations 0 and 10 ran on the same worlds: median 250 against 859. The physics-only list (gen 0, list 00) had 399.
The median was still rising at the end; the best levelled off near 1,050 (82% of the animal-days) from generation 5.

Where the numbers went (mean of each generation's best four, physics list -> generation 11):
- discount horizon 0.5 -> 0.17 (6 hours -> 42 minutes); trace length 0.082 -> 0.025 (10 minutes -> 1 minute);
  forgetting 5.1 -> 6.7. **Selection drove the future toward nothing**: the brain lives on the worth of the act itself
  and about the next one. This confirms cause (a) by another road. A guarded food needs credit over several acts
  (lift, strike, eat), so this brain would fail E-B3 for that known reason.
- jitter 0.5 -> 1.2, bonus 1 -> 0.63, the fit's starting spread 1 -> 0.67, walk length 2 -> 3.1 blocks.
- act priors from 0: rest +0.78, take in +0.72, approach +0.52, push +0.26, grip +0.36; move on -1.15, release -0.92,
  go to -0.52. A packed habit: take in and rest are favoured before anything is learned, roaming is held down.
- set-point 0 -> 0.23 (wandered 0.08 to 0.34); the tiredness weight halved; reservoir and hidden scales moved little.

Held back (worlds 41 to 46, 40 days, 48 animals; the list is `docs/research/agentb/sel40-best.txt`, generation 11's
best, run on the brain of commit 9a690ed):

| | share of animal-days | alive at day 40 | thirst / hunger deaths |
|---|---|---|---|
| selected list | 0.837 | 29 of 48 | 9 / 10 |
| physics-only list | 0.405 | 3 of 48 | 21 / 23 |
| selected, learning frozen from birth | 0.131 | 0 | 48 thirst (median day 3) |
| selected, list shuffled | 0.032 | 0 | 48 thirst (day 2) |

Against the prediction (written for worlds 41 to 60 at day 40): selected 19 to 38% alive, **wrong**, better (60%);
physics-only 5 to 9%, right (6%). Frozen from birth, every animal dies of thirst by about day 3: the selected list
does not live by a packed habit alone; it needs learning in life. The shuffled list dies by day 2.

Rank check: generation 11's first and second lists rerun on worlds 9 to 12: 0.697 against 0.679, the order kept,
but alive at day 40 went the other way (12 against 17). Four worlds separate lists that are far apart, not close
ones; the next selection runs 6 worlds a generation.

### Remedy 3, result (worlds 1 to 12, 160 days, physics-only list `b3-physics-*`; always pays under `agentb-see`, set-point under `agentb`; source in the commit after 142c518)

| | share of animal-days | alive at day 40 | thirst deaths (median day) | hunger deaths (median day) |
|---|---|---|---|---|
| always pays | 0.060 | 0 of 96 | 51 (4) | 45 (16) |
| set-point | 0.058 | 0 of 96 | 52 (4) | 44 (15) |
| remedy 1 (for comparison) | | 6 of 96 | | |

Against the prediction: alive at day 40, 2 to 10, **wrong** (0). Drunk when thirsty and in reach, 15 to 40%, **wrong**
(2.0% of 5,961 such decisions). Moving minutes on days 1 to 4, each 300 to 600, **wrong** (303, 187, 101, 81 on days
0 to 3; 72 on day 4). Worse than remedy 1 on every count. This is the third failed remedy.

From the brain's own printout (lead's two numbers): the share of thirsty-with-water-in-reach decisions where the drink
had the highest preference was 1.6% on day 1 (no such decision on day 0 but one) and 1.5% on day 3; 2.0% over the
whole run. One life does not move the links: the share does not rise from day 1 to day 3. With the act priors zeroed
the share is the same, because the physics-only list's priors are already 0 and the printed rank is by preference
alone.

What the animals did instead (measured, worlds 1 to 12):
- **Take in floods the choice.** 78% of all decisions (800,191 of 1,028,701) were one-minute take-ins, and 0.03% of
  them were paid drinks. Minutes of take in per animal rose from 161 on day 0 to 814 on day 4, while moving fell.
- **A futile one-minute act is hardly punished per try.** A futile take in cost -0.0046 of the measure per decision,
  near rest's -0.0034, although per minute it is 13 times worse (-0.0046 against -0.00035). The discount is by
  minutes, so over one minute it is near 1 and delta is about the reward; divided by the delta's running spread
  (which moving sets, near 0.18) each futile try moves the preference by about a fortieth of a step. Each of up to 24
  things in reach offers its own take-in candidate with an untried pair's jitter, so take in keeps winning.
- **A paid drink is a small signal in loud noise.** The 527 paid drinks gave a mean reward of 0.045 (median 0.013);
  the reward's spread over all decisions was 0.070, over moving acts 0.180. Most drinks came at a water reading of
  0.28 against a death line of 1.5, where the squared drive is about 0.035: the bounded measure pays almost nothing
  for drinking until the animal is close to death, and then it is too late to learn.

Reading (not a measurement): the faults are the cheapness of futile short acts per try, the flat bottom of the squared
drive, and the delta scaled by a spread that moving dominates. Each is one change, but the rule of three failed
remedies makes this a failure report; I stop here and do not start selection of the new brain. Research files
returned to when stuck: 10 part 1 (Sutton and Barto ch. 13 on the critic and doer; the count of tries the jitter uses
is my addition, not theirs) and 18 section 1 (Keramati and Gutkin's drive, where a drink at mild thirst still pays).

## Selection of the remedy 3 brain (lead's ruling on the failure report; written before generation 0)

The mechanism is unchanged. Two numbers join the inborn list, both 0 in the physics-only list, so the unselected brain
is the same: a straight-line weight beside the water drive's square (water drive = u^2 + a u, u the water reading
over its death line, held at 1), and one for the reserve (reserve drive + b (1 - r), with r the reserve reading
held between 0 and 1). The reserve drive is 1/(1+r) less half the set-point, which is not a square, so its straight
line is the deficit of the reserve against the start. List length 40. Selection may move only these: the 16 act
priors, the three drive weights (13, 19, 20), the preferences' step (10), discount (6), trace (7), jitter (11), and
the two new weights (38, 39; added to and held at 0 or above). Everything else is fixed at the physics-only list. The
harness and its numbers are unchanged: 16 lists, keep 4, 40-day lives, 12 generations, ranked by animal-days only.
The one change is 6 worlds a generation, on seeds 1 + (6 g mod 35) and the next five, so all stay inside 1 to 40.
Budget: 2 machine-hours, held-back runs included.

Prediction for held-back worlds 41 to 46 at day 40 (48 animals):
- selected list: 3 to 12 alive (centre 6). Below the stop line of 10 more likely than not, because one life does not
  move the links (drink ranked first 1.5% on day 3 unselected), so the selected list must live mostly on its priors
  and the straight-line water weight.
- frozen from birth: 0 to 6. Expect it within a few animals of the selected list: if learning adds little, freezing
  takes little away. The old brain's gap (29 against 0) will not repeat.
- shuffled: 0 to 1.
- take-ins as a share of decisions: from 78% in generation 0 to under 40% in the last (a negative take-in prior is
  the easiest move for selection); water straight-line weight above 0.5; trace and discount shorter than at the start.

## Where the drinks went under remedy 3 (measured after the failure report)

629,218 water take-ins over the run; 628,879 of them at a water reading under 0.2, of which 288 paid. At readings
0.2 to 0.4 63% paid, at 0.6 to 0.8 70%, above 0.8 every one. So the flood of take-ins is a sated animal sipping
at a pond, minute after minute, and the links to the readings never made the drink depend on thirst. The two death
causes are two groups: animals that found a pond and sat sipping until they starved (45 hunger deaths, median day 16),
and animals that never reached water (51 thirst deaths, median day 4).

## The owner's direction (30 Nov): decide, build, measure, move on

The lead's rulings are advice now. The remedy 3 selection is left running, because each run takes about 15 seconds and
it answers whether selected leanings rescue a critic-and-doer, at little cost. Meanwhile I build what I judge better.

**Approach (one line): learn what to do from a memory of what followed each act, read by nearest case; no model of
what an act does to any reading.**

## Remedy 4, episodic worth (new brain `agentb-ep`, file `pen/src/brains/agentb_ep.rs`; remedy 3 stays as built)

Reading behind it (29-agent-b-reading.md): Blundell et al. 2016, checked in part; Lengyel and Dayan 2007, abstract
only. What I take from them, and what I change:
- For each act on a look (and each act with no look), a few cases, each the readings when it was done and the worth of
  what followed: the change of the one bounded measure, discounted by minutes over the next hours, less the critic's
  worth of the state it was done in. The worth is written at once, after the first act (the one-step worth), and
  refined as the hours pass. Once the weight of the future falls under 1/256 it is the plain forward sum: credit
  carried across steps with no bootstrapping in the end.
- The mean, not the best (their max rule assumes a world that never varies; ours does).
- Read by nearness of the readings now to the case's readings, each reading over its death line or its own scale,
  with a weight 1/(1 + d^2/width^2) squared, so that drinking while sated and drinking while thirsty are separate
  cases. A case close to a new one takes it into its mean and its count; otherwise the case with the fewest counts
  gives way.
- Kept from remedy 3: the bounded measure with the straight-line weights, the critic (RLS-TD) as the baseline, the
  fading units, the places, the act priors, the bonus and the jitter, which shrink with the nearby count.
- Gone: the preference links, the pair links and their traces, the hidden mix.
Inborn list: the same 40 places; place 10 (was the preferences' step) is the width of nearness, 0.5 in the
physics-only list; place 18 (was the hidden layer's scale) is how many counts' worth of doubt the estimate starts
with, 1. So `b3-physics-*.txt` serve as its physics-only list.

What my measurements say for it: (1) the links did not move in one life (drink ranked first 1.6% on day 1 and 1.5%
on day 3); a case written at once needs no long run of updates. (2) The sated sipping: a sated drink's case holds
worth near 0 and is a different case from a thirsty drink. (3) A futile try sets its pair's case at once. Against it:
a drink at mild thirst is still worth little (the drive's flat bottom stays unless the straight-line weight is
raised), the worth over hours carries the noise of everything that follows (spread 0.18 a decision over moving
acts), and a new look is unknown until tried, so a new world means a round of tries.

Prediction, E-B1 rerun (worlds 1 to 12, 160 days, physics-only list, always pays, under the printing twin):
- alive at day 40: 5 to 25 of 96;
- drunk when thirsty and in reach: 30 to 70%;
- water take-ins at a reading under 0.2: under 10% of all decisions;
- moving minutes a day on days 1 to 4: 200 to 600;
- drink ranked first by worth alone, thirsty and in reach: day 3 above day 1.

### Remedy 3 selection, curve so far (this PC)

| gen | seeds | best | median | worst (of 1,920 animal-days) |
|---|---|---|---|---|
| 0 | 1-6 | 686 | 480 | 151 |
| 1 | 7-12 | 829 | 574 | 403 |

Remedy 4's E-B1 command (once built): `judge --mind agentb-ep-see --seeds 1..12 --threads 4` with the same world flags
as remedy 3's rerun, `--days 160 --animals 8 --inborn docs/research/agentb/b3-physics-pay.txt`, stderr to
`pen/out/see/r4.txt`; then `--mind agentb-ep` with `b3-physics-set.txt`.
