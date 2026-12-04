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
