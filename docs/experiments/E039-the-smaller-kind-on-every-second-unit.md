# E039: the smaller kind on every second unit, in both complements

**Written 6 Dec 2026, 10:21, before any of its runs. Decided at plan check 16. Step 1,
for the promise to the owner.**

## The question

E036 and E037 gave the 160 kind to every eighth living unit of the whole world and asked
whether it came to hold half the world. The outside review (research note 93) and the
records show what that asked: the world ends as two territories, each founded by one or
two units standing where the surface water parts (columns 0 and 252), and the kind held
half when its eighth happened to hold such a unit. That was known in part since E026.

**When both kinds stand at every place where lasting lines start, does the kind that
divides at 160 take the world? If it does not, does it go on gaining after its first
63,000 steps, or does the place of a unit decide the rest?**

## The runs

No build and no new command. From each seed's settled world (the saves of step 63,000
of `e032/G1` and `e032/G2`), the 160 kind is given to every second living unit with
`fe change --every 2 --phase P --gene-th 6,160`, once from unit 0 and once from unit 1.
(**Added 6 Dec 2026, 11:36: that value is wrong.** The 160 kind's value is -13,410; see
"The first start was not valid" at the end.)
The two runs of a seed are **complements**: every unit that is of the kind in one is
unchanged in the other.

| Run | Seed | The kind is given to |
|---|---|---|
| `H1e` | 1 | every second living unit from unit 0 |
| `H1o` | 1 | every second living unit from unit 1 |
| `H2e` | 2 | every second living unit from unit 0 |
| `H2o` | 2 | every second living unit from unit 1 |

Each is run four stretches of 63,000 steps, to step 315,000. The program of build B027
(`fe-b027.exe`); records every 100 steps; saves every 21,000 steps (E036 saved every
7,000; the disk has 4.5 GB free); 4 threads. Two chains on this PC, one for each seed,
the two complements of a seed taking turns stretch by stretch. Scripts `e039-run.sh` and
`e039-chain.sh`; reader `gen/e039read.py`.

## Why complements

In the unchanged run the units from unit 0 and the units from unit 1 hold shares that
sum to 1. Place alone gave the half from unit 0 these shares of the living built matter:

| Step | Seed 1 | Seed 2 |
|---|---|---|
| 126,000 | 0.499 | 0.350 |
| 189,000 | 0.620 | 0.326 |
| 252,000 | 0.817 | 0.427 |
| 315,000 | | 0.661 |

and these founders (units of step 63,000 that still have living descendants; from unit
0, then from unit 1): seed 1: 54 and 53, 30 and 30, 17 and 17; seed 2: 41 and 75, 21 and
41, 12 and 24, 7 and 16.

With `k_e` and `k_o` the kind's share of the living built matter in the two complements
of a seed at one step, and the log odds of a share `p` written `L(p) = ln(p / (1 - p))`
(a share is held to 0.01 to 0.99 for this): **the kind's lead** is

`g = (L(k_e) + L(k_o)) / 2`.

Whatever place gives one half of the units it takes from the other, so place falls out
of `g` and the kind's doing stays. **Tried on the unchanged run before this was written
(plan check 16, decision 5d):** there `g` is 0 at every step by construction, and the
log odds of the half from unit 0 are 0.00, +0.49, +1.50 (seed 1) and -0.62, -0.73, -0.29,
+0.67 (seed 2), which is the size of place alone. What `g` cannot remove: the two
complements are two worlds, and which of a few units comes to hold a territory differs
between worlds (note 93). If that falls independently in the two, `g` carries a noise of
about 0.65 at the last save in each seed (the lead's estimate from the figures above,
not a measured one).

## What is read, fixed beforehand

Every share is a share of living built matter. A unit is of the kind if it carries the
new genome. At the saves of steps 126,000, 189,000, 252,000 and 315,000, for each run:

1. The kind's share of the world, and its share in each half-world (columns 126 to 377,
   around column 252; and the rest, around column 0).
2. The founders: units of step 63,000 that still have living descendants, the kind's
   and the rest's, and the kind's part of them.
3. For each seed: `g`.

Lines:

- **The kind takes the world:** it holds 0.9 or more in all four runs at step 315,000.
- **The kind goes on gaining where both stand, and has not taken the world at this
  length:** `g` at step 315,000 less `g` at step 126,000 is +1.0 or more in both seeds
  (+1.0 is +8 parts in a thousand for each 1,500 steps over the 189,000 steps), and the
  first line is not met.
