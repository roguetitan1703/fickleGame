# E030. A direction drawn anew at each division: are the permanent breeders gone, and what is left of the favoured places?

**Written 5 Dec 2026 at plan check 11, before anything is built or run. Step 1, before the
law of heredity. It tests law L11, part (c) (`docs/spec/laws.md`; worked in
`docs/spec/worked/L11turn.py`). Build plan B023.**

## The question

E029 showed two things apart. When every unit points up or every unit points down, each
division sets one daughter above the other, the upper one keeps the light, and a place in
the top rows passes down one line without contest: over 63,000 steps 137 and 140 founders
still have living descendants and the chance that two living share one is 0.0088 in both.
(Whether the piece at the top is "the same piece" all that time is only which daughter
keeps the number: 130 such pieces pointing up, 2 pointing down, the same world otherwise.)
When sisters lie side by side the places are contested: 96 founders, the chance 0.0156,
and the world fills a fifth sooner. And whichever way the units point, the four bands
beside the two places where the surface water parts hold about 0.60 of the living by
their founder's band, against a third by area.

Law L11, part (c), gives a free piece a direction drawn anew at each division, as real
water does to a free cell.

**In world C with part (c): does the law compute what the lead worked; are the places in
the top rows contested, as in the sideways world, or handed down one line, as in the
worlds pointing up and down; and how much do the places where the water parts still
decide whose descendants fill the world?**

It serves plan check 11's decision on the world step 2 starts in, and gives the world in
which the first instrument of step 2 (a hand-made better unit set against its ancestor)
is first tried.

## What is built

By build plan B023, in the engine: the process `TURN`, `fe new-world --turn`, the draw in
the division. With no `--turn` the world made and its run are byte for byte what they
were. The card program refuses a world with the turning until its own stage.

## The worlds and the runs

World C exactly (E027's and E029's command) with `--turn`, 126,000 steps each, a record
every 100 steps and a save every 7,000, on 4 threads.

| Run | Seed |
|---|---|
| T1 | 1 |
| T2 | 2 |
| U, S, D, X (not run again) | E027's world C and E029's runs |

## What is read

As E029, for both runs: the number living and the living matter at each save; the step at
which the living matter passes 200,000 (thousand millions); the level; the mean life; C3;
the time between divisions over steps 84,000 to 126,000 and the share of those divisions
that are by a piece that had divided before; over steps 63,000 to 126,000 the founders
with living descendants, the chance that two living share one, the pieces living through
as the same piece and the share of the living that descend from them, and the share of
the living whose founder was in the four bands of 42 columns beside columns 0 and 252.

