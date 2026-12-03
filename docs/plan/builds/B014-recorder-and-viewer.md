# Build plan B014: the recorder and the first viewer

For a builder. The lead's plan, owed since check 3 and written at check 4 (4 Dec 2026). It
serves the plan's step 1 ("a recorder: events, measures over time and by place; a viewer") and
the rule that the lead must be able to see what happened in a world without watching a screen.
Where the code cannot follow this plan, or a choice is missing, stop and report; do not guess.

**This build starts after build B013 (make-up and division) is merged into `pen-a2`,** because
its events are divisions and removals.

## What it is for

Until now a law is checked by comparing a small world with the lead's own program. A world of a
hundred thousand living units cannot be checked that way. The lead needs, from files alone:

1. whether every account still holds, and every limit counter;
2. how much there is of everything, over time;
3. where it is, by depth;
4. what the pieces are like, as distributions and not one by one;
5. what happened: who divided, who ended, where and when;
6. who descends from whom;
7. a picture of the world at any recorded step;
8. a short report that says what changed, what cycles, and what broke an expectation written
   before the run.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; the GNU toolchain; `--offline`.
Do not edit `docs/` or `gpu/`. **The recorder reads the world and never writes to it: a run's
saved bytes and fingerprint are the same with the recorder on and off, on any number of
threads.** Every file the recorder writes is the same, byte for byte, on any number of threads.
Whole numbers only in every file, except where a line is marked as a rate for reading.

## What is recorded

`fe run ... --record DIR --every N` (N steps between records; default 100) writes into `DIR`:

- `run.txt`: the engine's version, the world's size, processes, constants, seed, `N`.
- `totals.tsv`: one line each record. Step; for each element its amount dissolved oxidised,
  dissolved reduced, in pools oxidised, in pools reduced, built; oxidant in water and in
  pools; usable energy; heat held; light entered and left, heat left, since the start; pieces;
  pieces with usable energy above an eighth of their store; divisions, removals and refusals
  since the start; every limit counter the engine keeps; and the three accounts of law L5 as
  three numbers that must never change.
- `depth.tsv`: one line for each record and each of 32 equal bands of depth. Light arriving at
  the top of the band in each waveband; heat held; each dissolved species; pieces whose centre
  is in the band; their built matter by element; the energy they captured in the last step;
  divisions and removals in the band since the last record.
- `pieces.tsv`: one line for each record and each of these quantities, as counts of pieces in
  32 fixed bins: built matter in all (bins by powers of two); share of A, of B, of C; usable
  energy as a share of the store; rate of self-digestion; radius; weight (sign and powers of
  two); age in steps since division (powers of two).
- `events.tsv`: one line for each division (step, parent's number, back daughter's number,
  centre, built matter of each daughter), each removal (step, number, centre, age) and each
  refusal. If a run would write more than 10 million lines the file stops and `run.txt` says
  so; the counts in `totals.tsv` stay exact.
- `lineage.tsv`: for each piece ever made: its number, the step it was made, the number of
  its parent and the step its parent was made (a number is used again after a removal, so a
  piece is named by number and step made).
- A full save of the world every `--save-every M` steps (the engine's own save).

A piece gains one saved number for this: the step it was made.

## What reads it

- `fe observe DIR` prints a report of at most 60 lines: for every column of `totals.tsv` its
  first, least, greatest and last value and the step of each; whether the three accounts ever
  changed (and the first step if so); every limit counter that rose; the number of pieces over
  time as ten values; the time for the pieces to double and to halve wherever either happened;
  for any column that rose and fell at least three times, the mean number of steps between its
  peaks; the band of depth holding the most pieces at the first, middle and last record; the
  median of each distribution of `pieces.tsv` at the first, middle and last record.
- `fe observe DIR --expect FILE` reads lines of the form `column  at STEP  <  VALUE` (also `>`
  and `=`, and `at end`) written before the run, and prints each with MET or NOT MET and the
  value found. It exits with an error if any is not met.
- `fe picture DIR --step S --show WHAT --out FILE.bmp` writes a picture from the save nearest
  step `S`: one pixel for a cell, the water shaded by `WHAT` (one dissolved species, heat, or
  light), pieces drawn as discs coloured by the shares of A, B and C in their built matter
  (red, green, blue), dimmed by how empty their store is. The colours are a first choice by
  the lead and will be changed by the lead after seeing them.

## Tests (`engine/tests/b014.rs`)

1. A run of `growing` (law L10) for 2,000 steps with and without `--record`: the same saved
   bytes.
2. The same recorded on 1, 6 and 12 threads: every file the same, byte for byte.
3. In every line of `totals.tsv` the three accounts equal their first value, and the number of
   pieces equals the count from the save at the same step.
4. The sums over bands in `depth.tsv` equal the totals; the sum of each distribution equals
   the number of pieces.
5. `events.tsv` of `again` (law L10) holds 31 divisions, and `lineage.tsv` 32 pieces whose
   parents lead back to piece 0.
6. `fe observe --expect` with one line that holds and one that does not: MET, NOT MET, and
   an error exit.
7. `fe picture` writes a file of the right size for a world of 64 by 48 cells.

## Measured

100,000 pieces with every law on, 300 steps, `--every 100` and `--every 10`: steps per second
on 6 threads with and without the recorder; the size of each file.

**The lead's prediction, written before the build:** recording every 100 steps costs under 2%
of the run and every 10 steps under 15%; a record of a full world is under 100 kilobytes. A
lower bound for the cost, as the lead's have been.

## Git

`git fetch origin`, then `git switch -c engine-1c-recorder origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1c-recorder`. Never push to `main` or `pen-a2`. Never use
`git stash`.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions.

## Report back, in under 250 words, numbers only

Branch and last commit; pass and fail counts; the six fingerprints; the cost figures and file
sizes; one `fe observe` report pasted for `growing`; anything not done.

---

## Result, 4 Dec 2026 (branch `engine-1c-recorder`, e127dc5; merged)

The builder's run and the lead's own run on the merged code agree.

- **Tests: 7 of 7 pass.** Every earlier test is as before (148 pass; the one failing clause of
  E017 is unchanged). The six fingerprints are unchanged.
- **The lead's own check:** the case `growing` of law L10 recorded for 2,000 steps on 1 and on
  6 threads gives the same five files, byte for byte. `events.tsv` holds the one division, at
  step 1,052. `fe observe` reports from the files alone: the accounts never changed; no limit
  counter rose; the pieces went from 1 to 2 at the record of step 1,100; no column cycled.
- **Sizes** for that run, 21 records: totals 7.6 kB, depth 75.6 kB, pieces 14.4 kB, events and
  lineage under 100 bytes, a save 38 kB.
- **Cost: not measured,** by the lead's order. The prediction is open; the timing is ordered
  with the others (branch `engine-1c-timing`).

Differences from the plan, accepted by the lead: the accounts are five columns (three
elements, oxidant less reduced matter, energy), not three; the front daughter keeps its
parent's step of making and only the back daughter is a new line of `lineage.tsv`; a case is
recorded with `fe case NAME --law N --record DIR`.

Not yet looked at by the lead: a picture from `fe picture`.

**Cost, measured by the lead 4 Dec on a quiet machine** (full world, 4,000 pieces, every law,
6 threads): a record every 100 steps costs 2% of the run and every 10 steps 5% (9.6 and 9.2
steps a second against 9.8). The prediction (under 2% and under 15%) holds, the first at its
edge. Table in E014.
