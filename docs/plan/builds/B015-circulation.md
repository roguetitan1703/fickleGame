# Build plan B015: the circulation of the water (law L11), and the test of E018

For a builder. The lead's plan, 4 Dec 2026. It serves experiments E018 and E019. Read first:
law L11 in `docs/spec/laws.md`; `docs/spec/worked/L11.py` (the lead's program: the engine must
give its figures exactly); `docs/experiments/E018-the-daughters-first-moves.md`;
`docs/experiments/E019-the-circulation.md`. Where the code cannot follow this plan, or a
choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types; the
GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu`); `--offline`. Do not edit `docs/` or
`gpu/`. Every result is the same on any number of threads. With the new process off, every
saved byte and every fingerprint is as before, and files saved before this build load and
save byte for byte.

## Part 1: the test of E018 (no change to the engine)

A new file `engine/tests/e018.rs` with checks 2 to 5 of E018: the cases `halves` and
`quarter` of law L10 with movement on and the adhesion of every half 0, 60 steps, reading
the count of moves cut short and the positions after every step. If the engine has no way to
tell which piece's move was cut, compare each daughter's move with an eighth of its radius.
Do this part first and report its result before part 2 is finished if it fails.

## Part 2: law L11

### What the world gains

- One new process, `CIRCULATE` (the next free bit after `DIVIDE`), switched by name like the
  others (`--circulate`).
- Five whole numbers for the trial flow: `cw`, `cd`, `cs`, `cq`, `nc`. `cw = 0` means the
  world has no flow. They are saved in a new section of the save file, written only when
  `cw` is not 0.
- Two tables made when the world is made or loaded, not saved: `U` (for each cell, the flow
  across its left side, positive to the right) and `V` (for each cell and for the floor row,
  the flow across its upper side, positive downward), as the law defines them from `psi`.
  `psi` is the law's formula: in a roll, at the corner `i` across from the roll's left edge
  and `j` down, `(i × (cw − i) × j × (cd − j) × (cd − j)) >> cs`, negative in every second
  roll, zero below row `cd` and along the surface.
- When the world is made, refuse with a message: a world whose width is not an even number
  of rolls; `cd` greater than the depth; any flow greater than `2^(cq + nc − 7)`; any cell
  whose leaving flows sum to more than `2^(cq − 1)`.

### Part (a) of the law

At the very start of a step whose number is a multiple of `2^nc`, before the end and
division of pieces (law L10) and before every other law: for each of the 8 amounts a cell
holds, across each side with flow `F`, `(old[d] × |F|) >> cq` moves from the cell `d` the
flow leaves to the cell it enters. Every side reads the amounts as they were before this
part. Compute each cell's new amount from its own four sides, so that the result does not
depend on the order of work. Across, the world wraps round. Pieces are not in the way.

The product is under 2 to the power 46 times 2 to the power 16 and fits in 64 bits.

### Part (b) of the law

In the movement of law L2, for each piece: with `(i, j)` the cell of its centre at the start
of the step (the row held inside the world, as laws L8 and L10 do),

`wx = ((U(i, j) + U(i+1, j)) × 32,768) / 2^(cq + nc)` and
`wy = ((V(i, j) + V(i, j+1)) × 32,768) / 2^(cq + nc)`, each rounded toward zero, and

`X = Fx × M + r × (sum of c_ij × ux_j) + r × (1024 − C) × wx + qx`, the same for `y` with
`wy`. `C` is the sum of the piece's covers after law L2 has scaled them, so at most 1,024.
With the process off, or no flow, `wx` and `wy` are 0 and nothing changes.

### What can be run

- `fe case NAME --law 11 --steps N` for `uniform`, `blob`, `blob_still`, `blob_each`,
  `sunk`, `sunk_still`, built exactly as `L11.py` builds them (the world of 32 by 16 cells,
  the heat law off, the same amounts in the same cells, the same constants), printing the
  same `water` lines as `python docs/spec/worked/L11.py dump NAME N`.
- `fe alone --flow full|small --x X --y Y --r R --w W --steps N`: the world of `L11.py`'s
  `full()` (500 by 320 cells, `cw = 250`, `cd = 256`, `cs = 16`, `cq = 17`, `nc = 4`) or
  `small()`, nothing dissolved, one piece of stiffness 1,024, movement and the circulation
  only. It prints the piece's position and the count of moves cut short, as
  `python docs/spec/worked/L11.py alone full X Y R W N` does.
- `fe case deep --law 11 --steps N` and `deep_still`: a world of 500 by 256 cells, spreading
  only (and the circulation, with the full flow, in `deep`), a thousand million of oxidised A
  in every cell of rows 240 to 255. It prints the sum of oxidised A in the top 64 rows.
- `fe bench-pieces ... --circulate`: the full flow in the world of the bench (the width
  must be a multiple of 500).
- `--record` works with all of them.

## Tests (`engine/tests/e019.rs`)

Checks 2 to 17 of E019, with its figures. Check 12 runs each of its 64 pieces for at most
600,000 steps; mark it so that it can be run alone, and run it in release mode.

## Measured

As E019 says: `deep_still` and `deep` at 20,000 and 60,000 steps; and the full world of 2,000
by 1,000 cells with 4,000 pieces and 8 species, every law on, 100 steps, on 1 and 6 threads
with `--circulate` off and on, three runs each, the middle value. **Before any timing, look
at what `cargo`, `rustc`, `fe`, `fg` and `python` processes run on this PC, and say in the
report what was running.** Write any record or save to a folder under
`D:/Work/Delpat/builds/tmp/`, never to C:, and delete it when done.

## Git

`git fetch origin`, then `git switch -c engine-1d-circulation origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1d-circulation`. Never push to `main` or `pen-a2`. Never use
`git stash`.

At most two heavy jobs run at once across all sessions on this PC: look before each build,
test or bench.

## Report back, in under 250 words, numbers only

Branch and last commit; pass and fail counts for `e018` and `e019` and for every earlier
test file; the six fingerprints; for every check of E019 that has a figure, the engine's
figure; the two measured items; anything not done, and any place where the code could not
follow the plan.
