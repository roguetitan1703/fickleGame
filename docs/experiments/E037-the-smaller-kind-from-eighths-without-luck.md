# E037: the smaller kind from eighths without luck

**Written 6 Dec 2026, 06:07, before any of its runs. Decided at plan check 15. Step 1,
for the promise to the owner.**

## The question

E036 found that a kind dividing at 160 gains over its first 63,000 steps in every run,
and that it came to hold half the living built matter in both seeds. Each "holds half"
was one run, made on an eighth that also rose to about a third when left unchanged (the
luckiest of 20 in seed 1, the second luckiest in seed 2), and one unchanged eighth in 40
reached half by itself. After step 126,000 the kind stayed about as far ahead of its own
eighth unchanged as it already was.

**Does the 160 kind come to hold half from an eighth that has no such luck? And does it
go on gaining on its own eighth unchanged after its first 63,000 steps, or keep the gain
it has?**

## The runs

No build, no new world, no new command. Three runs of E036 exist to step 126,000:
`S160g2p1`, `S160g2p2`, `S160g2p3` (seed 2; the 160 kind given to every eighth living
unit of G2's save of step 63,000, from unit 1, 2 and 3). Each is carried on three
stretches of 63,000 steps to step 315,000 (`e036-on.sh NAME 2`, `3`, `4`; the program of
build B027; records every 100 steps, saves every 7,000). Seed 2's unchanged run carried
on to step 315,000 exists (`e036/G2on`) and is the control for all three.

What is known of the three before the runs:

| Run | The kind at step 63,000 | The kind at step 126,000 | The same eighth unchanged at 126,000 | Log odds apart at 126,000 | The same eighth unchanged at 315,000 |
|---|---|---|---|---|---|
| S160g2p1 | 0.128 | 0.251 | 0.147 | 0.67 | 0.014 |
| S160g2p2 | 0.121 | 0.163 | 0.097 | 0.60 | 0.298 |
| S160g2p3 | 0.122 | 0.292 | 0.134 | 0.98 | 0.057 |

For comparison, E036's run on the eighth from unit 0 (`S160g2`): 0.190 against 0.110 at
step 126,000 (0.64 apart), 0.527 against 0.363 at step 315,000 (0.67 apart).

## What is read, fixed beforehand

Every share is a share of living built matter. A unit is of the kind if it carries the
new genome (E036's check 5 showed that is its descent). For each run, at each save from
step 126,000: the kind's share; the share of the same eighth's descendants in the
unchanged run; the log odds of the first against the second.

- **Holds half:** the kind's share is 0.5 or more at any save. Beside it: 1 of 20
  unchanged eighths of this seed does so.
- **The distance at the end:** the log odds apart at step 315,000 less the log odds
  apart at step 126,000.
  - **Keeps its first gain:** within 0.3 either way. (E036's four carried-on runs gave
    -0.19, -0.22, +0.03, -0.15.)
  - **Goes on gaining:** more than +0.6. (+0.63 is a slope of +5 parts in a thousand a
    generation over the 126 generations.)
  - **Loses its gain:** less than -0.6.
  - Between these: not told.
- The slope of the log odds for each stretch, reported as in E036.

## Checks before anything is read as a result

| # | Check | Pass |
|---|---|---|
| 1 | The accounts | One value of the five accounts of law L5 and no negative amount in every record of every stretch (`gen/e036acc.py`) |
| 2 | The kind is still two genomes | Every save holds two genomes |
| 3 | The world's level | Living built matter at step 315,000 within 2% of 200,800 |
| 4 | The reader | Run on `S160g2` with the eighth from unit 0, it gives E036's figures again (0.527 and 0.363 at step 315,000) |

## Predictions

The lead's. Low confidence: the lead's slopes in E036 were wrong four times of four.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 4 | pass | E036: the accounts held in every stretch |
| Holds half | none of the three | finding 4 of plan check 15: the later course follows the eighth's place |
| The distance at the end | "keeps its first gain" in at least two of the three | E036's four carried-on runs |
| The kind's share at step 315,000 | p1: 0.02 to 0.04. p2: 0.36 to 0.51. p3: 0.11 to 0.18 | the unchanged eighth's share at 315,000 moved by the log odds apart at step 126,000, 0.3 either way |
| If instead the kind went on gaining at its first rate | p1 about 0.16, p2 about 0.84, p3 about 0.52 | +15 parts in a thousand a generation for 126 generations more |

## What each outcome would mean

- **None holds half and the distance is kept** (predicted). A kind that divides smaller
  gains once, over some tens of generations, and then holds that gain; where its units
  stand decides the rest. "Takes over" in E036 was the eighth's luck with the kind's
  first gain on top. That goes to the owner in those words, and the promise is his to
  judge on it.
- **The kind goes on gaining in two or three, or holds half from p1 or p3.** The
  advantage lasts and overcomes a poor place. "Takes over" stands more firmly.
- **The kind's shares bear no relation to the unchanged eighths** (for example p1 stays
  near 0.25 while its eighth unchanged is at 0.014). The changed and unchanged worlds
  have parted, the unchanged eighth is no control at this length, and the distance says
  nothing; then only "holds half" against 1 in 20 is read. Three runs cannot settle
  this; it is said if seen.

## What this does not answer

Why the smaller kind gains. Whether the gain depends on how common the kind is. Seed 1.

## Machine time

Nine stretches of about 40 minutes on this PC, in one or two chains as places are free.
About 2.5 GB of records and saves on D:.

## A reading beside it, from records that exist (plan check 15, decision 3)

**Written 6 Dec 2026, 06:08, before it is worked.** No run. For E036's carried-on runs
(`S160`, `S200` in seed 1; `S160g2`, `S200g2` in seed 2), at the saves of steps 70,000,
126,000, 189,000, 252,000 and (seed 2) 315,000: the world's 504 columns are cut into 24
bands of 21, and in each band the kind's share `p_b` of the living built matter is taken.
With `p` the kind's share of the whole and `w_b` each band's share of the living built
matter, the measure is `F = sum of w_b (p_b - p)^2 / (p (1 - p))`: 0 when every band
holds the kinds in the world's proportion, 1 when every band holds one kind only. Beside
it, the same measure for the same eighth's descendants in the unchanged run, which says
how far kin stand together when nothing differs.

What it is for: the second candidate of plan check 15 (the advantage acts only where the
two kinds share water, and kin live together) needs the kinds to stand apart. If `F` is
low throughout, that candidate is out.

The lead's expectation, low confidence: `F` between 0.1 and 0.4 at every save, in the
changed and the unchanged runs alike, with no steady rise. Carried from: the surface
water carries daughters away from where they are made (E025), and about 80 units found
the later world (E026), which pulls the two ways.

### The reading's result, 6 Dec 2026, 06:09 (`gen/e037mix.py`; four runs and their two unchanged runs)

| Step | S160 seed 1 | S200 seed 1 | seed 1 unchanged, the same eighth | S160 seed 2 | S200 seed 2 | seed 2 unchanged, the same eighth |
|---|---|---|---|---|---|---|
| 70,000 | 0.067 | 0.065 | 0.062 | 0.096 | 0.076 | 0.080 |
| 126,000 | 0.429 | 0.365 | 0.339 | 0.357 | 0.262 | 0.316 |
| 189,000 | 0.753 | 0.658 | 0.723 | 0.605 | 0.585 | 0.634 |
| 252,000 | 0.841 | 0.832 | 0.843 | 0.799 | 0.823 | 0.790 |
| 315,000 | | | | 0.899 | 0.859 | 0.894 |

Bands of the 24 that hold one kind only: none at step 70,000; 6 to 14 at step 126,000;
16 to 20 at the last save, in the changed and the unchanged runs alike.

**The lead's expectation (0.1 to 0.4, no steady rise) is wrong.** `F` rises at every
save in all six runs, from under 0.1 to 0.8 to 0.9, and as fast for an eighth that is
not changed as for the kind. So this is the world's doing and not the kind's: along the
surface the descendants of a unit stay where it stood, and within a band of 21 columns
one line of descent comes to hold nearly everything.

What it says for plan check 15's second candidate: it is not out. The kind's first gain
falls in the stretch where the kinds still share bands (`F` under 0.4), and its lead
stops growing as the bands come to hold one kind each. That the one causes the other is
not shown by this; the unchanged run shows the same sorting with no kind in it.

Not worked here and open: whether, inside the bands that still hold both kinds, the kind
goes on gaining. It can be read from the same records once E037's three runs are in.

## Result so far, 6 Dec 2026, 08:31: two of the three runs

`S160g2p1` and `S160g2p3` are at step 315,000 (prints `e036/on-S160g2p1.txt` and
`e036/on-S160g2p3.txt`). `S160g2p2` is running. Numbers only here; what the experiment
says is written when the third run is read.

Checks, for these two runs:

| # | Check | p1 | p3 |
|---|---|---|---|
| 1 | The accounts | pass: 2,524 records in 4 stretches, one value of the five accounts, no negative amount | pass: the same |
| 2 | Two genomes at every save | pass: 28 of 28 saves from step 126,000 | pass: 28 of 28 |
| 3 | Living built matter at step 315,000 within 2% of 200,800 | pass: 201,262 | pass: 201,738 |
| 4 | The reader | passed before the runs | |

Shares of living built matter and the log odds apart:

| Step | p1: the kind | p1: the same eighth unchanged | p1: log odds apart | p3: the kind | p3: the same eighth unchanged | p3: log odds apart |
|---|---|---|---|---|---|---|
| 126,000 | 0.251 | 0.147 | 0.667 | 0.292 | 0.134 | 0.983 |
| 189,000 | 0.368 | 0.119 | 1.466 | 0.289 | 0.148 | 0.854 |
| 252,000 | 0.354 | 0.063 | 2.093 | 0.221 | 0.148 | 0.489 |
| 315,000 | 0.238 | 0.014 | 3.061 | 0.121 | 0.057 | 0.816 |

The kind's greatest share at any save: p1 0.408 (step 210,000); p3 0.314 (step 140,000).
By number at step 315,000: p1 0.371, p3 0.202.

Slopes of the log odds by stretch, in parts in a thousand a generation: p1 +17.8, +11.0,
+10.0. p3 -3.9, -7.7, +11.5.

By the lines fixed beforehand:

- **Holds half:** neither.
- **The distance at the end:** p1 +2.39, which is "goes on gaining". p3 -0.17, which is
  "keeps its first gain".

Beside p1's line, as numbers: the kind's own share at step 315,000 (0.238) is below its
share at step 126,000 (0.251) and has fallen from 0.408 since step 210,000. The distance
grew because the same eighth unchanged fell from 0.147 to 0.014. This file named that
case before the runs, with these figures, as the one in which the unchanged eighth may
be no control at this length.

In both runs the kind's share fell through the last stretch (p1 0.354 to 0.238; p3 0.221
to 0.121). In E036's run on the eighth from unit 0 it rose over the same stretch (to
0.527).

