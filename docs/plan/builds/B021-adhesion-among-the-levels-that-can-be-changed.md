# Build plan B021: adhesion among the levels `fe change` can give, and bonds in `fe units`

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E028 (does a line whose
units stick together hold the place where the surface water parts). It changes no law and
nothing in the step: one more switch on a command and three more columns in a table.
Where the code cannot follow this plan, or a choice is missing, stop and report; do not
guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types in
the engine's library; the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/` or `gpu/`, and do not touch `engine/src/record.rs`
(another builder is working in it). `cargo test` stops at the first failing file and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. At most two
heavy jobs run on this machine across all sessions: before a build or a test run, look at
what `cargo`, `rustc`, `fe`, `fe-b020` and `fg` processes are running, and wait if there
are two. Temp files only under `D:/Work/Delpat/builds/tmp/b021/` (never on C:), with
`CARGO_TARGET_DIR` set there; you delete what you make there when done, except the
program named below.

Branch `engine-1j-adhesion-level`, cut from `origin/pen-a2`, in your own worktree.

## Part 1: `fe change --adh F,B`

`fe change` (build B020) gains `--adh F,B`: the changed pieces get `mk.adh = [F, B]`, each
from 0 to 1,024. Everything else about the command is as it is: which pieces are changed,
what is printed, that nothing else in the world changes, that with no level given the
file written equals the file read. A value outside the range is an error with a plain
message and no file written.

## Part 2: three more columns in `fe units`

After the present 16 columns, in this order: `adh_f`, `adh_b` (`mk.adh`), and `bonds` (the
number of bonds of law L3 the piece is in at this step). The present columns keep their
places and the last line is unchanged. A world whose pieces have no make-up prints 0 in
`adh_f` and `adh_b`.

## Part 3: tests (`engine/tests/b021.rs`)

1. **Only what is asked changes.** As test 1 of build B020, with `--adh 1024,1024` on
   `K = 8`, `P = 3`: exactly those pieces have the adhesion; every other field of every
   piece, every cell, the step, the bonds and the accounts are equal to the world before.
2. **With the other levels.** `--adh 512,0` together with `--sw 2048`: both are set on the
   changed pieces only.
3. **Daughters carry it and stay joined.** After `--adh 1024,1024` on `K = 2`, `P = 0`,
   run until at least one changed piece has divided (at most 6,000 steps): both daughters
   of a changed piece have the adhesion, and at the step after the division the two are
   joined by a bond. Both daughters of an unchanged piece have adhesion 0 and no bond. If
   daughters of a changed piece are not joined, **stop and report**: that is a finding
   about laws L3 and L10, not something to mend here.
4. **A changed and an unchanged piece that touch do not bond** (law L3: both facing halves
   must have adhesion above 0): in the world of test 3 at its end, no bond has an
   unchanged piece at either end.
5. **The step still runs and the accounts hold** for 2,000 steps after the change; the
   same saved bytes on 1 and 6 threads.
6. **The error** of part 1.
7. **`fe units`**: the three new columns for a changed piece with a bond, a changed piece
   without one and an unchanged piece; the old columns as before.
8. Every earlier test as before, except those that fix the number of columns of
   `fe units` (16 becomes 19); list each one you change.

## Also

Leave the built program at `D:/Work/Delpat/builds/tmp/b021/fe-b021.exe` for the lead's
runs.

## Report (under 200 words, numbers, no interpretation)

The commit; the files changed; the full test count; test 3's figures (how many changed and
unchanged pieces divided, what the daughters held, how many bonds); the tests of part 3,
item 8, that you changed; anything done differently.
