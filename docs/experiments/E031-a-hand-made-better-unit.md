# E031. A hand-made better unit: does it take the world from where it arises?

**Written 5 Dec 2026, after plan check 11 and before E030 was read; the predictions were
added after E030 was read and before any run of this experiment. Step 1, before the law
of heredity is built. Build plan B025 (a small addition to `fe change`). This is the test
promised to Om: before any run in which units change by themselves, a hand-made unit that
is a little better must be shown to take over.**

## The question

Step 2 lets units change by themselves and reads what spreads. That reading means
something only if, in the world it is run in, a unit that is better does spread. Two
things could stop it. An unchanged eighth of the living already moves between 0.08 and
0.17 of the world in 63,000 steps by the luck of place (E027's world C and E029's
sideways world, read with the lead's `eighths.py`): a small gain could be lost in that.
And about 0.6 of the living descend from founders in the four bands beside the two places
where the surface water parts (E029): a better unit that arises far from those places
might never reach them.

**In world C with the turning of law L11, part (c): of two hand-made units, one with a
tenth more of its capacity in use and one with a tenth less, does the better one take
the world when it starts as an eighth of the living beside the places where the water
parts, and when it starts as an eighth far from them?**

It decides, by plan check 11, whether a flow that changes in time is derived before
step 2.

## The two units set against the hand-made one

The hand-made unit drives each of reducing and building, for each element, at 128 of
1,024: three quarters of its capacity (law L5).

- **More**: all six drives at **140**. It is what the starting genome of law L12 becomes
  when it loses one of its three genes that drive nothing (`L12.py`).
- **Less**: all six drives at **114**. It is what the starting genome becomes when it
  gains a tenth gene, of a working gene's strength, that drives nothing.

Both are one change of a genome away. **Which of the two is the better unit is not
assumed.** Worked by hand in law L10's closed growing case (one unit, 24 by 24 cells,
2,000 steps; built matter in thousand millions at the end, the hand-made unit first): in
dim light (4 thousand millions a cell) 342.4, then 341.3 with drives of 140 and 330.2
with 171; in light four times as bright 464.4, then 484.4 and 539.6. More drive grows
faster at first everywhere, and over 2,000 steps it pays in the brighter case and loses
a little in the dim one. World C's light is 12 thousand millions at the surface and less
under shade, and its water is open, so those figures do not carry to it: the experiment
sets both units down and reads which one spreads.

Nothing else differs. A daughter takes its parent's drives (law L10), so each kind is
inherited as it stands.

## What is built

By build plan B025, in the engine: `fe change` gains `--red a,b,c` (the drives to reduce)
beside `--syn`, and `--cols l,h,...` (only the living pieces in those columns are counted
and listed). No law changes.

## The worlds and the runs

E030's runs T1 (seed 1) and T2 (seed 2) at their saves of step 63,000, changed, and run
63,000 steps to step 126,000 with a record every 100 steps and a save every 7,000, on 4
threads. **The unchanged run of each world is E030's own run over the same steps**: the
same units, listed and not changed.

- **Near**: the living in columns 0 to 41, 210 to 293 and 462 to 503 (the four bands of
  42 columns beside columns 0 and 252).
- **Far**: the living in columns 42 to 209 and 294 to 461.
- Of those, every `K`-th is changed, from the first, with `K` the whole number nearest to
  8 times their share of all the living at step 63,000 (and at least 1): about an eighth
  of the living in each run. Worked from the saves of step 63,000 before any run: in T1
  2,237 living, 646 near and 1,591 far; in T2 2,206, 591 and 1,615. So `K` is 2 for near
  (323 and 296 units, 0.144 and 0.134 of the living) and 6 for far (266 and 270 units,
  0.119 and 0.122).

| Run | World | Listed | Drives |
|---|---|---|---|
| N1+ | T1 at 63,000 | near | 140 |
| F1+ | T1 at 63,000 | far | 140 |
| N1- | T1 at 63,000 | near | 114 |
| F1- | T1 at 63,000 | far | 114 |
| N2, F2 | T2 at 63,000 | near, far | the drives that gained in seed 1 |

