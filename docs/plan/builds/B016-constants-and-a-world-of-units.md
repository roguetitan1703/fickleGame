# Build plan B016: constants as values of the world, and a world of units

For a builder. The lead's plan, 4 Dec 2026. It serves experiment E020
(`docs/experiments/E020-the-constants.md`): read that first. **It starts after build B015
(the circulation) is merged into `pen-a2`.** Where the code cannot follow this plan, or a
choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types; the
GNU toolchain; `--offline`. Do not edit `docs/` or `gpu/`. No law changes: with the trial
values every saved byte and fingerprint is as before, every earlier test passes as before,
and files saved before this build load and save byte for byte. Every result is the same on
any number of threads.

## Part 1: three constants become values of the world

| Value | Trial value | Where it is now | What it is |
|---|---|---|---|
| `kt` | 2 | `makeup.rs`, `KT` | The capacity of one unit of built B, in 1,024ths (law L9) |
| `kd` | 768 | `chem.rs`, `KD` | The rate of self-digestion for a share of B of one (law L7) |
| `kl` | 1 | new | The leak of the store is `(E × kl) >> 12` a step (law L7 has `E >> 12`, which is `kl = 1`) |

They are held by the world, saved in a new section of the save file that is written only
when one of them differs from its trial value, and refused with a message when out of
range: `kt` 1 to 1,024; `kd` 1 to 8,192 (so that the rate stays under law L5's limit of an
eighth at the greatest warmth); `kl` 1 to 64.

## Part 2: a command that makes a world with units in it

`fe new-world --width W --depth H --dissolved N --light N --kt N --kd N --kl N --ks N
--t0 N --tds N --flow cw,cd,cs,cq,nc --units N --seed S --divide-at N --share N --out FILE`

- Every cell holds `N` of each of the three oxidised forms and nothing else. Light of `N`
  enters each top cell in each of the two wavebands, and the water takes 8 and 4 in 1,024
  a cell, as the case `growing` has it. Heat law on with `ks`, `t0`, `tds`; every block
  starts at `t0` for each of its cells. The flow of law L11 with the five numbers given.
- `--units N` (0 allowed): `N` pieces made exactly as the case `growing` of law L10 makes
  its piece (a hundred thousand million of each element built, the same drives, water and
  levels), but with the adhesion of both halves 0, dividing when built matter reaches
  `--divide-at` with the share `--share`. Their centres are drawn with the world's own
  random numbers from `--seed`: across anywhere, down between rows 32 and 224, in order of
  number; a place within four radii of an earlier unit is drawn again.
- The processes on: spreading, movement, matter in the way, exchange, the chemistry, light
  without scattered light, self-digestion, heat, make-up, division, the circulation.

`fe run FILE --steps N --record DIR --every N --save-every M --threads T` runs it (extend
the existing `run` if it lacks an option).

## Tests (`engine/tests/b016.rs`)

1. A world made with the trial values of `kt`, `kd`, `kl` saves no new section, and the case
   `growing` gives the same saved bytes as before this build.
2. The case `thirds` of law L9 with `kt = 6`, `kd = 2304`, `kl = 3`, light of 12,000,000,000
   entering each top cell in each waveband and 3,000,000,000 of each oxidised form in every
   cell (give `fe case` the options `--kt`, `--kd`, `--kl`, `--light`, `--dissolved` for
   this). From the lead's program (`L9.py` with `L9.KT = 6`, `L7.KD = 2304`, `L7.KLN = 3`),
   the built matter of A, B and C, then the usable energy: after 1 step 99926853179,
   99926853179, 99926853180 and 5417014056; after 30 steps 99805517106, 99805517101,
   99805517100 and 48526861927; after 600 steps 113023020517, 113023020511, 113023020517
   and 639022789644, with radius 139,320. Every figure exact.
3. Out-of-range values are refused.
4. `new-world` with 16 units and one seed, twice: the same file. With another seed: a
   different file. No two units within four radii.
5. A world of 504 by 504 cells with 16 units run 500 steps on 1 and 6 threads, and saved at
   250 steps, loaded and run on: the same saved bytes.

## Then run E020

When the tests pass, run the worlds of E020 as its file says, **with its two sections
"Added 4 Dec 2026" read first** (the lifeless world is run 500 cells wide for the 200,000
steps and 2,000 wide for 20,000; all three scales of the small world are still run), with
records under
`D:/Work/Delpat/builds/tmp/e020/` (never on C:; a save of the full world is 124 MB, so
save the lifeless world only at the end, and the small worlds every quarter of their run).
For the lifeless world use `ks = 16`. For the small worlds use `ks = 16` at scale 1, 48 at
scale 3 and 160 at scale 10, `tds = 34`, and for `t0` the temperature the lifeless world's
top row of blocks settles at (report the figure you used). Keep the record folders (not
the saves of the lifeless world) until the lead has read them, and say where they are.

## Git

`git fetch origin`, then `git switch -c engine-1e-constants origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1e-constants`. Never push to `main` or `pen-a2`. Never use
`git stash`. At most two heavy jobs run at once on this PC across all sessions: look before
each build, test or run.

## Report back, in under 300 words, numbers only

Branch and last commit; pass and fail counts; the six fingerprints; for E020, each check
with pass or fail, and every measured item at each scale as its file lists them; the output
of `fe observe` for the three small worlds, by path, not pasted; anything not done.
