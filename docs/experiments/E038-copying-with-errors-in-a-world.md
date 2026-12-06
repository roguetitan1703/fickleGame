# E038: copying with errors, in a world

**Written 6 Dec 2026, 08:38, on paper, by decision 6 of plan check 15. Law L13's test in
a world, and the first run in which units change by themselves. NOT TO BE RUN before the
owner has answered on the promise (plan check 15, decision 1) and before the plan check
that follows E037 and its outside review. It needs build B028.**

## The question

Law L13 is built and tested in a small world at a raised chance of error. It has no test
in a world of thousands of units at the chance the law sets, one gene in 64.

**With copying errors on in world C: does the engine do what the law's page says, does
the world go on living, and what do the living come to carry?**

It is the law's test, not yet the experiment on adaptation. No condition is changed, no
kind is placed, and nothing is asked of the units but to go on.

## The runs

World C made by its genome exists in two seeds, settled, with one genome in every unit:
`e032/G1` and `e032/G2`, saves of step 63,000. Their unchanged runs exist to step
252,000 (`e036/G1on`) and 315,000 (`e036/G2on`). Those are the control with copying off.

| Run | Start | What is changed | Steps |
|---|---|---|---|
| `M2` | G2's save of step 63,000 | copying on, 1,024 of 65,536 | 63,000 to 126,000, then on to 252,000 if the checks pass |
| `M1` | G1's save of step 63,000 | the same | the same |
| `M2twice` | the same file as `M2` | the same | 63,000 to 70,000, for check 6 |
| `M2rare` | G2's save of step 63,000 | copying on, 1 of 65,536 | 63,000 to 70,000, for check 5 |

Copying is turned on in a saved world by the command of build B028. The program is that
build's; records every 100 steps, saves every 7,000; 4 threads. Everything is on this PC.

## Measured in the unchanged runs, for the predictions

From the records of `e032/G1` and `e032/G2`, steps 63,000 to 126,000:

| | Seed 1 | Seed 2 |
|---|---|---|
| Divisions | 8,715 | 8,979 |
| Copies of a genome (two a division) | 17,430 | 17,958 |
| Living at step 126,000 | 2,301 | 2,381 |
| Copies along the line of descent of a unit living at step 126,000 (`gen/e038gen.py`): mean, least, greatest | 8.1, 3, 16 | 7.9, 2, 17 |

## The worked figures of law L13 that bear on it

From `L13.py` and its print, for the starting genome (ten genes), at 1,024 of 65,536:

- of copies, 0.1476 carry at least one error and **0.1298 differ from their parent**
  (12,984 of 100,000, worked 6 Dec with `gen/e038diff.py`);
- error lines for each copy 0.1583, of which 0.1379 change the genome and 0.0205 could
  not happen;
- the 16 values of an error's kind are equally likely;
- of single changes: 0.307 change nothing a unit does, 0.028 only the size at division,
  0.187 move a drive a little, 0.061 raise a working drive by over a tenth, 0.115 lower
  one by over a tenth, 0.259 take one under half, 0.039 stop division, 0.003 divide at
  every tick;
- a copy holds 10 genes in 0.981 of cases, 9 in 0.0098, 11 in 0.0089.

Carried to the world's amounts, for one stretch of 63,000 steps:

| | Seed 1 | Seed 2 |
|---|---|---|
| Error lines | 2,760 | 2,843 |
| Daughters that differ from their parent | 2,262 | 2,331 |
| Share of the living built matter at step 126,000 whose line of descent had no change, if a change made no difference to a line's success (0.8702 to the power of the copies along each line) | 0.37 | 0.38 |
| The same, if every change that alters what a unit does ended its line at once (0.9565 a copy) | 0.72 | 0.73 |

No worked figure exists for what a changed unit's descendants do in a world, beyond
E036: a unit dividing at 160 or 200 gains on one dividing at 311, by +7 to +35 parts in a
thousand for each 1,500 steps.

## Checks before anything is read as a result