The four runs of seed 1 are run first, one at a time (the other place on the machine is
the builder's), and read; then the two of seed 2. **If the kind that gains has not passed
a half** (below), its four runs are run on for 63,000 steps more, and E030's runs are run
on for the same steps to stay the unchanged run.

## What is read

For each run, at each save: the share of the living, by number and by built matter, that
descend from the listed units, **beside the share of the same listed units' descendants
in the unchanged run at the same step**. For the unchanged run, the same share for 16
other choices of as many units from the same columns: choice `j` (1 to 16) takes the
living units there whose number `n` gives `rnd(1, j, n, 0x4C495354) mod K = 0`. The
spread of those 16 shares is the luck of place for a listing of that size in those
columns of that world. (`K` came out as 2 for near and 6 for far in both worlds at step
63,000, so the phases of the listing itself would give too few shares to measure a
spread.)

Also: the number living and the living matter of the world; where the changed kind's
living are (the top 16 rows; the near bands); the founders of step 63,000 with living
descendants at step 126,000 and how many of them are of the changed kind.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The accounts of law L5 never change; no amount is negative |
| 2 | Only the listed units were changed | At step 63,000 every piece equals the unchanged world's in every column of `fe units` but the six drives; the listed units hold the given drives and are the ones `fe change` printed |
| 3 | The kind is inherited | At every save, the living units that hold the changed drives are exactly the living descendants of the listed units (by the record of descent) |
| 4 | The listing is in the right place | Every listed unit's column is in the ranges given; the number listed is within one of the number in the ranges divided by `K`; the listed units are the ones the lead's script picks from E030's save by the same rule |
| 5 | The unchanged run is the same world | A run from the unchanged save of step 63,000 with the built program writes a save at step 70,000 equal to E030's byte for byte (seed 1) |

## The reading, fixed beforehand

For a run, with `s` the standard deviation of the 16 unchanged shares by number at the
last save, each taken as a share of what its own choice began with, and `m` the
unchanged share of the same listed units there (all shares divided by the share the
choice or the listing held at step 63,000, so that choices of slightly different size
compare):

- **A gain**: the changed kind's share by number at the last save is above `m + 3 s` and
  above the greatest of the 16 unchanged shares.
- **A loss**: it is below `m - 3 s` and below the least of them.
- **Not told apart**: neither.
- **Taking over**: a gain, the share itself (not divided) is above a half, and it rose
  over each of the last three saves.

**A better unit is shown to take over** when, for one of the two kinds, its near and far
runs in both seeds are all taking over at step 126,000, or at step 189,000 after the
runs are continued once, **and the other kind is not a gain in either of its runs**. If
both kinds gain from the same listing, the listing and not the drives made the gain, and
nothing is read from it.

**Added 5 Dec 2026, after E030 was read and before any run: what the rule comes to in
these worlds.** Worked from E030's own runs with the lead's `e031pre.py` (the unchanged
run of each listing is known before anything is changed):

| Listing | Begins as | Unchanged, ends as (`m`) | The 16 other choices end as | A gain is a share above | A loss is a share below |
|---|---|---|---|---|---|
| T1 near | 0.144 | 0.320 | 0.25 to 0.40 of the living | 0.435 | 0.204 |
| T1 far | 0.119 | 0.056 | 0.02 to 0.09 | 0.113 | cannot be told |
| T2 near | 0.134 | 0.324 | 0.27 to 0.36 | 0.397 | 0.250 |
| T2 far | 0.122 | 0.077 | 0.02 to 0.12 | 0.165 | cannot be told |

Place alone more than doubles a near listing and halves a far one in 63,000 steps. For a
far listing `m - 3 s` is below nothing, so the rule cannot call a loss there; a far run
of the lesser kind is read as "not a gain" or not, which is all the reading asks of it.

## Predictions, written before any run

The lead's. What is carried is named. Confidence is moderate on which kind gains and low
on the sizes.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 5 | pass | B025's tests; E026 and E028 passed the same kind of checks |
| The kind that gains | more drive (140), near and far, in both seeds | Every founder of E030 was in the top 16 rows, where the light is brightest, and a unit there doubles in 1,500 steps, faster than the bright worked case (some 3,200): so a breeding unit is short of capacity, not of light. In the bright worked case drives of 140 add 12% to what is grown |
| N1+ and N2: the share at step 126,000 | 0.55 to 0.95: a gain, and taking over in at least one of the two | the unchanged 0.32; a gain of 5% to 10% a division over some 40 divisions |
| F1+ and F2: the share at step 126,000 | 0.20 to 0.75: a gain; above a half in neither or one | the unchanged 0.056 and 0.077; the same gain, against place |
| ... so, after 63,000 steps, the better unit is not yet shown to take over, and the runs are continued once | yes | the two lines above |
| ... and at step 189,000 all four are above a half | yes, with low confidence for the far runs | the same rate carried on |
| N1-: the share at step 126,000 | 0.03 to 0.20: a loss | the unchanged 0.32 |
| F1-: the share at step 126,000 | under 0.04: not a gain | the unchanged 0.056 |
| The world's living matter at step 126,000 in the runs of more drive | within 3% of the unchanged 201,737 and 201,560 | what a column carries is set by light through shade, not by the drives |
| Cost, as a lower bound | 35 minutes a run on 4 threads with one other job on the machine | E029: 56 to 66 minutes for 126,000 steps, two at once |

## What each outcome would mean

- **One kind takes over from near and from far, in both seeds; the other does not gain.**
  In this world a difference of a tenth in the capacity in use spreads from where it
  arises. World C with part (c) is the world step 2 starts in; a flow that changes in
  time is not derived before step 2. The promise to Om is kept, and the figures (how
  fast the share rises) set how long a run of step 2 must be to see a gain of that size.
  Which kind it was says whether the first easy change of the starting genome is the
  loss of a gene or not.
- **A kind takes over from near and not from far** (in either seed). Where a unit arises
  decides whether its gain is kept: selection in this world is weaker than the luck of
  place for most of the living. Then a flow that changes in time is derived before step
  2 (Thorpe 2004 and Weller and Price 1988 are read first), and this experiment is run
  again in it.
- **A kind gains everywhere but no run passes a half by step 189,000.** The gain spreads
  too slowly for a run of step 2 to read it. The rate is put beside the cost of a run,
  and the plan check decides between a longer run, a smaller world and a changing flow.
- **Neither kind is told apart from the unchanged eighth in most runs.** A tenth more or
  less of the capacity in use does not matter to a unit in this world. Then what limits
  a unit here is found first (light, the pools or the capacity), since the same reason
  would hide what the genome can reach by gaining or losing a gene; nothing is concluded
  about the world from this alone, and a difference is chosen from what limits.
- **Both kinds gain, or a check fails.** The listing or the build is wrong, and nothing
  else is read.

## What this does not answer

Whether a gain that arises in one unit (not an eighth of the living at once) survives its
first generations. What a gain smaller than a tenth does. Anything about units with
genomes (experiment E032) or about a flow that changes in time.

## Machine time

Each run is 63,000 steps from a settled world: about 35 to 40 minutes on 4 threads by
E029's and E030's runs. Four runs one at a time: about two and a half hours; the two of
seed 2, 75 minutes more; a continuation the same again, with E030's two runs continued
beside. In the predictions as a lower bound.

## Result so far, 5 Dec 2026, 12:05 (the engine of build B025, pen-a2 e713eec; the lead's runs and reading)

The two runs of the unit with more drive, seed 1, are read. The two of the unit with less
drive are running; seed 2 and the reading by the rule are added when they end. Every
figure is from the saved records, read with `e031read.py`, `e031gap.py` and `limits.py`
of the lead's scripts.

**The checks, for the two runs read.**

| # | N1+ (near, drives 140) | F1+ (far, drives 140) |
|---|---|---|
| 1 | 631 records, one value of the five accounts, no negative amount | the same |
| 2 | 2,237 living at step 63,000; no unit whose six drives disagree with the list | the same |
| 3 | at every save, no living unit whose drives disagree with its descent | the same |
| 4 | 323 of the 646 living in the columns listed; none outside them | 266 of 1,591; none outside |
| 5 | The unchanged save run on 7,000 steps with this program equals E030's save of step 70,000 byte for byte | |

**The share of the living descended from the listed units, at each save.**

| Step | N1+: changed | the same units unchanged (E030) | F1+: changed | the same units unchanged |
|---|---|---|---|---|
| 63,000 | 0.144 | 0.144 | 0.119 | 0.119 |
| 70,000 | 0.162 | 0.162 | 0.124 | 0.123 |
| 77,000 | 0.187 | 0.191 | 0.143 | 0.128 |
| 84,000 | 0.213 | 0.219 | 0.128 | 0.113 |
| 91,000 | 0.227 | 0.235 | 0.102 | 0.104 |
| 98,000 | 0.256 | 0.246 | 0.074 | 0.089 |
| 105,000 | 0.294 | 0.258 | 0.062 | 0.068 |
| 112,000 | 0.303 | 0.279 | 0.062 | 0.056 |
| 119,000 | 0.316 | 0.301 | 0.060 | 0.055 |
| 126,000 | 0.339 | 0.320 | 0.051 | 0.056 |

By the rule fixed beforehand: near, a gain needs a share above 0.435 and the changed kind
has 0.339; far, a gain needs a share above 0.113 and it has 0.051. **Neither run is told
apart from the unchanged listing.** Living at the end 2,335 and 2,338, living matter
201,573 and 201,629 (unchanged: 2,298 and 201,737). Founders of step 63,000 with living
descendants at step 126,000: 115 in both runs, 31 and 10 of them of the changed kind.

**The time between divisions, steps 63,000 to 126,000** (pieces that had divided before in
the record; every division is in the top 16 rows):

| | The listed kind: median, mean | The rest: median, mean |
|---|---|---|
| N1+ (drives 140) | 1,469; 2,663 | 1,489; 2,766 |
| the same units unchanged | 1,504; 2,922 | 1,527; 3,063 |
| F1+ (drives 140) | 1,347; 2,277 | 1,519; 2,807 |
| the same units unchanged | 1,406; 2,406 | 1,541; 3,125 |

Within a run the listed kind's median is 1.3% under the rest's with drives of 140 and
1.5% under it unchanged (near); 11.3% and 8.8% (far). A tenth more drive does not shorten
the time between divisions by an amount that can be told from the difference between two
runs (the rest's own median moves 2.5% from run to run).

**What limits a unit in this world** (asked for by the fourth outcome written beforehand;
from E030's run T1 at step 126,000, the same at step 63,000):

| Rows | Living | Built matter, median (thousand millions) | Store of usable energy over built matter: tenth, median, nine-tenths |
|---|---|---|---|
| 0 to 3 | 153 | 211 to 232 | 4.000, 4.000, 4.000 |
| 4 to 7 | 175 | 198 to 220 | 3.990, 4.000, 4.000 |
| 8 to 15 | 394 | 184 to 187 | 0.007, 0.010 to 0.222, 3.4 to 4.0 |
| 16 to 31 | 1,564 | 14 to 16 | 0.000, 0.004, 0.011 |

| Band of depth (16 rows each) | Dissolved oxidised A | Light arriving (first kind) | Light captured | Living |
|---|---|---|---|---|
| 0 | 2,368 | 6,048 | 3,986 | 707 |
| 1 | 13,823 | 1,961 | 671 | 1,579 |
| 2 | 18,856 | 1,224 | 3 | 7 |
| 5 | 19,080 | 837 | 0 | 0 |

- **Energy does not limit the units that breed.** Law L5 stops the store at 4 times the
  built matter. Every unit of the top 8 rows is at that stop: it captures more than it
  can keep.
- **The dissolved matter of the top band is drawn down to about an eighth of the deep
  water's** (2,368 against some 19,000 to 24,000 for the same number of cells; 0.29
  thousand millions a cell against the 3 the world was made with).
- **The capacity in use does not limit them either**: that is what the two runs above
  measure.
- So what limits a breeding unit here is the dissolved matter reaching its surface. This
  is a reading of three measurements, not yet a test of its own: the test is a unit that
  takes up more for its matter (experiment E034).
- Two thirds of the living by number (rows 16 to 31) are small units with an empty
  store, on their way down: they hold a tenth of the built matter of a unit of the top.

### The predictions scored so far

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 to 5 | pass | pass, for the two runs read | Right so far |
| The kind that gains | more drive, near and far | neither run is told apart | **Wrong** |
| N1+: the share at step 126,000 | 0.55 to 0.95 | 0.339 | **Wrong** |
| F1+: the share at step 126,000 | 0.20 to 0.75 | 0.051 | **Wrong** |
| The world's living matter in the runs of more drive | within 3% of 201,737 | 201,573 and 201,629 | Right |
| Cost, as a lower bound | 35 minutes a run | 29 and 30 minutes, alone on the machine | Below the bound: the bound was set with another job on the machine |

**Why the prediction was wrong.** The lead reasoned that a unit of the top rows is short
of capacity because it doubles in 1,500 steps, "faster than the bright worked case (some
3,200)". The 3,200 is from law L13's small closed world, where the water runs out: a
figure of a closed world was set beside open water, which the lead's own rule forbids.
The worked figures that did bear on it (law L12, by hand: drives of 140 against 128 give
3,413 against 3,424 where light is short, and 4,844 against 4,644 where neither light
nor matter is) say that more drive pays only where nothing else is short, and no worked
case had the matter outside held low. That case is now worked (`E034-size.py`).

### What it means so far, by the list written beforehand

Heading for the fourth outcome: neither kind told apart. If the two runs of less drive
agree, a tenth more or less of the capacity in use does not matter to a unit in this
world, nothing is concluded about the world from this alone, and the difference to test
is chosen from what limits. **The promise to the owner is not yet kept: no hand-made unit
has been shown to take over, because the unit made was not a better one here.**

### Correction, 5 Dec 2026, 12:52: what limits a unit is not found yet

The section "What limits a unit in this world" above says more than its measurements
carry. Two things read after it was written:

**Where the divisions happen** (E030's run T1, the 8,728 divisions after step 63,000, by
the row of the parent):

| Rows | Share of the divisions |
|---|---|
| 0 to 7 | 0.366 |
| 8 to 11 | 0.619 |
| 12 and 13 | 0.015 |

Rows 8 to 15 are where the store of energy runs from full to empty (median 0.01 to 0.22
of the built matter, against a stop of 4). So the statement "energy does not limit the
units that breed" holds for the units of the top 8 rows, which make a third of the
divisions, and is not shown for the units that make the other two thirds.

**The worked case with the water held** (`E034-size.py`: one hand-made unit, light 12, no
heat law, the oxidised dissolved matter of every cell set back to `c` after every step;
6,000 steps):

| `c` (thousand millions a cell) | Divides at | Drives | Steps between divisions |
|---|---|---|---|
| 0.3, 1 and 3: the same figures | 315 | 128 | 2,975 |
| the same | 315 | 140 | 2,723 |
| the same | 315 | 114 | 3,333 |
| the same | 283, 252, 158 | 128 | 2,975 |

In that case the amount of matter outside makes no difference down to 0.3, the size at
division makes none, and the drives do (9% more drive, 8.5% less time). It is not the
world: it has no heat law, no neighbours and no shade, and it sets the unit's own cell
back at every step, so matter never runs short beside the unit. But it says the reading
"the dissolved matter reaching its surface limits a breeding unit" does not follow from
the average of the top band, and that a smaller size at division is not shown to help.

**What stands:** in seed 1 a tenth more drive is not told apart from none, near or far;
the units of the top 8 rows hold a full store; the top band's dissolved matter is at an
eighth of the deep water's; two thirds of the divisions are in rows 8 to 11. **What does
not stand:** any one of light, matter or capacity named as what limits. What a unit
holds in its pools (taken up and not yet reduced; reduced and not yet built) would say
which step is short, and no command prints it. That is for plan check 12 to order.

### Added 5 Dec 2026, 13:15, before any run of seed 2: two runs that the file did not plan

The file planned seed 2 "with the drives that gained". In seed 1 none gained (the four
runs are below), so by the file there are no runs of seed 2. One seed is thin for what
the plan check has to decide, so two runs are added and named as an addition: from T2's
save of step 63,000, the near listing (every second living unit of columns 0 to 41, 210
to 293 and 462 to 503) given all six drives at 140 (**N2+**) and at 114 (**N2-**), 63,000
steps, read by the same rule. For T2's near listing the unchanged run ends at 0.324 of the
living; a gain is a share above 0.397 and a loss one below 0.250.

Predicted, carried from seed 1: neither is told apart (N1+ 0.339 and N1- 0.265 beside
an unchanged 0.320). If the order seen near in seed 1 is real and not luck, N2+ ends
above 0.324 and N2- below it; a single pair cannot show that either way.

## Result, 5 Dec 2026, 14:20 (all six runs; the engine of build B025; the lead's runs and reading)

Six runs of 63,000 steps on 4 threads, 29 to 39 minutes each. The four of seed 1 are the
file's; the two of seed 2 are the addition above. The sections "Result so far" and
"Correction" above stay as they were written.

**The checks.** In all six runs: 631 records with one value of the five accounts and no
negative amount (check 1); no unit at step 63,000 whose six drives disagree with the list
(check 2); at every one of the nine saves no living unit whose drives disagree with its
descent (check 3); the listing is every K-th living unit of the columns and none outside
them (check 4). Check 5 (the unchanged save run on 7,000 steps equals E030's save byte
for byte) was run once, with seed 1, and passes.

**The share of the living at step 126,000 descended from the listed units.**

| Run | Seed, place, drives | Began as | Changed | The same units unchanged | A gain needs above | A loss needs below | By the rule |
|---|---|---|---|---|---|---|---|
| N1+ | 1, near, 140 | 0.144 | 0.339 | 0.320 | 0.435 | 0.204 | not told apart |
| F1+ | 1, far, 140 | 0.119 | 0.051 | 0.056 | 0.113 | cannot be told | not told apart |
| N1- | 1, near, 114 | 0.144 | 0.265 | 0.320 | 0.435 | 0.204 | not told apart |
| F1- | 1, far, 114 | 0.119 | 0.062 | 0.056 | 0.113 | cannot be told | not told apart |
| N2+ | 2, near, 140 | 0.134 | 0.321 | 0.324 | 0.397 | 0.250 | not told apart |
| N2- | 2, near, 114 | 0.134 | 0.292 | 0.324 | 0.397 | 0.250 | not told apart |

As a share of what the listing began with, beside the unchanged listing `m` and the
spread `s` of the 16 other choices: N1+ 2.349, N1- 1.835 (`m` 2.215, `s` 0.267); N2+
2.389, N2- 2.173 (`m` 2.412, `s` 0.183); F1+ 0.432, F1- 0.525 (`m` 0.472, `s` 0.161).
The world's living matter at the end is 201,573 to 201,979 in the six runs (unchanged:
201,737 and 201,560); living 2,276 to 2,338.