Read also, for the law: at every save the axis of every piece; over the whole run, at
each division, which daughter is the upper one.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in both runs | The accounts of law L5 never change; no amount is negative |
| 2 | The recorder against the saves | `living` equals what `fe units` counts at every save |
| 3 | The build changed nothing else | With the built program, world C's start file made with no `--turn` equals E027's byte for byte (both seeds), and its recorded run of 7,000 steps writes a save at step 7,000 equal to E027's byte for byte (seed 1) |
| 4 | Only the switch differs at the start | The start file made with `--turn` equals world C's of the same seed in every column of `fe units` |
| 5 | Every axis is one of the 64 | At every save, the axis of every piece that has divided or been born of a division is one of the 64 directions of the law; a first unit that has not yet divided still points up |
| 6 | The draw is the law's | For each of the first 200 divisions in the record of run T1, the axis of both daughters at the next save in which neither has divided again equals `direction(rnd(seed, step, n, TURN) & 63)`, by the lead's own script from the worked program (not the engine's code) |
| 7 | The directions are even | Over all divisions of a run, the share with the front daughter set above its sister is 0.47 to 0.51 (31 of 64 is 0.484), and no eighth of the circle holds under 0.095 or over 0.155 of the living pieces' axes at step 126,000 (three times the spread chance gives for some 1,150 pairs of sisters) |

## Predictions, written before the build

The lead's. What is carried is named; confidence is moderate for the first block and low
for the second.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 7 | pass | the worked program; B023's tests |
| Living at the end, both seeds; level | 2,260 to 2,400; yes | S 2,287, X1 2,285, U 2,372 and 2,364: what a column carries is set by light through shade |
| The living matter passes 200,000 | between steps 48,000 and 62,000 | S 48,600 (every division sets a daughter on fresh surface), X1 56,900, U 61,500; here a division is sideways-leaning half the time |
| Median time between divisions | 1,400 to 1,800 steps | U 1,486 and 1,497; S 1,527; X1 1,506 |
| Of the divisions, the share by a piece that had divided before | 0.44 to 0.54 | S 0.497; X1 0.46; the worked figure: the front daughter is above in 31 of 64 |
| Mean life over the last 14,000 steps; C3 | 15,000 to 16,500 steps; under 0.002 | U, S, X1: 15,560 to 15,790; 0.00096 to 0.00102 |
| Founders over steps 63,000 to 126,000; the chance two living share one | 85 to 125; 0.010 to 0.020: between the sideways world and the worlds pointing up and down, nearer the sideways one | S 96 and 0.0156; X1 120 and 0.0114; U 137 and 126, 0.0088 and 0.0161; D 140 and 0.0088. A division here leans sideways as often as not, and one sideways division is enough to contest a place |
| Pieces living through that span as the same piece, and the share of the living that descend from them | 3 to 40; under 0.4. A count of which daughter keeps the number, not of the world: read to see that it is so | U 130 and 0.99; D 2 and 0.02; S 33 and 0.49 |
| The share of the living whose founder was in the four bands beside the places where the water parts | 0.50 to 0.70 | U 0.61 and 0.60; S 0.60; X1 0.66: the flow is unchanged, so the places stay |
| Cost, as a lower bound | 56 minutes a run on 4 threads | S 66 minutes, X1 56 |

## What each outcome would mean

- **The founders fall toward the sideways world's and the places keep about 0.6.** Part
  (c) does what it was written for and no more. A place in the top rows is no longer
  handed down one line; the favoured places are the flow's. Whether those places stop a
  better unit from winning is
  then measured directly (the next experiment: a hand-made better unit set down beside a
  place where the water parts, and one set down far from it), and only that measurement
  decides whether a flow that changes in time is derived before step 2.
- **The places' share falls well under 0.5.** The belt needed the fixed direction more
  than E029's sideways run showed, and world C with part (c) is nearer to a world where
  place is not inherited. The next experiment is the same, with less at stake.
- **The founders stay at the level of the worlds pointing up and down (over 130 in both
  seeds).** Drawing the direction did not make the places contested; the reason is found
  from where the lines are before anything else is done.
- **Check 3, 6 or 7 fails.** The build is wrong, and nothing else is read.

## What this does not answer

Whether a better unit can take the world from where it arises (the next experiment).
What a flow that changes in time would do. The turning of joined pieces. Anything on the
graphics card.

## Machine time

Two runs of about an hour, both at once: about an hour and ten minutes. In the
predictions as a lower bound.

## Result, 5 Dec 2026 (the engine of build B023, pen-a2 15fdb03; the lead's runs and reading)

Two runs of 126,000 steps on 4 threads, both at once, 100 and 99 minutes. Every figure is
from the saved records, read with the lead's scripts (`e030-read.sh` and what it calls).

**All seven checks pass.**

| # | T1 (seed 1) | T2 (seed 2) |
|---|---|---|
| 1 | 1,261 records, one value of the five accounts, no negative amount | the same |
| 2 | `living` equals `fe units` in 19 of 19 saves | 19 of 19 |
| 3 | With no `--turn`: both start files equal E027's byte for byte, and the save at step 7,000 equals E027's (seed 1) | |
| 4 | The start file equals world C's in every column of `fe units` | the same |
| 5 | 98,726 axes looked at: none outside the 64; 16 first units still pointing up | 94,093; none; 22 |
| 6 | Of the first 200 divisions, 80 could be read at the next save (in the other 120 a daughter had divided again or was gone): both daughters hold the drawn axis in 80 of 80 | 82 of 82 |
| 7 | 15,356 divisions, the front daughter above its sister in 0.4786; the eighths of the circle hold 0.112 to 0.137 of the living at the end | 14,782; 0.4859; 0.113 to 0.135 |

Check 6 was written for 200 divisions and could be read for 80: a save every 7,000 steps
is too far apart for pieces that divide every 1,500. None of those read is wrong.

**What the world does.**

| | T1 | T2 | Beside (E027, E029) |
|---|---|---|---|
| Living at the end | 2,298 | 2,324 | U 2,372 and 2,364; S 2,287 |
| Living over steps 84,000 to 126,000 | 2,254 to 2,337 | 2,252 to 2,331 | |
| Living matter at the end (thousand millions) | 201,737 | 201,560 | |
| The living matter passes 200,000 at step | 48,200 | 60,500 | S 48,600; U 61,500 |
| Mean life over the last 14,000 steps | 15,683 | 15,821 | 15,560 to 15,790 |
| Share of built matter not living (C3) | 0.00108 | 0.00099 | 0.00096 to 0.00107 |
| Time between divisions, steps 84,000 to 126,000: median (quartiles) | 1,504 (1,216 to 2,993) | 1,515 (1,217 to 2,952) | U 1,486; S 1,527 |
| Of those divisions, by a piece that had divided before | 0.496 | 0.496 | U 0.73; D 0.27; S 0.497 |
| Founders of step 63,000 with living descendants at step 126,000 | 111 | 117 | U 137 and 126; D 140; S 96 |
| ... all of them in the top 16 rows at step 63,000 | 111 | 117 | |
| The chance that two living share one | 0.0114 | 0.0117 | U 0.0088; S 0.0156 |
| Half of the living descend from | 34 founders | 32 | |
| Pieces living through as the same piece; their lines' share | 27; 0.26 | 38; 0.35 | U 130 and 0.99; D 2 and 0.02 |
| Share of the living whose founder was in the four bands beside the places where the water parts | 0.63 | 0.61 | 0.60 to 0.66 |
| The living in those four bands at step 63,000, as a share of all | 0.289 | 0.268 | a third by area |

- **The places in the top rows are contested, as in the sideways world.** The founders
  fall from the 126 to 140 of the worlds pointing up and down to 111 and 117, the chance
  that two living share a founder rises from 0.0088 to 0.0114 and 0.0117, and a division
  is as often by a piece that divided before as by a newborn (0.496 in both runs).
- **The favoured places stay, as predicted.** The units living in the four bands at step
  63,000 are 0.29 and 0.27 of the living; 63,000 steps later their descendants are 0.63
  and 0.61. Every founder was in the top 16 rows.
- **The luck of an unchanged eighth is larger than in the earlier worlds.** Of eight
  eighths listed at step 63,000, the descendants hold 0.053 to 0.164 of the living at
  step 126,000 in T1 (standard deviation 0.040) and 0.069 to 0.238 in T2 (0.060), against
  0.026 and 0.036 in the sideways world and world C. Not explained; it is the measure
  experiment E031 has to beat, and E031 takes its own from these runs.

### The predictions

| What | Predicted | Seen | |
|---|---|---|---|
| Checks 1 to 7 | pass | pass; check 6 on the 80 and 82 divisions that could be read | Right |
| Living at the end; level | 2,260 to 2,400; yes | 2,298 and 2,324; yes | Right |
| The living matter passes 200,000 | between steps 48,000 and 62,000 | 48,200 and 60,500 | Right, at both ends of the range |
| Median time between divisions | 1,400 to 1,800 | 1,504 and 1,515 | Right |
| Share of divisions by a piece that had divided before | 0.44 to 0.54 | 0.496 and 0.496 | Right |
| Mean life; C3 | 15,000 to 16,500; under 0.002 | 15,683 and 15,821; 0.00108 and 0.00099 | Right |
| Founders over steps 63,000 to 126,000; the chance | 85 to 125; 0.010 to 0.020 | 111 and 117; 0.0114 and 0.0117 | Right |
| Pieces living through; their lines' share | 3 to 40; under 0.4 | 27 and 38; 0.26 and 0.35 | Right |
| Share of the living from founders in the four bands | 0.50 to 0.70 | 0.63 and 0.61 | Right |
| Cost, as a lower bound | 56 minutes a run | 100 and 99 | Above the bound, and no measure of the engine: from 08:03 another job of four workers shared the machine |

Ten of ten right. The ranges were set from four earlier worlds that bracket this one, so
this is the least surprising run so far; what it adds is that the bracket holds.

### What it means, by the list written beforehand

The first outcome. **Part (c) does what it was written for and no more.** A place in the
top rows is no longer handed down one line, and the favoured places are the flow's. So
world C with part (c) is the candidate world for step 2, and whether those places stop a
better unit from winning is measured directly by experiment E031. Only that measurement
decides whether a flow that changes in time is derived before step 2.

### Done differently from what was written

Nothing in the runs. Check 6 could be read for 80 of the 200 divisions it names (above).
The reading of an unchanged eighth was added after the runs had started and before they
were read; it is not one of the file's predictions.