| # | Check | Pass |
|---|---|---|
| 1 | The accounts | One value of the five accounts of law L5 and no negative amount in every record (`gen/e036acc.py`) |
| 2 | The rate of errors | Among all copies in `M1` and in `M2`, steps 63,000 to 126,000: the share with at least one error line is 0.13 to 0.16, and the share that differ from their parent is 0.115 to 0.145 (law L13's line, as read on 6 Dec, which is for genomes of ten genes; the mean number of genes among the genomes copied is given beside it and must be 9.8 to 10.2 for the check to be read) |
| 3 | The kinds | Each of the 16 values of the kind, among all error lines of a run, is within 4 standard deviations of a sixteenth of them (the standard deviation of a count of `n/16` out of `n`) |
| 4 | The limit of 64 genes | `full` is 0 at every record. One refusal means the limit is in the way, and the run is not read |
| 5 | Copying on changes nothing until a genome changes | In `M2rare`, up to the last record before its first error line (the whole run if it has none): every column of `totals.tsv` that the unchanged run also has is equal to G2's, record for record |
| 6 | The same twice | `M2twice` and `M2` have the same fingerprint at step 70,000 |
| 7 | The table | At every save the number of genomes `fe genome` prints equals the `genomes` column; every unit's genome is in the table |
| 8 | The recorder against the saves | The fingerprints of the genomes that living units carry at the save of step 126,000 are all among those the `divide` lines gave to a daughter, or the starting genome's |

## What is read, fixed beforehand

Every share is a share of living built matter. At steps 84,000, 105,000 and 126,000 (and
each 21,000 steps after, if carried on), in `M1` and `M2` beside the unchanged run:

1. **The world's level:** living built matter, and the number living.
2. **The starting genome:** the share whose genome is the starting genome exactly.
3. **What the genomes do.** Each genome a living unit carries is put through `classify`
   of `L13.py`, unchanged, as the worked table was made, and the share in each of its
   eight classes is given. For this reading three are taken together as **harmed**: a
   working drive under half, never divides, divides at every tick.
4. **The size at division:** the median built matter of a dividing piece over the 21,000
   steps before, beside the unchanged run's.
5. **The genes:** the share with 9 or fewer, 10, 11 or more; the longest; the number of
   genomes in the table.
6. **The time a stretch takes**, beside 40 minutes for a world of one genome.

Lines fixed beforehand:

- **The world goes on living:** its living built matter at step 126,000 is at least half
  the unchanged run's at that step. Under a tenth: it does not. Between: not told, and
  the run is carried on before anything is said.
- **Selection is seen without anyone computing it:** the harmed classes hold under 0.10
  at step 126,000. If a change made no difference to a line's success they would hold
  about 0.19 (0.63 of the matter in changed lines, 0.30 of changes harmed); if they
  hold 0.19 or more it is not seen; between, not told.

## Predictions

The lead's. Low confidence where it says so.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 8 | pass | build B026's tests in the small world; E036's accounts |
| Error lines, steps 63,000 to 126,000 | 2,600 to 3,000 in each seed | the table above, a tenth either way for a world that changes |
| The share of copies that differ from their parent | 0.125 to 0.135 | 0.1298; 18,000 copies give it to within 0.005 |
| The world's living built matter at step 126,000 | within 3% of the unchanged run's | E036: the level held whichever kind held it. Low confidence: harmed units stand in the light too |
| The starting genome exactly, at step 126,000 | 0.40 to 0.60 | between the two worked figures (0.37 and 0.72), nearer the first: a harmed line still lives about 16,000 steps |
| Harmed classes at step 126,000 | 0.05 to 0.12 | under the 0.19 of no selection. Low confidence |
| The median size at division | within 3% of the unchanged run's | changes that move only the size are 0.028 of changes, and a line gains slowly: 8 divisions in the stretch |
| Genes | 10 in over 0.9 of the living built matter; longest 12 or 13 | the worked shares over 8 copies |
| Genomes in the table at step 126,000 | 600 to 1,500 | about 2,300 changed daughters made, most in lines that end. Low confidence |
| A stretch's time | 40 to 60 minutes | one table entry for each genome; not measured |

## What each outcome would mean

- **Checks pass, the world goes on, harmed classes under 0.10** (predicted). Law L13 has
  its test in a world and becomes the thirteenth law final for one machine. Units that
  inherit a harmful change leave fewer descendants, seen in the records with nothing in
  the engine that scores a unit. The runs are carried on to step 252,000 and read the
  same way.
- **A check fails.** Nothing is read. The law, the build or the worked program is wrong,
  and which one is found first.
- **The world does not go on living, or falls under half.** One gene in 64 is more than
  this unit bears. The law's chance was fixed from choice 6 and one bacterium without
  repair; that is then known to be too high here, it goes to the plan check, and no
  number is turned by hand to make a world live.
- **Harmed classes at 0.19 or more.** Descent in world C goes by place more than by what
  a unit does (E026, E036), strongly enough to hide a halved drive over 8 divisions.
  That is said as found, and it bears on every later experiment.
- **The size at division moves by more than 3%.** A change spreads faster than the lead
  worked. Read which genomes carry it before saying more.

## What this does not answer

Whether lines come to differ by condition (the plan's question for step 2). The three
instruments of step 2 against each other. Reproduction randomised. The advantage at half
the time step. Buying a more exact copy and the genome as matter, both left out of law
L13's draft and named there; the length of every genome is read here because of the
second.

## Machine time

Two short runs (7,000 steps each, about 5 minutes) and two stretches at first; four more
if carried on. About 300 MB of records and saves for each stretch on D:.
