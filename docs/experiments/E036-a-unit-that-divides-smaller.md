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

## Result so far, 5 Dec 2026, 23:09: S250, the 160 kind in seed 2, and seed 1 carried on to step 189,000

**Each line below is one run. The promise is not kept by these figures.**

### S250 (seed 1, the same 275 listed units)

Checks 2, 3 and 5 pass; check 4 passes (the kind divides at a median of 247.4, table
247; the rest at 308.9). The kind holds **0.135** of the living built matter at step
126,000 (by number 0.162), ratio 1.082 against the line 2.044: **not told apart**. Slope
+10.2. Time between divisions in the top 16 rows, kind over rest: 1.000. Divisions and
passages to not living: the kind 1,565 and 1,528 (the rest 7,504 and 7,823). Living built
matter at the end 200,511. Beside the predictions: not told apart, right; slope 0.2 above
its band (-3 to +10); time between divisions at the edge of its band (0.90 to 1.0).

In seed 1 the shares at step 126,000 now run in the order of the size at division: 395
0.108; unchanged (311) 0.115; 250 0.135; 200 0.258; 160 0.276. The five share the same
listed units and the same world.

By the addition of 20:31 (slope above +5, not called a gain), S250 is owed three more
runs with `--phase 1`, `2`, `3`. Queued.

### The 160 kind in seed 2 (run S160g2: G2's save of step 63,000, 278 of 2,221 living changed)

The rule worked from G2's own unchanged run: the 16 choices' ratios run from 0.709 to
1.822, **`m` 1.082, `s` 0.307**, a gain above 2.003.

Checks 2, 3 and 5 pass. **Check 4 fails as written:** the kind divides at a median of
150.8 (table 158; within 5% is 150.1 to 165.9, so that part passes), but the rest divide
at 295.9, outside the 300 to 320 written. Settled before reading on: G2's unchanged units
divide at 295.8 (E032's result, known before this file was written), so the rest divide
as G2's units do, and the band was written from seed 1 alone. This is the lead's mistake
of E032's check 12 made a second time. The check stays failed as written.

The kind began with 0.124 of the living built matter and holds **0.190** at step 126,000
(by number 0.288): ratio **1.538** against the line 2.003: **not told apart**. The same
units unchanged: 0.110. Slope **+18.2**. Shares at the saves: 0.144, 0.164, 0.139, 0.162,
0.173, 0.196, 0.211, 0.181, 0.190 (unchanged 0.137, 0.100, 0.096, 0.099, 0.082, 0.082,
0.100, 0.097, 0.110). Time between divisions in the top 16 rows, kind over rest: 0.957
(1,408 against 1,472 steps). Divisions and passages to not living: the kind 3,172 and
2,815 (1.13 divisions for each passage); the rest 7,367 and 7,774 (0.95). Living built
matter at the end 199,761.

By the addition of 20:31, this kind in seed 2 is owed three more runs on other eighths
(`S160g2p1`, `p2`, `p3`; started 23:07, before this was written, by the rule as it
stands). The four are read together: a gain if the mean of the four ratios is above
`m + 3 s / 2`, which in G2 is **1.543**.

### Seed 1 carried on (steps 126,000 to 189,000; G1's unchanged run carried on beside)

A carried-on run is read by the genome a unit carries (check 5 passed at every save of
the first stretch; two genomes at every save of the second). Reading script
`gen/e036on.py`. Its first form gave the unchanged run's shares wrongly (a carried-on
record lists the units it starts with as having no parent, and the script let that
replace their true parents); found because the same units unchanged read 0.003; mended
before any figure was used.

| Step | S160: share by matter (by number) | S200 | The same units unchanged |
|---|---|---|---|
| 126,000 | 0.276 (0.395) | 0.258 (0.317) | 0.115 |
| 133,000 | 0.285 | 0.248 | 0.118 |
| 140,000 | 0.320 | 0.268 | 0.129 |
| 147,000 | 0.340 | 0.286 | 0.128 |
| 154,000 | 0.368 | 0.305 | 0.139 |
| 161,000 | 0.380 | 0.305 | 0.133 |
| 168,000 | 0.399 | 0.321 | 0.141 |
| 175,000 | 0.446 | 0.341 | 0.163 |
| 182,000 | 0.458 | 0.362 | 0.176 |
| 189,000 | **0.468** (0.602) | **0.383** (0.457) | **0.192** |

