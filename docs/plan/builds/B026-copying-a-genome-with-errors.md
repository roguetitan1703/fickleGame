# Build B026: copying a genome, with errors (law L13) in the engine

**Written by the lead, 5 Dec 2026, by plan check 12's decision 7. For a builder (Sonnet).
The law is the draft "L13" of `docs/spec/laws.md`; its whole-number program is
`docs/spec/worked/L13.py` and its prints are `L13-figures.txt` and `L13-world.txt` in the
same folder. The engine it builds on is build B024 (law L12), merged in `pen-a2`.**

No world run of this law is ordered. Plan check 12 holds every run in which units change
by themselves until the owner's promise is kept. This build is the engine and its tests.

## Rules

- The law is fixed. If the engine and the worked program disagree, the engine is wrong
  until shown otherwise. Never change an expected figure, `L13.py`, a print of it, or a
  test's pass line to make a test pass. If you come to believe the worked program and
  the law's page disagree with each other, stop and report where, with both figures.
- No design choices. Data layouts are yours; everything a unit or a world holds, and
  every formula, is given here or in `L13.py`.
- The engine stays repeatable: the world's own `rnd`, no platform randomness, no
  floating point in the step, the same bytes on 1 thread and on 4.
- With copying off, a world and its run are byte for byte what build B024 gives.
- Standard library only; `#![forbid(unsafe_code)]` stays; cargo `--offline`.

## What the law says (do not change it)

At a division of a unit that has a genome, in a world whose chance of error `err` is not
0, each daughter's genome is copied separately by `copy(seed, step, n, side, genome,
err)` of `L13.py`: `step` is the step of the division, `n` the number of the piece that
divides, `side` 0 for the front daughter (the piece that keeps the number) and 1 for the
back one. `copy` returns the daughter's genes, and for each of them the place in the
parent's genome it came from (none for a second copy).

When a copy differs from the parent's genome (at least one error that is not a
"nothing"), the daughter carries the new genome, and its parts `P` are: for a gene that
was copied, the daughter's own part of that gene after law L12's sharing; for a second
copy, 0. The part of a gene that was not copied is dropped from `P` (law L12's next tick
divides it again). When every error is a "nothing", or there is none, the daughter keeps
the parent's genome and its parts as law L12 left them.

The order within a step is `lifecycle()` of `L13.World`: law L12's division first (the
parts shared, division off in both), then the copies, for the dividing pieces in the
order of their numbers and for each the front daughter before the back.

## Part 1: the switch and the world's number

- A process `COPY` (the next free bit, 16,384), named `copy` in `run.txt`. It needs
  `GENOME`.
- The world holds `err`, 1 to 65,535 when `COPY` is on. It is saved in a section of its
  own written only when `COPY` is on, so a world without it saves as before.
- `fe new-world ... --genome start --copy-errors N`: `N` from 1 to 65,535 turns `COPY` on
  with `err = N`. Without `--genome`, or with `N` outside the range, an error and no
  file. Without `--copy-errors` nothing about the command changes.

## Part 2: the copy (`engine/src/genome.rs` or a file beside it)

`tag`, `power`, `fields`, `point` and `copy` of `L13.py`, in whole numbers of the widths
the genes already have. The random numbers are `rnd(seed, step, n, tag(side, i, j))`
with `tag = 0x43000000 | side << 20 | i << 8 | j`. Return what `copy` returns: the
genes, the source of each, and the events (for each: the gene's place and its kind).

## Part 3: at a division

In the engine's division, after law L12's sharing, as the order above says. A daughter
whose copy differs gets the new genome: the table gains an entry unless an entry with
exactly the same genes exists, in which case the daughter carries that one.

**The table is tidied at every tick, before the network runs:** an entry no piece
carries is dropped and the rest keep their order. Nowhere else. (So what a save holds
does not depend on when it was taken.)

## Part 4: what is recorded and printed

- **A name for a genome that does not move:** a 64-bit fingerprint of its genes (every
  field of every gene, in order), by the engine's own `hash`. `fe genome FILE` prints it
  for each entry, in a column added at the end of the genome lines.
- `events.tsv`, only when `COPY` is on: a `divide` line gains two columns at its end, the
  fingerprints of the front and of the back daughter's genomes after copying; and for
  every error a line `error`, the step, the number of the dividing piece, the side, the
  gene's place, the kind as `d(1) & 15` gives it (0 to 15), and 1 if it changed the
  genome or 0 if it was a "nothing".
- `totals.tsv`, only when `COPY` is on, five columns at its end: `genomes` (entries a
  piece carries), `errors` (all errors that changed a genome, since the start),
  `nothings` (errors that could not happen, since the start), `full` (of the nothings,
  the second copies refused at 64 genes) and `longest` (the most genes in a genome a
  piece carries).

## Part 5: tests (`engine/tests/b026.rs`)

Figures are taken from the prints named, never typed from this page.

1. **The copy, counted.** `report()` of `L13.py` makes 100,000 copies of the starting
   genome of seed 1 with `copy(1, 1000 + t // 100, t % 100, t & 1, g0)` for `t` from 0:
   the same call in the engine gives the counts of the first three lines of
   `L13-figures.txt`: copies with at least one error, errors by kind, and the copies by
   number of genes.
2. **The copy, gene for gene.** For the first 2,000 of those copies that carry an error,
   the engine's genes, sources and events equal `L13.py`'s. (Print them from the Python
   program into a file under your temp folder and compare; the test reads that file from
   `engine/tests/data/`, where you commit it.)
3. **Every kind at its ends.** A number at the end of its range, a gene with four sites,
   a gene with no site, a genome of 64 genes, a genome of one gene whose only gene would
   not be copied: each gives the "nothing" `L13.py` gives.
4. **The small world.** `world_case()` of `L13.py` (law L10's growing case in bright
   light, the unit made by its genome, `err` 16,384, 6,000 steps): the engine gives
   every line of `L13-world.txt`: the step of each division, each daughter's number of
   genes and its events, the pieces and built matter at each thousand steps, and for
   each piece at the end its matter, genes, drives and shares; the energy spent on
   remaking and the ticks cut short.
5. **Copying off is law L12.** A world made with `--genome start` and no
   `--copy-errors`, and its run of 3,000 steps, are byte for byte build B024's (take the
   fingerprints from `fe-b024.exe` at `D:/Work/Delpat/builds/tmp/fickle-lead/` before you
   change anything).