**The time between divisions, steps 63,000 to 126,000**: the median of the listed kind
over the median of the rest, in the same run.

*(The figures of this table and of the table of the same name further up are wrong by a
fault of the lead's reading script; the corrected table is at the end of this file,
"Correction, 5 Dec, 15:37". The shares are not affected.)*

| | Drives 140 | Unchanged | Drives 114 |
|---|---|---|---|
| Seed 1, near | 0.987 (1,469 over 1,489) | 0.985 (1,504 over 1,527) | 1.020 (1,522 over 1,492) |
| Seed 1, far | 0.887 (1,347 over 1,519) | 0.912 (1,406 over 1,541) | 0.971 (1,465 over 1,509) |
| Seed 2, near | 0.977 (1,468 over 1,502) | 1.005 (1,547 over 1,539) | 1.026 (1,546 over 1,507) |

- **No run is told apart by the rule.** Not one of six.
- **The unit with less drive ends lower than the unchanged listing in both near runs**
  (1.4 and 1.3 times `s` below), and its time between divisions is 2% to 6% longer in all
  three of its runs. The unit with more drive is within half an `s` of unchanged in every
  run, and its time between divisions is 0% to 3% shorter. A direction is there; its size
  is a few parts in a hundred where the worked case with nothing short gives 8.5% and
  12%, and the rule cannot tell it from luck in a run of this length.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 to 5 | pass | pass | Right |
