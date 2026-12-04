# E023. What sets the number of units living at the steady size

**Written 5 Dec 2026, before anything is run. Step 1. It follows the first twelve runs of
E022. Nothing is built: three worlds are made and run with the engine as it is (build
B018).**

## The question

E022's first runs gave two kinds of world.

- At the fast rates of self-digestion (2304, 4608) the population ends as one patch at the
  middle of the surface, where the two rolls of the flow meet: 155 living at 4608, packed
  nearly as tight as discs can be. Lives are short enough for choice 7 (4 to 5 doubling
  times).
- At the slow rates (144, 576) thousands live over the whole width, short of an element,
  and lives are too long for choice 7 (45 doubling times at 576) or do not end (144).

Step 2 needs both at once: a population large enough for selection to act, and lives that
end. The lead's reading of note 88 is that a world of about a thousand units cannot select
on an effect under about a thousandth; a world of 155 cannot under about a hundred and
fiftieth.

**Is the number living at the fast rates set by the flow, which gathers the units at one
line? And is there a rate between 576 and 2304 at which lives end soon enough and the
population still fills the width?**

It serves plan check 8. It sets no constant.

## The three runs

World E as in E022 (504 by 504 cells, scale 3, temperature changing no rate, no scattered
light, the unit of thirds, division in equal halves at 315 thousand million, 16 units
placed between rows 4 and 60, seed 1, 84,000 steps, a save every 7,000), except as said.

| Run | Rate of self-digestion | Flow |
|---|---|---|
| S1 | **1152** | two rolls, as E022 (`252,256,16,17,4`) |
| S2 | 4608 | **four rolls** (`126,256,15,17,4`): rolls half as wide, the water at the surface half as fast, the water rising and sinking as fast as before. The surface water meets at columns 126 and 378 |
| S3 | 4608 | **none** (`252,256,48,17,4`: every flow is zero) |

S1 also has E022's part 1 (64 units that never divide between rows 4 and 500, seeds 1 and
2, 4,000 steps), so that C1 and C4 can be read at its rate.

Four rolls with the surface as fast as before is not possible: the water rising between
the rolls would pass law L11's limit (18,962 against 16,384; the engine refuses it).

## What is read

E022's measures C1 to C5 as they are written there, and beside them:

- the number living at steps 70,000, 77,000 and 84,000;
- the columns that hold the living at the end, in twelve bands of 42 columns;
- the cover: in the top 16 rows, over the columns that hold the middle nine tenths of the
  living there, the share of the cells their discs cover;
- where the pieces that are not living lie, by depth.

## The checks

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The three accounts of law L5 never change; no amount is negative |
| 2 | The counts agree | As check 3 of E022 |

There is no pass line for the question: it is a measurement. The predictions are below.

## Predictions, written before the runs

They rest on E022's twelve runs: world E, scale 3, temperature changing no rate, no
scattered light, the flow of two rolls, division at 315 thousand million, seed 1 for the
populations. The lead's two predictions of where a population settles were wrong in E022,
so the confidence here is low.

- **Checks 1 and 2 pass.**
- **S1 (rate 1152).** C1 met: the middle unit gains down to between rows 130 and 230 (320
  at 576, 68 at 2304). C4: a doubling of 1,150 to 1,350 steps. The living at the end:
  1,000 to 2,500, in at least 8 of the 12 bands of columns. C2 met. C5: a mean life of 12
  to 25 doubling times (7 at 2304, 45 at 576), so it may fall either side of choice 7's
  limit of 20. Cover 0.3 to 0.6.
- **S2 (four rolls).** The living end in two patches, round columns 126 and 378, and none
  elsewhere. 200 to 400 living in all. Cover over 0.6 in each patch. A mean life of 4 to 6
  doubling times.
- **S3 (no flow).** The living stay where the 16 units were placed and spread sideways
  only by dividing: at least 8 of the 12 bands of columns hold living units at the end.
  300 to 2,000 living. The living matter is not level at the end (C2 not met). Most of
  the pieces that are not living lie below row 400.
- **Cost, as a lower bound:** 35 minutes for each population on 4 threads, 3 minutes for
  S1's part 1.

## What each outcome would mean

