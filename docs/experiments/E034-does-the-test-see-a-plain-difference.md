# E034. Does the test see a plain difference, and how does a unit's success answer to its drives?

**Written 5 Dec 2026, after plan check 12 and before any run. Ordered by that check's
decision 2. Step 1; it serves the promise to the owner (a hand-made better unit shown to
take over before any run in which units change by themselves). No new code: the engine
and the commands of build B025.**

## Why

Experiment E031 set a unit with a tenth more of its six drives, and one with a tenth
less, against the hand-made unit in world C with the turning. None of six runs was told
apart from the same units left unchanged. Two things are missing before anything else
is tried:

- **A control.** The test has never been shown a unit that plainly differs. Until it
  calls one, "not told apart" may be the test's own blindness.
- **The answer to the drives over a wide span.** A tenth either way moved the time
  between divisions by a few parts in a hundred. Half and double say whether success
  rises with the drives, is flat, or has its best near where the hand-made unit sits.

## The question

**Set beside the hand-made unit in the same world, is a unit with half its drives called
a loss by the rule; and what does a unit with double its drives do?**

## The runs

From E030's run T1 (seed 1), the save of step 63,000: 2,237 living. The near listing of
E031: every second living unit of columns 0 to 41, 210 to 293 and 462 to 503 (323 of 646).
The listed units are given all six drives (the three to reduce and the three to build)
at the stated level; nothing else is changed. 63,000 steps on 4 threads, a record every
100 steps, a save every 7,000. The unchanged run is E030's own.

| Run | All six drives | Command, after `fe change --in ... --cols 0,41,210,293,462,503 --every 2 --phase 0` |
|---|---|---|
| N1h | 64 | `--red 64,64,64 --syn 64,64,64` |
| N1d | 256 | `--red 256,256,256 --syn 256,256,256` |

The lead's script is E031's (`e031-run.sh N1h T1 near 64` and `N1d T1 near 256`); the
runs lie beside E031's in the lead's folder.

## What is read

As E031: the share of the living descended from the listed units at each save, by
number and by built matter, beside the same units in the unchanged run; the 16 other
choices of as many units and their spread; the time between divisions of the listed
kind and of the rest. Added by plan check 12: **the slope of the log odds** of the
kind's share against the same units unchanged, for each 1,500 steps (one time between
divisions), with the spread of the 16 choices in the same unit.

## The checks, and the reading

E031's checks 1 to 4 with their pass lines (the accounts; the list against the saved
world; the drives against descent at every save; the listing against the columns).
Check 5 of E031 (the byte-for-byte repeat with this program) passed on 5 Dec and is not
run again.

E031's rule, unchanged: a gain is a share, as a part of what the listing began with,
above `m + 3 s` and above the greatest of the 16 unchanged choices; a loss is one below
`m - 3 s` and below the least. For this listing: the unchanged listing ends at 0.320 of
the living; **a gain is a share above 0.435 and a loss one below 0.204.**

## Predictions, written before any run

The lead's. What is carried is named; the lead's last six predictions of this kind were
wrong, and that is why the outcomes below are written for every case.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 4 | pass | E031's six runs |
| N1h (drives 64): the share at step 126,000 | **under 0.10: a loss** | E031: a ninth less drive lengthened the time between divisions by 2% to 6% and gave -3.6 and -6.3 parts in a thousand a generation near. The worked case with nothing short gives a time in inverse proportion to the drive. Half the drives is taken to lengthen the time by a quarter at the least |
| N1h: the time between divisions of the listed kind over the rest's (median) | 1.25 or more (unchanged: 0.985) | the same |
| N1d (drives 256): the share at step 126,000 | **0.20 to 0.42: not a gain** | E031: a tenth more drive gave +2.0 and -0.3 parts in a thousand near and 0% to 3% less time. Law L12's worked figures by hand: where light is short, drives of 171 end 3.6% lower in built matter than 128, and two thirds of the divisions are in rows where the store runs short |
| N1d: the time between divisions over the rest's | 0.90 to 1.02 | the same |
| The world's living matter at step 126,000 | N1d within 1% of 201,737; N1h within 3% | E031: within 0.2% in six runs; half the drives in a seventh of the living may leave light unused for a while |
| Cost, as a lower bound | 29 minutes a run with nothing else on the machine | E031's runs alone |

## What each outcome would mean

- **N1h a loss; N1d not a gain.** The test sees a plain difference. A unit's success
  rises with its drives up to about where the hand-made unit sits and not beyond: the
  drives are not where a better unit is to be had. Then what each unit holds in its
  pools is printed (a small build) to find which step is short, before any other
  difference is chosen.
- **N1h a loss; N1d a gain.** The test sees a plain difference, and success rises with
  the drives over the whole span; a tenth was too little for a run of this length. Then
  the size of difference the test can see is read from the three levels, and a unit of
  more drive is set near and far in both seeds as the test promised to the owner. The
  owner is told that "slightly better" was too slight for this test and by how much.
- **N1h not told apart.** Either the test is blind or the lead's picture of the unit is
  wrong (the drives of the units that breed are not in use). Nothing else is run until
  it is known which: first the drives the listed units hold at each save and the amounts
  they reduce and build are read from the records.
