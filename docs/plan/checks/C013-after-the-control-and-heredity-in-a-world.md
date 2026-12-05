# Check 13 against the plan: after the control and heredity in a world

**5 Dec 2026, 18:37. Plan check 12 set this one for after E034 and E032's world runs: whether
the test sees a plain difference, what a unit's success answers to, and whether the
starting genome is a starting genome. Counts first, readings after.**

## Where the plan says we are

Step 1 of seven. World C with the turning of law L11, part (c), is the candidate for the
world step 2 starts in. The promise to the owner stands and is not kept: before any run
in which units change by themselves, a hand-made slightly better unit must be shown to
take over.

## Counts

**Laws written as arithmetic: 13 of about 17. Built in the engine and merged: 12. Final
for one machine: 11.** Law L13 is built by a builder (build B026: its report says 244
tests pass and the one known failure); the lead's own run of the tests is going and
nothing of it is merged.

**Experiments: 34 written. 33 run in full; E033 in part** (part A read, part B running).

**E034: one run each of five kinds, one seed, one listing. E032 part 2: one run for each
of two seeds.**

**The lead's predictions since check 12: 12 right, 6 wrong, of 18 scored; one that cannot
be scored.** E034: 6 right of 8. E032 part 2: 5 right, 4 wrong, 1 not scorable. The count
of tests after the correction of law L12 (235): right.

**The engine:** 235 tests pass and the one known failure, on the lead's own run of the
merged code (pen-a2 0268e8d).

**The card:** its checks in full pass on the merge of law L12's correction (run r5,
17:47: every line; life check 33 of 33; bond check 25 of 25). It refuses a world with the
turning or with a genome. `main` is at this morning's commit: the owner's yes for the
release was given (11:19, for 24 hours) and the push hook refuses it, for a reason on the
hook's side that the lead has not found and does not work round.

**The machine:** E033 part A: 892 runs of the large world on the processor in one hour,
none wrong, not under the full load of the morning. Part B (with the card) runs now.

**Started since check 12, all of it decided there:** E034; E032's world runs; E033;
build plan B026 and its build. One thing not decided there: the correction of law L12's
tick, forced by E032's runs stopping on a fault. No mechanism was added and no candidate
for a better unit was built, scanned or queued.

## Did we do what check 12 decided?

| Decided | Done |
|---|---|
| 1. The promise stands | It stands, unkept |
| 2. The control E031 lacked (E034: drives at a half and at double) | Run and read. **Half the drives is not called a loss by the rule.** Which of the two is wrong, the test or the lead's picture, is settled from the records: the picture |
| 3. What limits a unit is found by measurement before any other difference is tried; if E034 leaves it open, a command that prints each unit's pools is ordered | E034 leaves it open. The command is ordered by this check (decision 2 below) |
| 4. A flow that changes in time is not derived now | Not derived |
| 5. The world step 2 starts in is still a candidate | Still a candidate |
| 6. E032's world runs go ahead | Run twice: the first runs stopped on a fault of the law's tick; made again after its correction; read |
| 7. Law L13: experiment file and build plan, then a builder | Build plan B026 written and built; no world run |
| 8. The machine: E033 today; `main` when the card passes and the owner answers | Part A read; part B running; the card passes; `main` refused by the hook |
| 9. The slope of the log odds reported with every test of kinds | Done in E034 |

## What was found

1. **A unit with half of all six drives, or double, is not told apart by its share**
   (E034, seed 1, near listing, 63,000 steps, the rule's line at 13 parts in a thousand
   a generation):

   | Drives | 64 | 114 | 128 (unchanged) | 140 | 256 |
   |---|---|---|---|---|---|
   | Share at the end (began 0.144) | 0.294 | 0.265 | 0.320 | 0.339 | 0.380 |
   | Slope against unchanged, parts in a thousand a generation | -2.9 | -6.3 | 0 | +2.0 | +6.3 |
   | Time between divisions in the top 16 rows, the kind over the rest | 1.494 | 1.064 | 1.018 | 1.017 | 0.980 |
   | Divisions for one living unit in 1,500 steps | 0.084 | 0.093 | 0.097 | 0.099 | 0.102 |
   | Passages to not living, the same | 0.069 | 0.082 | 0.082 | 0.082 | 0.083 |
   | Divisions for one unit of the top 16 rows in 1,500 steps | 0.247 | 0.270 | 0.274 | 0.283 | 0.293 |
   | Steps a unit lasts below row 16 | 14,566 | 12,327 | 12,331 | 12,409 | 12,473 |

