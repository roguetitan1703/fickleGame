# Independent review of the pen, its judge, its training and its minds (28 Nov 2026)

Reviewer: an outside session, with two helper sessions (one on the simulation, one on the minds).
Nothing tracked was changed. Binary used: `D:/Work/Delpat/builds/tmp/fickle-review-target/release/fickle-pen.exe`,
built from branch pen-a2 at 22ee72b. Helpers used instrumented copies of `pen/` under
`pen/out/review/sim/pen-copy` and `pen/out/review/minds/pen-copy`; each was shown to give the same
`hash` as the real binary before use. Sealed worlds 101 to 130 were not run.

"Shown" means a command and its output are given. "Shown from the project's files" means the evidence
is a file the lead's own runs left under `pen/out/`. "Read only" means code reading, not a run.
Where a helper did the run I say so; I re-ran the items marked "re-run by me".

Count of findings: 3 critical, 5 high, 8 medium, 6 low.

---

## Critical

### C1. The headline rests on one training, and the first exact repeat of it failed completely

Claim (CANDIDATES 36, LOG E1 question): the old mind bred in the pen keeps 11.68 / 11.82 / 11.45 of 12
alive on worlds 61 to 100; "most of the starving was numbers".

Evidence, shown from the project's files:

| Training | Command difference | Alive of 12 at winter's end, a / b / c, worlds 61-100 | File |
|---|---|---|---|
| draw 4301 (the headline) | - | 11.68 / 11.82 / 11.45 | `pen/out/oldmind/fresh-bred.txt` |
| draw 4311 (E1 repeat 1) | same command | **0.35 / 0.20 / 0.30** | `pen/out/e1/alive-r1.txt` (written 06:59) |
| pen life of 60 days, generation 40 | `--pen-days 60` | 11.25 / 11.07 / 11.50 | `pen/out/e1/alive-year.txt` |
| draw 4312 (E1 repeat 2) | same command | not yet judged (file empty) | `pen/out/e1/alive-r2.txt` |

In repeat 1, start b, every one of 40 worlds had 12 alive at day 30 and 0 to 2 at day 60. In
`pen/out/e1/life-r1-s61-b.txt` eleven of twelve die of damage on days 41 to 48.

What this invalidates: the claim as worded. One of two like-for-like trainings gives 11.7 and the other
0.3; that is a spread of the whole scale. LOG E1 still reads "Result. Not yet in" and CANDIDATES 36 is
unqualified, although the failing file existed before the last three commits to LOG.md. E1's own stop
line (two of five below 9) is half reached after one repeat. Until five are in, the honest statement is
"pen training sometimes produces a mind that winters, and sometimes one that poisons itself in autumn".

How sure: sure of the numbers (I reproduced the headline for worlds 61 and 62, see "Sound" below; the
minds helper reproduced the repeat-1 life and its eleven damage deaths, hash d570734bfabdeee8).

### C2. The training score cannot be expected to select for living the year

What is scored (`pen/src/evolve.rs`, read; figures shown from history files):

- 14 small one-animal lives plus one pen life, the pen weighing 12 of 26 (lines 145-147, 464).
- The pen life is start a only, 20 days (year days 15 to 34): all of summer and five days of autumn.
  The fat target does not start to rise until run day 23, so the training never contains the autumn
  hunger, winter, or starts b and c. Nothing in it prices laying up for winter.
- One pen world per generation, drawn afresh, shared by all 24 animals. The 6 kept are re-scored on the
  next generation's worlds. The genome taken as the result is simply the top of the last generation on
  that generation's single pen world (`genomes/table-bred-v3.txt` = `table-v3/gen-060.txt`;
  `table-r1-best.txt` = `table-r1/gen-060.txt`; checked with `cmp`). No re-scoring of the finalists on
  held-back training worlds.
- The score is 1 minus the mean of the largest of the held (0 to 1) energy, water and damage needs.

Shown from the project's files: the score does not predict the judge.

| Training | Pen score of the best, last generations | Judged alive (a / b / c) |
|---|---|---|
| 4301 | 0.943, 0.972 | 11.68 / 11.82 / 11.45 |
| 4311 | 0.979, 0.951 | 0.35 / 0.20 / 0.30 |

