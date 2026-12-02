# Build plan B012: heat (law L8)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E015-heat.md`.
Read, in this order: that file; law L8 in `docs/spec/laws.md` (and L5 part a and c, and L7);
`docs/spec/worked/L8.py` (the lead's reference; it imports `L7.py`, and `L5.py` now calls
`warm_cell` in two places); then the engine.

**This build starts only after build B010 (self-digestion) is merged into `pen-a2`.**

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change.**

**The law is `laws.md`, and `L8.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, the same shifts. `>>` on a negative number rounds down (an
arithmetic shift of a signed 64-bit integer); the division by 8 in part (b) rounds toward zero.
Where `L8.py` and `laws.md` differ, stop and report. You do not change a formula or a constant.

## Changes

- One new process, `HEAT = 256`, **off unless a world turns it on**, saved in the same field as
  the others. It needs `CHEMISTRY`; turning it on without is an error.
- The world gains: `hs` (0 to 4; default 3), `ks` (0 to 512), `t0`, `tds` (0, or 10 to 50), the
  heat of each block, and the count of heat that has left. Turning the process on in a world
  whose width or depth is not whole blocks is an error. They are saved in a new section,
  `HET1`, written only when the process is on. Old saved files load and save byte for byte.
- With the process on, in each step:
  1. every multiplier `warm` is worked from the heat of the blocks at the start of the step;
  2. the step goes on exactly as now, with the three rates multiplied as law L8, part (d),
     says (in `L5.py`: the two lines that call `warm_cell`; in `L8.py`: `rate`);
  3. at the end of the step, all heat in species 7 of every cell is added to the cell's block
     and the cell's species 7 is set to 0; then the blocks spread and the top row loses, both
     from the blocks' heat at the start of the step (`advance` of `L8.py`).
- A block's heat at or above 2 to the power 60 stops the run with an error.
- **The result must not depend on the number of threads.**
- `cases.rs`: the worlds of `L8.py` by the names in its `CASES` table. `fe case NAME --steps N`
  prints, for these cases, what `python docs/spec/worked/L8.py dump NAME N` prints: note the
  lines `heat` and `blocks` at the end.
- `fe bench-pieces --heap --exchange --species 16 --chemistry --light --digest` gains `--heat`
  (with `ks = 16`, `tds = 0`).
- `engine/tests/e015.rs`: one test per check 1 to 12 of E015, with exactly the pass lines
  written there. Check 13 is the lead's.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L8.py`, `fe case NAME --steps N` with
`python docs/spec/worked/L8.py dump NAME N` at N = 1, 30 and 700 (strip the line ends Python
prints; the Python is slow: run the 700-step dumps one at a time), and report every difference.
Then, with no other bench running, three times each, middle value: `fe bench-pieces --heap
--exchange --species 16 --chemistry --light --digest --pieces 100000 --steps 100` on 1 and 6
threads, with and without `--heat`.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions. Wait if two are running.

## Git

`git fetch origin`, then `git switch -c engine-1b-heat origin/pen-a2`. Plain commit messages, no
co-author or "generated with" lines. Push with `git push -u origin engine-1b-heat`. Never push
to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the six fingerprints; the comparison with `L8.py` (same or the first
difference, per case and step); the speed figures; anything not done, and any place where
`L8.py`, `laws.md` and this plan disagree.