The mixing measure `F` (`gen/e037mix.py`), the kind and then the same eighth unchanged:

| Step | p1: the kind | p1: unchanged | p3: the kind | p3: unchanged |
|---|---|---|---|---|
| 70,000 | 0.083 | 0.074 | 0.072 | 0.072 |
| 126,000 | 0.166 | 0.216 | 0.306 | 0.215 |
| 189,000 | 0.522 | 0.295 | 0.585 | 0.579 |
| 252,000 | 0.794 | 0.367 | 0.794 | 0.793 |
| 315,000 | 0.810 | 0.146 | 0.733 | 0.646 |

Bands of the 24 holding one kind only at step 315,000: p1 19 (unchanged 20); p3 18
(unchanged 21). An eighth that is nearly gone gives a low `F` (p1 unchanged, 0.146 at a
share of 0.014) while 20 bands hold none of it.

Predictions so far: checks pass, right for two runs. Holds half, none: right for two
runs. The kind's share at step 315,000: p1 predicted 0.02 to 0.04, got 0.238, wrong
(above also the 0.16 worked for a kind that goes on gaining at its first rate); p3
predicted 0.11 to 0.18, got 0.121, right. "Keeps its first gain in at least two of
three" waits on p2.

## Result, 6 Dec 2026, 10:00: all three runs