2. **The test is not blind to the change.** With half the drives a unit takes half as
   long again between divisions (the median, 2,296 steps against 1,537).
3. **Births and losses move together.** With half the drives a kind has fewer divisions
   and as many fewer passages to not living, because its units last longer below the lit
   rows. Why they last longer is not known.
4. **Over a range of four in the drives, the divisions of a unit of the top rows change
   by under a fifth** (0.247 to 0.293). What holds them there is not known.
5. **A world of units made by the starting genome persists as the hand-made world does**
   (E032, two seeds): living at the end 2,301 and 2,381, median time between divisions
   1,504 in both, mean life 15,706 and 15,945, founders 107 and 116.
6. **The starting genome is not the same organism in every world.** It divides at a
   median of 308.9 thousand millions of built matter in seed 1 and 295.8 in seed 2. The
   worked program gives the same order: 318 and 311 (dim, bright) at seeds 1 and 4, 307
   and 304 at seed 2, 309 and 306 at seed 3. In the seeds with the smaller size a
   reading or a working product has a pattern within 5 bits of the dividing gene's site
   (seed 2: the reading of built B and the product for reducing C, each at a strength
   of 4 in 1,024; seed 3: four readings at 1); in seeds 1 and 4 nothing present has. The
   size was not computed from these strengths; the match holds in the four seeds tried.
   Choice 8 says the starting genome "is the same organism in every world". That does
   not hold exactly: the size at division differs by up to 4%.
7. **Daughters carry the parent's dividing product until their next tick.** E032's check
   11 allowed 0 to 10 parts in 1,024; the worlds give 11 to 15 in the daughters of a
   division at that tick, and in no other unit. The worked program gives 8 to 11 in
   eight cases tried after the read (11 at seed 2 in four times the bright light); 12
   to 15 is not reproduced in it.
8. **The energy spent on remaking in a level world cannot be set beside the energy of
   building**, because all the matter built over a run is not recorded. It is at most
   0.028 of it. The living matter stands 0.5% below the hand-made world's at the end.
9. **The law's tick had a fault no worked case met:** a unit that could not pay took its
   store below zero. The law, its worked program and the engine were corrected and a
   test added; counted below.

## The lead's mistakes since check 12

| What | Caught by |
|---|---|
| A reading script took a piece's number as the piece; numbers are used again after a removal, so every time between divisions in E031 and E034 was wrong until corrected | the lead, from a count that did not equal a known figure |
| E034's prediction that half the drives would leave a share under 0.10 | the result |
| E032's bands for the size at division and the dividing share, and the words "the same organism", taken from seed 1's worked cases alone though the runs use seeds 1 and 2 | the result |
| E032's prediction of the energy of remaking, a growing case's figure carried into a level world | the result |
| Law L12 said nothing of a unit that cannot pay | the world runs stopping |
| Twice a time written into a file without reading the clock | the lead, corrected in the next commit |

The first is the one that matters: a figure was used without opening the recorder's
code, against the lead's own rule. Since then a piece in any reading is the pair (number,
step made), and the two scripts behind E032's founders and times between divisions were
reread before use: they hold.

## Readings

- **The lead's picture of the unit was wrong, not the test.** More drive was taken to
  mean more offspring. In world C it means a little faster division in the lit rows and
  nothing seen in the share.
- **The share of all the living is a blunt measure here.** By E034's counts two thirds
  of a kind's living units are below row 16, where none divides. A kind's share there
  follows how long its units last as much as how fast it breeds. This is a reading of
  one seed's records and decides nothing by itself.