- **The kind keeps a first gain and place decides the rest:** that difference is within
  0.5 either way in both seeds.
- **The kind loses its gain:** that difference is -1.0 or less in both seeds.
- Anything else: not told at this length, and said so.

The founders have no line. They are given beside each result, and beside the unchanged
halves' figures above.

## Checks before anything is read as a result

| # | Check | Pass |
|---|---|---|
| 1 | The accounts | One value of the five accounts of law L5 and no negative amount in every record of every stretch (`gen/e036acc.py`) |
| 2 | The kind is two genomes | Every save holds two genomes |
| 3 | The listing | At the start the kind is carried by exactly the units at that place of every 2 in the order of `fe units`, and the two complements of a seed list all the living between them (2,194 in seed 1; 2,221 in seed 2) |
| 4 | Genome is descent | At every save no living unit's genome disagrees with the unit of step 63,000 it descends from |
| 5 | The world's level | Living built matter at step 315,000 within 3% of 200,800 (E036: within 2% whichever kind held it; here the kind may hold nearly all) |

## Predictions

The lead's. Low confidence: of the lead's last ten predictions on this kind, five were
wrong.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 5 | pass | E036 and E037: the accounts held and every save held two genomes in every run |
| `g` at step 126,000 | +0.3 to +1.0 in both seeds | E036: the kind 0.60 to 1.08 ahead of its own eighth unchanged at step 126,000. From a half it may be less, since more of its neighbours are its own kind; that is not known |
| The kind's part of the founders at step 315,000 | 0.80 to 0.95 in every run | Note 93: from an eighth its part rose to 0.50 to 0.67, which is odds multiplied by 7 to 14; from a half that gives 0.88 to 0.93 |
| The kind holds 0.9 or more at step 315,000 | in 1 of the 4 runs | The founders' prediction leaves the rest 1 to 3 founders a run; one of them at a place where water parts keeps that territory |
| `g` at step 315,000 less `g` at step 126,000 | +0.5 to +2.0, and +1.0 or more in at least one seed | The founders' steady rise speaks for going on; E037's shares speak against. So by the lines: "not told" or "goes on gaining" |
| The number living at step 315,000 | 3,800 to 4,600 | E036: 3,420 living with the kind at 0.52, against 2,419 unchanged |
| A stretch's time | 40 to 55 minutes | 40 minutes for 2,400 living; more units |

## What each outcome would mean

- **The kind takes the world.** A hand-made better unit is shown to take over where it
  stands with the rest at the places that found the world. The promise is kept in
  E031's sense as nearly as this world allows, and that goes to the owner with what
  E031 asked and this did not (near and far listings).
- **It goes on gaining and has not taken the world.** The advantage acts on descent late
  as well as early. The runs are carried on and read the same way before "takes over" is
  said or denied.
- **It keeps a first gain and place decides the rest.** Then a kind of this advantage
  does not take over in this world, even standing at the places that found it. That
  bears on step 2 directly: a change of this size arising by itself would not be seen to
  spread. It goes to the plan check and to the owner as found.
- **Not told.** Said as that, with the numbers.

## What this does not answer

Why the smaller kind gains. Whether a kind that starts as one unit at such a place
spreads (here it starts as half of them). The kind at other starting shares. A third
seed.

## Machine time

Sixteen stretches, two at a time: about six and a half hours on this PC. About 1.8 GB of
records and saves on D:.

## Added 6 Dec 2026, 11:36: the first start was not valid, and why

