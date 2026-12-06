# Build B028: copying turned on, or off, in a saved world

**Written by the lead, 6 Dec 2026, 08:38, on paper, by decision 6 of plan check 15. For a
builder (Sonnet). NOT TO BE STARTED before the plan check that follows E037. It is what
experiment E038 needs: law L13's first world run starts from a settled world that
exists, and the engine can only turn copying on when a world is made.**

No world run is part of this build. It is one command and its tests.

## Rules

- The law is fixed (`docs/spec/laws.md`, L13; `docs/spec/worked/L13.py`). Nothing in the
  step, in the copy, or in what is recorded changes.
- No design choices. Data layouts are yours.
- The engine stays repeatable. Standard library only; `#![forbid(unsafe_code)]` stays;
  cargo `--offline`.
- Every existing test passes unchanged. Never change an expected figure or a pass line.

## The command

`fe copy-errors --in A --out B --errors N`

- `A` is a saved world with the genome on (`GENOME`). Without it: an error naming the
  reason, and no file.
- `N` from 1 to 65,535: `B` is `A` with the process `COPY` on and the world's chance of
  error `err = N`. If `A` already has `COPY` on, its `err` becomes `N`.
- `N` = 0: `B` is `A` with `COPY` off and no section for `err`. The table of genomes and
  the genome each unit carries stay as they are.
- `N` missing, not a whole number, or above 65,535: an error and no file.
- Nothing else in the world changes: not the step, not a piece, not the table, not the
  order of anything.
- It prints one line: the step, the number of genomes in the table, and `copy on, N of
  65536` or `copy off`.
- The usage text of `fe` names it.

## Tests (`engine/tests/b028.rs`)

1. **The same world as made with it on.** `fe new-world` with `--genome start
   --copy-errors 16384`, and the same `new-world` without `--copy-errors` followed by
   `copy-errors --errors 16384`: the two files are equal byte for byte. Use the world of
   test 10 of `b024.rs`.
2. **On, then off, is the world it was.** A world with the genome and without copying,
   run 1,000 steps and saved; `copy-errors --errors 1024` and then `--errors 0` on the
   result: the last file equals the save byte for byte.
3. **Changing the chance.** A world with `err` 16,384, `copy-errors --errors 1024`: equal
   byte for byte to the same world made with `--copy-errors 1024`.
4. **Copying on changes nothing until a genome changes.** The world of test 10 of
   `b024.rs`, run 3,000 steps with copying off; and the same world given `copy-errors
   --errors 1`, run 3,000 steps. Report the `errors` and `nothings` columns at the end of
   the second. If both are 0: `fe units` and `fe genome` print the same for the two end
   files, and every column of `totals.tsv` that both runs have is equal, record for
   record. If not both 0, say so and compare up to the record before the first error
   line; do not change the chance to get zeros.
5. **A run from it is the law.** The world of test 6 of `b026.rs`, made there with
   `--copy-errors 16384`: made instead without it and given `copy-errors --errors
   16384`, its run of 3,000 steps ends in the same bytes as that test's run.
6. **Refusals.** A world without the genome; `--errors` missing; `--errors 65536`;
   `--errors -1`; `--errors x`. Each gives an error and writes no file.

Expected: 254 tests pass (248 and these six) and the one known failure
(`e17_check7_daughters_part`).

## What to hand back (numbers, not readings; under 200 words)

1. The commit on your branch.
2. The full suite: passed, failed, the names of the failing tests, the log's path.
3. Each of the six tests: pass or fail; for test 4 the two counts it reports.
4. The program at `D:/Work/Delpat/builds/tmp/b028/fe-b028.exe`.
5. Every place where you were unsure what is asked, with what you did.
6. What you did not do. Never "works" for something not run.