| The kind that gains | more drive, near and far, in both seeds | none | **Wrong** |
| N1+ and N2: the share at step 126,000 | 0.55 to 0.95 | 0.339 and 0.321 | **Wrong** |
| F1+ and F2 | 0.20 to 0.75 | 0.051 (F2 not run) | **Wrong** |
| The runs are continued once; all four above a half at 189,000 | yes | not continued: nothing gained | **Wrong** |
| N1- | 0.03 to 0.20, a loss | 0.265, not told apart | **Wrong** |
| F1- | under 0.04 | 0.062 | **Wrong** |
| The world's living matter in the runs of more drive | within 3% of the unchanged | within 0.2% | Right |
| Cost, as a lower bound | 35 minutes a run | 29 to 39 | Two runs under the bound: it was set with another job on the machine, and those ran alone |
| The two added runs of seed 2 | neither told apart | neither told apart | Right |

Three of ten right (the cost not counted either way). The six wrong ones are one mistake
counted six times: the lead took a tenth more drive to be a tenth more growth. Why, and
what the worked figures did and did not say, is in "Result so far" above.

### What it means, by the list written beforehand

The fourth outcome: **neither kind is told apart from the unchanged listing in most
runs** (none of six). By what was written: a tenth more or less of the capacity in use
does not matter to a unit in this world, by this test; what limits a unit here is found
first; nothing is concluded about the world from this alone; and a difference is chosen
from what limits.