- **S1 meets C1 to C5 with a thousand or more living over the width.** The rate has a
  range where lives end and the population is large. Choice 7's search in step 2 covers
  it, and the trial rate is no longer its natural start.
- **S1 fails C5, or its living gather in one patch.** With this flow no rate gives both.
  Then S2 and S3 say whether the flow's own numbers can.
- **S2 gives two patches of about the size of one.** The number living at a fast rate
  goes with the number of lines where the surface water meets. The flow's numbers are
  then among the numbers choice 7 searches, and patches that exchange no living unit are
  separate populations of 150, not one of 300.
- **S3 fills the width.** The flow is what gathers the units. (It is also what brings the
  dead's matter back up; a world with no flow is not a candidate for step 2.)

## What this does not answer

Whether a population of patches is one population. The three too-easy ways of living.
Anything about a genome.

## Machine time

In the predictions.

## Result, 5 Dec 2026 (the merged engine, df6c807; the lead's runs and reading)

Five runs: S1's part 1 in two seeds, then S1, S2 and S3 (2,039, 2,050 and 1,946 seconds on
4 threads; a card job and an engine build ran beside some of them). Every figure is from
the saved records. Amounts in thousand millions; shares of dissolved matter are of what
the water started with.

**Checks 1 and 2 pass in all five.** The accounts never changed; no amount was negative;
`living` equals what `fe units` counts in 13 of 13 saves of each population. Pieces less
living equals wastes less regains less removals: 3,696 = 3,953 − 257 − 0 (S1); 5,022 =
5,140 − 118 − 0 (S2); 1,302 = 1,316 − 14 − 0 (S3).

**S1's part 1 (rate 1152).** The middle unit gains down to rows 132 to 163 in both seeds
and loses from rows 196 to 227 on; rows 164 to 195 are at the turn (1.02 and 0.83 to
0.98). The doubling of the middle unit of rows 4 to 35: 1,230 to 1,345 steps (seed 1),
1,326 to 1,343 (seed 2). C1 and C4 met.

| | S1: rate 1152, two rolls | S2: rate 4608, four rolls | S3: rate 4608, no flow |
|---|---|---|---|
| Living; living matter at 70,000 | 2,345; 253,816 | 802; 78,324 | 299; 31,630 |
| at 77,000 | 2,312; 249,893 | 793; 78,969 | 346; 36,733 |
| at 84,000 | 2,268; 246,840 | 800; 79,390 | 407; 41,596 |
| **C2:** greatest over least; refused | 1.028; 0. Met | 1.014; 0. Met | **1.315, rising; 0. Not met** |
| Level by C2's measure from step | 49,000 | 42,000 | not level |
| **C3** | 0.0010 | 0.0010 | 0.0006 |
| Mean living; wastes; regains, last 14,000 steps | 2,314; 1,122; 60 | 801; 1,326; 36 | 348; 477; 7 |
| Mean life, steps | 28,871 | 8,452 | 10,221 |
| **C5:** in doubling times | **21.5 to 23.5. Not met** | 4.2 to 5.2. Met | 5.1 to 6.3 (size not steady) |
| Divisions in the last 14,000 steps | 983 | 1,284 | 581 |
| Living by 42 columns, left to right | 49, 53, 77, 156, 351, 452, 469, 341, 148, 78, 48, 46 | 0, 0, 72, 144, 111, 77, 80, 104, 139, 73, 0, 0 | 80, 112, 109, 37, 10, 16, 1, 17, 0, 16, 8, 1 |
| Living in rows 0 to 15; 16 to 47; below | 370; 891; 1,007 | 635; 163; 2 | 389; 15; 3 |
| Cover of the top 16 rows, over the middle nine tenths of the living there | 0.41 (466 columns) | 0.67 (271 columns) | 0.26 (370 columns) |
| Living matter a column, by 42 columns | (not gathered) | 0, 0, 177, 280, 261, 234, 232, 250, 287, 168, 0, 0 | 197, 251, 259, 115, 19, 43, 1, 44, 0, 38, 21, 0 |
| Oxidised A in the top 16 rows, by 42 columns | 0.000 to 0.013 | 0.95, 0.92, 0.52, 0.34, 0.19, 0.12, 0.12, 0.19, 0.33, 0.56, 0.92, 0.95 | 0.36, 0.29, 0.29, 0.52, 0.81, 0.83, 0.89, 0.84, 0.94, 0.85, 0.85, 0.81 |
| Store of the middle living unit, rows 0 to 15; rows 16 to 47 (4,096 is full) | 4,096; 4 | 680; 0 | 642; 0 |
| Pieces not living, by 64 rows from the top | 51; 800; 2,440; 405 | 2,145; 1,527; 1,292; 58 | 1,302; 0; 0; 0 |
| What limits the size | an element: the top rows are empty of dissolved matter and the top stores are full | light, through shade: the layer below starves in water that holds most of its dissolved matter | not at its limit |