`S160g2p2` reached step 315,000 at 09:59 (print `e036/on-S160g2p2.txt`). The figures of
p1 and p3 are in the section above.

Checks for p2: the accounts pass (2,524 records in 4 stretches, one value of the five
accounts, no negative amount); two genomes at 28 of 28 saves; living built matter at
step 315,000 is 200,649, within 2% of 200,800. So checks 1 to 4 pass for all three runs.

p2, shares of living built matter and the log odds apart:

| Step | The kind | The same eighth unchanged | Log odds apart | `F`, the kind | `F`, unchanged |
|---|---|---|---|---|---|
| 70,000 | 0.124 | 0.106 | | 0.050 | 0.047 |
| 126,000 | 0.163 | 0.097 | 0.596 | 0.288 | 0.207 |
| 189,000 | 0.256 | 0.076 | 1.435 | 0.515 | 0.521 |
| 252,000 | 0.428 | 0.149 | 1.449 | 0.678 | 0.859 |
| 315,000 | 0.523 | 0.298 | 0.951 | 0.866 | 0.952 |

The kind's share rose at 24 of the 27 steps from save to save and is 0.5 or more at the
saves of steps 301,000 (0.501), 308,000 (0.517) and 315,000 (0.523, its greatest). By
number at step 315,000: 0.662. Slopes of the log odds by stretch, for each 1,500 steps:
+23.3, -3.6, -12.6 parts in a thousand. Bands of the 24 holding one kind only at step
315,000: 19 (unchanged 21).

