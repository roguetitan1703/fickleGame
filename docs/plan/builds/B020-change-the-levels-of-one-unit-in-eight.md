# Build plan B020: change the levels of some living units in a saved world

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E026 (the three too-easy
ways of living, measured by invasion). It changes no law and nothing in the step: one new
command and four more columns in a table. Where the code cannot follow this plan, or a
choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types in
the engine's library; the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/` or `gpu/`. `cargo test` stops at the first failing file
and `e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. At most two
heavy jobs run on this machine across all sessions: before a build or a test run, look at
what `cargo`, `rustc`, `fe` and `fg` processes are running, and wait if there are two.
Temp files only under `D:/Work/Delpat/builds/tmp/b020/` (never on C:), with
`CARGO_TARGET_DIR` set there; you delete what you make there when done.

Branch `engine-1i-change-levels`, cut from the branch the lead names when he starts you
(it holds build B019).

## Part 1: `fe change` (`engine/src/bin/fe.rs`, the work in `engine/src/cases.rs`)

`fe change --in FILE --out FILE --every K --phase P [--sw N] [--perm F,B] [--syn A,B,C]`

- Loads the world. Takes the pieces that are living by the recorder's own line (built
  matter over `record::LIVING`), in the world's order of pieces. Counting those from 0,
  each one whose count `c` has `c % K == P` is **changed**; no other piece is touched.
- A changed piece gets each level that is given: `--sw N` sets `mk.sw` (1 to 4,096, as `add_made` holds it);
  `--perm F,B` sets `mk.perm` (each 0 to 1,024; the law holds permeability to at least 64
  and to what the surface can do, as for any piece); `--syn A,B,C` sets `chem.syn` (each 0
  to 1,024). A level not given is left as it is. With no level given, nothing in the world
  changes and the file written is byte for byte the file read.
- Nothing else changes: no matter, no energy, no position, no number, no step, no draw.
  The three accounts of law L5 are the same before and after.
- Prints one line for each changed piece, tab-separated: `number`, `made` (the step the
  piece was made, `mk.born`), `row`, `col`; then a last line `changed N of M living`.
- Errors, each with a plain message and no file written: `K` under 1; `P` not under `K`;
  a level outside its range; a world without law L9 (`MAKEUP` off).

## Part 2: four more columns in `fe units` (`cases::units_table`)

After the present columns, in this order: `made` (`mk.born`), `sw`, `perm_f`, `perm_b`,
`syn_a`, `syn_b`, `syn_c`. The present columns keep their places and the last line is
unchanged. A world whose pieces have no make-up prints 0 in the new columns.

## Part 3: tests (`engine/tests/b020.rs`)

1. **Only what is asked changes.** A world of `fe new-world` with 16 units, run 3,000
   steps. `change` with `K = 8`, `P = 3`, `--sw 2048`: exactly the living pieces with
   count 3 and 11 have `sw` 2,048; every other field of every piece, every cell, the step
   and the accounts are equal to the world before.
2. **No level, no change.** The same with no level given: saved bytes equal.
3. **Each level.** `--perm 64,64` and `--syn 64,64,256`, each alone and all three
   together: the fields are set on the changed pieces only.
4. **Daughters carry the levels.** After `--sw 2048 --perm 64,64 --syn 64,64,256` on
   `K = 2`, `P = 0`, run until at least one changed piece has divided (at most 6,000
   steps): both daughters of a changed piece have the three levels; both daughters of an
   unchanged piece have the old ones. If a level is not carried to a daughter, **stop and
   report**: that is a finding about law L10, not something to mend here.
5. **The step still runs and the accounts hold** for 2,000 steps after a change of all
   three levels; the same saved bytes on 1 and 6 threads.
6. **The errors** of part 1.
7. **`fe units`**: the new columns for a changed and an unchanged piece; the old columns
   as before.
8. Every earlier test as before.

## Report (under 200 words, numbers, no interpretation)

The commit; the files changed; the full test count; test 4's figures (how many changed
and unchanged pieces divided, and what the daughters held); anything done differently.
