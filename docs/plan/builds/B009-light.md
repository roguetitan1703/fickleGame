# Build plan B009: light (law L6)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E012-light.md`. **It starts
only after the chemistry (B008, branch `engine-1b-chemistry`) is merged into `pen-a2`.**
Read, in this order: that file; laws L5 and L6 in `docs/spec/laws.md`;
`docs/spec/worked/L6.py` (the lead's reference: the law and every test world, in Python; it
imports `L5.py`); then the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change.**

**The law is `laws.md`, and `L6.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, the same shifts, every division of two numbers that are 0 or more
rounded down. Where `L6.py` and `laws.md` differ, stop and report. You choose data layout and
how the work is divided between threads. You do not change a formula or a constant.

## Changes

- Two new processes, `LIGHT = 32` and `SCATTER = 64`, **both off unless a world turns them
  on**, saved in the same field as the others. `SCATTER` does nothing without `LIGHT`. `LIGHT`
  needs `CHEMISTRY` (species 7 is heat; a piece's income is L5's); turning it on without is an
  error.
- The world gains: the energy entering each top cell in a step for each of two wavebands; the
  water's share for each (at most 512); the table of hours, each an amount (0 to 1,024) and a
  slope (−2 to 2); the number of steps in an hour (at least 1); and two totals, the energy that
  has entered and the energy that has left through the surface. Defaults: nothing entering,
  shares 32 and 4, one hour of (1,024, 0), one step in an hour.
- A piece gains: for each waveband three numbers of 0 to 1,024 whose sum is at most 1,024
  (captures, absorbs as heat, scatters); and what it captured in the last step in all, by its
  front half and by its back half. All default 0. As in B008, prefer a layout that leaves the
  fields of `Piece` as they are, and say so in the report if it must gain fields.
- **In one step:** light is worked first, from where the pieces are at the start of the step.
  It gives each piece its income (which law L5 uses in the same step; with `LIGHT` on, every
  piece's income is what light gives it and nothing else) and a heat for each cell. The heat of the light is added to the cells after
  spreading, exchange and the chemistry have been worked from the amounts at the start, and is
  counted in the energy come in.
- The crossing of a cell by a line, direct light, scattered light and what a piece gets:
  exactly as `L6.py` computes them (`cover`, `cross`, `shine`). In particular: a cell is
  covered by a piece if `dx × dx + dy × dy <= r × r` from the piece's centre to the cell's
  centre, with the piece taken at its own position and the column wrapped; the cell of a line
  in row `j` is `x0 + ((j × k) >> 1)` with the shift rounding downward for negative numbers;
  the hour is `(step / steps in an hour)` modulo the number of hours, `step` being the count of
  steps before this one.
- A run stops with an error naming the step and the cell if light on a line would reach 2 to
  the power 46, if the sum of the numbers of the pieces covering one cell reaches 65,536, or
  if heat in a cell would pass 2 to the power 46.
- **The result must not depend on the number of threads.** Every line is independent of every
  other line; a cell's heat and a piece's capture are sums of integers.
- Saving and fingerprint. After everything written now, **only if anything of the above differs
  from its default:** the bytes `LIT1`; the two entering amounts; the two shares of the water;
  the steps in an hour; the number of hours, then each hour's amount and slope; the energy
  entered and the energy left; then for each piece in order its six optical numbers (waveband
  0 then 1; captures, absorbs, scatters) and what it captured in all, by its front half and by
  its back half. Each as `i64`, little-endian. A world without it gives the bytes it gives now.
- `cases.rs`: the worlds of `L6.py` by the names in its `CASES` table. `fe case NAME --steps N`
  prints, for these cases, what `python docs/spec/worked/L6.py dump NAME N` prints: the lines
  `water`, `pool`, `built`, `lit`, `held` and `light`, in the same format.
- `fe bench` gains `--light` (chemistry and light on, no pieces, a thousand million entering in
  each waveband). `fe bench-pieces --heap --exchange --species 16 --chemistry` gains `--light`
  and `--scatter`: every piece with the numbers (48, 8, 16) in both wavebands; it prints steps
  per second and the share of time in direct light and in scattered light beside the shares it
  prints now.
- `engine/tests/e012.rs`: one test per check 1 to 17 of E012, with exactly the pass lines
  written there. Check 18 is the lead's.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L6.py`, `fe case NAME --steps N` with
`python docs/spec/worked/L6.py dump NAME N` at N = 1, 30 and 700 (strip the line ends Python
prints), and report every difference. Then, with no other bench running, three times each,
middle value: `fe bench` for 2,000 by 1,000 cells with 16 species and 300 steps on 1 and 6
threads, with and without `--light`; `fe bench-pieces --heap --exchange --species 16
--chemistry --pieces 100000 --steps 100` on 1 and 6 threads with neither, with `--light`, and
with `--light --scatter`.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions. Wait if two are running.

## Git

`git fetch origin`, then `git switch -c engine-1b-light origin/pen-a2`. Plain commit messages,
no co-author or "generated with" lines. Push with `git push -u origin engine-1b-light`. Never
push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 300 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the fingerprints of E001 checks 4 and 12, E004 check 13 and E006 checks 4 and 5;
the comparison with `L6.py` (same or the first difference, per case and step); the speed
figures; whether `Piece` gained fields; anything not done, and any place where `L6.py`,
`laws.md` and this plan disagree.
