# Build plan B022: the direction of the first units, and the axis in `fe units`

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E029 (does the direction
the units point decide who breeds). It changes no law and nothing in the step: one more
switch on a command and two more columns in a table. Where the code cannot follow this
plan, or a choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types in
the engine's library; the GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release
--offline`). Do not edit `docs/` or `gpu/`, and do not touch `engine/src/record.rs`
(another builder is working in it). `cargo test` stops at the first failing file and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`. At most two
heavy jobs run on this machine across all sessions: before a build or a test run, list
the running processes whose names begin with `cargo`, `rustc`, `fe` or `fg`; if two
separate jobs are running (a run of `fe-b021.exe` is one; `fg-r.exe` is one; a `cargo` or
`rustc` of another worktree is one), wait five minutes and look again. Writing code needs
no slot. Temp files only under `D:/Work/Delpat/builds/tmp/b022/` (never on C:), with
`CARGO_TARGET_DIR` set there; you delete what you make there when done, except the
program named below.

Branch `engine-1k-first-axis`, cut from `origin/pen-a2`, in your own worktree
(`.claude/worktrees/b022`).

## Part 1: `fe new-world --axis WAY`

`WAY` is one of `up`, `down`, `left`, `right`, `mixed`. With `Q` the scale of an axis
(2 to the power 30) and rows counted downward, the axis `(ax, ay)` given to each first
unit is:

| `WAY` | `(ax, ay)` |
|---|---|
| `up` (and when `--axis` is not given) | `(0, -Q)` |
| `right` | `(Q, 0)` |
| `down` | `(0, Q)` |
| `left` | `(-Q, 0)` |
| `mixed` | unit `n` (its number, from 0): `up`, `right`, `down`, `left` for `n mod 4` = 0, 1, 2, 3 |

Nothing else about the command changes. The places of the units are drawn exactly as now
and before any axis is set, so they do not depend on `WAY`. The world made with no
`--axis`, and with `--axis up`, is byte for byte the world made today. Any other value is
an error with a plain message, and no file is written. `NewWorld` gains one field for
this; its default is `up`. The line `fe new-world` prints gains the way at its end only
when `--axis` is given.

## Part 2: two more columns in `fe units`

After the present 19 columns, in this order: `ax`, `ay` (the piece's axis as it is held).
The present columns keep their places and the last line is unchanged.

## Part 3: tests (`engine/tests/b022.rs`)

A small world for all of them: the one `engine/tests/b021.rs` makes in its `np()` (128
cells wide, flow `64,64,48,17,4`), with 16 units and seed 1 unless a test says otherwise;
if no division happens within 3,000 steps there, lower `divide_at` until at least four
do, and say what you chose.

1. **Nothing changed by default.** The file made with no `--axis` equals the file made
   with `--axis up` byte for byte, for seeds 1 and 2.
2. **Each way.** For `up`, `right`, `down`, `left`: every first unit has that axis in
   `fe units`. For `mixed`: unit `n` has the axis of `n mod 4` as in the table.
3. **Places do not depend on the way.** For seed 1 the rows and columns of the 16 units
   are the same in all five worlds, and every column of `fe units` but `ax`, `ay` is the
   same.
4. **Daughters keep the axis and lie along it.** Run the `right` world 3,000 steps with
   events on. Every piece has axis `(Q, 0)` at the end. For the first division in the
   record: at the step after it, the back daughter's centre is to the left of the front
   daughter's (compare across the world's edge by the shorter way) and their rows differ
   by less than one cell. The same in the `down` world: the back daughter's centre is
   above the front daughter's and their columns differ by less than one cell.
5. **A wrong value.** `--axis sideways` is an error and writes no file.
6. **The columns.** The heading of `fe units` has 21 names ending `bonds`, `ax`, `ay`.

Update the older tests that count the columns of `fe units` (as B021 did for B017 and
B020), changing only the counts.

## Part 4: one run outside the tests, reported

With the program built, make world C's start file for seeds 1 and 2 with `--axis up`:

`--width 504 --depth 504 --flow 126,256,17,17,4 --tds 0 --t0 64000000000 --ks 48 --kt 6
--kl 3 --light 12000000000 --dissolved 3000000000 --kd 2304 --seed S --units 16 --rows
4,60 --divide-at 315000000000`

and compare each byte for byte (`cmp`) with
`D:/Work/Delpat/builds/tmp/fickle-lead/e027/C/start.fkw` (seed 1) and
`.../e027/C2/start.fkw` (seed 2). Read those two files only; change nothing in that
folder.

## What to leave behind

The branch pushed. The release program copied to
`D:/Work/Delpat/builds/tmp/b022/fe-b022.exe`.

## What to report (under 200 words, numbers only)

The commit; the files changed; each of the six tests with pass or fail; the whole test
run's counts (the lead expects the 200 that pass today plus the new ones, and the one
known failure); the `--divide-at` chosen; the two `cmp` results; anything not done.
