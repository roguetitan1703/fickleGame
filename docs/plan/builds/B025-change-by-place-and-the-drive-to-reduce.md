# Build plan B025: `fe change` by place, and the drive to reduce

For a builder. The lead's plan, 5 Dec 2026. A small addition to the engine's command
`fe change` (build B020), for experiment E031. No law changes. Every choice is made here.
Where the code cannot follow this plan, or a choice is missing, stop and report; do not
guess.

## Rules

Work inside `engine/` only. Standard library only; no `unsafe`; no floating-point types in
the engine's library; the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/`. `cargo test` stops at the first failing file and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. The count
before this build is 215 passing and that one failure.

**Machine.** Your brief names a file and a line to wait for before any `cargo` job; look
once every five minutes and do not look at the process list instead. After it, one `cargo`
job at a time. Temp files only under `D:/Work/Delpat/builds/tmp/b025/` (never on C:), with
`CARGO_TARGET_DIR` set there; you delete what you make there when done, except the program
named at the end.

Branch `engine-1n-change-by-place`, cut from the lead's branch `pen-a2` as it stands in
the lead's worktree (`D:/Work/games/fickleGame/.claude/worktrees/agent-acf5103d36a9a52e5`;
the commit is in your brief), in your own worktree `.claude/worktrees/b025`.

## What is added

`fe change --in A --out B --every K --phase P` lists every K-th living piece, from the
P-th, in the order of the pieces, and sets the given levels on the listed ones
(`engine/src/cases.rs`, `change`). Two things are added; with neither given, the command
and its output are byte for byte what they are now.

1. **`--red a,b,c`**: the listed pieces' three drives to reduce (elements A, B, C) become
   `a`, `b`, `c`, each 0 to 1,024, checked and refused as `--syn` is. It sits beside
   `--syn` in the levels.
2. **`--cols l,h[,l,h...]`**: one or more pairs of whole numbers, each pair a range of
   columns of cells `l` to `h`, both ends included, `0 <= l <= h < width`. Only living
   pieces whose column (`x / CELL`, as the command prints it) lies in one of the ranges
   are counted and listed: the count that `--every` and `--phase` work on runs over those
   pieces only, in the order of the pieces. The last line of the output becomes `changed N
   of M living in the columns given (L living in all)`. An odd number of values, a range
   outside the world or `l > h` is refused with a plain message and no file.

3. **`fe units` shows the drives to reduce** (added by the lead on 5 Dec, after the
   builder had started): three columns at the end of each line, after `ay`, named
   `red_a`, `red_b`, `red_c` in the header. The first 21 columns stay as they are, in
   their places.

`--cols` with no level at all (the listed pieces are printed and nothing is changed) is
allowed, as `--every` with no level is now if it is; if it is not now, leave that as it is
and say so.

## Tests (`engine/tests/b025.rs`)

Use the small settled world `engine/tests/b020.rs` uses for `change`.

1. **Nothing changed by default.** `change` with `--every 8 --phase 0 --syn` as a test of
   `b020.rs` calls it gives the same text and the same world as before this build (take
   the world's fingerprint with the untouched program first and write it into the test).
2. **`--red`.** After `--every 2 --phase 1 --red 140,141,142`: every listed piece holds
   those three drives to reduce, no other piece's drives changed, and nothing else in the
   world changed (compare every other field of every piece, and the cells). The text
   `fe units` prints for that world has 24 columns, the last three `140`, `141`, `142`
   for the listed pieces and the unchanged drives for the others, and its first 21
   columns equal what the untouched program prints for the same file.
3. **`--cols`.** With one range and with two ranges: the listed pieces are exactly every
   K-th, from the P-th, of the living pieces whose column is in a range, in the order of
   the pieces (work the list out in the test from the world itself); the last line gives
   the three counts.
4. **`--red` and `--syn` and `--cols` together** change exactly the listed pieces in both
   sets of drives.
5. **Refusals.** `--red` with a value of 1,025 or with two values; `--cols` with three
   values, with `l > h`, with `h` equal to the width: each writes no file.

## What to hand back

The commit; the files changed; the count of passing tests and the names of any failing
(expected: 220 passing and the one known failure); the built program copied to
`D:/Work/Delpat/builds/tmp/b025/fe-b025.exe`; anything not done. Under 150 words.
