# Build plan B008: the chemistry (law L5)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E011-the-chemistry.md`.
Read, in this order: that file; laws L1, L4 and L5 in `docs/spec/laws.md`;
`docs/spec/worked/L5.py` (the lead's reference: the law and every test world, in Python; it
imports `L4.py`); then the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change:** every world that exists now must give exactly
the bytes and fingerprints it gives now.

**The law is `laws.md`, and `L5.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, every division rounded toward zero, the same shifts. Where `L5.py`
and `laws.md` differ, stop and report. You choose data layout and how the work is divided between
threads. You do not change a formula or a constant.

## Changes

- One new process, `CHEMISTRY = 16`, **off unless a world turns it on**, saved in the same field
  as the others. A world can turn it on only if it has at least 8 species; turning it on with
  fewer is an error. With it on, species 0 to 7 are, in order: A oxidised, A reduced, B oxidised,
  B reduced, C oxidised, C reduced, the oxidant, heat. Species from 8 up are not touched by this
  law.
- The world gains: a rate of oxidation by itself for each of the three elements (default 1, 1,
  1), and the total of energy that has come in from outside (default 0).
- A piece gains: built matter of each of the three elements; usable energy; a rate of decay
  `kd`; a rate `kt`; twelve drives, each 0 to 1,024 (to reduce, to oxidise, to build and to break
  down, for each element); an income of energy a step. All default 0. Existing ways of adding a
  piece keep their arguments and give the defaults. **Prefer a layout that leaves the fields of
  `Piece` as they are** (the measuring program in `gpu/` builds a `Piece` field by field); if
  `Piece` must gain fields, say so in the report.
- **Every part reads the state at the start of the step:** the old amounts in the water, the old
  pools, the old built matter and energy, and the old position of each piece. In one step the
  new amount in a cell is the old amount, less what spreading moves out of it, less what its
  places take, less what part (a) oxidises, plus the heat made in it. The new pool is the old
  pool plus what exchange gives it plus what parts (b) and (c) give it.
- Part (a), every cell: exactly lines "(1)" of `L5.py`. The three elements each read the same
  old amount of oxidant; each is held to an eighth of its own reduced amount and a sixteenth of
  the oxidant.
- Parts (b) and (c), every piece: exactly lines "(2) and (3)" of `L5.py`, in that order of
  operations, including the second working of `cost` after a cut and the store's limit computed
  from the built matter after the step's changes. The number drawn is
  `rnd(seed, step, piece's number, element)` with `step` the count of steps before this one (0
  in the first step). A piece whose new fields are all 0 comes out unchanged by this arithmetic;
  no special case is needed.
- The heat a piece makes goes to the cell `(floor(x / cell) mod width, floor(y / cell) held to
  0 … height − 1)` of its centre **at the start of the step**.
- The limit of 2 to the power 46 for an amount in a cell holds for heat as for every species. If
  adding heat would take a cell above it, the run stops with an error that names the step and
  the cell. Nothing is clamped.
- **The result must not depend on the number of threads.** Every amount is a function of old
  values only and every sum is of integers.
- A counter, not saved: times a piece's spending was cut to its usable energy.
- Saving and fingerprint. After everything written now, **only if any rate of oxidation by
  itself is other than 1, the energy come in is above 0, or any piece has any of its new fields
  above 0:** the bytes `CHM1`; the three rates; the energy come in; then for each piece in order
  its built A, B, C, usable energy, `kd`, `kt`, the drives to reduce A, B, C, to oxidise A, B, C,
  to build A, B, C, to break down A, B, C, and its income. Each as `i64`, little-endian. The
  section follows whatever is last now (the pieces, `BND1` or `PCS3`). A world without it gives
  the bytes it gives now.
- `cases.rs`: the worlds of `L5.py` by the names in its `CASES` table, with seed 1. The case
  `sinking` uses law L2 with weight 2 to the power 25 to move the piece 1,024 units a step, as
  the two `sink` cases of E009 do; every other case has `MOVE` off. `fe case NAME --steps N`
  prints, for these cases, what `python docs/spec/worked/L5.py dump NAME N` prints: the lines
  `water` (species 0 to 7), `pool`, `built` and `held`, in the same format.
- `fe bench` gains `--chemistry` (the process on, no pieces, the water as `fe bench` fills it
  now). `fe bench-pieces --heap --exchange --species 16` gains `--chemistry`: every piece with
  built matter of a thousand million of each element, usable energy a thousand million, `kd` 64,
  `kt` 2, all twelve drives 128 and income a million; it prints steps per second and the share
  of time in spreading, the factors, exchange, the chemistry of the cells, the chemistry of the
  pieces, and the movement of pieces.
- `engine/tests/e011.rs`: one test per check 1 to 17 of E011, with exactly the pass lines written
  there. Check 18 is the lead's.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L5.py`, `fe case NAME --steps N` with
`python docs/spec/worked/L5.py dump NAME N` at N = 1, 30 and 700 (Python prints line ends the
engine does not: strip them before comparing), and report every difference. Then, with no other
bench running, three times each, middle value: `fe bench` for 2,000 by 1,000 cells with 16
species and 300 steps on 1 and 6 threads, with and without `--chemistry`;
`fe bench-pieces --heap --exchange --species 16 --pieces 100000 --steps 100` on 1 and 6 threads,
with and without `--chemistry`.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions. Wait if two are running.

## Git

`git fetch origin`, then `git switch -c engine-1b-chemistry origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1b-chemistry`. Never push to `main` or `pen-a2`. Never use
`git stash`.

## Report back, in under 300 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the fingerprints of E001 checks 4 and 12, E004 check 13 and E006 checks 4 and 5;
the comparison with `L5.py` (same or the first difference, per case and step); the speed
figures; whether `Piece` gained fields; anything not done, and any place where `L5.py`,
`laws.md` and this plan disagree.
