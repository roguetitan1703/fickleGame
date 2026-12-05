# E036. A unit that divides smaller: does it take the world?

**Written 5 Dec 2026, 20:28, before any run, by plan check 14's decisions 2 to 4. The
fifth kind of hand-made unit tried for the promise to the owner: before any run in which
units change by themselves, a hand-made unit that is a little better must be shown to
take over. No new code.**

## The question

E035 measured that in the top 8 rows of world C every living unit has usable energy at
the stop and is held by the matter in its pools, in water drawn down to a fiftieth of the
deep water's. Law L4 gives a unit what its surface lets in (in proportion to its radius)
and law L5 makes it want in proportion to its built matter (the square of the radius).

**In world C with the turning, among units made by their genome: does a kind that
divides at a smaller size than the starting unit gain, and one that divides larger lose,
when each starts as an eighth of the living?**

## How it arises in real organisms

As the lead recalls it and has opened no source for here: in lit water stripped of
nutrients small cells do better, for their greater surface for each unit of volume. It
is used only to say that the question is a real one. Nothing is concluded from it, and a
primary source is read before it is used anywhere (plan check 14, decision 7).

## The worked figures carried

`docs/spec/worked/E036-size.py`, expected figures written before its run; print
`E036-size.txt`. One hand-made unit, world C's own numbers, the water held (a device
that is not a law):

| Water held at | Light | Divides at 315 | 250 | 200 | 160 | Expected |
|---|---|---|---|---|---|---|
| 35 million (rows 0 to 7) | 12 | 9,727 to 9,833 steps between divisions | 8,820 to 8,850 | 7,926 to 8,005 | 7,152 to 7,234 | 9,300, 8,300, 7,400, 6,700, each within a tenth: **all four inside**, each 5% to 8% over |
| 550 million | 12 | 986, 986 | 1,731, 1,030 | 1,055, then none in 8,000 steps | 1,628, then none | 950 to 1,100 at every size: **right at 315 only** |
| 550 million | 2 | none in 12,000 steps | none | none | none | not predicted |

With the store full (0.98 to 0.99 of the steps) and the water at the top rows' amount,
the time between divisions goes as the square root of the size: 0.90, 0.81 and 0.73 of
the starting unit's at 250, 200 and 160.

