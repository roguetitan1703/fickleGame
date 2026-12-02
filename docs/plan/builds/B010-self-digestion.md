# Build plan B010: self-digestion (law L7)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E013-self-digestion.md`.
Read, in this order: that file; laws L5 and L7 in `docs/spec/laws.md`;
`docs/spec/worked/L7.py` (the lead's reference; it imports `L6.py`); then the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change.**

**The law is `laws.md`, and `L7.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, the same shifts, every division of two numbers that are 0 or more
rounded down. Where `L7.py` and `laws.md` differ, stop and report. You do not change a formula
or a constant.

## Changes

- One new process, `DIGEST = 128`, **off unless a world turns it on**, saved in the same field
  as the others. It needs `CHEMISTRY`; turning it on without is an error.
- With it on, at the start of each step and for every piece, in this order:
  1. the piece's rate `kd` is set by `rate` of `L7.py`, from its built matter and the usable
     energy it holds at that moment (a piece with no built matter gets 0);
  2. the piece loses `max(E >> 12, 1)` of its usable energy if it holds any;
  3. the step then goes on exactly as now (light, spreading, exchange, the chemistry with the
     new `kd` and the lowered energy), and the energy lost in 2 is added as heat to the cell of
     the piece's centre at the start of the step, together with the heat of light, after the
     chemistry.
- The constants `KD = 768`, `KL = 12`, `CMIN = 32` are constants of the engine, not saved.
  The `kd` already saved with each piece now holds the value last worked.
- **The result must not depend on the number of threads.**
- `cases.rs`: the worlds of `L7.py` by the names in its `CASES` table. `fe case NAME --steps N`
  prints, for these cases, what `python docs/spec/worked/L7.py dump NAME N` prints: note that
  its `built` line has the rate as a sixth number.
- `fe bench-pieces --heap --exchange --species 16 --chemistry --light` gains `--digest`.
- `engine/tests/e013.rs`: one test per check 1 to 11 of E013, with exactly the pass lines
  written there. Check 12 is the lead's.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L7.py`, `fe case NAME --steps N` with
`python docs/spec/worked/L7.py dump NAME N` at N = 1, 30 and 700 (strip the line ends Python
prints), and report every difference. Then, with no other bench running, three times each,
middle value: `fe bench-pieces --heap --exchange --species 16 --chemistry --light --pieces
100000 --steps 100` on 1 and 6 threads, with and without `--digest`.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions. Wait if two are running.

## Git

`git fetch origin`, then `git switch -c engine-1b-digest origin/pen-a2`. Plain commit messages,
no co-author or "generated with" lines. Push with `git push -u origin engine-1b-digest`. Never
push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the six fingerprints; the comparison with `L7.py` (same or the first
difference, per case and step); the speed figures; anything not done, and any place where
`L7.py`, `laws.md` and this plan disagree.
