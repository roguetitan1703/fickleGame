# Build plan B002: the same spreading, computed faster

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves experiment `docs/experiments/E002-spreading-made-faster.md`.

## Rules

The rules of plan B001 all hold (`docs/plan/builds/B001-engine-1a.md`): work only inside
`engine/`; nothing from `core/`, `pen/`, `cli/`, `lab/`, `web/`; standard library only; no
`unsafe`; no floating-point numbers; the GNU toolchain; check for heavy jobs before building.

**The one thing that must not change is any result.** Every existing test must pass unchanged. Do
not edit `engine/tests/e001.rs` or `engine/KNOWN-HASHES.txt`.

## Changes

### `engine/src/world.rs`

1. **New limits in `Params::validate`**: `den` must be a power of two and `den <= 65536`. Error
   messages: `"den must be a power of two"`, `"den must not exceed 65536"`.
2. **`pub const MAX_AMOUNT: i64 = 1 << 46;`** `World::put` and `World::fill_uneven` return
   `Result<(), String>` and fail with `"amount exceeds 2^46"` if an amount is negative or above
   `MAX_AMOUNT` (for `fill_uneven`: if `fill_max > MAX_AMOUNT as u64`). Update every caller.
3. **`World` gains a second buffer**: `pub scratch: Vec<i64>`, the same length as `cells`. It is
   not part of the state: it is not saved, not fingerprinted, and `load` creates it zeroed.
4. **Keep the present computation** under the name `pub fn advance_reference(&mut self, threads: usize)`,
   unchanged in what it computes (128-bit, division).
5. **New `pub fn advance(&mut self, threads: usize)`**, computing the same values:
   - `shift = den.trailing_zeros()`; `mask = (den - 1) as i64`.
   - For a difference `diff = a - b` (both `i64`), with `nu = num[s] as i64`:
     `v = nu * diff`; `f = (v + ((v >> 63) & mask)) >> shift`. This is `v / den` rounded toward
     zero. (`v` cannot overflow: `|diff| <= 2^46` and `nu <= 2^13`.)
   - `new = a - (sum of f over the neighbours that exist)`, neighbours exactly as in B001.
   - Write into `scratch`, then `std::mem::swap(&mut self.cells, &mut self.scratch)`.
   - Threads: the same bands as B001.
   - If `SPREAD` is off: cells unchanged. Then `step += 1`.
6. `Cargo.toml` is not changed (`overflow-checks = true` stays).

### `engine/src/bin/fe.rs`

`fe bench` gains an optional `--reference` flag that times `advance_reference` instead. Nothing
else changes.

### New tests: `engine/tests/e002.rs`

| Test | World | Assert |
|---|---|---|
| e2_same_as_reference | For each `den` in 8, 1024, 65536 with `num = den / 8`: 48 by 32, 2 species (both with that `num`), seed 11, `fill_uneven(MAX_AMOUNT as u64)`. Two copies; 300 steps; one by `advance(3)`, one by `advance_reference(3)` | Cells equal after every step |
| e2_refuses_bad_den | `den = 1000`, `num = 100` | `World::new` returns an error |
| e2_refuses_big_den | `den = 131072`, `num = 1` | `World::new` returns an error |
| e2_refuses_big_amount | Any valid world; `put(0, 0, 0, MAX_AMOUNT + 1)` | Returns an error |

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then, three times each, taking the middle value:

- `fe bench --width 1024 --height 512 --species 8 --steps 200 --threads T` for `T` = 1, 6, 12;
- the same with `--reference` for `T` = 1.

## Git

In your worktree: `git fetch origin`, then `git switch -c engine-1a-fast origin/pen-a2`. Commit
with plain messages and no co-author or "generated with" lines. Push with
`git push -u origin engine-1a-fast`. Never push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 200 words, numbers only

- The branch and the last commit.
- Every test of `e001.rs` and `e002.rs`: pass or fail. The fingerprints printed by c4 and c12.
- The four speed figures.
- Anything not done, and any place the plan could not be followed.