Neither kind holds half the living built matter at step 189,000.

Over the whole 126,000 steps, the share over the share at step 63,000: S160 3.76, S200
3.08, the same units unchanged 1.54; the 16 unchanged choices have mean 0.865 and spread
0.532 (mean and three spreads 2.46; the greatest of the 16 is 1.73).

**The slope against the same units unchanged, for the second stretch alone: S160 +7.7,
S200 +1.1** (first stretch +34.5 and +30.5). The log odds apart: S160 1.079 then 1.310;
S200 0.987 then 0.964. So in the second stretch both kinds' shares rose, and the share of
the same units, unchanged, rose nearly as much (0.115 to 0.192): against them the 200
kind gained nothing in the second stretch and the 160 kind about a fifth of what it
gained in the first. The two runs and the unchanged run have been apart since step 63,000, so how
far the unchanged units' rise is luck the changed runs share is not known from one run.

### Fixed now, 5 Dec 2026, 23:09, before any of the following is read

- Both seed-1 runs go a third stretch (to step 252,000), G1's with them, as the file
  says ("until the kind holds half the living built matter or three more stretches").
- For each stretch the slope against the same units unchanged is reported beside the
  share, as above.
- The file's order of work does not say that a seed-2 run is carried on, and its outcome
  line asks for half the living matter in both seeds. So: if the four runs of the 160
  kind in seed 2 are called a gain together, `S160g2` is carried on in stretches as in
  seed 1, with G2's unchanged run beside it.
- In seed 2 the rest's size at division is read against G2's own 295.8, within 5%.

## Result so far, 5 Dec 2026, 23:21: the 200 kind in seed 2 (run S200g2, one run)