Both trainings "succeeded" equally by their own score. Which one winters is not something selection
acted on; it is a by-product (the helper's trace: the 4301 genome happens to carry a damage weight four
times the 4311 one, see M2).

With the pen life a whole year the score has a low ceiling that is the instrument's, not the brain's:
every mind's held energy need reads 1.000 from about day 41 whatever it does (all life reports, blocks
5 and 6), so about 25 of 60 days score 0. Best pen scores: `table-year` 0.48 to 0.63, `c3d-year` 0.52 to
0.58. CANDIDATES 35 reads the flat c3d-year score as "the tree's seventeen numbers are at their
ceiling, and what it lacks is not a number". That reading is not supported: the score was at its own
ceiling.

Invalidates: "most of the starving was numbers" as a finding about the method; the c3d-year reading;
any use of "best score" as progress. How sure: sure of the mechanics and figures; the ceiling value
(about 0.6) is inferred from the files, not from a constructed best-possible animal.

### C3. "Alive at winter's end" is three different tests, and only start b is a whole year

`run_t2_world` (`situations.rs:1104-1132`): winter's end is run day 45 for start a, 60 for b, 38 for c.
The run goes on to day 60 but deaths after winter's end are not counted. "Day 30" is autumn's end for a,
summer's end for b, midwinter for c.

Shown, re-run by me (`life-report --mind table --seed S --variant a|c`, outputs in `pen/out/review/`):

| Mind, world, start | Judge's figure (winter's end, from the project's file) | Alive at day 60 (my run) |
|---|---|---|
| written, 61, a | 8 | 4 (hunger days 47, 53, 57, 58) |
| written, 62, a | 9 | 3 |
| written, 61, c | 10 | 6 |
| written, 62, c | 10 | 5 |
| bred 4301, 61, a | 12 | 12 |
| bred 4301, 62, a | 12 | 12 |
| bred 4301, 61, c | 10 | 10 |
| bred 4301, 62, c | 12 | 11 (hunger day 60) |

Invalidates: reading the written mind's 9.25 / 5.60 / 10.30 as "start b is the hard start". Start b is
the only start judged over 60 days; a and c stop the count at 45 and 38 days, before the written mind's
spring deaths. The written mind probably ends the run near 3 to 6 of 12 on every start (two worlds per
start only). The ruling "judged by living a whole year" is met by start b alone. The bred mind's figures
hardly move, so the gap between bred and written is, if anything, larger than stated on a and c.
How sure: sure for these four worlds; the size over 40 worlds is not measured.

---

## High

### H1. Food is duplicated: a pushed or carried tuft makes its patch grow another

`world.rs:1448-1462` grows a new tuft when the old one is off its cell; a tuft that was pushed or carried
still holds its tuber. Shown by the simulation helper (instrumented copy, hash equal to the real binary;
`ledger --world big --days 60`): duplicate tufts per 60-day run 332 (seed 1, start a), 370 (start b),
355 (start c), 413 (seed 2), 372 (seed 61): 93,000 to 116,000 kJ, 7 to 9% of all energy eaten. In the
winter window of start a, duplicates were 11%, 38% and 41% of the new food created (seeds 1, 2, 61).
The ledger's "1 per patch" is false. Not measured: how many of the duplicates were eaten.

Invalidates: the ledger's winter budget (item 6); any claim about what winter offers. Affects every
mind that pushes or grips (the old mind does about 250 handling acts a day), not the minds that cannot,
so it is not a fault "all brains meet alike". How sure: sure of the creation; effect on survival unknown.

### H2. No floor has been run, and the bred mind lives close to where a floor would be

LOG E2 (rest and eat what is in reach) is unrun; `pen/out/e2/` is empty. The bred mind rests 0.81, 0.95,
0.93 of days 1 to 30 (`pen/out/e1/life-r0-s61-b.txt`), walks 100 to 380 cells a day, and lives on fruit
within reach. Its hunger reads 1.000 from day 41 and its fat falls from 0.10 to 0.06 by day 60. The
judge counts heads only; ruling 0.3 in PROGRAMME says it must not. "T2 is met" on tuning worlds with a
fat rise over autumn of 0.103 to 0.112 (`pen/out/oldmind/t2-table-bred.txt.runs`), against a body target
that triples. Until the floor is in, nobody can say the pen tells this mind from a trivial one
(method rule 5). Read from files; no run of mine.