### The question, answered

**Is the number living at the fast rates set by the flow?** Yes. The same rate, light and
elements hold 155 living with two rolls and 800 with four rolls at half the surface speed;
with no flow the population was still growing sideways at step 84,000. Where the units
are gathered, a column of the world carries about the same living matter in every run at
this rate: 277 and 284 with two rolls (E022, two seeds), 232 to 287 in the six full
bands with four rolls (177 and 168 in the two at its edges), 251 and 259 in the two full bands with no flow. The flow sets how
many columns hold units; light sets what a column holds.

**Is there a rate between 576 and 2304 at which lives end soon enough and the population
still fills the width?** Not at 1152: 2,268 live over the whole width, limited by an
element, and the mean life is 21.5 to 23.5 doubling times against choice 7's limit of 20.
It misses by about a tenth.

By the list written beforehand: the second outcome for S1 ("S1 fails C5": with this flow
no rate of the four tried gives both). For S2 the list's outcome did not happen as
written: not two patches of the size of one, but one band of units 272 columns wide, with
the fewest where the surface water parts at column 252 and no gap there. For S3: the
width was filling, not filled.

### The predictions

| Predicted | Seen | |
|---|---|---|
| Checks pass | Pass | Right |
| S1: gain down to between rows 130 and 230 | Down to rows 132 to 163; the turn in rows 164 to 195 | Right |
| S1: doubling 1,150 to 1,350 | 1,230 to 1,345 | Right |
| S1: 1,000 to 2,500 living in at least 8 of 12 bands | 2,268 in 12 of 12 | Right |
| S1: C2 met | 1.028 | Right |
| S1: mean life 12 to 25 doubling times | 21.5 to 23.5 | Right |
| S1: cover 0.3 to 0.6 | 0.41 | Right |
| S2: two patches round columns 126 and 378, none elsewhere | One band from column 97 to 403, densest round columns 150 and 355 | **Wrong** |
| S2: 200 to 400 living | 800 | **Wrong**, twice too few |
| S2: cover over 0.6 | 0.67 | Right |
| S2: mean life 4 to 6 doubling times | 4.2 to 5.2 | Right |
| S3: living in at least 8 of 12 bands | 11 of 12, but 301 of the 407 in the three leftmost | Right by the line |
| S3: 300 to 2,000 living | 407 | Right |
| S3: C2 not met | 1.315, rising | Right |
| S3: most of the not living below row 400 | All 1,302 in the top 64 rows | **Wrong** |
| Cost: 35 minutes each | 32 to 34 minutes | Right |

Thirteen right and three wrong, of sixteen. The two wrong ones for S2 are one mistake: the
lead took the patch's width to be a property of a line where water meets, when it depends
on how fast the surface water moves toward it. The wrong one for S3: the lead expected the
remains of the dead to sink; a remain of 21 units weighs nothing by law L9's arithmetic
and stays where the unit died (in the worlds with a flow the water carries them down).

### Seen and not explained

- **With no flow, seven of the bands hold 8 to 17 living from step 28,000 to the end,
  while one place grew** from 13 living in a band to a full layer three bands wide. The
  lead does not know why small groups stall and one does not.
- **Who divides.** The middle age of a piece at its division in the last quarter of the
  run is 11,141 steps at 1152, 21,719 at 4608 with four rolls and 24,237 with no flow; the
  middle age at wasting is 23,416, 7,309 and 7,135. At the fast rate most pieces waste
  young and the pieces that divide are old.

### Not done

Whether the two halves of S2's population exchange living units. A second seed of any
population. The folders are in the lead's temp folder and are deleted when plan check 8
and E025 no longer need them.
