# Build plan B006: bonds between pieces, and the turning of a piece (law L3)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E007-bonds-between-pieces.md`.
Read, in this order: that file; laws L2 and L3 in `docs/spec/laws.md`; `docs/spec/worked/L3.py`
(the lead's reference: the law and every test world, in Python); then the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change:** a world with no bonds and every adhesion 0 must
give exactly the bytes and fingerprints it gives now.

**The law is `laws.md`, and `L3.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, every division rounded toward zero, the exact integer root, the
same order of the two places of a bond (sign +1 first). Where `L3.py` and `laws.md` differ, stop
and report. You choose data layout and how bonds are stored and found. You do not change a
formula or a constant.

## Changes

- `Piece` gains `ax, ay` (the axis, default `1 << 30, 0`), `qt` (turning remainder, default 0),
  `af, ab` (adhesion of front and back half, 0 to 1,024). **`add_piece` keeps its present
  arguments and gives adhesion 0 on both halves,** so every existing world forms no bond. A new
  `add_piece_full(x, y, r, w, s, af, ab, ax, ay)` sets them.
- A bond: the two pieces (lower number first), and for each of its two places the four numbers
  `(pi, qi, pj, qj)` as `L3.py` computes them, and which half of each piece it is on (fixed when
  it forms: the sign of the sum of the two `p` values, as `pmid` in `L3.py`).
- The step, reading old state and writing new, in the order of `L3.py`: contacts and covers as
  now; candidates for new bonds (gap not above 0, centres apart, not bonded, both facing halves
  above 0); forces and torques of existing bonds, with breaking; walls and weight; movement as
  now; turning. Bonds broken in a step are removed after it; bonds formed in a step are added
  after it and act from the next. The result must not depend on the number of threads: compute
  each bond once, or from both sides with exactly opposite results, and apply breaking and
  forming in a fixed order (by lower number, then higher number).
- Counters, not saved: bonds formed, bonds broken, moves cut short (turning included).
- Saving and fingerprint. After the pieces section as it is now, **only if any piece has an axis
  other than the default, a non-zero `qt`, non-zero adhesion, or any bond exists:** the bytes
  `PCS2`, then for each piece in order `ax, ay, qt, af, ab` as `i64`; then `BND1`, the count as
  `u64`, then each bond in order of (lower, higher): the two numbers as `u64`, the eight place
  numbers in the order `L3.py` prints them as `i64`, the two halves as `u64` (1 front, 0 back).
  All little-endian. A world without these gives the bytes it gives now.
- `cases.rs`: the worlds of `L3.py` by the names in its `CASES` table, with their schedules of
  weight changes exactly as the Python functions make them (`pull` and `chain` change weights at
  given steps). `fe case NAME --steps N` prints what `python docs/spec/worked/L3.py dump NAME N`
  prints: lines `piece ...`, `bond ...` and the `counts` line, in the same format.
- `fe bench-pieces --heap --bonded`: the same heap with adhesion 1,024 on both halves.
- `engine/tests/e007.rs`: one test per check 1 to 9, 11 and 12 of E007, with exactly the pass
  lines written there. Check 10 is the lead's; check 13 is the existing tests.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES`, `fe case NAME --steps N` with
`python docs/spec/worked/L3.py dump NAME N` at N = 1, 30, 700 and 3500 (ignore any line of the
Python output that does not begin with `piece`, `bond` or `counts`), and report every difference.
Then `fe bench-pieces --heap --bonded --pieces 100000 --steps 200` on 1 and 6 threads, three
times each, middle value, with no other bench running.

## Git

`git fetch origin`, then `git switch -c engine-1b-bonds origin/pen-a2`. Plain commit messages, no
co-author or "generated with" lines. Push with `git push -u origin engine-1b-bonds`. Never push to
`main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the fingerprints of E001 checks 4 and 12, E004 check 13 and E006 checks 4 and 5;
the comparison with `L3.py` (same or the first difference, per case and step); the two speed
figures; anything not done, and any place where `L3.py`, `laws.md` and this plan disagree.
