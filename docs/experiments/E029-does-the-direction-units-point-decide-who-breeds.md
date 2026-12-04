# E029. Does the direction the units point decide who breeds?

**Written 5 Dec 2026, before anything is built or run. Step 1, before the law of heredity.
Build plan B022 (the direction of the first units as a choice in `fe new-world`; the axis
in `fe units`).**

## The question

Found on 5 Dec while reading for the law of heredity (research note 90, the lead's
addition): in every world of units run so far every unit points up. The first units are
placed so; daughters keep the parent's axis (law L10); a piece turns only by the torque of
a bond (law L3), and units without adhesion have no bonds. Law L11 lists "the turning of a
piece by the water" among what it does not yet include. So each division puts the front
daughter above and the back daughter below, and in world C the upper daughter goes on to
divide again in about 0.73 of cases against 0.27 for the lower.

The direction is ours (it is in the placing), it is inherited without a genome, and a real
free cell does not keep one: the water turns it all the time. Before the law of heredity
is written on this world, the lead needs to know how much of what world C shows comes
from that one direction.

**In world C, does the direction the first units point, which every descendant keeps,
change how many lines breed, how fast the world fills and what it holds; and when lines
pointing different ways share a world, does one direction take it?**

It serves the law of heredity (which daughter's prospects a changed genome meets; what a
marker with no effect does), choice 8 (how the first unit is placed) and plan check 11
(whether the turning of a piece by the water is derived before step 2).

## What is built

By build plan B022, in the engine: `fe new-world --axis up|down|left|right|mixed`, and the
axis of each piece in `fe units`. No law changes; with no `--axis` the world made is the
one made today, byte for byte.

## The worlds and the runs

World C exactly (`--flow 126,256,17,17,4`, the trial rate 2304, 16 first units, every
other number as E027's), 126,000 steps each, a record every 100 steps and a save every
7,000, on 4 threads.

| Run | First units point | Seed |
|---|---|---|
| U (not run again) | up: E027's world C | 1 and 2 |
| D | down | 1 |
| S | right | 1 |
| X1, X2 | mixed: unit `n` points up, right, down, left for `n mod 4` = 0, 1, 2, 3, so four first units each way | 1 and 2 |

Left is the mirror image of right in a world whose flow is symmetric, so it is not run
alone. The first units' places are drawn before their directions, so they are the same
places as world C's in every run of the same seed.

## What is read

For every run, as for world C:

- the number living and the living matter at each save; the step at which the living
  matter passes 200,000 (thousand millions); the level at the last three marks; the mean
  life; the share of matter not living (C3); the units in the top 16 rows;
- **the time between divisions** (median and mean) over steps 84,000 to 126,000, and of
  the divisions in that span **the share that are by a piece that had divided before**
  (the front daughter going on to divide);
- the founders with living descendants over the last 42,000 and 49,000 steps, where they
  were, and the chance that two living units share one.

For X1 and X2 also, at each save: the living descendants of the four first units of each
direction, their living matter, and how many are in the top 16 rows.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The three accounts of law L5 never change; no amount is negative |
| 2 | The recorder against the saves | `living` equals what `fe units` counts at every save |
| 3 | The build changed nothing else | The start file made with `--axis up`, and the one made with no `--axis`, equal world C's start file of E027 byte for byte (both seeds) |
| 4 | No unit turns | At every save every piece has the axis of its first ancestor |
| 5 | Only the direction differs at the start | At step 0 each run's pieces equal world C's of the same seed in every column of `fe units` but the axis |

## Predictions, written before the build

The lead's confidence is low for S and lower for X. What is carried is named.

| Run | What | Predicted | Carried from |
|---|---|---|---|
| all | Checks 1 to 5 | pass | |
| D | The mirror of U: living at the end | 2,300 to 2,450, level | U: 2,372 and 2,364 |
| D | Of the divisions, the share by a piece that had divided before | 0.20 to 0.35 (in U 0.73): now the back daughter is the upper one | law L10: the front daughter lies along the axis, the back against it |
| D | Founders over 42,000 steps; the chance two share one | 140 to 200; 0.006 to 0.008 | U: 166 and 181; 0.0069 and 0.0068 |
| S | Of the divisions, the share by a piece that had divided before | 0.42 to 0.58: sisters lie side by side in the same light | law L10; law L6 (a piece shades what is under it, not what is beside it) |
| S | The living matter passes 200,000 | before step 56,000 (U: 63,000 and 84,000): each division sets a daughter on fresh surface | law L10's worked case: equal daughters part by about 0.6 of the parent's radius, here about one cell, along the axis |
| S | Living at the end; level | 2,300 to 2,450; yes | what a column carries is set by light through shade (E027: 435 to 447 a column in every world that filled) |
| S | Median time between divisions | 1,400 to 1,800 steps | U: 1,486 and 1,497; E022's doubling |
| S | Founders over 42,000 steps | 60 to 130, fewer than U: no piece keeps its place by where its daughter goes, so lines last by chance alone | U's 136 pieces of the top layer older than 42,000 steps |
| S | The chance two living share a founder | 0.009 to 0.03 | the same |
| X1, X2 | At step 126,000, the share of the living that descend from the units pointing left or right | over 0.6 in both seeds: only a line that divides along the surface gains new surface, and its daughters push sideways on lines that do not | no worked figure; the lead's argument, stated as such |
| X1, X2 | Up against down | within a factor of two of each other in both seeds | mirror images, but for the order pieces are worked in |
| X1, X2 | Living at the end | 2,300 to 2,450 | as S |
| all | Cost, as a lower bound | 71 minutes a run on 4 threads | world C |

## What each outcome would mean

- **D is U's mirror, S is close to both, and no direction takes X.** The direction a unit
  points does not shape the world. World C stands as it is described, and the law of
  heredity is written without regard to it.
- **S differs much from U** (the founders, the speed of filling or what the world holds),
  **or one direction takes X.** Then the direction is an inherited trait under selection
  before any genome exists, and three things follow. How the first unit is placed is
  stated in choice 8 as a choice of ours with a measured effect. Plan check 11 decides
  whether "the turning of a piece by the water" is derived as part of law L11 before
  step 2, since a real free cell keeps no direction. And step 2's first instrument (the
  advantage of a variant over its ancestor) has a hand-made case to be checked on.
