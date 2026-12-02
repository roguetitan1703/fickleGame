# Build plan B005: the engine with each species in its own block

For a builder. Serves `docs/experiments/E006-the-engine-with-species-apart.md`; read it first.
Where the code cannot follow this plan, or a choice is missing, stop and report; do not guess.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. **No result may change.**

## Changes

- `World::cells` is held with each species in its own block: index `s*w*h + y*w + x`. `scratch`
  likewise. Provide `pub fn cell(&self, x, y, s) -> i64` and keep `put`, `fill_uneven`, `total`,
  `min` giving exactly the values they give now. `fill_uneven` must fill each cell with the same
  value as now (`rnd(seed, x, y, s) % fill_max`).
- `save::to_bytes` writes cells in the old order (`(y*w + x)*k + s`), and `load` reads that order
  into the new layout. Nothing else in the bytes changes. Fingerprints therefore do not change.
- `advance(threads)`: computes L1 over the new layout, one species at a time, row by row, with
  plain slices so the compiler can compute several cells at once; the arithmetic is the present
  fast form with the plain (checked) operators. Port the inner loop from `gpu/src/cpu.rs` (its
  `--checked` path), which is already measured.
- `advance_reference` keeps its arithmetic (128-bit, division) over the new layout.
- New `pub fn run(&mut self, steps: u64, threads: usize)`: the same result as calling
  `advance(threads)` `steps` times, with threads started once and kept (safe code; the mechanism
  of `gpu/src/cpu.rs` is expected). Pieces (law L2, if `MOVE`) are stepped inside the same kept
  threads, each step after spreading, exactly as `advance` does.
- `fe run`, `fe bench`, `fe case` and `fe bench-pieces` use `run` for their steps.
- Tests: do not change what any existing test asserts. Where a test reads `w.cells[i]` by the
  old index, change only that expression to `w.cell(x, y, s)` or to a comparison of whole worlds
  that does not depend on order. List every such edit in your report.
- New `engine/tests/e006.rs`: checks 4, 5 and 6 of E006. For check 6 you need files saved before
  the change: build the engine at `origin/pen-a2` first, in your worktree, and save two worlds
  with it. One with dissolved matter only: `engine/exp/e001.exp` after 200 steps. One with
  pieces: the heap of 54 after 300 steps, saved through a few lines of test code using
  `fickle_engine::cases` and `fickle_engine::save` as they are at `origin/pen-a2`. Commit the two
  files under `engine/tests/data/`.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then, three times each, middle value, with no other `fe`, `fg`, `cargo` or `rustc` process
running that is not yours (another builder has a queue of `fe bench-pieces` runs; take the gaps):
`fe bench --width W --height H --species K --steps S --threads T` for `K` = 2, 8, 16 at
256x128 (4000 steps), 1024x512 (400 steps), 2000x1000 (50 steps), `T` = 1, 6, 12.

## Git

`git fetch origin`, then `git switch -c engine-1a-planes origin/pen-a2`. Plain commit messages,
no co-author or "generated with" lines. Push with `git push -u origin engine-1a-planes`. Never
push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

Branch and last commit; every test file's pass and fail counts; the fingerprints of checks 2, 3
and 4; checks 5 and 6; the speed table in millions of updates per second; every edit made to an
existing test; anything not done.