The three runs by the lines fixed beforehand, with E036's run on the eighth from unit 0
beside them. The place among 20 is the place of that eighth's share at step 315,000
among the 20 unchanged eighths of this seed (`gen/e036ctl.py`; greatest first):

| Run | The kind at 126,000 | Its greatest share | The kind at 315,000 | The same eighth unchanged at 315,000 | Its place among 20 | Holds half | The distance at the end | By the line |
|---|---|---|---|---|---|---|---|---|
| p1 | 0.251 | 0.408 | 0.238 | 0.014 | 17th | no | +2.39 | goes on gaining |
| p2 | 0.163 | 0.523 | 0.523 | 0.298 | 5th, equal with one other | **yes** | +0.36 | not told |
| p3 | 0.292 | 0.314 | 0.121 | 0.057 | 11th | no | -0.17 | keeps its first gain |
| E036, unit 0 | 0.190 | 0.527 | 0.527 | 0.363 | 2nd | yes | +0.03 | keeps its first gain |

The predictions:

| What | Predicted | Got | |
|---|---|---|---|
| Checks 1 to 4 | pass | pass | right |
| Holds half | none of the three | p2 does | **wrong** |
| The distance at the end | "keeps" in at least two of three | one keeps, one goes on gaining, one not told | **wrong** |
| The kind's share at step 315,000 | p1 0.02 to 0.04; p2 0.36 to 0.51; p3 0.11 to 0.18 | 0.238; 0.523; 0.121 | p1 wrong, p2 wrong (above by 0.013), p3 right |

### What it says

One seed, three runs; with E036's, four runs of the 160 kind in this seed and one in
seed 1.

**The first part of the question: does the 160 kind come to hold half from an eighth
that has no such luck? Not in these runs.** It held half in one of the three, and that
one is the eighth that itself rose, unchanged, to 0.298 (fifth of 20). On the two
eighths that fell when left unchanged (to 0.014 and 0.057) the kind did not reach half
(0.408 and 0.314 at its greatest) and its share was falling through the last stretch.
Over all five runs of the 160 kind in the two seeds: it held half in the three whose
eighth unchanged ended at 0.298 or more (0.348 in seed 1, whose runs end at step 252,000; 0.363 and 0.298 in seed 2),
and in neither of the two whose eighth unchanged ended under 0.06. Five runs; a rule is
not shown by five.

**The second part: does it go on gaining on its own eighth unchanged after its first
63,000 steps? These three do not tell.** One each of "goes on gaining", "not told" and
"keeps", and p1's "goes on gaining" is made by its unchanged eighth nearly dying out,
the case this file named beforehand as one in which the unchanged eighth is no control.
In p2 the distance rose to 1.45 by step 189,000 and fell back to 0.95 by step 315,000.

**What held in every run:** at step 315,000 the kind holds more than its own eighth
does unchanged, in all four runs of this seed (0.238 against 0.014; 0.523 against
0.298; 0.121 against 0.057; 0.527 against 0.363; log odds apart 0.67 to 3.06).

**Against the outcomes written beforehand:** none of the three is met whole. Not the
first: one of the three holds half, and "keeps" is one of three. Not the second: the
kind goes on gaining by the line in one run, not two, and half is held from p2, not
from p1 or p3. The third is seen in p1, as named. The first outcome's sentence, that
"takes over" in E036 was the eighth's luck with the kind's gain on top, fits p2 as it
fits E036's two runs; its other half, that none would hold half, did not happen.