The cases at 550 million do not answer the question. Traced (`gen/e036trace.py` in the
lead's folder): in a still world of 24 cells the daughters lie within two rows of the
parent and shade it; every unit's usable energy runs out by step 3,000 at a size of 200,
and the unit that keeps dividing at 315 is the one that was set above the others. The
lead's expected figure there assumed energy in plenty and was wrong. **Where energy is
short, what a smaller size does is not known from any worked case.**

## What is run

The world of E032's run G1 (seed 1; units made by the starting genome, version 2) at its
save of step 63,000, changed and run 63,000 steps to step 126,000 with a record every
100 steps and a save every 7,000, on 4 threads, by the program of build B027.

- **Listed and changed:** every 8th living unit of the whole world, from the first
  (`fe change --every 8 --phase 0 --gene-th 6,V`): the basal level of its dividing gene
  becomes `V`. A daughter carries its parent's genome, so the kind is inherited. The
  command cannot list by place, so the listing is not E031's near listing.
- **The unchanged run** is G1's own run over the same steps: the same units, listed and
  not changed.

| Run | Basal level `V` | Size at division it should give (thousand millions) |
|---|---|---|
| S160 | -13,410 | 158 (worked: `gen/e036th.py`) |
| S200 | -13,740 | about 198 (by 1,024 for each halving; checked in the world) |
| S250 | -14,070 | about 247 |
| L395 | -14,764 | about 395 |
| unchanged | -14,411 | 311 worked; 308.9 in G1 |

S160 and L395 first, then S200 and S250. If a kind is called a gain, its run is made in
G2 (seed 2) too, and its run of seed 1 is run on in stretches of 63,000 steps (G1's run
with it, to stay the unchanged run) until the kind holds half the living built matter or
three more stretches have run.

## What is read, fixed beforehand

A kind that divides smaller has more units for the same matter, so **every share here is
a share of living built matter**, not of the number of units; the share by number is
printed beside it and decides nothing.

For each run, at each save: the share of the living built matter held by the
descendants of the listed units, beside the share of the same units' descendants in the
unchanged run. A piece is the pair (number, step made).

- **The rule (E031's, by built matter).** In the unchanged run, for 16 other choices of
  an eighth of the living at step 63,000 (choice `j` takes the units whose number `n`
  gives `rnd(1, j, n, 0x4C495354) mod 8 = 0`), the share at step 126,000 over the share
  at step 63,000: its mean `m` and its spread `s`. A kind is **called a gain** if its
  ratio is above `m + 3 s`, **a loss** if below `m - 3 s`, and otherwise **not told
  apart**. `m` and `s` are worked from G1's records before any changed run is read.
- **The slope** of the log odds of the kind's share against the same units unchanged, for
  each 1,500 steps, in parts in a thousand (plan check 12, decision 9).
- **The kind's share of the living built matter of the top 16 rows**, at each save, read
  beside the same units unchanged; reported, with no line.
- For the kind and for the rest: the median built matter of the parent at division; the
  median time between divisions in the top 16 rows; divisions and passages to not living
  for one living unit in 1,500 steps.

## Checks before anything is read as a result

| # | Check | Pass |
|---|---|---|
| 1 | The program is the one G1 was run with, on this world | G1's save of step 63,000 run 7,000 steps by the program of build B027 equals G1's save of step 70,000 byte for byte |
| 2 | Only the listed units are changed | The start file holds two genomes that differ in the basal level of gene 6 alone; the units carrying the new one are the listed ones (an eighth of the living, within 1); every column of `fe units` equals the save's |
| 3 | The accounts | The accounts of law L5 never change in any run; no amount is negative |
| 4 | The kind divides at its size | The median built matter of the parent, over the kind's divisions after step 70,000, is within 5% of the table's figure; the rest's is 300 to 320 |
| 5 | The kind is inherited | At every save the table holds two genomes and every living descendant of a listed unit carries the new one |

## Predictions

The lead's, with what each is carried from. Low confidence: four kinds were tried before
this and none was told apart, and where energy is short no worked figure exists.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 5 | pass | build B026's test 5; E032 |
| `m` and `s` in G1 | `m` 0.9 to 1.1; `s` 0.05 to 0.15 | a whole-world eighth has no advantage of place; E031's near listing had `s` 0.267 on an `m` of 2.2 |
| Time between divisions in the top 16 rows, the kind over the rest | S160 0.75 to 0.95; S200 0.82 to 0.97; S250 0.90 to 1.0; L395 1.0 to 1.15 | worked: 0.73, 0.81, 0.90 with a full store at 35 million; a third of divisions are in rows 0 to 7 and three in ten of the units of rows 8 to 15 are held by matter (E035); elsewhere no effect is assumed |
| S160 | called a gain; slope +10 to +30 | the two lines above; E034's double drives gave 5% more divisions and a slope of +6.3 |
| S200 | slope +5 to +20; called or not, not predicted | the same |
| S250 | not told apart; slope -3 to +10 | the same |
| L395 | not told apart or a loss; slope -15 to 0 | the square-root law the other way |
| Living built matter at the end, every run | within 2% of G1's 200,800 | the world's level is set by its matter and light, not by a kind |

## What each outcome would mean

- **S160 (or S200) is called a gain and L395 is not.** The first hand-made unit seen to
  be better. It is run on and repeated in seed 2 as said above; if it comes to hold half
  the living matter in both seeds, the promise is kept, and that goes to the owner as it
  stands.
- **Nothing is told apart.** Five kinds tried. The time between divisions and the
  births and losses say whether the kind bred faster and lost it elsewhere, as in E034.
  Plan check 15 before anything else.
- **The smaller kinds lose.** Being small costs more than it gains here (energy, or the
  dark below): read from the same figures; plan check 15.
- **A check fails.** Nothing is read until it is settled.

No further kind is built, scanned or queued before this is read and plan check 15 is
written.

**Added 5 Dec 2026, 20:31, after the rule's numbers were worked from G1's unchanged run
and before any changed run has ended or been read.** For the 16 choices of an eighth, the
share of living built matter at step 126,000 over that at step 63,000 runs from 0.293 to
1.487: **`m` 0.952, `s` 0.364**, so a gain is a ratio above 2.044 and no loss can be
called (`m - 3 s` is below 0). The lead predicted `s` of 0.05 to 0.15: **wrong**. A
whole-world eighth holds only about 13 of the 107 lines that found the later world, and
its share moves with their luck. Measured for other listings in the same run, with 32
choices each (`gen/e036noise.py`): to be called a gain a kind needs a slope of about 20
parts in a thousand for each 1,500 steps as an eighth of the world, 16 as a quarter, 17
as a half, 14 as half of the units near where the water parts (which the command cannot
list). So one run of this length sees an advantage of about two parts in a hundred a
generation and no less, whatever the listing.

What follows, fixed now: the runs go ahead as written and are read by the rule as
written. **If a kind's slope is above +5 and it is not called a gain, it is run three
more times from the same save with `--phase 1`, `2` and `3`** (three other eighths), and
the four are read together: the mean of their four ratios is called a gain above
`m + 3 s / 2` (1.498), which is a slope of about 11. A kind that should lose is read the
same way with the signs turned (a mean ratio below `m - 3 s / 2`, 0.406).

## What this does not answer

Whether a kind that gains would arise by itself (law L13's runs). Whether it gains from
a place far from where the water parts. Anything on the card.

## Machine time

Four runs of about an hour, two at a time when the card's checks leave a place.

## Result so far, 5 Dec 2026, 21:39: three runs of seed 1 read; S250 and seed 2 not yet

**One run each, one seed, and the same 275 listed units in all three, so the three share
their luck of place and are not three independent trials.**

Checks: 1 passes (the program reproduces G1's save of step 70,000 byte for byte). In all
three runs 2, 3 and 5 pass (two genomes that differ in the basal level of gene 6 alone;
the listed units and no others carry the new one, at the start and at every save; every
unit line equals the save's; one value of the accounts over 631 records, none negative).
Check 4 passes: the kind divides at a median of 157.4 (S160; table 158), 202.5 (S200;
198) and 405.0 (L395; 395); the rest at 308.9 in every run.

The kind began with 0.124 of the living built matter. The rule: `m` 0.952, `s` 0.364, a
gain above a ratio of 2.044.

| Run | Share of living built matter at step 126,000 (by number) | Ratio | By the rule | Slope against the same units unchanged | Time between divisions in the top 16 rows, kind over rest |
|---|---|---|---|---|---|
| S160 | 0.276 (0.395) | 2.214 | **called a gain** | +34.5 | 0.978 |
| S200 | 0.258 (0.317) | 2.069 | **called a gain**, by 0.025 | +30.5 | 1.022 |
| L395 | 0.108 (0.079) | 0.871 | not told apart | +0.2 | 1.000 |
| the same units unchanged | 0.115 (0.106) | 0.920 | | | |

The share at the saves from step 70,000, by built matter: S160 0.154, 0.141, 0.151,
0.157, 0.188, 0.242, 0.251, 0.265, 0.276; S200 0.143, 0.143, 0.158, 0.156, 0.164, 0.186,
0.234, 0.238, 0.258; L395 0.138, 0.113, 0.095, 0.096, 0.090, 0.067, 0.085, 0.093, 0.108;
unchanged 0.145, 0.147, 0.128, 0.109, 0.106, 0.088, 0.094, 0.102, 0.115. The kind's
share of the living built matter of the top 16 rows follows its share of the whole
within 0.02 at every save. Living built matter at the end: 200,715, 200,129 and 201,207
(G1: 200,800).

Divisions and passages to not living over the run: S160 the kind 3,428 and 2,732 (the
rest 6,995 and 7,550); S200 2,442 and 2,011 (7,104 and 7,668); L395 620 and 751 (7,930
and 8,196).

Beside the predictions so far: checks pass, right; `m` right and `s` wrong (said above);
S160 called a gain, right, with a slope above the band (+34.5 against +10 to +30); S200
slope above its band (+30.5 against +5 to +20); L395 not told apart, right, slope inside
its band; living built matter within 2%, right. **The time between divisions is wrong in
all three** (0.978, 1.022, 1.000 against 0.75 to 0.95, 0.82 to 0.97 and 1.0 to 1.15):
the smaller kinds do not divide sooner in the top rows by the median.

So the two smaller kinds are called a gain in this one seed and the larger one is not
told apart; and **the way the lead said a smaller unit would gain is not the way it
gains.** A smaller kind has more divisions for each passage to not living (1.25 and 1.21,
against 0.83 for the larger kind and about 0.93 for the rest). Why is not known.

By the file: both kinds called a gain are run in seed 2 (started) and their runs of seed
1 carried on, with G1's own run carried on beside them. Nothing is concluded for the
promise before those are read.