- **The promise to the owner is not kept by this experiment.** No hand-made unit was
  shown to take over, because neither unit made is better or worse here by an amount
  this test can see.
- **Whether the fixed flow's favoured places stop a better unit from winning is not
  answered.** Plan check 11 hung the question of a flow that changes in time on that.
- **What limits a unit is not found** (the correction above). The measurements so far:
  full stores in the top 8 rows; two thirds of the divisions in rows 8 to 11 where
  stores run from full to empty; the top band's dissolved matter at an eighth of the deep
  water's; the worked case with the water held shows no effect of the matter outside.

### What this experiment could not show, found in running it

The test has never been seen to tell anything apart. Every run so far is "not told
apart", and nothing in the experiment shows that a unit which is plainly worse (or
better) would be called so by the rule. Without that, six runs of "not told apart" say
that the differences made are small beside luck, and do not say how large a difference
would have to be. A run with a unit made plainly worse is the missing control; it needs
no new code. Plan check 12 decides it.

### Done differently from what was written

Seed 2 was run with both kinds near and none far, as an addition written before those
runs, because no kind had gained in seed 1. The continuation to step 189,000 was not
run. The reading of what limits a unit was added during the experiment, overstated by
the lead in "Result so far", and corrected in "Correction".

## Correction, 5 Dec 2026, 15:37: the times between divisions were read with a faulty script

