# Build plan B018: the recorder counts the living and the wasted; then run E022

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E022
(`docs/experiments/E022-the-criteria-with-the-hand-made-unit.md`): read that first. Where
the code cannot follow this plan, or a choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types in
the engine's library (the command `fe observe` may print a quotient as two whole numbers,
never as a float); the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/` or `gpu/`. **No law changes and nothing in the step
changes:** every saved byte and fingerprint is as before, and the recorder still never
writes to the world. Every earlier test passes as before, except a test that fixes the
exact list of columns of `totals.tsv` or the exact text of `fe observe`: change only that
expectation and say which test. `cargo test` stops at the first failing file and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. Every file the
recorder writes is the same byte for byte on any number of threads.

## Part 1: living pieces in the recorder (`engine/src/record.rs`)

A piece is **living** when its built matter (A plus B plus C) is over `LIVING =
1_000_000_000`, the same line `fe units` uses. Make it one public constant and use it in
both places.

- `totals.tsv` gains two columns at the end: `living` (the number of living pieces) and
  `built_living` (the built matter of the living pieces, all three elements together).
- At every record after the first, the recorder compares with the record before:
  - a piece (by its number) that was living at the record before and is in the world and
    not living now: a line in `events.tsv`
    `waste<TAB>STEP<TAB>NUMBER<TAB>X<TAB>Y<TAB>AGE<TAB>BUILT`;
  - a piece that was in the world and not living at the record before and is living now:
    `regain<TAB>STEP<TAB>NUMBER<TAB>X<TAB>Y<TAB>AGE<TAB>BUILT`.
  `STEP` is the step of this record, `X` and `Y` the piece's centre as the `remove` line
  gives them, `AGE` the step minus the step the piece was made (as the `remove` line's
  age), `BUILT` its built matter now. A piece made since the record before is compared
  from its first record on. A piece removed since the record before gets no `waste` line
  (its `remove` line is there already). These lines are written after the engine's own
  events of the same stretch, in order of piece number, and count toward the cap on event
  lines.
- `depth.tsv` gains one column at the end, `living`: the living pieces of the band.

**Added 5 Dec 2026 by the lead, after reading commit 62ffa93 and before any run of E022
(the lead's omission, not the builder's).** Law L10 gives a new piece the lowest free
number, so a number can pass from a removed piece to a daughter between two records. The
comparison "by its number" would then compare two different pieces and write a `regain`
line for a daughter that took a wasted piece's number. A piece is the same piece only when
its number **and the step it was made** are both the same as at the record before; a piece
whose number is in the record before with another step of making is a new piece and gets
no line at its first record. Test 6: the cases `mixed_free` and `late_kill` recorded every
10 steps: no `waste` or `regain` line names a number that has a `remove` line in the same
stretch of steps; say how many such lines commit 62ffa93 wrote for the two cases.

## Part 2: `fe observe`

After what it prints now, and without changing those lines:

- `living at ten records from first to last: ...` (as the line for pieces).
- For each quarter of the record (four equal stretches of steps; say the steps):
  `quarter Q steps A to B: divisions D wastes W regains R removals V; at its end pieces P
  living L built_living M; median age at division G; median age at waste H`
  (the age at division is the step of the `divide` line minus the step its parent was
  made, from `lineage.tsv`; print `-` where there is none).
- With `--life-from STEP`: over the records from that step to the last,
  `life from STEP: steps S, mean living N (sum of living over those records / number of
  records, as two whole numbers and their whole quotient), wastes W, regains R, removals V;
  mean life = mean living × S / W = X steps` (whole-number quotient; `no waste` when W is
  0).
- `store of the middle living piece, rows 0 to 15 and rows 16 to 47, at the last save:`
  for each of the two ranges the number of living pieces there and the median of
  `store × 1024 / built` (so 4,096 is a full store).

## Tests (`engine/tests/b018.rs`)

1. A world from `fe new-world` (504 by 504, 16 units, seed 1, rows 4 to 60, the constants
   of scale 3, `tds` 0), 3,000 steps recorded every 100 on 1 thread and on 6: every file of
   the two records is the same byte for byte; the saves equal those of the same run
   without the recorder.
2. In that record, at every line of `totals.tsv`: `living` is at most `pieces`, and at the
   saved steps `living` equals what `fe units` counts in the save.
3. A world of 24 by 24 cells with one unit (`--rows 8,16`, no flow, `--divide-at 0`), no
   light (`--light 0`) and `--kd 8192`, run 60,000 steps: it wastes. There is exactly one
   `waste` line for it, at the first record at which its built matter is at or under
   `LIVING`; `living` is 1 before that record and 0 from it on. If it has not wasted by
   60,000 steps, stop and report its built matter at every 10,000 steps.
4. For the record of test 1 and for test 3's: no piece is made not living, and pieces at
   the end minus living at the end equals wastes minus regains minus the removals of
   pieces whose last line before their `remove` was a `waste`.
5. `fe observe` on test 1's record prints every new line, and with `--life-from 2000` the
   life line; the old lines are unchanged (compare with the output of the program before
   your change, saved first).

## Then run E022

Exactly as its file lists, all records under `D:/Work/Delpat/builds/tmp/e022/` (never on
C:). World E for every run: 504 by 504 cells, `--flow 252,256,16,17,4`, `--tds 0 --t0
64000000000 --ks 48 --kt 6 --kl 3 --light 12000000000 --dissolved 3000000000`, no
`--scatter`. Four values of `--kd`: 144, 576, 2304, 4608.

- **Part 1** for each `--kd`, seeds 1 and 2: `--units 64 --rows 4,500 --divide-at 0`,
  4,000 steps, record every 100, save every 2,000. Eight runs of about two minutes.
- **Part 2** for each `--kd`, seed 1: `--units 16 --rows 4,60 --divide-at 315000000000`,
  84,000 steps, record every 100, save every 7,000. Four long runs; run them one at a time,
  on 4 threads, in the order 2304, 4608, 576, 144. If a run stops on a limit (pieces), keep
  what it wrote and report the step and the limit; do not change the limit.
- The checks of E022 that need extra runs (its check 2).

Before each run look at what else runs (`tasklist`): at most two heavy jobs on this PC
across all sessions; a card builder may be running one. Say for each timing whether the
machine was quiet.

Give the lead numbers, not readings. For every run, as files, by path: `fe observe` (with
`--life-from 70000` for part 2) and `fe units` for each save. Then these tables in the
report:

- Part 1, each `--kd` and seed, by band of 32 rows of the unit's centre at step 0: number of
  units; least, middle and greatest of built matter at step 4,000 over step 2,000; and the
  same three for step 2,000 over step 0.
- Part 2, each `--kd`: `pieces`, `living` and `built_living` at steps 0, 14,000, 28,000,
  42,000, 56,000, 70,000, 77,000 and 84,000; the four quarter lines; the life line; the
  store line; divisions refused; the share of built matter held by pieces that are not
  living, at the end.
- Checks 1 to 3 of E022, each pass or fail with the figure. Check 4 and the five criteria
  are the lead's to read: give the figures only.

When the lead has read them the lead deletes the folder; do not delete it yourself.

## Git

`git fetch origin`, then `git switch -c engine-1g-living origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1g-living`. Never push to `main` or `pen-a2`. Never use
`git stash`.

## Report back, in under 300 words plus the tables

Branch and last commit; pass and fail counts of the tests; the tables; the paths; anything
not done or done differently.