**For the promise** (the owner's to judge): a unit made to divide at 160 gains on the
rest in every run made, and it has come to hold half the living built matter in 3 of 5
runs, where 1 unchanged eighth in 40 does. It has done so only from an eighth that also
does well unchanged. From a poor place it rose for a time and then fell with its place.

The lead's prediction "none holds half" was wrong, and the lead's own predicted range
for p2 (up to 0.51) stood against it at the time it was written.

## A second reading from the same records: inside the bands that hold both kinds

**Written 6 Dec 2026, 08:39, before it is worked, and before the third run is in.** No run. It is the reading left open above. Program `gen/e037in.py`.

Fixed beforehand. The 24 bands of 21 columns, as in the first reading. For each pair of
saves 21,000 steps apart, from step 70,000 (`t` and `t + 21,000`): a band is **shared**
at `t` if the kind holds 0.1 to 0.9 of its living built matter. The bands shared at `t`
are taken together, and the kind's share of the living built matter in those same bands
is taken at `t` and at `t + 21,000`. The change of the log odds is given for each 1,500
steps. Beside it, by the same rule, the same eighth's descendants in the unchanged run.
For each run the mean over its pairs after step 126,000 is its figure; the pairs before
step 126,000 are given beside it. Seven runs: E036's four carried-on runs and this
experiment's three.

What it cannot tell apart: a unit carried along the surface into or out of a band
changes a band's share with no gain or loss. The unchanged eighth is the control for
that, and it is one draw for each run.

The lead's expectation, low confidence (the lead's slopes have been wrong more often
than right): inside shared bands the kind goes on gaining after step 126,000. Its mean
is above zero in at least 5 of the 7 runs, and the middle one of the seven is between +8
and +35 for each 1,500 steps (the range of the kind's slopes over its first 63,000
steps). The unchanged eighths: the middle one of the seven between -8 and +8, signs
mixed.

What each outcome would mean:

- **As expected.** The kind gains wherever the two kinds stand in the same water, late
  as well as early, and its lead over the whole world stops growing as the bands come to
  hold one kind each. That supports the second candidate of plan check 15; it does not
  show the cause.
- **The kind's figure is about that of the unchanged eighths.** After its first gain the
  kind does no better than its place gives, even where it meets the rest. That speaks
  for a single gain at the start (the third candidate).
- **The figures scatter widely in both** (unchanged eighths as far from zero as the
  kind). The measure does not tell, and that is what is said.

### The second reading's result, 6 Dec 2026, 10:01 (`gen/e037in.py`; print `e036/in-all.txt`)

Change of the log odds inside the bands shared at the first save of each pair, in parts
in a thousand for each 1,500 steps; the mean over a run's pairs, and how many of the
pairs are above zero. Seed 1's runs end at step 252,000 (5 pairs after step 126,000),
seed 2's at step 315,000 (8 pairs). S160 and S200 of one seed have the same unchanged
eighth, so the seven runs have five unchanged eighths.

| Run | The kind, after 126,000 | above zero | The same eighth unchanged, after 126,000 | above zero | The kind less the unchanged | The kind, before 126,000 (3 pairs) | Unchanged, before 126,000 |
|---|---|---|---|---|---|---|---|
| S160, seed 1 | +30.9 | 5 of 5 | +1.8 | 3 of 5 | +29.1 | -3.0 | -30.2 |
| S200, seed 1 | +13.8 | 4 of 5 | +1.8 | 3 of 5 | +12.0 | -7.4 | -30.2 |
| S160, seed 2, unit 0 | +24.6 | 7 of 8 | +15.7 | 5 of 8 | +8.9 | -7.8 | -35.0 |
| S200, seed 2, unit 0 | +17.6 | 7 of 8 | +15.7 | 5 of 8 | +1.9 | -7.6 | -35.0 |
| S160, seed 2, p1 | -9.7 | 4 of 8 | -49.9 | 0 of 8 | +40.2 | +3.0 | -24.1 |
| S160, seed 2, p2 | +14.4 | 7 of 8 | +20.5 | 6 of 8 | -6.1 | -8.1 | -34.4 |
| S160, seed 2, p3 | -16.2 | 2 of 8 | -23.8 | 1 of 8 | +7.6 | +17.7 | -30.9 |