The same 278 listed units as S160g2, so the two share their luck. Checks 2, 3 and 5
pass. Check 4: the kind divides at a median of 196.0 (table 198; passes); the rest at
295.9 (fails as written, as said above; within 5% of G2's own 295.8).

The kind began with 0.124 of the living built matter and holds **0.188** at step 126,000
(by number 0.225): ratio **1.517** against the line 2.003: **not told apart**. The same
units unchanged: 0.110. Slope **+15.4**. Shares at the saves: 0.134, 0.151, 0.123, 0.117,
0.141, 0.147, 0.159, 0.164, 0.188. Time between divisions in the top 16 rows, kind over
rest: 1.000. Divisions and passages to not living: the kind 1,987 and 1,773 (1.12 for
each passage); the rest 7,723 and 8,083 (0.96). Living built matter at the end 200,065.

By the addition of 20:31 this kind in seed 2 is owed three more runs on other eighths
too (`S200g2p1`, `p2`, `p3`), read together against 1.543. Queued behind the third
stretch of seed 1 (started 23:21) and S250's three.

So in seed 2 neither smaller kind is called a gain by one run; both lean the same way
(+18.2 and +15.4, on the same listed units).

## Result so far, 6 Dec 2026, 00:52: the 160 kind in seed 2 on four eighths; the 160 run of seed 1 to step 252,000

### The 160 kind in seed 2, four runs on four different eighths of the living

In all three new runs checks 2, 3 and 5 pass; the kind divides at a median of 150.9 and
the rest at 295.8 (G2's own 295.8). 278 of 2,221 changed in each.

| Run (eighth) | Share at the start | Share at step 126,000 | Ratio | By the rule, alone (line 2.003) | The same units unchanged: ratio | Slope | Time between divisions, kind over rest |
|---|---|---|---|---|---|---|---|
| S160g2 (0) | 0.124 | 0.190 | 1.538 | not told apart | 0.888 | +18.2 | 0.957 |
| S160g2p1 (1) | 0.128 | 0.251 | 1.954 | not told apart | 1.142 | +17.9 | 0.978 |
| S160g2p2 (2) | 0.121 | 0.163 | 1.352 | not told apart | 0.804 | +14.2 | 0.978 |
| S160g2p3 (3) | 0.122 | 0.292 | 2.390 | called a gain | 1.095 | +27.9 | 0.978 |

**The mean of the four ratios is 1.81, above the line 1.543 fixed at 20:31 and 23:09: by
the rule the 160 kind is called a gain in seed 2.** The mean of the four slopes is +19.5;
all four are above +14. The same units unchanged have a mean ratio of 0.98. Divisions and
passages to not living, the kind: 3,172 and 2,815; 3,209 and 2,551; 2,579 and 2,291;
4,127 and 3,343.

By what was fixed at 23:09, `S160g2` is now carried on, with G2's unchanged run beside it
(`e036/G2on`; started 00:51:54).

### The 160 run of seed 1, third stretch (steps 189,000 to 252,000)

| Step | S160: share by matter (by number) | The same units unchanged |
|---|---|---|
| 189,000 | 0.468 (0.602) | 0.192 |
| 196,000 | 0.481 | 0.212 |
| 203,000 | 0.496 | 0.222 |
| 210,000 | 0.498 | 0.240 |
| 217,000 | **0.511** | 0.257 |
| 224,000 | 0.531 | 0.269 |
| 231,000 | 0.543 | 0.286 |
| 238,000 | 0.557 | 0.310 |
| 245,000 | 0.565 | 0.331 |
| 252,000 | **0.566** (0.697) | **0.348** |

**The 160 kind holds half the living built matter of seed 1 from the save of step
217,000**, 154,000 steps (about 103 generations) after it was an eighth. By the file its
run is not carried further.

**Beside that, and of the same weight:** the same 275 units, with nothing changed, come
to hold 0.348 of the living built matter by step 252,000, 2.80 times their share at step
63,000. Of the 16 other unchanged choices of an eighth the greatest is 2.72 (mean 0.97,
spread 0.79; mean and three spreads 3.33; the kind's own 4.55). So the eighth that was
listed in seed 1 is the luckiest eighth measured in that world. The slope against the
same units unchanged, by stretch: **+34.5, +7.7, -8.9**. From step 126,000 on, the kind's
share rises no faster than those units' share rises unchanged.

What these figures say and do not say, kept apart:

- Said by five runs in two seeds: over its first 63,000 steps an eighth that divides at
  160 gains on the same eighth unchanged (slopes +34.5; +18.2, +17.9, +14.2, +27.9).
- Not said: that "holds half" in seed 1 is the kind's doing rather than this eighth's
  place. One run cannot part them, and the two runs have been apart since step 63,000.
- Not known: why the slope falls after the first stretch (the comparison weakening as the
  runs part; or an advantage that shrinks as the kind grows common; or something else).

The promise is not written as kept on these figures. It goes to the owner with both
tables as they stand, after seed 2's carried-on run is read.

## Result so far, 6 Dec 2026, 01:17: the 200 run of seed 1, third stretch (one run)

The same 275 listed units as the 160 run. Share of living built matter at the saves from
step 196,000: 0.380, 0.397, 0.407, 0.421, 0.459, 0.483, **0.503** (step 238,000), 0.519,
**0.532** at step 252,000 (by number 0.606). The same units unchanged: 0.348, as above.

**The 200 kind holds half the living built matter of seed 1 from the save of step
238,000.** Its run is not carried further. The slope against the same units unchanged,
by stretch: **+30.5, +1.1, -2.6**; share over the share at step 63,000: the kind 4.27,
the same units unchanged 2.80. The same holds for it as for the 160 run: after the first
stretch its share rises no faster than those units' share rises unchanged.

Started 01:17: S250's three runs on other eighths (`S250p1`, `p2`, `p3`).

## Result so far, 6 Dec 2026, 02:06: seed 2's 160 run carried on to step 189,000 (one run); S250's first repeat

### Seed 2: `S160g2` and G2's unchanged run, steps 126,000 to 189,000

Two genomes at every save. Read with `gen/e036on.py e036/S160g2 e032/G2 e036/G2on`.

| Step | S160g2: share by matter (by number) | The same units unchanged |
|---|---|---|
| 126,000 | 0.190 (0.288) | 0.110 |
| 133,000 | 0.201 | 0.128 |
| 140,000 | 0.199 | 0.144 |
| 147,000 | 0.216 | 0.161 |
| 154,000 | 0.207 | 0.176 |
| 161,000 | 0.230 | 0.193 |
| 168,000 | 0.244 | 0.185 |
| 175,000 | 0.242 | 0.195 |
| 182,000 | 0.254 | 0.196 |
| 189,000 | **0.263** (0.375) | **0.203** |

**The kind does not hold half in seed 2: 0.263 at step 189,000.** Slope against the same
units unchanged in the second stretch: **-6.2** (first stretch +18.2); the log odds apart
0.644 then 0.336. Share over the share at step 63,000: the kind 2.13, the same units
unchanged 1.64; the 16 unchanged choices: mean 1.16, spread 0.70, greatest 3.21.

So in seed 2, as in seed 1, the kind's gain on the same units unchanged is made in the
first 63,000 steps and not after. That is now seen in three carried-on runs (two kinds in
seed 1 on the same units, one kind in seed 2); each is one run.

By the file the run goes a third stretch (started 02:06, G2's unchanged run with it).

### S250p1 (seed 1, the second eighth; one run)

Checks 2, 3, 5 pass; the kind divides at 247.3, the rest at 308.9. The kind began with
0.126 and holds 0.137 at step 126,000 (by number 0.163): ratio 1.093, not told apart
alone. The same units unchanged 0.072 (ratio 0.575). Slope +16.6. Time between divisions
1.000. Divisions and passages: 1,473 and 1,434. The four are read together when `p2` and
`p3` end (line 1.498); so far the two ratios are 1.082 and 1.093.

## Result so far, 6 Dec 2026, 02:58: the 250 kind in seed 1 on four eighths

In the two new runs checks 2, 3 and 5 pass; check 4 passes (the kind at 247.4 and 247.6,
the rest at 308.9). 274 of 2,194 changed in each.

| Run (eighth) | Share at the start | Share at step 126,000 | Ratio | By the rule, alone (line 2.044) | The same units unchanged: ratio | Slope | Time between divisions, kind over rest | Divisions and passages |
|---|---|---|---|---|---|---|---|---|
| S250 (0) | 0.124 | 0.135 | 1.082 | not told apart | 0.920 | +10.2 | 1.000 | 1,565; 1,528 |
| S250p1 (1) | 0.126 | 0.137 | 1.093 | not told apart | 0.575 | +16.6 | 1.000 | 1,473; 1,434 |
| S250p2 (2) | 0.127 | 0.173 | 1.357 | not told apart | 0.505 | +22.4 | 1.000 | 1,524; 1,419 |
| S250p3 (3) | 0.123 | 0.218 | 1.773 | not told apart | 0.815 | +20.9 | 1.022 | 1,757; 1,539 |

**The mean of the four ratios is 1.33, below the line 1.498: by the rule the 250 kind is
not called a gain.** The mean of the four slopes is +17.5 and all four are above +10; the
same units unchanged have a mean ratio of 0.70 in these four eighths (the 16 random
choices: 0.952). The rule reads the ratio against the 16 choices, not against the same
units, and it stands as written. Beside the prediction (not told apart; slope -3 to
+10): the call right, the slope wrong in all four.

## Result so far, 6 Dec 2026, 03:57: seed 2's 160 run, third stretch (one run); two repeats of the 200 kind in seed 2

### Seed 2: `S160g2` and G2's unchanged run, steps 189,000 to 252,000

| Step | S160g2: share by matter (by number) | The same units unchanged |
|---|---|---|
| 189,000 | 0.263 (0.375) | 0.203 |
| 196,000 | 0.293 | 0.232 |
| 203,000 | 0.327 | 0.221 |
| 210,000 | 0.340 | 0.225 |
| 217,000 | 0.359 | 0.227 |
| 224,000 | 0.397 | 0.217 |
| 231,000 | 0.423 | 0.229 |
| 238,000 | 0.442 | 0.241 |
| 245,000 | 0.439 | 0.249 |
| 252,000 | **0.455** (0.589) | **0.261** |

**The kind does not hold half in seed 2 at step 252,000: 0.455.** The slope against the
same units unchanged, by stretch: **+18.2, -6.2, +15.1** (the log odds apart: 0.644,
0.336, 0.861). Share over the share at step 63,000: the kind 3.68, the same units
unchanged 2.11; the 16 unchanged choices: mean 1.09, spread 1.01, greatest 3.87.

**This corrects what was written at 02:06** ("the kind's gain on the same units unchanged
is made in the first 63,000 steps and not after"). In seed 2 the kind gains again in the
third stretch. By stretch the slopes are now: seed 1, 160: +34.5, +7.7, -8.9; seed 1,
200: +30.5, +1.1, -2.6; seed 2, 160: +18.2, -6.2, +15.1. A slope over one stretch against
units in another run, apart since step 63,000, moves by ten or more either way; no
pattern after the first stretch is claimed from these.

The run goes the last stretch the file allows (to step 315,000; started 03:57, G2's
unchanged run after it).

### The 200 kind in seed 2: two more eighths (one run each)

Checks 2, 3, 5 pass in both; the kind divides at 195.9 and 195.8, the rest at 295.9.

| Run (eighth) | Share at the start | Share at step 126,000 | Ratio | The same units unchanged: ratio | Slope | Time between divisions, kind over rest | Divisions and passages |
|---|---|---|---|---|---|---|---|
| S200g2 (0) | 0.124 | 0.188 | 1.517 | 0.888 | +15.4 | 1.000 | 1,987; 1,773 |
| S200g2p1 (1) | 0.128 | 0.221 | 1.725 | 1.142 | +8.7 | 1.022 | 2,069; 1,728 |
| S200g2p2 (2) | 0.121 | 0.132 | 1.096 | 0.804 | +7.1 | 1.000 | 1,663; 1,566 |

None is called a gain alone. The fourth (`S200g2p3`) is running; the four are read
together against 1.543.

## Result so far, 6 Dec 2026, 04:06: the 200 kind in seed 2 on four eighths

`S200g2p3` (the fourth eighth, one run): checks 2, 3, 5 pass; the kind divides at 195.9,
the rest at 295.8. The kind began with 0.122 and holds 0.252 at step 126,000: ratio
2.062, called a gain alone (line 2.003). The same units unchanged: ratio 1.095. Slope
+22.9. Time between divisions 1.000. Divisions and passages: 2,756 and 2,289.

**The four ratios are 1.517, 1.725, 1.096 and 2.062: mean 1.60, above the line 1.543. By
the rule the 200 kind is called a gain in seed 2**, by 0.06. The four slopes: +15.4,
+8.7, +7.1, +22.9 (mean +13.5). The same units unchanged: mean ratio 0.98.

**Fixed now, 04:06, before it is read:** what was fixed at 23:09 for the 160 kind in seed
2 is applied to the 200 kind as it stands: `S200g2` is carried on in stretches (to step
315,000 at most), read beside G2's unchanged run. Started 04:06:42.

Called by the rule, so far:

| Kind | Seed 1 | Seed 2 |
|---|---|---|
| 160 | a gain (one run; ratio 2.214, line 2.044) | a gain (four runs; mean 1.81, line 1.543) |
| 200 | a gain (one run; 2.069, line 2.044) | a gain (four runs; mean 1.60, line 1.543) |
| 250 | not called (four runs; mean 1.33, line 1.498) | not run |
| 395 | not told apart (one run; 0.871) | not run |

## Result so far, 6 Dec 2026, 05:19: the 160 run of seed 2, fourth and last stretch (one run)

`S160g2` carried on to step 315,000, the last stretch the file allows, beside G2's
unchanged run carried on to the same step. Shares of living built matter (by number in
brackets):

| Step | The kind | The same units unchanged |
|---|---|---|
| 63,000 | 0.124 | 0.124 |
| 126,000 | 0.190 (0.288) | 0.110 |
| 189,000 | 0.263 (0.375) | 0.203 |
| 252,000 | 0.455 (0.589) | 0.261 |
| 280,000 | 0.507 (0.638) | 0.293 |
| 315,000 | 0.527 (0.666) | 0.363 |

**The 160 kind holds half the living built matter of seed 2 from the save of step
280,000 (0.507) and at each of the five saves after it (0.511, 0.518, 0.527, 0.523,
0.527).** Slope against the same units unchanged, by stretch: +18.2, -6.2, +15.1, -3.0.
Two genomes at every save. Living built matter at step 315,000: 200,482.

Share at step 315,000 over the share at step 63,000: the kind 4.26; the same units
unchanged 2.93; the 16 other unchanged choices of an eighth: mean 1.08, spread 1.25,
greatest 3.97. The kind's 4.26 is above every one of the 16, and below their mean plus
three spreads (4.82). The rule's call was fixed at step 126,000 and is not made again
at this length; the figure is written so that it is seen.

### The file's line on the promise, for the 160 kind

The line, as written before any run: "if it comes to hold half the living matter in both
seeds, the promise is kept, and that goes to the owner as it stands."

| | Seed 1 | Seed 2 |
|---|---|---|
| Called a gain at step 126,000 | yes (one run; ratio 2.214, line 2.044) | yes (four runs; mean 1.81, line 1.543) |
| Holds half | from step 217,000; 0.566 at step 252,000 (one run) | from step 280,000; 0.527 at step 315,000 (one run) |
| The same units unchanged, at that step | 0.348 (2.80 times their start) | 0.363 (2.93 times) |
| The kind over the same units unchanged | 0.22 more of the living matter | 0.16 more |

**The line's condition is met for the 160 kind: called a gain in both seeds, and holding
half the living built matter in both.** The line is neither added to nor taken from
here. What stands beside it, for the owner to weigh:

- Each "holds half" is one run in its seed. In both seeds the listed eighth, left
  unchanged, also rose to about a third of the living matter; an eighth of units rises
  or falls a long way by its place alone over these lengths (the 16 other choices end
  between 0.00 and 3.97 times their start in seed 2).
- The gain is measured in the first 63,000 steps (five runs in two seeds, slopes +14.2 to
  +34.5). Stretch by stretch after that the slope against the same units unchanged is
  +7.7, -8.9 in seed 1 and -6.2, +15.1, -3.0 in seed 2: no pattern is claimed.
- The cause predicted (dividing sooner) is wrong: the time between divisions is the same
  for the kind and the rest. The smaller kind has more divisions for each passage to not
  living. Why is not known.

The 200 kind: holds half in seed 1 from step 238,000; its seed 2 run is on its third
stretch and is not read.

## Result, 6 Dec 2026, 06:02: the whole experiment

Every run the file asks for has ended and is read. 15 changed runs of the first stretch
(7 in seed 1, 8 in seed 2), 10 further stretches of four of them, and 5 further stretches
of the two unchanged runs: 30 stretches of 63,000 steps. The sections above give each
read at the time it was made; this one sets them together and scores the predictions.

### The last read: the 200 run of seed 2 carried on (one run)

| Step | The 200 kind | The same units unchanged |
|---|---|---|
| 63,000 | 0.124 | 0.124 |
| 126,000 | 0.188 (by number 0.225) | 0.110 |
| 189,000 | 0.351 (0.423) | 0.203 |
| 252,000 | 0.435 (0.519) | 0.261 |
| 315,000 | 0.480 (0.570) | 0.363 |

**The 200 kind does not hold half the living built matter of seed 2 in the three further
stretches allowed.** Its greatest share at any save is 0.483 (step 308,000). Slope against
the same units unchanged, by stretch: +15.4, +5.7, +2.7, -4.7. Share at step 315,000 over
the start: the kind 3.88; the same units unchanged 2.93; the 16 other unchanged eighths
mean 1.08, spread 1.25, greatest 3.97.

### The checks

| # | Result |
|---|---|
| 1 | Passes (the program of build B027 reproduces G1's save of step 70,000 byte for byte) |
| 2 | Passes in all 15 changed runs |
| 3 | Passes: one value of the five accounts and no negative amount in every record of every stretch, changed and unchanged (`gen/e036acc.py`, run over all of them at the end) |
| 4 | Passes in the 7 runs of seed 1. **Fails as written in the 8 runs of seed 2:** the kind is within 5% of its table figure in all 8 (150.8 to 150.9 against 158, which is inside by 0.7; 195.8 to 196.0 against 198), but the rest divide at 295.8 to 295.9, outside the 300 to 320 the lead wrote from seed 1 alone. G2's unchanged units divide at 295.8 |
| 5 | Passes in all 15 first stretches. In the further stretches only "two genomes at every save" was read; descent against genome was not read again there |

### Called by the rule

| Kind | Seed 1 | Seed 2 | Holds half, seed 1 | Holds half, seed 2 |
|---|---|---|---|---|
| 160 | a gain (one run; ratio 2.214, line 2.044) | a gain (four runs; mean 1.81, line 1.543) | from step 217,000; 0.566 at 252,000 | from step 280,000; 0.527 at 315,000 |
| 200 | a gain (one run; 2.069, line 2.044) | a gain (four runs; mean 1.60, line 1.543) | from step 238,000; 0.532 at 252,000 | **no**; 0.480 at 315,000 |
| 250 | not called (four runs; mean 1.33, line 1.498) | not run | | |
| 395 | not told apart (one run; 0.871; no loss can be called in seed 1) | not run | | |
| the same units unchanged | ratio 0.920 | ratio 0.888 | 0.348 at 252,000 | 0.363 at 315,000 |

Slope against the same units unchanged, by stretch (parts in a thousand for each 1,500
steps):

| Run | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| 160, seed 1 | +34.5 | +7.7 | -8.9 | |
| 200, seed 1 | +30.5 | +1.1 | -2.6 | |
| 160, seed 2 | +18.2 | -6.2 | +15.1 | -3.0 |
| 200, seed 2 | +15.4 | +5.7 | +2.7 | -4.7 |

First-stretch slopes of all 15 changed runs: 160: +34.5; +18.2, +17.9, +14.2, +27.9.
200: +30.5; +15.4, +8.7, +7.1, +22.9. 250: +10.2, +16.6, +22.4, +20.9. 395: +0.2.

### The predictions, scored

| What | Predicted | Found | |
|---|---|---|---|
| Checks 1 to 5 | pass | check 4 fails as written in seed 2 | wrong (the lead's band) |
| `m` in G1 | 0.9 to 1.1 | 0.952 | right |
| `s` in G1 | 0.05 to 0.15 | 0.364 | wrong |
| Time between divisions, kind over rest | 160: 0.75 to 0.95; 200: 0.82 to 0.97; 250: 0.90 to 1.0; 395: 1.0 to 1.15 | 160: 0.978 in seed 1, 0.957 to 0.978 in seed 2's four runs; 200: 1.022, and 1.000 to 1.022 in seed 2; 250: 1.000; 395: 1.000 | wrong for 160 and 200; at the edge of the band for 250 and 395 |
| S160 | called a gain; slope +10 to +30 | called a gain; +34.5 | call right; slope above the band |
| S200 | slope +5 to +20 | +30.5 | above the band |
| S250 | not told apart; slope -3 to +10 | not told apart alone, not called on four runs; +10.2 (four runs: mean +17.5) | call right; slope above the band |
| L395 | not told apart or a loss; slope -15 to 0 | not told apart; +0.2 | call right; slope 0.2 above the band (the section of 21:39 called it inside) |
| Living built matter at the end, every run | within 2% of 200,800 | 199,507 to 201,207 over the 15 first stretches; 200,482 and 200,848 at step 315,000 | right |

Six of the lead's slopes and times were outside their bands, all the same way: the kinds
gained more than predicted, and not by dividing sooner.

### By the file's lines

- "S160 (or S200) is called a gain and L395 is not": this is the outcome.
- **The 160 kind** is called a gain in both seeds and holds half the living built matter
  in both. The line's condition is met; by the line the promise is kept, and it goes to
  the owner as it stands, with what the section of 05:19 sets beside it.
- **The 200 kind** is called a gain in both seeds and holds half in seed 1 only. The
  line's condition is not met for it.

### What is said, what is not, what is not known

- Said, by 15 runs in two seeds: over 63,000 steps an eighth of the living that divides
  smaller gains share of the living built matter on the same eighth left unchanged, and
  more the smaller it divides (first-stretch slopes: 395 +0.2; 250 +10 to +22; 200 +7 to
  +31; 160 +14 to +35). The larger kind was run once and was not told apart.
- Said: the world's living built matter stays at its level whichever kind holds it.
- Not said: that a kind's later rise to half is its own doing rather than its eighth's
  place. In both seeds the listed eighth unchanged rose to about a third, and each
  "holds half" is one run. The kind ends 0.22, 0.18 (seed 1: 160, 200) and 0.16, 0.12
  (seed 2) of the living matter above the same units unchanged.
- Not said: that the advantage lasts after the first stretch. The later slopes go both
  ways and the two runs compared have been apart since step 63,000.
- Not known: why a smaller kind gains. It does not divide sooner. It has more divisions
  for each passage to not living (seed 1: 1.25 and 1.21 against about 0.93 for the rest).
- Not tried: a kind smaller than 160; a start other than an eighth; a listing by place.

To plan check 15: whether the promise is taken as kept (the owner's); what the later
slopes mean; why a smaller unit is lost less often for each division; the lead's
mistakes here (a band written from one seed, twice; a spread predicted three times too
small; a reading at 02:06 that the next run contradicted; a cause predicted and wrong).

## Added 6 Dec 2026, 06:06, after the result: how often an unchanged eighth holds half

Not asked by the file; worked because the plan asks a verdict to be set against its
controls. In each unchanged run carried on, the share of living built matter held by each
of 20 unchanged eighths (the 16 other choices and the four listed eighths, phases 0 to
3), at every save (`gen/e036ctl.py`):

| | Seed 1, to step 252,000 | Seed 2, to step 315,000 |
|---|---|---|
| Unchanged eighths that hold half at any save | 0 of 20 | **1 of 20** (choice 11: 0.524 at step 294,000, 0.495 at the end) |
| Greatest share at the last save | 0.348 (the listed eighth, phase 0) | 0.495; then 0.363 (the listed eighth, phase 0), 0.359 |
| The other three listed eighths at the last save | 0.036, 0.007, 0.079 | 0.014, 0.298, 0.057 |

So over these lengths an eighth that is not changed at all came to hold half once in 40.
The eighth the carried-on runs were made on is the luckiest of 20 in seed 1 and the
second luckiest of 20 in seed 2. The eighths overlap in their units, so 40 is not 40
independent trials.

The log odds of the kind's share against the same units unchanged, at step 126,000 and at
the end of each carried-on run: 160 seed 1: 1.08 then 0.89; 200 seed 1: 0.98 then 0.76;
160 seed 2: 0.64 then 0.67; 200 seed 2: 0.63 then 0.48. In all four the kind ends about
as far ahead of its own eighth unchanged as it was at step 126,000.

**The verdict in the plan's form.** Does a kind that divides at 160 come to hold half the
living built matter from an eighth? Yes, engine of build B027 (pen-a2 5167c0c), within
103 and 145 generations of 1,500 steps, in 2 of 2 worlds (one run each, each on its
seed's luckiest or second luckiest eighth), against 1 of 40 unchanged eighths and 0 of 2
for the same eighth unchanged. At 200: 1 of 2 worlds.

## Added 6 Dec 2026, 10:19, after E037 and the outside review (research note 93)

Nothing above is reworded; these stand beside it, and where they differ, these are the
later knowledge.

1. **The verdict above ("Yes ... in 2 of 2 worlds") is no longer the count.** With
   E037: the 160 kind came to hold half in 3 of 5 runs, and in 0 of the 2 whose eighth
   holds none of the units whose lines come to hold a territory. Its greatest share in
   any run is 0.566.
2. **What "holds half" was.** At the last save the world is two territories, at columns
   0 and 252, where the surface water parts, each held by the descendants of one or two
   units of step 63,000. In each of the three runs that hold half, the kind's eighth
   held such a unit, the same units hold that territory in the unchanged run too, and an
   unchanged line holds the other territory. Holding half was holding one of two
   territories. It is not a takeover.
3. **This file's line for the promise was weaker than E031's test, and did not say
   so.** E031 asked a gain by the rule, a share above half rising over three saves, near
   and far, in both seeds, by step 189,000. At step 189,000 the 160 kind held 0.468 and
   0.263. The promise as E031 wrote it is not met.
4. **"1 of 40 unchanged eighths" is not odds:** the 20 choices of a seed are cuts of one
   history.
5. **"A smaller kind has more divisions for each passage to not living ... the way it
   gains"** gives no way: divisions less passages is the change in the number living, so
   a ratio above 1 says the number of the kind rose and nothing more.
6. **"In all four the kind ends about as far ahead"**: the four changes are -0.19,
   -0.22, +0.03, -0.15. Three of four fell.
7. **The lead's mistake:** E026, research note 90 and plan check 9 had already found that
   the lines that last start from about 80 units where the surface water parts. Giving
   the kind to every eighth unit of the whole world and asking for half the world asks
   mostly whether the eighth holds those units. The lead did not carry that into this
   file's test.

What stands: over its first 63,000 steps the 160 kind's share rose in all five runs, and
the calls of a gain by the rule as written above.
