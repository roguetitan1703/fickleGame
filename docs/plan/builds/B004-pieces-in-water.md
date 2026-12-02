# Build plan B004: pieces of matter in water (law L2)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves experiment
`docs/experiments/E004-pieces-of-matter-in-water.md`. Read, in this order: that file; law L2 in
`docs/spec/laws.md`; `docs/spec/worked/L2.py` (the lead's reference: the law and the test worlds
in Python); then the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating-point numbers except to print a timing; the GNU toolchain; `--offline`; check for heavy
jobs before building. Do not edit `engine/tests/e001.rs`, `engine/tests/e002.rs`,
`engine/KNOWN-HASHES.txt`, or anything in `docs/` or `gpu/`.

**The law is `laws.md`, and `L2.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, every division rounded toward zero (Rust's `/` on `i64`), the same
square root (the exact floor of the root). Where `L2.py` and `laws.md` differ, stop and report.
You choose the data layout and how neighbours are found. You do not change a formula or a
constant.

## Changes

### `engine/src/pieces.rs` (new)

- `pub struct Piece { pub n: u64, pub x: i64, pub y: i64, pub r: i64, pub w: i64, pub s: i64,
  pub ux: i64, pub uy: i64, pub qx: i64, pub qy: i64 }`.
- Constants: `CELL = 65536`, `ONE = 1024`, `M = 4096`, `CONTACT = 256`.
- `pub fn isqrt(v: u64) -> u64`: exact floor of the square root, integers only.
- The step for all pieces, reading the old pieces and writing new ones, split over threads by
  ranges of pieces. For a piece `i`, compute everything from `i`'s side: for each neighbour `j`
  the cover `c_ij` and the force on `i`. Rounding toward zero makes the force on `i` from `j` the
  exact opposite of the force on `j` from `i`, so no shared sums are needed. For coincident
  centres the sign is defined for the lower-numbered piece as in `L2.py` (`rnd(seed, step, lower
  n, higher n) & 1`), and the higher-numbered piece gets the opposite.
- Finding neighbours: your choice (a uniform grid of buckets is expected). It must find every pair
  with `|dx| <= R + h` and `|dy| <= R + h`, across the wrap, and the result must not depend on
  the order in which neighbours are visited (all sums are integer sums, so it will not).

### `engine/src/world.rs`

- `World` gains `pub pieces: Vec<Piece>`, `pub cut_short: u64` (moves cut short so far; not
  saved, not fingerprinted) and `pub contact: i64` (default `CONTACT`; not saved, not
  fingerprinted; changed only by the control test).
- `pub const MOVE: u32 = 2;` `World::new` sets `processes = SPREAD | MOVE`.
- `pub fn add_piece(&mut self, x: i64, y: i64, r: i64, w: i64, s: i64) -> Result<u64, String>`:
  refuses `r` outside 4,096 to 1,048,576, `|w|` above 2 to the power 40, `s` outside 1 to 1,024,
  `x` outside the world's width, `y` outside 0 to the floor. The number is the count of pieces so
  far.
- `advance(threads)`: spreading exactly as now (if `SPREAD`), then the pieces' step (if `MOVE`),
  then `step += 1`. `advance_reference` does the same for pieces.
- Also `pub fn contact_sums(&self) -> (i64, i64, i64)`: the sum over pieces of the contact forces
  along `x`, along `y`, and the sum of wall pushes along `y`, for the present state; and
  `pub fn overlap_energy(&self) -> i128` and `pub fn deepest_overlap(&self) -> i64` as `L2.py`
  computes them. These are for tests and may be slow.

### `engine/src/save.rs`, `engine/src/hash.rs`

After the existing bytes, **only if there is at least one piece**: the four bytes `PCS1`, the
count as `u64`, then each piece in order of `n`: `n` as `u64`, then `x, y, r, w, s, ux, uy, qx,
qy` as `i64`, all little-endian. A world with no pieces gives exactly the bytes it gives now.

### `engine/src/cases.rs` (new) and `engine/src/bin/fe.rs`

`cases.rs` builds the worlds of `L2.py` by name, exactly: `case1`, `case2`, `case3`,
`case4_side`, `case4_vertical`, `case5`, `case6` (seed 3), `tower8`, `slow`, `relax` (seed 9),
`wide_heap` (seed 5). Grid for all: the width and height in cells that `L2.py` gives, 1 species,
`den` 1024, `num` 128, no dissolved matter.

- `fe case NAME --steps N [--threads T]`: runs it and prints one line per piece:
  `n x y ux uy qx qy`.
- `fe bench-pieces --pieces N --steps S --threads T`: `N` typical pieces on a lattice 3 radii
  apart with a jitter of up to 30,000 from `rnd`, in a world wide enough to hold them 20 deep;
  2,000 steps untimed, then `S` steps timed. Prints piece updates per second and the mean number
  of neighbours within reach.

### `engine/tests/e004.rs` (new)

One test per check 1 to 13, 15 of E004, with exactly the pass lines written there. Check 14 is the
lead's and check 16 is the existing tests.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then: `fe case wide_heap --steps 20000` and `fe case NAME --steps 300` for every other case, each
saved to a file under `engine/target/e004/` (not committed). Then `fe bench-pieces` for 10,000
and 100,000 pieces, `--steps 200`, on 1 and 6 threads, three times each, middle value.

## Git

In your worktree: `git fetch origin`, then `git switch -c engine-1b-pieces origin/pen-a2`. Commit
with plain messages and no co-author or "generated with" lines. Push with
`git push -u origin engine-1b-pieces`. Never push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

- The branch and the last commit.
- Each test of `e004.rs`, `e001.rs`, `e002.rs`: pass or fail; for a failure the figure got and
  the figure expected. The fingerprints of check 13.
- The first three lines of `fe case wide_heap --steps 20000`.
- The four speed figures and the mean number of neighbours.
- Anything not done, and any place where `L2.py`, `laws.md` and this plan disagree.