### H3. The reading of why `net` fails is contradicted by the project's own E4b files, and `net` is not "the table swapped and nothing else"

- LOG E4: "its wish to try things is tied to its error ... it never loses interest and wanders". E4b
  change A (bonus off) predicted under 1,000 cells a day and more than 3 alive. Shown from the project's
  files (`pen/out/e4b/`, world 61 start b, days 1-10 / 21-30): default 1,594 / 2,654 cells; A 1,887 /
  2,470; alive over worlds 61-70: default 0.10 / 0.20 / 0.30, A 0.40 / 0.10 / 0.40. The helper
  reproduced both and measured the bonus at 0.0002 to 0.0004 against beliefs of 0.14 to 0.21. The
  reading is wrong. LOG E4b still says "Result. Not yet in".
- What the helper's trace does show (one animal, one world): 81% of `net`'s take-ins in days 2-5 gave
  nothing (fruit above reach); it believes 35 to 60% of a real meal's relief; move-on and go-to choices
  are 4 to 10 times the table's.
- `net` is given inputs the table never has: day length (a season clock, `boundary.rs:534-543`,
  `net.rs:144-146`), local temperature, own place, rest run. Colour and smell enter as ordinal numbers
  (2/16, 6/16), not as the table's categories. Its "room" rule tests a different quantity from the
  table's (`mind.rs:1640`, `net.rs:293` against `mind.rs:521`). When watching, it learns the actor's
  whole input row, the actor's needs included (`mind.rs:1758-1765`; shown by print).

Invalidates: CANDIDATES 37 "a difference between table and net is a difference between a table and a
network, and nothing else"; the E4 reading. The E4 counts of animals alive stand. How sure: sure the
bonus is not the cause on this world; the alternative cause is a reading from counts.

### H4. In autumn and winter an animal's eight sensed things are mostly litter, and the old mind sees no food at all

Shown by the simulation helper (instrumented copy, seed 1, noon): things within 12 m of an animal 108
(day 11), 286 (day 26), 375 (day 51); food-bearing things among the eight it senses 4.8, 2.5, **0.0**.
Litter at day 60: 2,115 tuft pieces, 1,515 nut-case pieces, 2,027 rotten fruit, 401 sticks (from 32).
Water is exempt from the eight (`mind.rs:785-811`); food is not. This applies to `table` and `net`;
boundary minds (n1, c3d) sense through other code that was not audited. So the litter the old mind
makes by handling blinds the old mind. This bears on "the bred mind does well by resting": resting
makes no litter. It also means E5's "comparisons stay valid, since all brains meet the same faults" is
not supported. How sure: sure of the counts for seed 1; effect on survival not measured.

### H5. Hunger held at 1 for weeks makes harmful food worth eating; deaths by "damage" are this

Shown by the minds helper (trace, world 61 start b, repeat-1 genome): at hunger 1.0 an animal at damage
0.773 chose a cap (true harm 0.30, believed 0.0096) with score +0.034 and died. All eleven damage deaths
were at fat 0.09 to 0.15, not starving. The bred 4301 mind also eats rotten fruit in autumn (damage need
0.22 in days 41-50) and survives on its larger damage weight. Rotten fruit and caps share a smell code
(`materials.rs`), so the coarse belief mixes them. The energy need is at 1 because the fat target climbs
3,000 kJ a day (helper: raw need above 1 for 12 of 12 from day 26, mean 11 at day 37). LOG E7 leaves
this open; it is the direct cause of the repeat-1 collapse and of n1's seven damage deaths.

---

## Medium

### M1. `state_hash` and `saveload` prove less than the log says

Shown (helper, `hashblind` on the copy): the hash did not change when patch timers, hive timers, limb
strength, body weight, the death cause or rain were altered. It reads no mind state
(`world.rs:1973-2073`, read). `saveload --minds table` saves 0 minds; with n1 all 12 were dead at the
save point. So "table unchanged, 7893a699eac57686" shows the bodies and things ended the same, not that
the mind is unchanged, and "save and load does not change a life" is untested for the old mind. Neither
helper could find the command that gives 7893a699eac57686.