- **What "better" is in this world is not a matter of the six drives.** Finding 4 says
  something else holds division in the lit rows. Two candidates the records name and do
  not separate: the dissolved matter of the top 16 rows (an eighth of the deep water's),
  and the light in rows 8 to 11 where the store runs empty. The lead named the first
  once and withdrew it; neither is taken up without the measurement.
- **Heredity works in a world, and the two failed checks of E032 are the lead's bands,
  not the engine**: the engine equals the worked program on every figure of part 1, and
  the worked program shows both effects. They are still failed checks, and the
  experiment stands as written.
- **Finding 6 matters for step 2**: a world is compared with itself, never one seed's
  units with another's as if they were one kind.

## Decided (the lead; Om can overrule)

1. **The promise stands as the owner gave it**, unkept. No run in which units change by
   themselves.
2. **The measurement check 12 set, now ordered.** Build B027: `fe units` gains a print of
   what each unit holds in its seven pools. Nothing in the world changes. Experiment
   E035 is written with its predictions before the print is read, on saves that exist
   (E030's T1 and T2): for the units of the top 8 rows, of rows 8 to 15 and below, which
   pool or the store is empty. No candidate for a better unit is built, scanned or
   queued before E035 is read.
3. **The starting genome, version 2, stays.** It persists with change off in both seeds,
   which is what choice 8 and the plan ask of it. Nothing in law L12 is changed to make
   the size the same in every seed: that would be a mechanism to answer a finding.
   Choice 8's sentence gets a dated note with the figures.
4. **Law L12 is final for one machine when one thing is done:** its worked print gains
   the growing case at seeds 2 and 3 beside seed 1, so that the next band is not written
   from one seed. The lead does it; no build.
5. **E032's checks 11 and 12 stay failed as written.** Neither line is reworded.
6. **Law L13 (build B026) is merged when the lead's own test run agrees with the
   builder's and the diff is read against the plan** (read: no departure found). The
   card's checks are rerun on the merge. Its first world run still waits for decision 1.
7. **All the matter built over a run is not added to the records now.** It would answer
   one prediction; it is set down for later.
8. **A flow that changes in time is not derived now**, as at check 12.
9. **The world step 2 starts in is still world C with part (c), a candidate.**
10. **The machine:** part B of E033 ends today. If it is clean the fault stays open as
    E033's third outcome and the safeguards stay.

## Counted, as the plan asks at every decision point

Revisions of the specification since check 12: 1 (law L12's tick: a unit that cannot pay;
class: a fault of the law found by a failed run, corrected in the law, its worked program
and the engine, with a test). Versions of the starting genome: 5, unchanged; version 2
has now run in two worlds. Hand-made units tried for the promise: 4 (drives 140, 114, 64,
256); none told apart. Searches over a parameter to meet a criterion: none since check
12. Code changes after a no: 1 (the tick's correction).

## Against the vision

Only the world and the unit are built: B027 is a print, and nothing decided here adds a
rule. No fitness function: the hand-made kinds of E034 live only in test worlds. The
world runs forward by itself. The scale of observation: which resource is short for a
free unit in a lit, mixed layer is found in real plankton by measuring what the cells
hold, and that is the measurement ordered.

## What Om should know

- **The promise is still not kept, and the reason is now clearer.** Units with half the
  machinery drive, or double, end with nearly the same share of the world as unchanged
  ones. The lead's idea of what makes a unit better here was wrong.
- **The test itself is sound**: it sees the half-drive units taking half as long again
  between divisions. But they also last longer in the dark water below, and the two
  nearly cancel in the share.
- **What holds a unit's breeding in the lit water is not known.** The next step measures
  it: a print of what each unit holds, read on runs that already exist. About a day to
  a candidate for a better unit, if the print is plain.
- **Heredity works in a world.** Units built by their genome live as the hand-made ones
  do, in two worlds. Two of its five checks failed by lines the lead drew from one seed;
  the law's own arithmetic shows both effects.
- **One thing the lead had wrong about the design:** the same starting genome divides at
  a size up to 4% different from world to world, because each world's patterns overlap
  a little differently. Nothing is changed; worlds are compared only with themselves.
- **The law of copying with errors is built** in the engine by a builder and waits for
  the lead's own test run before it is merged. No world of it runs before the promise.
- **The laptop's processor passed an hour of the repeated computation** (892 runs, none
  wrong); the part with the graphics card runs now.
- **`main` is still behind**: he said yes this morning; the push hook refuses it.

## Next plan check

After E035 is read: what is short for a unit in the lit rows, and what the candidate for
a better unit is.