Shared bands fall from 10 to 20 of the 24 at step 70,000 to 3 to 8 at the last pair, in
the changed and the unchanged runs alike.

Against the expectation, to its letter:

| What | Expected | Got | |
|---|---|---|---|
| The kind's mean after step 126,000 above zero | in at least 5 of the 7 runs | 5 of 7 | right |
| The middle one of the seven | +8 to +35 | +14.4 | right |
| The unchanged eighths: the middle one | -8 to +8, signs mixed | +1.8 (of seven and of the five); three above zero, two below | right |

**But the third outcome written beforehand is met too, and it is the one that governs:**
the unchanged eighths lie as far from zero as the kind (-49.9 to +20.5 against -16.2 to
+30.9). So the measure, read by itself, does not tell that the kind goes on gaining
where the two kinds share water, and the first outcome's sentence is not claimed.

What the numbers show beside that:

- **The measure leans downward for a group that holds little, and the lead did not see
  that when writing it.** Before step 126,000 every one of the 15 pairs of the five
  unchanged eighths is below zero (means -24 to -35), with nothing differing between
  those units and the rest. A band is chosen for holding 0.1 or more of a group whose
  share of the world is about 0.12, so the bands chosen are those where the group
  happens to stand high, and they fall back. The kind's own figure carries the same
  lean; only the kind less its unchanged eighth is free of it, and that is one draw for
  each run.
- **The kind less its unchanged eighth.** Before step 126,000: +23 to +27 in six of the
  seven runs and +49 in the seventh. After step 126,000: above zero in six of seven
  (+1.9 to +40.2), below in one (p2, -6.1); the middle one +8.9. Seven runs from five
  eighths in two seeds; the figures after step 126,000 lie from -6 to +40, and the
  unchanged eighths by themselves from -50 to +21.
- **The kind's figure goes with its eighth's:** the two runs where the kind is below
  zero (p1, p3) are the two whose eighth unchanged is furthest below zero.

What it says, and no more: after step 126,000 the kind does better inside shared bands
than its own eighth unchanged in six runs of seven, by less than in its first 63,000
steps in five of them, and the control scatters too widely for seven runs to say whether
that is a lasting gain. Plan check 15's second candidate is neither supported nor out.

## Corrections, 6 Dec 2026, 10:19, after the outside review (research note 93)

Nothing above is reworded; these stand beside it.

1. **"Gains on the rest in every run made" (under "For the promise") is wrong for the
   whole length.** p3's kind held 0.122 at step 63,000 and 0.121 at step 315,000. What
   holds in every run is the gain over the kind's first 63,000 steps.
2. **"Where 1 unchanged eighth in 40 does" is not odds.** The 20 choices of an eighth in
   a seed are 20 cuts of one history, in which two to four units of step 63,000 decide
   every large share.
3. **"It has done so only from an eighth that also does well unchanged" is said more
   exactly by descent** (note 93): the world ends as two territories, at columns 0 and
   252, each held by the descendants of one or two units of step 63,000. The kind held
   half in the three runs in which its eighth held such a unit, and in each of them an
   unchanged line held the other territory. Its greatest share in any run is 0.566.
4. **The title's "without luck" does not fit p2**, whose eighth unchanged is 5th of 20.
   The question was put to two runs, not three.
5. **"Shared bands fall from 10 to 20 of the 24 at step 70,000"**: the print gives 10 to
   17 at step 70,000.
6. **Two sentences of the second reading are withdrawn:** "only the kind less its
   unchanged eighth is free of it" (the lean depends on a group's share, and the kind's
   share and its control's differ) and "the kind does better inside shared bands than its
   own eighth unchanged in six runs of seven" as evidence of anything (six runs are four
   eighths of five, and p1's +40.2 comes from a control that is dying out). "The measure
   does not tell" stands.
7. **The unchanged eighth is a weak control at this length.** Which unit's line holds a
   territory differs from run to run among the same few units, changed or not (the unit
   at column 251 holds 0.325 in the unchanged run and 0.018 or less in p1, p2 and p3,
   where it is equally unchanged). So the "distance at the end" says little, in all
   three runs and in E036's four.