6. **Repeatable.** The world of test 10 of `b024.rs` with `--copy-errors 16384`, 3,000
   steps: 1 thread and 4 threads end in the same bytes; a run saved at step 1,000 (not a
   tick) and loaded ends as the run in one go.
7. **The accounts and the bounds**, in test 6's run: no account of law L5 changes; no
   part is below 0; at every tick a unit's parts add up to no more than its built B.
8. **The table.** In test 6's run, after every tick: every piece's genome is an entry;
   no entry is carried by no piece; no two entries hold the same genes. At the end,
   report the number of entries, of errors by kind and of nothings.
9. **Refusals.** `--copy-errors` without `--genome`; 0 and 65,536; a file with `COPY`
   given to the card program (it already refuses `GENOME`; show the line).

Expected: 243 tests pass and the one known failure (`e17_check7_daughters_part`).

*(Added 5 Dec, 16:34, before the build: law L12's tick was corrected and a test added
(test 15 of `b024.rs`, merged in pen-a2 0268e8d), so the engine now has 235 passing and
the known failure. With this build's nine: **244 pass and the one known failure.** The
branch is cut from pen-a2 at or after 0268e8d.)*

*(Added 5 Dec, 17:49, before the build: for test 5 the program of build B024 is the one
with the corrected tick, `fe-b024c.exe` in the same folder (built from pen-a2 0268e8d),
not `fe-b024.exe`, whose tick is the one that was corrected.)*

## What to hand back (numbers, not readings)

1. The commit on your branch.
2. The full suite: passed, failed, the names of the failing tests, the log's path.
3. Each of the nine tests: pass or fail. For test 4 the engine's lines beside the
   print's where they differ; for test 8 the figures it reports.
4. The program at `D:/Work/Delpat/builds/tmp/b026/fe-b026.exe`.
5. Every place where you were unsure what the law asks, with what you did.
6. What you did not do. Never "works" for something not run.