Found by the lead while reading experiment E034's records. The engine gives the number of
a removed piece to a later piece. The lead's script for the time between divisions
(`e031gap.py`) told the listed kind by the piece's number alone, so a piece that took
the number of a removed piece of the listed kind was counted with that kind whatever its
descent, and so were its descendants. The shares, check 3 and every figure of
`e031read.py` follow descent by number and step of making and are not affected (the
script's own count of the kind's living at step 126,000 equals the share's).

The script now gives a daughter its parent's kind whatever its number held before.
**The corrected table** (the median of the listed kind over the median of the rest, in
the same run; divisions in the top 16 rows, steps 63,000 to 126,000):

| | Drives 140 | Unchanged | Drives 114 |
|---|---|---|---|
| Seed 1, near | 1.017 (1,499 over 1,474) | 1.018 (1,533 over 1,506) | 1.064 (1,570 over 1,475) |
| Seed 1, far | 0.901 (1,353 over 1,501) | 0.953 (1,450 over 1,521) | 1.049 (1,572 over 1,499) |
| Seed 2, near | 1.000 (1,492 over 1,492) | 1.043 (1,589 over 1,524) | 1.066 (1,590 over 1,492) |

Against the same units unchanged: a ninth less drive lengthens the time between
divisions by 4.5%, 10.1% and 2.2% (written before: 2% to 6%); a tenth more shortens it by
0.1%, 5.5% and 4.1% (written before: 0% to 3%). The direction is as written; the sizes
are these. No reading of the result changes: no run is told apart by the rule, and the
rule reads shares.

In a changed run the record begins at step 63,000, so a piece's first division after
that step has no time before it and is left out (about a seventh of the kind's
divisions); in the unchanged run the record runs from step 0 and none is left out.