### M2. A genome file is not the genome in effect

`Tune::from_slice` clamps silently (`mind.rs:108`). Shown (helper print): 4301's "fullness onset" is 2.0
in the file and 0.95 in effect; 4311's go-to discount is 1.813 in the file and 1.0 in effect. CANDIDATES
36 lists "largest moves" from file values. Breeding walks past a bound at no cost. Differences that
matter between the two trainings: energy weight 1.26 / 1.87, damage squared weight 1.75 / 0.41, belief
prior 1.89 / 4.08.

### M3. The mind is told things no animal could know

Read only (helper), `mind.rs:1430-1505`: what an act "did" is worked out against what resting at the
start cell would have cost, using the world's terrain, cover and rain there, after a walk that may have
taken it out of sense range. Damage learned is the act's own exact harm, not the felt change. A watcher
receives the actor's exact harm number and the actor's own keys. Not names, and no other animal's
needs for `table`; for `net` see H3.

### M4. `life-report` guessing error is unsound in more needs than LOG E7 says

Besides energy and water: damage (report includes healing and others' strikes, belief is own harm),
tired and cold (belief is against staying, report is raw). Read only (helper). All E4 and E4b error
figures are void, as the lead already wrote.

### M5. Per-animal figures are over the living only

`life.rs:158-173` divides by living animal-minutes; `situations.rs:1088, 1142` take mean fat over the
living and divide all energy eaten in a period by those alive at its end. Shown from the project's
file: `life-r1-s61-b.txt` block 6 reports "alive 0", fat 0.18, 3,091 kJ a day, from one animal that died
on day 52. Mean fat rising over a winter can be the thin ones dying. The T2 pass rule (fat at autumn's
end above summer's end) uses these means.

### M6. LOG E3: "the training score does not measure what the judge measures" is too strong

Shown (helper, copy command): the pen-life part of n1 generation 150's score on worlds 21-23 is 0.45,
0.21, 0.44 (the bred old mind: 0.95, 0.97). The blended 0.6 to 0.77 is lifted by the six small lives.
The pen part did register that n1 fails. The sound statement is C2: the pen part is short, summer only,
and 46% of the score. Also the scores quoted "by generation" in E3 are each one generation off
(shown: history has 25: 0.307, 50: 0.463, 75: 0.532, 100: 0.569, 125: 0.636; the log's 0.33, 0.36, 0.54,
0.49, 0.60 are generations 24, 49, 74, 99, 124). 107, 149 and 150 are right.

### M7. The three starts share one body and one stock whatever the season

Shown (helper): fat 22,519 kJ, summer coat and the same 66,775 kJ of food on all three; 24 berries are
placed in spring where they cannot regrow. Start b has 352 minutes of dry cold (a and c: 0), so the
ledger's item 12 is false for b. Start c gets 8 summer days before autumn. With C3, the starts differ
in length, season order and preparation at once.

### M8. Checking worlds 61 to 100 are doing the work of tuning worlds

E1, E3, E4, E4b, the choice of which generation of n1 to judge (107, its highest training score), and
the decision to study damage deaths all used worlds 61 to 100; 61 start b is the single world behind
every "one recorded life". PROGRAMME 0a admits they are "no longer blind". Nothing is yet reported with
the interval rule 4 asks for. Read from the log.

---

## Low

- L1. `fat_winter_first` is filled with the autumn's-end value (`situations.rs:1158`); known to the lead.
- L2. Water from food is thrown away when the deficit is 0: 38 to 45% of it (helper, shown). By design,
  unstated; it is why fruit eaters seldom drink.
- L3. The thirst limit shrinks with lean and steps at midnight; one animal died "of thirst" at 00:00
  exactly on that step (helper, shown, seed 1).
- L4. Stale text: `run --out` settings say winter mean -2 (code 2) and 400 entries (code 1,200);
  `world.rs:45` says 300 kJ a fruit (178.2); BODY.md 10a says winter has no food; `meetings` reports a
  mismatch (0.0108 against 0.05; ledger item 18, shown true). `season.rs` and `main.rs:428` use the
  constant start day, not the setting (read only).
- L5. The tired need is not judged against resting as the comments say; effort is charged twice for
  energy (read only, helper).
- L6. An animal acts in the minute it dies; cause order is hunger, thirst, damage (read; no double
  crossing occurred in the runs looked at).

---

## The ledger's 18 items

Shown true: 1, 2, 4, 5, 6 (but see H1), 7, 8, 9, 10, 13, 14, 16 (start a only), 17, 18. Shown true and
understated: 11 (H4). True for starts a and c, false for b: 12. Half shown: 15 (blocked push not run).
Could not be shown in a run: 3. Missed by the ledger: H1, H4's size, M1, M7, L2, L3. Details and
commands: `pen/out/review/sim/`.

## Stated results checked and found sound

- The headline figures themselves: `t2-alive --mind table --genome pen/genomes/table-bred-v3.txt
  --seeds 61..62` gives 12 12 / 12 12 / 10 12, equal to the first entries of
  `pen/out/oldmind/fresh-bred.txt`, at 1 thread and at 4 threads (re-run by me).
- CANDIDATES 36 table: means, worst runs (10 / 10 / 9 and 6 / 1 / 8) and "25 of 40 start-b runs with six
  or fewer" match the files; the day-by-day table matches the four life reports for worlds 1 and 2.
- E3 and E4 counts of animals alive match their files; the n1 genome is applied inside the judge's
  worker threads (helper: different files give different results, and reproduce the E3 file).
- Training seeds: every seed in every `history.txt` is in 11 to 60.
- Energy is conserved to 1e-4 kJ a day and 4e-16 a minute; food leaves the world only by eating,
  splitting or the winter removal of hoppers (helper, five runs).
- Body bench 11 of 11; `bench-check` clean; fat target, coat, day length and the shortening flag right
  on day 0 of each start.
- Same seed, same hash: big pen, 60 days, seeds 1, 2, 3, three starts, and across processes; `table`,
  `net`, `n1` for 20 days.
- `net`: gradient right (finite-difference test), output weights zero at birth, newborn choices equal
  the table's, replay uses seeded draws. Learning target is what the table learns.
- LOG E7's withdrawal is right: the mind learns energy and water from the unheld need.
- The old mind's four inborn entries are keyed on sensed properties, not names. Boundary minds get no
  names or ids.

## Not checked

- Anything on sealed worlds. The written or bred mind's end-of-run survival over all 40 worlds (two
  per start only). Whether duplicate tubers are eaten and by whom. Boundary minds' own sensing
  (`boundary.rs`) and whether litter blinds them too. `kit.rs` beyond its data flow. E4b B, C, D.
  Thread counts other than 1 and 4. A constructed best-possible score for the 60-day pen life.
  The command behind hash 7893a699eac57686. Whether world layouts differ enough between seeds to make
  "unseen worlds" mean much (counts and stock are identical in every world; only positions and draws
  differ).

## What I would require before believing "the old mind bred in the pen keeps 11.7 of 12 alive on unseen worlds"

Five trainings reported as a spread (already 11.7 and 0.3); alive at day 60 for every start; a floor
mind on the same worlds; the tuft duplication mended or shown harmless; and one run on worlds never
looked at.

## The five things to do first

1. Write the repeat-1 result (0.35 / 0.20 / 0.30) and the E4b result into LOG.md now, and qualify
   CANDIDATES 36. Finish the five trainings and report the spread, not the best.
2. Make the judge one thing: count at day 60 on every start (or state the three horizons beside every
   figure), and add condition (fat and lean of every animal that started, dead ones as zero).
3. Run the floor (E2) before any further brain work.
4. Mend the training score before trusting any training: a whole year, more than one pen world per
   generation, finalists re-scored on held-back training worlds, and a need measure that is not pinned
   at 1 for the season that decides.
5. Mend the world faults that differ by brain: tuft duplication (H1) and the eight-nearest litter (H4);
   then decide the autumn hunger question (H5), since it is what kills by "damage".