**The mistake, the lead's.** The command above gives the dividing gene the value 160.
160 is the size at division the kind is named for (in thousand millions of built
matter). The value the gene takes is its basal level, and for this kind that is
**-13,410** (E036's table; the unchanged genome has -14,411). The lead wrote the command
from the kind's name and did not open E036's file or its script.

**What it did.** With a basal level of +160 the dividing gene is on at every size. The
runs `H1e` and `H2e` were started at 10:24. Read at 11:33, both stood at step 68,400
(5,400 steps in 69 minutes, where a stretch of 63,000 was predicted to take 40 to 55).
In `H1e` 59,328 pieces were made in the first 400 steps (E036's run of the kind on an
eighth: 132 in its first 400), the world reached the program's limit of 65,536 pieces,
and the record of events reached its limit of 10,000,000 lines. Those two runs are not
runs of the 160 kind. Nothing was read from them as a result. Both chains were stopped by
11:36 and the two folders removed (about 447 MB).

**What caught it, and what did not.** The stretch's predicted time caught it, 69 minutes
late, when the owner asked how things stood. Nothing in this file's five checks would
have caught it before step 126,000: check 2 asks for two genomes and there were two. The
only thing read at the start was "changed 1097 of 2194 living", which is right for any
value.

**Changed, and only this:**

- The command is `fe change --every 2 --phase P --gene-th 6,-13410`.
- **Check 0, added before the second start:** in each starting world, before any step is
  run, the kind's genome has -13,410 as the basal level of gene 6 and the unchanged
  genome has -14,411; the script stops otherwise. Read at 11:36 for `H1e` and `H2e`:
  -13,410 carried by 1,097 and by 1,111; -14,411 by the rest.
- **A reading at the start, added:** within the first ten minutes of each chain the
  steps run and the pieces made are read against E036's first stretch.

The question, the runs, the statistic, the lines, the five checks and the predictions
are as written at 10:21. Second start: 11:36, both chains.

**The reading at the start, 11:37:** `H1e` at step 64,100 and `H2e` at step 64,200 about
half a minute after the start. Pieces made in steps 63,000 to 63,199, then in each 200
steps after: `H1e` 304, 38, 39, 34; `H2e` 284, 45, 41, 43 (E036's eighth: 105, 27, 32,
24). The number of pieces is 6,702 and 6,340 (E036's run in seed 1 at step 64,000: 6,395). Both runs behave as
runs of the 160 kind on four times as many units.

## Added 6 Dec 2026, 14:11: the machine ran out of memory at 14:05; carried on at 14:10

**What happened.** At 14:05:42 both chains stopped with "memory allocation failed". The
machine's committed memory stood at 55,768 MB of a limit of 57,029 MB when read at
14:06. A web browser process that is not the lead's, started at 14:02:26, held 8,657 MB
then, 9,774 MB at 14:07 and 5,662 MB at 14:10. The two engine runs hold about 0.5 GB
each. The page file, which is on D:, had grown until D: had 229 MB free.

**What was finished and what was not.** Finished and whole: stretch 1 of all four runs
(to step 126,000) and stretch 2 of `H1e` and `H2e` (to step 189,000). Stopped part-way:
stretch 2 of `H1o` (at step 142,100) and of `H2o` (at step 144,600); the script then
began stretch 3 of `H1e` and `H2e`, which stopped at once. Those four part-records were
removed; they are run again from the finished saves, and the program gives the same
world from the same save. The failure emptied one listing (`H1e`, step 189,000); it was
made again from its save, and the other listings written at that moment were compared
with fresh ones and are the same.

**Changed in the script, nothing in the test:** a stretch that does not end is set aside
whole and the chain stops; a listing is written beside and moved only when whole.

**Disk.** 186 of the lead's own saves of E036 (those not at a multiple of 21,000 steps,
each with its listing of units and its genomes kept) were removed: D: 4.2 GB free.

**Carried on at 14:10**, committed memory 51,245 MB of 57,029 MB. Five stretches are left
in each chain. Times so far: stretch 1 took 2,193 to 2,304 seconds (predicted 40 to 55
minutes: 37 to 38, just under), stretch 2 3,181 and 3,484 seconds.

### Read at the interruption: the saves that are finished

These are the readings fixed beforehand, at steps that are not the last. No line is
applied before step 315,000.

| Run | Step | Living | Built matter (thousand millions) | The kind's share | Log odds | Half-world at 252 | Half-world at 0 | Founders: the kind, the rest | The kind's part |
|---|---|---|---|---|---|---|---|---|---|
| `H1e` | 126,000 | 3,625 | 199,015 | 0.799 | +1.38 | 0.885 | 0.713 | 81, 35 | 0.70 |
| `H1o` | 126,000 | 3,581 | 198,838 | 0.734 | +1.02 | 0.602 | 0.867 | 74, 42 | 0.64 |
| `H2e` | 126,000 | 3,344 | 199,289 | 0.530 | +0.12 | 0.604 | 0.458 | 55, 58 | 0.49 |
| `H2o` | 126,000 | 3,891 | 198,109 | 0.833 | +1.61 | 0.729 | 0.938 | 103, 23 | 0.82 |
| `H1e` | 189,000 | 3,853 | 199,127 | 0.878 | +1.97 | 1.000 | 0.756 | 49, 5 | 0.91 |
| `H2e` | 189,000 | 3,437 | 199,844 | 0.554 | +0.22 | 0.724 | 0.385 | 36, 23 | 0.61 |

Every save read holds two genomes, and no living unit's genome disagrees with its
descent (checks 2 and 4, so far). The kind was given to 1,097 and 1,097 of 2,194 (seed
1) and to 1,111 and 1,110 of 2,221 (seed 2). The accounts (check 1) are not yet read.

**`g` at step 126,000:** seed 1 **+1.20**; seed 2 **+0.865** (from the printed log
odds). Predicted +0.3 to +1.0 in both seeds: seed 2 inside, seed 1 above by 0.20, so
the prediction as written is wrong. In all four runs the kind holds more than half at
step 126,000. `g` at step 189,000 waits for `H1o` and `H2o`.

## Result. Added 6 Dec 2026, 18:52: all four runs ended at step 315,000

Both chains ended by themselves (seed 1 at 18:44:51, seed 2 at 18:48:15); every one of
the sixteen stretches ended with exit 0. Read with `gen/e039read.py` and
`gen/e036acc.py`, unchanged since they were written.

### The checks

| # | Check | Read | |
|---|---|---|---|
| 0 | The starting genome (added 11:36) | In all four runs the changed units' dividing gene is -13,410 and the rest's -14,411 | pass |
| 1 | The accounts | In each run: 4 stretches, 2,524 records, one value of the five accounts, no negative amount | pass |
| 2 | The kind is two genomes | Every save of every run holds two genomes (13 saves a run) | pass |
| 3 | The listing | At step 63,000 the kind is carried by exactly the units at its place of every 2 (no unit disagrees); 1,097 and 1,097 of 2,194 in seed 1; 1,111 and 1,110 of 2,221 in seed 2 | pass |
| 4 | Genome is descent | No living unit's genome disagrees with its descent, and none is without a root, at any save of any run | pass |
| 5 | The world's level | Living built matter at step 315,000: 199,478, 200,473, 199,615 and 199,480 thousand millions (200,800 less 3% is 194,776) | pass |

### The readings fixed beforehand

| Run | Step | Living | Built matter (thousand millions) | The kind's share | Log odds | Half-world at 252 | Half-world at 0 | Founders: the kind, the rest | The kind's part |
|---|---|---|---|---|---|---|---|---|---|
| `H1e` | 126,000 | 3,625 | 199,015 | 0.799 | +1.38 | 0.885 | 0.713 | 81, 35 | 0.70 |
| `H1e` | 189,000 | 3,853 | 199,127 | 0.878 | +1.97 | 1.000 | 0.756 | 49, 5 | 0.91 |
| `H1e` | 252,000 | 4,006 | 199,649 | 0.937 | +2.69 | 1.000 | 0.873 | 32, 2 | 0.94 |
| `H1e` | 315,000 | 4,099 | 199,478 | 0.996 | +4.60 (held at 0.99) | 1.000 | 0.992 | 16, 1 | 0.94 |
| `H1o` | 126,000 | 3,581 | 198,838 | 0.734 | +1.02 | 0.602 | 0.867 | 74, 42 | 0.64 |
| `H1o` | 189,000 | 3,565 | 199,582 | 0.703 | +0.86 | 0.557 | 0.849 | 45, 13 | 0.78 |
| `H1o` | 252,000 | 3,480 | 200,448 | 0.628 | +0.52 | 0.564 | 0.693 | 31, 7 | 0.82 |
| `H1o` | 315,000 | 3,470 | 200,473 | 0.601 | +0.41 | 0.636 | 0.567 | 17, 4 | 0.81 |
| `H2e` | 126,000 | 3,344 | 199,289 | 0.530 | +0.12 | 0.604 | 0.458 | 55, 58 | 0.49 |
| `H2e` | 189,000 | 3,437 | 199,844 | 0.554 | +0.22 | 0.724 | 0.385 | 36, 23 | 0.61 |
| `H2e` | 252,000 | 3,682 | 199,559 | 0.700 | +0.84 | 0.846 | 0.555 | 22, 11 | 0.67 |
| `H2e` | 315,000 | 3,920 | 199,615 | 0.805 | +1.42 | 0.799 | 0.811 | 17, 4 | 0.81 |
| `H2o` | 126,000 | 3,891 | 198,109 | 0.833 | +1.61 | 0.729 | 0.938 | 103, 23 | 0.82 |
| `H2o` | 189,000 | 4,127 | 198,719 | 0.953 | +3.01 | 0.936 | 0.970 | 57, 5 | 0.92 |
| `H2o` | 252,000 | 4,249 | 199,231 | 0.993 | +4.60 (held at 0.99) | 1.000 | 0.985 | 33, 1 | 0.97 |
| `H2o` | 315,000 | 4,269 | 199,480 | 1.000 | +4.60 (held at 0.99) | 1.000 | 1.000 | 17, 0 | 1.00 |

In `H2o` no unit of the rest is living at the saves of steps 294,000 and 315,000.

**The kind's lead `g`** (from the printed log odds; a share above 0.99 is held at 0.99,
as written beforehand):

