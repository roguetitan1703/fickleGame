# Build B027: a print of what each unit holds in its pools

**Written by the lead, 5 Dec 2026, by plan check 13's decision 2 (plan check 12's
decision 3). For a builder (Sonnet). A print only: nothing a world holds or does changes.
It builds on build B026 merged in `pen-a2`.**

## Rules

- No world, save or record changes by a byte. Every existing test gives what it gave.
- Without the new option `fe units` prints exactly what it prints now.
- No design choices: the columns and their order are given here.
- Standard library only; `#![forbid(unsafe_code)]` stays; cargo `--offline`.

## What is built

`fe units FILE --pools`: the print of `fe units FILE` with ten more columns at the end
of every line, in this order, each the whole number the world holds:

| Column | What |
|---|---|
| `p_ox_a`, `p_red_a`, `p_ox_b`, `p_red_b`, `p_ox_c`, `p_red_c` | the unit's own pools of the oxidised and the reduced form of A, B and C |
| `p_oxidant` | the unit's own pool of oxidant |
| `w_ox_a`, `w_ox_b`, `w_ox_c` | the dissolved oxidised A, B and C of the cell of water the unit's centre is in (the cell law L4's uptake draws from) |

The header line gains the ten names. The option may stand before or after the file's
name. A world whose units have no pools (if such a world can be saved) prints 0.

## Tests (`engine/tests/b027.rs`)

1. **The print without the option is unchanged.** For the world of test 10 of
   `b024.rs` run 1,000 steps: `fe units` gives the same bytes as the program of build
   B026 gave (take its fingerprint from `fe-b026.exe` in your temp folder's sibling
   `D:/Work/Delpat/builds/tmp/b026/` before you change anything), and its lines are the
   first 24 columns of the lines of `fe units --pools`.
2. **The pools add up.** In the same world, the sum over all units of each of the seven
   pool columns equals what the world's totals give for it at that step (the columns
   `pool_ox_A`, `pool_red_A`, `pool_ox_B`, `pool_red_B`, `pool_ox_C`, `pool_red_C` and
   `oxidant_pools` of `totals.tsv`).
3. **The water's columns are the cell's.** For every unit of that world the three `w_`
   columns equal the dissolved oxidised amounts of the cell at the unit's row and
   column, read from the world in the test.
4. **A world without a genome prints too** (the world of test 1 of `b023.rs`, or any
   hand-made world a test already makes): tests 2 and 3 on it.

Expected: four more tests pass than the suite has on the commit your branch is cut from,
and the one known failure (`e17_check7_daughters_part`) stays.

## What to hand back (numbers, not readings)

1. The commit on your branch.
2. The full suite: passed, failed, the names of the failing tests, the log's path.
3. Each of the four tests: pass or fail.
4. The program at `D:/Work/Delpat/builds/tmp/b027/fe-b027.exe`.
5. Every place where you were unsure what is asked, with what you did.
6. What you did not do. Never "works" for something not run.
