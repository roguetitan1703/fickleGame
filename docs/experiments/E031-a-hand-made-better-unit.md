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
