# E006. The engine with each species in its own block of memory

**Written 2 Dec 2026, before anything is changed or run. Step 1, part 1a.**

## The question

Can the engine take the memory layout and the kept threads measured in E005, with every result
unchanged, and reach the speed the measuring program reached?

It serves: Q3. It also puts the engine's memory in the form the graphics card needs (E003).

## What is changed

Only how the engine holds and computes dissolved matter, not what any law says.

- Each species is held in its own block (index `s × W × H + y × W + x`).
- The bytes saved and fingerprinted stay exactly as now, in the old order.
- A run of many steps keeps its threads for the whole run. A single step works as before.
- Overflow checks stay on. The slow reference form of L1 stays, for comparison.
- Pieces of matter (law L2) are computed as now, inside the same kept threads.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | Every test of E001, E002 and E004, with the test files unchanged except where they read a cell directly | All pass |
| 2 | The fingerprints of E001 checks 4 and 12 | `b6ad282e3e0168c6`, `af1a177b11c2ba3a` |
| 3 | The fingerprints of E004 check 13 | `acb96ebd52d20d83`, `f475c7c1f9712355` |
| 4 | The large world of E003 check 5 (1,024 by 512, 8 species, 500 steps) | `ce30539dd3caa0a9` |
| 5 | A run of 500 steps in one call against 500 single steps, on 1, 3, 6 and 12 threads, for a world with dissolved matter and the heap of 54 | One fingerprint |
| 6 | A file saved by the engine before this change, loaded by the engine after it, and saved again | Byte for byte the same file |

## Predictions, written before the run

- All six checks pass.
- **Speed for 1,024 by 512 with 8 species: at least 280 million updates per second on one thread
  and at least 950 million on six** (the engine now: 174 and 462; the measuring program with
  checks: 310 and 1,057). The lead allows a tenth below the measuring program because the engine
  carries more than the program did.

## What a no would mean

- **A fingerprint changes:** the change is not the same law. It is not merged.
- **Check 6 fails:** saved worlds would no longer load. It is not merged.
- **Slower than predicted:** not a no. The difference from the measuring program is found before
  anything else is built on the engine's speed.

## Machine time

Under fifteen minutes.