| Step | Seed 1 | Seed 2 |
|---|---|---|
| 126,000 | +1.200 | +0.865 |
| 189,000 | +1.415 | +1.615 |
| 252,000 | +1.605 | +2.720 |
| 315,000 | +2.505 | +3.010 |
| 315,000 less 126,000 | **+1.305** | **+2.145** |

### By the lines written beforehand

- **The kind takes the world** (0.9 or more in all four runs at step 315,000): **not
  met.** It holds 0.996 and 1.000 in two runs, 0.805 in one and 0.601 in one.
- **The kind goes on gaining where both stand, and has not taken the world at this
  length** (the difference of `g` +1.0 or more in both seeds, and the first line not
  met): **met.** +1.305 and +2.145.

So by this file the result is the second outcome: the kind goes on gaining and has not
taken the world. As written beforehand for that outcome, "takes over" is neither said
nor denied, and the runs are to be carried on and read the same way.

### What stands beside that result

These are figures from the table, set out because the two numbers above do not show
them.

1. **In one run of the four the kind's share fell after step 126,000.** `H1o`: 0.734,
   0.703, 0.628, 0.601. Its part of the founders rose over the same saves (0.64, 0.78,
   0.82, 0.81): 17 of the kind's founders and 4 of the rest's have living descendants
   at step 315,000, and the rest's 4 hold 0.399 of the living built matter. In its
   half-world at column 0 the kind's share went from 0.867 to 0.567.
