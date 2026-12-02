# Build plan B007: pieces and the water (law L4)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E009-pieces-and-the-water.md`.
Read, in this order: that file; laws L1 and L4 in `docs/spec/laws.md`;
`docs/spec/worked/L4.py` (the lead's reference: the law and every test world, in Python); then
the engine.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change:** every world that exists now must give exactly
the bytes and fingerprints it gives now, and spreading with the new processes off must run at
the speed it runs now.

**The law is `laws.md`, and `L4.py` computes it. Port the arithmetic exactly:** the same
operations in the same order, every division rounded toward zero, the same shifts. Where `L4.py`
and `laws.md` differ, stop and report. You choose data layout and how the work is divided between
threads. You do not change a formula or a constant.

## Changes

- `Piece` gains `pt` (the passage it leaves, 0 to 1,024, default 1,024), `pf, pb` (permeability
  of the front and back half, 0 to 1,024, default 0) and a pool: one amount for each species of
  the world, default 0. The world gains an ease for each species (0 to 1,024, default 1,024). Existing ways of adding a piece keep
  their arguments and give the defaults. A new way sets them.
- Two new processes beside `SPREAD` and `MOVE`: `OBSTRUCT = 4` (part a of the law) and
  `EXCHANGE = 8` (part b). **Both are off unless a world turns them on,** so every existing world
  and saved file behaves as now. They are saved in the same field as the others.
- Every law reads the state at the start of the step. So in one step: the factors of the paths
  and the cells of the places are worked from the pieces' old positions and axes; spreading reads
  old amounts and those factors; exchange reads old amounts in the water and old pools; law L2
  and L3 move the pieces as now. The new amount in a cell is the old amount, less what spreading
  moves out of it, less what its places take.
- Part (a): two factors for each cell (the path to the right, the path downward), 1,024 where no
  piece touches. With `OBSTRUCT` off the present code path for spreading is used unchanged. With
  it on, each amount moved is the present amount `f0`, then `(f0 × g) / 1024` rounded toward
  zero.
- Part (b): the eight places, the count of places in each cell and its shift, `Vk`, `u`, `k` and
  the two limits, exactly as `L4.py` computes them, including which four places are the front
  half and the rule for a place above the surface or below the floor.
- **The result must not depend on the number of threads.** Every amount moved is a function of
  old values only, and every sum is of integers, so any division of the work gives the same
  result if each amount is computed once and applied to both its holders.
- Counters, not saved: times a place was held to the cell's limit, times held to the pool's
  limit.
- Saving and fingerprint. After everything written now, **only if any piece has a passage
  other than 1,024, a permeability above 0 or a pool above 0, or any ease is other than
  1,024:** the bytes `PCS3`, then the ease of each species as `i64`, then for each piece in
  order `pt`, `pf`, `pb` and its pools in the order of the species, each as `i64`,
  little-endian. If there are no pieces but an ease differs, the section is written with no
  pieces after the eases. This section can follow the
  pieces section directly or follow `BND1`. A world without it gives the bytes it gives now.
- `cases.rs`: the worlds of `L4.py` by the names in its `CASES` table. The two `sink` cases use
  law L2 with weight 2 to the power 25 to move the piece 1,024 units a step, where `L4.py` moves
  it by hand; every other case has `MOVE` off. `fe case NAME --steps N` prints, for these cases,
  what `python docs/spec/worked/L4.py dump NAME N` prints: lines `water`, `pool` and `held`, in
  the same format (the check value of the water is the sum over cells of amount times
  `(y × width + x + 1)`, kept to 64 bits).
- `fe bench` gains `--obstruct` (the process on, no pieces). `fe bench-pieces --heap --exchange
  --species K`: the heap with passage 410 and permeability 1,024 on both halves, `K` species in even water, both
  new processes on; it prints steps per second and the share of time in spreading, in the
  factors, in exchange and in the movement of pieces.
- `engine/tests/e009.rs`: one test per check 1 to 17 of E009 (check 1 is the existing tests plus
  one test that loads the two files under `tests/data` and saves them byte for byte), with
  exactly the pass lines written there. Check 18 is the lead's.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L4.py`, `fe case NAME --steps N` with
`python docs/spec/worked/L4.py dump NAME N` at N = 1, 30 and 700, and report every difference.
Then, with no other bench running, three times each, middle value:
`fe bench` for 2,000 by 1,000 cells with 16 species and 300 steps, on 1 and 6 threads, with and
without `--obstruct`; `fe bench-pieces --heap --exchange --species 16 --pieces 100000 --steps
100` on 1 and 6 threads.

## Git

`git fetch origin`, then `git switch -c engine-1b-water origin/pen-a2`. Plain commit messages, no
co-author or "generated with" lines. Push with `git push -u origin engine-1b-water`. Never push
to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 300 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the fingerprints of E001 checks 4 and 12, E004 check 13 and E006 checks 4 and 5;
the comparison with `L4.py` (same or the first difference, per case and step); the speed
figures; anything not done, and any place where `L4.py`, `laws.md` and this plan disagree.
