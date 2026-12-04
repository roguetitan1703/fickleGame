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