2. **Seed 1's +1.305 is the mean of one run that rose by 3.22 and one that fell by
   0.61.** `g` was built to do that (what place gives one complement it takes from the
   other), and the lead's estimate of its noise, written beforehand, was about 0.65 in
   each seed. The rise is twice that estimate.
3. **Seed 2's difference is held down by the hold at 0.99:** `H2o` is at the hold from
   step 252,000.
4. **The two complements of a seed ended far apart:** log odds 4.19 apart in seed 1 and
   3.18 apart in seed 2 at step 315,000. In the unchanged run of seed 2 the half from
   unit 0 was ahead at step 315,000 (+0.67); here the run with the kind on that half
   (`H2e`) is the one behind.
5. Two seeds, two worlds each. One kind, one starting share (a half).

### The predictions, scored

| What | Predicted | Found | |
|---|---|---|---|
| Checks 1 to 5 | pass | all pass, and the added check 0 | right |
| `g` at step 126,000 | +0.3 to +1.0 in both seeds | +1.200 and +0.865 | wrong (seed 1 above by 0.20) |
| The kind's part of the founders at step 315,000 | 0.80 to 0.95 in every run | 0.94, 0.81, 0.81, 1.00 | wrong (`H2o` above; three of four inside) |
| The kind holds 0.9 or more at step 315,000 | in 1 of the 4 runs | in 2 of the 4 | wrong |
| `g` at step 315,000 less `g` at step 126,000 | +0.5 to +2.0, and +1.0 or more in at least one seed | +1.305 and +2.145 | wrong as written (seed 2 above by 0.145, with the hold); the second part right |
| The number living at step 315,000 | 3,800 to 4,600 | 4,099, 3,470, 3,920, 4,269 | wrong (`H1o` below; three of four inside) |
| A stretch's time | 40 to 55 minutes | 2,193 to 4,220 seconds (37 to 70 minutes); 8 of 16 inside, 4 under (all of stretch 1), 4 over | wrong |