- **N1h a gain, or a check fails.** The listing or the build is wrong; nothing is read.
- **N1d a loss.** More drive costs more than it gives here (energy spent on reducing
  what is not then built). Read with N1h: the best is between; the same next step as the
  first outcome.

## What this does not answer

Whether a better unit takes over from far (not run here). What limits a unit, unless
the second outcome holds. Anything about units with genomes.

## Machine time

Two runs of about half an hour, one after the other, beside the card's checks.

## Result, 5 Dec 2026, 15:29 (the engine of build B025; the lead's runs and reading)

Two runs of 63,000 steps on 4 threads, 33 and 31 minutes, with other jobs on the machine.
Read with E031's scripts and `e034where.py`.

**The checks pass in both runs**: 631 records with one value of the five accounts and no
negative amount; no unit at step 63,000 whose drives disagree with the list; at each of
the nine saves no living unit whose drives disagree with its descent; 323 of the 646
living in the columns listed and none outside.

*(The column of the time between divisions in this table is wrong by a fault of the
lead's reading script; corrected at the end of this file, "Correction and addition, 5 Dec,
15:37". The shares, the slopes and the rule are not affected.)*

**What the listed units did, at step 126,000, beside E031's runs of the same listing**
(seed 1, near; the unchanged listing began as 0.144 of the living):

| All six drives | Time between divisions, the kind over the rest (median) | Share of the living | As a part of what it began with (`m` 2.215, `s` 0.267) | Slope of the log odds, parts in a thousand a generation | Share of the living of rows 0 to 15 | By the rule |
|---|---|---|---|---|---|---|
| 64 (N1h) | **1.435** (2,222 over 1,548) | 0.294 | 2.039 | -2.9 | 0.310 | not told apart |
| 114 (N1-) | 1.020 | 0.265 | 1.835 | -6.3 | 0.294 | not told apart |
| 128 (unchanged) | 0.985 | 0.320 | 2.215 | 0 | 0.353 | |
| 140 (N1+) | 0.987 | 0.339 | 2.349 | +2.0 | 0.375 | not told apart |
| 256 (N1d) | 0.950 (1,437 over 1,513) | 0.380 | 2.632 | +6.3 | 0.400 | not told apart |

A gain needs a share above 0.435 and a loss one below 0.204; three spreads of luck are
about 13 parts in a thousand a generation for this listing.

The world's living matter at the end: 212,637 thousand millions with half the drives in
a seventh of the living (unchanged 201,737: 5.4% more), 202,523 with double.

- **Half the drives is not called a loss.** The units given it take 44% longer from one
  division to the next, at every save their drives are as given, and after 63,000 steps
  their descendants are 0.294 of the living where the same units unchanged are 0.320.
  They hold 0.310 of the living of the top 16 rows, where every division happens,
  against 0.353.
- **Double the drives is not a gain.** Its units divide 5% sooner and end at 0.380.
- **The five levels do lean one way**: from half to double the share of the top rows goes
  0.310, 0.294, 0.353, 0.375, 0.400. Each step of that is inside luck.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 to 4 | pass | pass | Right |
| N1h: the share at step 126,000 | under 0.10: a loss | 0.294, not told apart | **Wrong** |
| N1h: the time between divisions over the rest's | 1.25 or more | 1.435 | Right |
| N1d: the share | 0.20 to 0.42: not a gain | 0.380 | Right |
| N1d: the time between divisions over the rest's | 0.90 to 1.02 | 0.950 | Right |
| The world's living matter, N1d | within 1% | 0.4% more | Right |
| The world's living matter, N1h | within 3% | 5.4% more | **Wrong** |
| Cost, as a lower bound | 29 minutes a run | 33 and 31 | Right |

Six of eight right. The one that matters is wrong: the lead took a unit that divides
much more slowly to lose its share of the living, and it does not, in a run of this
length.

### What it means, by the list written beforehand

The third outcome: **N1h is not told apart.** The list says: either the test is blind or
the lead's picture of the unit is wrong, and nothing else is run until it is known
which; first the drives the listed units hold and what they build are read from the
records.

- **The test is not blind to the change.** The drives are held by every descendant at
  every save, and the change shows where it should: 44% more time between divisions.
- **The lead's picture is wrong.** In this world, over 42 times between divisions, how
  fast a line of units divides hardly decides what share of the living, or of the places
  in the light, it holds. Dividing 44% more slowly costs about 3 parts in a thousand a
  generation by this measure, and that figure is itself inside luck.
- **So no difference in the rate of growth, of the size a unit could plausibly be given,
  can be shown to take over in a run of this length.** The promise to the owner cannot
  be kept by a faster-growing unit in this world as it is run now. That goes to the
  owner as it stands.
- **What a line's share does depend on is not known.** Nothing here measures it. The
  earlier runs say where to look and no more: every founder of a lasting line sits in
  the top 16 rows; six tenths of the living descend from units of a third of the
  surface, whatever the units are (E027 to E030); and a unit of the top 8 rows has more
  energy than it can hold.

### Done differently from what was written

Nothing in the runs. The share of the living of rows 0 to 15 was added to the reading
after the first run was seen, because the share of all the living counts two units
going down for each one in the light; it has no pass line and decides nothing.

### What is not concluded

That the world cannot select. Units that plainly could not live (no division at all)
were not tried, and a difference in where a unit stays was not tried. One seed, one
place. And the measure is the share after 63,000 steps: a difference that tells only
over ten times that would not show.

## Correction and addition, 5 Dec 2026, 15:37 (from the same records; no new run)

**The correction.** The engine gives the number of a removed piece to a later piece, and
the lead's script for the time between divisions told the listed kind by the number
alone (see the correction of the same hour in E031's file). Corrected, the column reads:

| All six drives | Time between divisions in the top 16 rows, the kind over the rest (median) | Written before |
|---|---|---|
| 64 (N1h) | **1.494** (2,296 over 1,537) | 1.435 |
| 114 (N1-) | 1.064 (1,570 over 1,475) | 1.020 |
| 128 (unchanged) | 1.018 (1,533 over 1,506) | 0.985 |
| 140 (N1+) | 1.017 (1,499 over 1,474) | 0.987 |
| 256 (N1d) | 0.980 (1,466 over 1,496) | 0.950 |

Units with half the drives take 47% longer between divisions than the same units
unchanged (written: 44%); with double, 4% less (written: 5%). The two predictions of this
column stay right (1.494 against "1.25 or more"; 0.980 against "0.90 to 1.02"); the
figure "unchanged: 0.985" quoted in the prediction is 1.018. The means: 3,925 steps
(half) against 3,099 for the same units unchanged, 27% more.

**The addition: births and losses of the listed kind, steps 63,000 to 126,000.** Read as
the list of outcomes orders, from the records only. A division adds one unit. A unit
"passes to not living" when its built matter falls under the line the record uses
(the `waste` lines of the record of events, written every 100 steps); a few pass back.
The kind is told by descent. Each count is also given for one living unit of the kind
in 1,500 steps, the living counted at the ten saves.

| All six drives | Living of the kind at step 126,000 (323 at the start) | Divisions | Passed to not living | Passed back | Divisions for one living unit | Passages to not living for one living unit | Net |
|---|---|---|---|---|---|---|---|
| 64 | 658 | 1,770 | 1,463 | 28 | 0.0839 | 0.0694 | +0.0159 |
| 114 | 603 | 1,975 | 1,743 | 48 | 0.0930 | 0.0821 | +0.0132 |
| 128 (unchanged) | 735 | 2,201 | 1,862 | 73 | 0.0968 | 0.0819 | +0.0181 |
| 140 | 792 | 2,328 | 1,943 | 84 | 0.0986 | 0.0823 | +0.0199 |
| 256 | 889 | 2,457 | 1,997 | 106 | 0.1020 | 0.0829 | +0.0235 |

In all five runs every passage to not living is below row 16 and every division but 26
is above it. The rest of the living, in the five runs: 0.088 to 0.090 divisions and
0.098 to 0.099 passages for one living unit.

- **With half the drives the kind makes a fifth fewer divisions (1,770 against 2,201)
  and loses a fifth fewer units (1,463 against 1,862).** For one living unit: 13% fewer
  divisions and 15% fewer passages to not living. The two nearly cancel: the net is
  +0.016 a generation against +0.018.
- From 114 to 256 the passages to not living for one living unit are the same to one
  part in a hundred (0.082 to 0.083); the divisions rise from 0.093 to 0.102.
- So the sentence of the result above, that the rate of division hardly decides a
  line's share, is sharpened to what the records carry: **half the drives lowers the
  kind's losses as much as its births.**

**Added 15:39, the same records, the living of the kind counted at the ten saves in the
top 16 rows and below them:**

| All six drives | Mean living of the kind in rows 0 to 15 | Below | Divisions for one unit of the top rows in 1,500 steps | Steps a unit lasts below (mean living below, over passages to not living less those passed back, for a step) |
|---|---|---|---|---|
| 64 | 170 | 332 | 0.247 | 14,566 |
| 114 | 174 | 332 | 0.270 | 12,327 |
| 128 (unchanged) | 191 | 350 | 0.274 | 12,331 |
| 140 | 196 | 366 | 0.283 | 12,409 |
| 256 | 199 | 374 | 0.293 | 12,473 |

The rest of the living, in the five runs: 0.284 to 0.290 divisions, and 10,900 to
11,100 steps below.

- For one unit of the top 16 rows, half the drives gives 10% fewer divisions (0.247
  against 0.274), and double 7% more; a unit with half the drives lasts 18% longer below.
- A unit of the top 16 rows divides once in about 5,500 steps on the mean, while the
  median time between two divisions of one piece is about 1,500 steps: most of the
  living of those rows are not dividing at that pace. The time between divisions is
  measured on the pieces that divide twice and says little about a unit of those rows
  taken at random.
- **What holds the divisions of the top rows near 0.27 to 0.29 for one unit, whatever
  the drives from 114 to 256, is not read here and is not known.** Nor is why a unit with
  half the drives lasts longer below. Both go to plan check 13 as measurements.

