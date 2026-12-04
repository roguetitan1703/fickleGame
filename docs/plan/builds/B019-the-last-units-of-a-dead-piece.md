# Build plan B019: the last units of a dead piece (a correction to law L5, part (b))

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E024
(`docs/experiments/E024-the-last-units-of-a-dead-piece.md`): read that first, then law L5
part (b) in `docs/spec/laws.md` with its note "Corrected 5 Dec 2026". Where the code cannot
follow this plan, or a choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types in
the engine's library; the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/` or `gpu/`: the card's program keeps the old arithmetic
until the lead orders its change, so **this branch is not merged by you and the card's
checks are not run on it**. `cargo test` stops at the first failing file and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. At most two heavy
jobs run on this machine across all sessions: before a build, a test run or a long run,
look at what `cargo`, `rustc`, `fe` and `fg` processes are running, and wait if there are
two. Temp files only under `D:/Work/Delpat/builds/tmp/e024/` (never on C:); you delete
what you make there except the run folders and logs the report names.

Branch `engine-1h-last-units`, cut from `origin/pen-a2`.

## Part 1: the one change (`engine/src/chem.rs`)

In the decay of built matter (law L5 part (b)), the line

`dec[k] = q.min(b[k] >> 3);`

becomes: `q` held to `b[k] >> 3`, or to 1 where `b[k]` is from 1 to 7 (and to 0 where
`b[k]` is 0). Nothing else in the step changes: the draw, the rate, breaking down by the
piece's own action (which keeps `b[k] >> 3`), the order of the parts, law L10's rule that
a piece with no built matter is removed.

## Part 2: tests (`engine/tests/e024.rs`, and the earlier files only as said)

1. **The limit.** For one piece holding 1, 3, 7, 8, 9 and 100 units of one element and
   none of the others, with no usable energy, run until that element is 0 or 200,000 steps
   have passed: it reaches 0 in every case; it never falls by more than 1 in a step while
   under 8; the three accounts of law L5 hold at every step; no amount is negative.
2. **`dead_small` goes and is removed.** The case `dead_small` (the world of `fe case
   dead_small`, with law L10 on as in `fe run`): the built matter after 10,000 and 30,000
   steps, and the step at which each element first reaches 0, are the figures in E024's
   check 2. The piece is removed in the step after its last unit goes, and the world then
   holds no piece; all the matter it held is in the water as reduced forms (account 1).
   If the case's world runs without law L10, add a test world that is the same with it on,
   and say so.
3. **Earlier tests.** Every earlier test passes as before, except a test that fixes a
   figure of a world in which an element of a piece falls under 8 units. The lead expects
   exactly one: `e13_check5_dead_small` (7, 9 and 8 after 10,000 steps). Change only the
   expected figures of such a test, to what the engine now gives, and **list every one in
   the report with the old and the new figures**; the lead checks each against his own
   program before the branch is merged. If a test changes that holds no piece under 8
   units of an element, stop and report.
4. **Repeatable.** E024's world (below), its first 4,000 steps on 1 and 6 threads: the
   same saved bytes and the same recorder files.

## Part 3: the runs of E024

Build the program once and keep a copy as `D:/Work/Delpat/builds/tmp/e024/fe-run.exe`.

- `fe case NAME --steps N` for the nine cases of law L7 at 1, 30 and 700 steps, and
  `dead_small` also at 10,000 and 30,000: save each output as
  `D:/Work/Delpat/builds/tmp/e024/case-NAME-N.txt`. The lead compares them with his program.
- The world of E022's part 2 at the rate 4608, seed 1, exactly as
  `D:/Work/Delpat/builds/tmp/e022/world.sh` and `p2.sh` made and ran it (84,000 steps, a
  record every 100, a save every 7,000, 4 threads, `fe observe --life-from 70000`,
  `fe units` on every save), into `D:/Work/Delpat/builds/tmp/e024/p2-kd4608-s1/`. Give the
  seconds the run took.
- The same at the rate 2304 into `p2-kd2304-s1/`.

## Report (under 300 words, numbers, no interpretation)

The commit; the files changed; the full test count; each changed expectation with old and
new figures; test 2's figures; for each of the two worlds: seconds, pieces, living,
removals and the living matter at steps 70,000, 77,000 and 84,000, the `life from` line,
whether check 3 of E022 holds (`check3.py` in the e022 folder may be copied and used),
the number of pieces not living at the end and the least, middle and greatest of their
built matter; anything done differently; what is left in the temp folder.