One of seven right as written. Of the six wrong, four are wrong by one run or one seed,
and in each of those the kind did more than predicted, except the number living in
`H1o`.

### What is not known

Why the kind's share fell in `H1o` while its part of the founders rose. Why the smaller
kind gains (unchanged from before). Whether `H1o` and `H2e` end with the kind, with the
rest, or with both.

## Added 6 Dec 2026, 18:55: the runs are carried on, as written above for this outcome

**Written before any carried-on stretch starts. Decided at plan check 17.** The
question, the statistic, the lines and the checks above are not changed.

**The runs.** `H1e`, `H1o` and `H2e` are carried on from their worlds of step 315,000
by four more stretches of 63,000 steps, to step 567,000: the same program, the same
script (`e039-run.sh`, stretches 5 to 8), records every 100 steps, saves every 21,000,
4 threads. `H2o` is not carried on: no unit of the rest is living in it and copying
makes no errors, so its shares cannot change; it stands at 1.000. A run stops at the
end of the stretch at which one kind has no founder with living descendants, for the
same reason, and stands at that share from there. Chain script `e039-more.sh`; `H1o` in
one chain, `H2e` and then `H1e` in the other. A stretch's saves are removed once their
listings are written (the records and the stretch's end file are kept).

**What is read.** The same readings, at each save, by the same reader. Checks 1, 2, 4
and 5 as above, at step 567,000 or where a run stops.

**What is said at step 567,000.** One of three, and nothing else:

- **The kind takes the world:** it holds 0.9 or more in all four runs (the first line
  above, at this step; `H2o` at 1.000).
- **The kind does not take every world:** in at least one run it holds less than half.
- **Otherwise:** the kind holds 0.9 or more in so many of the four runs, and in the
  others both kinds still live, with the shares.

Whichever it is goes to the owner as E039's last word. These runs are not carried
further by the lead.

**The log odds of `H1o` and `H2e`** at steps 378,000, 441,000, 504,000 and 567,000 are
given beside it, a share held to 0.01 to 0.99 as before. The lead `g` is not carried
on as a line: one complement of each seed is at the hold already.

**Predictions.** The lead's. Low confidence: one of the seven above was right.

| What | Predicted | From |
|---|---|---|
| The checks | pass | they passed in sixteen stretches |
| `H1e` | the rest has no founder with living descendants by step 378,000, and the run stops there | one founder of the rest is left; the rest's share went 0.026, 0.004 over the last two saves |
| `H2e` | the kind holds 0.9 or more from step 441,000 and at step 567,000; the rest has 2 founders or fewer at step 567,000 | its log odds rose by 0.19 for each 21,000 steps over the last three saves and stand at +1.42; 0.9 is +2.20 |
| `H1o` | both kinds live at step 567,000 and the kind holds between 0.3 and 0.8 | its share fell for 189,000 steps (0.734 to 0.601) while its part of the founders rose; the lead does not know why, and this range is wide for that reason |
| What is said | "otherwise": 0.9 or more in three of the four | the three lines above |
| The number living at step 567,000 | `H1o` 3,300 to 3,600; `H2e` 4,000 to 4,300 | 3,470 now in `H1o`; 4,099 and 4,269 in the two runs the kind holds |
| A stretch's time | 45 to 65 minutes with two running | 48 to 70 minutes in stretches 2 to 4 |

**Machine time.** Up to twelve stretches, two at a time: four and a half to seven and a
half hours. About 1 GB more on D: with the saves removed as they are listed.

**Started 6 Dec 2026, 18:56, and read at 18:57.** Both chains run stretch 5 from step
315,000. First record of each: `H1o` 3,470 living and 13,751 pieces, `H2e` 3,920 living
and 15,208 pieces, which are the worlds of step 315,000 in the table above. At steps
316,900 and 316,700: 3,433 living and 13,725 pieces; 3,899 living and 15,208 pieces.
Before the start the 64 saves inside the records of stretches 1 to 4 were removed, each
having its listing of units and its genomes; D: 4.3 GB free.
