# Build plan B017: where units are placed, and a list of the pieces of a save

For a builder. The lead's plan, 5 Dec 2026. It serves experiment E021
(`docs/experiments/E021-a-unit-in-open-water.md`): read that first. Where the code cannot
follow this plan, or a choice is missing, stop and report; do not guess.

## Rules

Work only inside `engine/`. Standard library only; no `unsafe`; no floating-point types; the
GNU toolchain (`cargo +stable-x86_64-pc-windows-gnu ... --release --offline`). Do not edit
`docs/` or `gpu/`. No law changes: every saved byte and fingerprint is as before, every
earlier test passes as before (`cargo test` stops at the first failing file, and
`e17_check7_daughters_part` is a known failure: run with `--no-fail-fast`). Every result is
the same on any number of threads.

## Part 1: `fe new-world --rows A,B`

- The centre of each unit is drawn down between rows `A` and `B` in place of 32 and 224.
  Default `32,224`: with the default the file made is byte for byte what it is now.
- Refused with a message unless `4 <= A < B` and `B + 4 <= depth`. The present refusal of a
  world under 224 rows deep becomes this one (so a world of 24 by 24 cells with
  `--rows 8,16` is allowed).
- `--flow 0,0,0,0,0` means no circulation, as now. Say in the report if it does not.
- `--divide-at 0` means the units never divide. If 0 already means something else, stop
  and report.

## Part 2: `fe units FILE`

Prints one line for each piece of a save, in order of number, tab-separated, with a header:
number, row of its centre (cells), column (cells), built A, built B, built C, store, the
rate of self-digestion it holds, its radius. Then one line `pieces N living M`, where
living counts pieces whose built matter (A plus B plus C) is over 1,000,000,000.

## Tests (`engine/tests/b017.rs`)

1. `new-world` with 16 units and no `--rows`: the same bytes as with `--rows 32,224`, and
   the same fingerprint as B016's test 4 world gives now (take the figure before changing
   the code).
2. `--rows 8,40`, 16 units, world 504 by 504: every centre lies in rows 8 to 40; no two
   within four radii.
3. A world of 24 by 24 cells, `--rows 8,16`, one unit, no flow: made; run 100 steps on 1
   and 6 threads: the same bytes.
4. `--rows 2,40`, `--rows 40,8`, and `--rows 8,250` in a world 252 deep: refused.
5. `fe units` on the world of test 2: 16 lines, the rows as test 2 found, `pieces 16
   living 16`.

## Then run E021

Exactly as its file lists, all records under `D:/Work/Delpat/builds/tmp/e021/` (never on
C:). In every run: `--tds 0 --t0 64000000000`, `--ks` 16, 48 or 160 for scales 1, 3, 10;
`--kt` 2, 6, 20; `--kd` 768, 2304, 7680; `--kl` 1, 3, 10; `--light` 4, 12, 40 thousand
million; `--dissolved` 1, 3, 10 thousand million; the flow of world E is
`252,256,16,17,4`; part 1's worlds A to D have `--flow 0,0,0,0,0`; no `--scatter`.
Record every 100 steps (every 20 at scale 10); save as E021 says. Keep saves small in
number: the worlds are small (a save of world E is about 16 MB).

Before each run look at what else runs (`tasklist`): at most two heavy jobs on this PC
across all sessions. Say for each timing whether the machine was quiet.

Give the lead numbers, not readings. For every run: the output of `fe observe` and of
`fe units` for each save, as files, by path. Then these tables in the report:

- Part 1, each world: built matter (A plus B plus C) and store at steps 1,000, 2,000,
  3,000, 4,000; the ratio of built matter at 3,000 to 2,000; the unit's row.
- Part 2, each scale and seed, by band of 16 rows: number of units; least, middle and
  greatest of built matter at the end over that at the half.
- Part 3, each run: pieces and living pieces at each quarter and the end; greatest number
  of living pieces; divisions; moves cut short.
- Checks 1 to 4, each pass or fail with the figure.

When the lead has read them the lead deletes the folder; do not delete it yourself.

## Git

`git fetch origin`, then `git switch -c engine-1f-rows origin/pen-a2`. Plain commit
messages, no co-author or "generated with" lines. Push with
`git push -u origin engine-1f-rows`. Never push to `main` or `pen-a2`. Never use
`git stash`.

## Report back, in under 300 words plus the tables

Branch and last commit; pass and fail counts of the tests; the tables; the paths; anything
not done or done differently.