- **D is not U's mirror.** Something in the engine depends on which daughter keeps the
  number (the order pieces are worked in). It is found before anything else is built.

## What this does not answer

What turning by the water would do. Directions between the four. A unit that turns itself
(step 3). Unequal division. Whether any of this holds with adhesion, where bonds turn
pieces.

## Machine time

Four runs of about 71 minutes, two at a time: about two and a half hours. In the
predictions as a lower bound.

## Added 5 Dec 2026, before any run of this experiment has started

World C's second span (E027) showed what the spans of 42,000 steps hid: over 126,000
steps the living descend from about 70 pieces that are still living as the same piece,
at the two places where the surface water parts. A piece is "the same piece" through a
division when it is the front daughter (law L10), which in the worlds run so far is the
upper one. So one more reading is added for every run, and it is the one that bears most
on the question.

**Read also, over steps 63,000 to 126,000:** the pieces living at 63,000 that are still
living as the same piece at 126,000; how many of them are in the top 16 rows and in each
band of 42 columns; and the share of the living at 126,000 that descend from them. For
X1 and X2 the same for each direction's lines apart.

**The same reading for the worlds already run, all pointing up** (from their saves, by
the lead's script):

| World, span | Founders with living descendants | Pieces living through as the same piece | The living at the end that descend from them | Of those pieces, in the four bands beside the two places where the water parts |
|---|---|---|---|---|
| C seed 1, 63,000 to 126,000 | 137 | 130 | 2,347 of 2,372 (0.99) | 64 |
| C seed 2, 63,000 to 126,000 | 126 | 119 | 2,350 of 2,364 (0.99) | 51 |
| C seed 1, 189,000 to 252,000 | 120 | 117 | 2,355 of 2,372 (0.99) | 49 |
| E025's world, 105,000 to 168,000 | 36 | 27 | 970 of 1,361 (0.71) | 24 of 27 in the two bands beside its one such place |

So in a world whose units point up, over 63,000 steps nearly nothing that breeds is ever
replaced: the living are the descendants of pieces that never died.

**Predictions added** (the lead's; low confidence for S and X):

| Run | What | Predicted | Why |
|---|---|---|---|
| D | Pieces living through; the share descending from them | under 20; under 0.3 | The piece that keeps its number is the front daughter, which in D is the lower one. The lines that last are then lines of back daughters, each a new piece |
| D | Founders over the same span, and the chance two living share one | 110 to 150; 0.008 to 0.017 | The mirror of U: 137 and 126; 0.0088 and 0.0161 |
| S | Pieces living through; the share descending from them | under 40; under 0.5 | Sisters lie side by side, so the front daughter has no better place than the back one; a line of front daughters lasts 63,000 steps (twenty or more divisions) only by chance |
| S | Founders over the same span | under 100, and over three quarters of the living at the end descend from founders in the four bands beside the two places where the water parts | With no piece holding a place, only lines that start where the water parts are not carried off |
| X1, X2 | Among the lines pointing up: the share of their living that descend from pieces living through | over 0.9, as U | |

**What the added reading would mean.** If S shows few pieces living through and many
founders replaced, the frozen direction is what makes the breeders permanent, and turning
by the water (law L11's missing part) would by itself let places be lost and won. If S
shows the same permanence at the places where the water parts, the fixed flow is enough
by itself to make it, and the flow has to change in time whatever the units do. Both go
to plan check 11.

## Result, 5 Dec 2026 (the engine of build B022, merged in pen-a2 as 8e3da19)

Four runs of 126,000 steps on 4 threads, two at a time beside the lead's card checks: S
66.5 minutes, X1 56.5, D 64.7, X2 65.8. Every figure is from the saved records, by the
lead's scripts (`gen.py`, `through.py`, `chk45.py`). U is E027's world C, seeds 1 and 2.

**Checks 1 to 5 pass in all four runs.** The accounts never changed and no amount is
negative. `living` equals what `fe units` counts at 19 of 19 saves. The start files made
with `--axis up` and with no `--axis` equal world C's byte for byte, both seeds (at the
acceptance of B022). No piece at any save has an axis other than its first ancestor's
(101,883, 97,314, 92,299 and 91,596 pieces looked at). At step 0 every column of `fe
units` but the axis equals world C's of the same seed.

### The worlds side by side

| | U seed 1 | U seed 2 | D | S | X1 | X2 |
|---|---|---|---|---|---|---|
| Living at step 126,000 | 2,372 | 2,364 | 2,354 | 2,287 | 2,285 | 2,317 |
| Living matter at 126,000 over that at 112,000 | 1.002 | 1.001 | 1.0007 | 1.0004 | 1.0019 | 1.0014 |
| The living matter passes 200,000 at step | 61,500 | | 59,200 | 48,600 | 56,900 | 72,500 |
| Mean life over the last 14,000 steps | 15,660 | 15,788 | 15,440 | 15,757 | 15,560 | 15,667 |
| Share of built matter not living (C3) | | | 0.00107 | 0.00096 | 0.00102 | 0.00106 |
| Living in rows 0 to 15 | | | 728 | 724 | | 727 |
| Time between divisions, steps 84,000 to 126,000: median; mean | 1,486; 2,996 | 1,497 | 1,466; 2,979 | 1,527; 2,934 | 1,506; 2,968 | 1,493; 3,035 |
| Of those divisions, by a piece that had divided before | 0.73 | | 0.27 (1,617 of 6,025) | 0.50 (2,870 of 5,769) | 0.46 (2,725 of 5,874) | 0.42 (2,484 of 5,929) |
| Founders over 42,000 steps; the chance two living share one | 166; 0.0069 | 181; 0.0068 | 166; 0.0069 | 137; 0.0111 | 147; 0.0086 | 165; 0.0082 |
| Founders over 63,000 steps; the chance; half the living from | 137; 0.0088; 43 | 126; 0.0161; 30 | 140; 0.0088; 45 | 96; 0.0156; 25 | 120; 0.0114; 32 | 132; 0.0114; 36 |
| Pieces living through those 63,000 steps as the same piece; the share of the living that descend from them | 130; 0.99 | 119; 0.99 | 2; 0.02 | 33; 0.49 | 47; 0.36 | 42; 0.34 |
| The living at the end whose founder (at step 63,000) was in the four bands beside the two places where the water parts | 0.61 | 0.60 | 0.60 | 0.60 | 0.66 | 0.60 |

**The mixed worlds, the living by the way their line points** (and of them in rows 0 to 15):

| Step | X1 up | right | down | left | X2 up | right | down | left |
|---|---|---|---|---|---|---|---|---|
| 21,000 | 383 | 350 | 202 | 215 | 102 | 245 | 340 | 345 |
| 49,000 | 867 | 303 | 581 | 392 | 427 | 250 | 867 | 327 |
| 84,000 | 715 | 283 | 757 | 528 | 580 | 132 | 1,132 | 413 |
| 126,000 | 328 (75) | 272 (87) | 810 (252) | 875 (305) | 464 (129) | 46 (11) | 1,284 (399) | 523 (188) |

Of the 16 first units, 9 have living descendants at the end in X1 and 8 in X2; the
greatest single line holds 817 and 951. In both, the lines that grew are those with
founders in the bands beside the places where the water parts (X1: left 35 of 37 founders
there, down 28 of 43, up none; X2: down 39 of 75, left 16 of 20, up 8 of 32, right none).
Among the up-pointing lines every living unit descends from a piece living through (328
of 328 and 464 of 464).

### The predictions

| Run | What | Predicted | Seen | |
|---|---|---|---|---|
| all | Checks 1 to 5 | pass | pass | Right |
| D | Living at the end; level | 2,300 to 2,450; yes | 2,354; 1.0007 | Right |
| D | Divisions by a piece that had divided before | 0.20 to 0.35 | 0.27 | Right |
| D | Founders over 42,000 steps; the chance | 140 to 200; 0.006 to 0.008 | 166; 0.0069 | Right |
| D | Pieces living through; the share from them | under 20; under 0.3 | 2; 0.02 | Right |
| D | Founders over 63,000 steps; the chance | 110 to 150; 0.008 to 0.017 | 140; 0.0088 | Right |
| S | Divisions by a piece that had divided before | 0.42 to 0.58 | 0.50 | Right |
| S | The living matter passes 200,000 | before step 56,000 | 48,600 | Right |
| S | Living at the end; level | 2,300 to 2,450; yes | 2,287; yes | **Wrong**, 13 under |
| S | Median time between divisions | 1,400 to 1,800 | 1,527 | Right |
| S | Founders over 42,000 steps | 60 to 130 | 137 | **Wrong**, above |
| S | The chance two living share a founder | 0.009 to 0.03 | 0.0111 | Right |
| S | Pieces living through; the share from them | under 40; under 0.5 | 33; 0.49 | Right, at the edge |
| S | Founders over 63,000 steps under 100, and over three quarters of the living from founders in the four bands | | 96; 0.60 | Right; **wrong** |
| X1, X2 | The share of the living pointing left or right | over 0.6 in both | 0.50; 0.25 | **Wrong** |
| X1, X2 | Up against down | within a factor of two | down 2.5 and 2.8 times up | **Wrong**, the same way in both |
| X1, X2 | Living at the end | 2,300 to 2,450 | 2,285; 2,317 | **Wrong** in X1 |
| X1, X2 | Among the up-pointing lines, the share from pieces living through | over 0.9 | 1.00; 1.00 | Right |
| all | Cost, as a lower bound | 71 minutes a run | 56.5 to 66.5 | **Wrong**: every run was under the bound |

13 right, 7 wrong (one line is right in one half and wrong in the other).

### What it means, by the lists written beforehand

**D is U's mirror.** Size, level, the time between divisions, the founders and the chance
agree with world C's to within what two seeds of world C differ by, and the share of
divisions by a piece that had divided before is 0.27 against 0.73. Nothing in the engine
was found to depend on which daughter keeps the number.

**And D shows that the reading added on 5 Dec was a poor measure, which is the lead's
mistake.** "Pieces living through as the same piece" is 130 in U and 2 in D, in worlds
that are otherwise the same: it counts which daughter keeps the number (the upper one in
U, the lower one in D), not anything in the world. What U and D share, and what the
reading was reaching for, is this: each division sets one daughter above the other, the
upper keeps the light, and so a place in the top rows is handed down one line without
contest. The measures that say so and do not depend on the numbering are the founders
and the chance: 137, 126 and 140 founders over 63,000 steps where the daughters are set
one above the other, 96 where they are set side by side.

**S differs from U, as the second outcome named.** With sisters side by side the world
fills a fifth sooner (48,600 steps against 61,500), holds 3.5% fewer at the end (2,287),
and its places in the top rows are contested: 96 founders over 63,000 steps against 137
and 126, the chance 0.0156 against 0.0088 and 0.0161. So the direction a unit points is
an inherited trait with an effect, before any genome exists.

**No direction took the mixed worlds, and they cannot say whether one would.** With four
first units each way, which lines grew followed where those units happened to sit
(beside a place where the water parts, or not), in both seeds. Down ended 2.5 and 2.8
times up in both; that is not explained, and two seeds with the same rule of which unit
points which way cannot tell direction from place.

**The favoured places do not depend on the direction.** In every run about 0.60 of the
living at the end descend from founders in the four bands (a third of the surface)
beside the two places where the surface water parts. The lead predicted over three
quarters for S, expecting that without lines holding places only those places would be
left; it is the same 0.60 with and without. So the two are separate: how daughters are
set decides whether a place is contested or handed down; the fixed flow decides which
places feed the rest.

**What follows, as written beforehand.** Choice 8 states how the first unit is placed as
a choice of ours with a measured effect. Plan check 11 decides whether the turning of a
piece by the water is derived as part of law L11 before step 2. Step 2's first
instrument has a hand-made case to be checked on.

### Not explained

Why down ended ahead of up in both mixed worlds. Why the worlds with sisters side by
side (S, and X1 where half the first units point sideways) hold about 80 fewer living
than U and D. Why every run cost less than world C's 71 minutes.
