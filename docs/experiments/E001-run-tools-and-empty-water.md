# E001. The run tools, and empty water

**Written 2 Dec 2026, before anything is built or run. Step 1a of the plan.**

## The question

Can a world of integers be made that conserves exactly, repeats exactly on any number of threads
and on a second machine, can be saved and branched, and is fast enough to be worth building on?

It serves: vision 2 ("Conserving", "Repeatable"); D9; choice 9 of the specification; law L1
(`docs/spec/laws.md`).

## What is built

The first part of the engine, in its own folder, using nothing from the existing code (D3):

- a grid of cells holding integer amounts of several dissolved species;
- law L1;
- saving, loading, and continuing from a saved state;
- a fingerprint of a state (one number that differs if anything in the state differs);
- processes that can be turned off, of which there is so far one: spreading;
- a tool that refuses to run an experiment whose file is not committed, and prints that file's hash;
- a picture of a state;
- a measure of speed.

Nothing alive, no matter in the water, no light.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | **Conservation.** A world 64 by 48 with 3 species, filled unevenly, run 1,000 steps | The total of each species is identical at every step |
| 2 | **Never negative** in the same run | No cell below zero at any step |
| 3 | **The hand case of L1.** A column of three cells, one cell wide, holding 80, 0, 0 at `d = 1/8` | 70, 10, 0 after one step; 63, 16, 1 after two |
| 4 | **Threads.** The same world run 500 steps on 1, 2, 3, 6 and 12 threads | Five identical fingerprints |
| 5 | **Branch.** Run 300 steps, save, load, run 200 more; against 500 steps straight | Identical fingerprints |
| 6 | **Turned off.** With spreading off, 100 steps | Every amount unchanged; the count of steps advanced |
| 7 | **Coming to rest.** A small world left to run until nothing moves | It stops changing; every pair of neighbours then differs by less than `den / num` |
| 8 | **The edges.** An amount placed in the last column | It reaches the first column directly; totals unchanged |
| 9 | **Saving.** Save, load, save again | The two files are identical byte for byte |
| 10 | **No floating-point numbers** anywhere in the engine's code | None found |
| 11 | **The gate.** The tool asked to run an experiment file that is not committed | It refuses |
| 12 | **A second machine.** The fingerprint of one fixed world after 200 steps, on this PC and on the laptop | Identical. If the laptop cannot be reached, this check is reported as not run |

## Predictions, written before the run

- Checks 1 to 11 pass. If one fails, the fault is in the code, since each follows from L1 by the
  hand working in `docs/spec/laws.md`. Check 7 is the one the lead is least sure of: a world could
  cycle between two states instead of stopping.
- **Speed:** between 10 million and 100 million updates of one species in one cell per second on
  one processor core, for a world 1,024 by 512 with 8 species. On 6 cores, at least 3 times the
  speed of one.

## What a no would mean

- **Checks 1, 2, 4, 5 or 12 fail and cannot be corrected:** integer arithmetic as chosen (choice 9)
  does not give what the vision requires, and the choice is revised on that evidence.
- **Speed below the prediction:** not a no. It is the first figure for Q3 and goes into the sizes
  of every later world.

## Machine time

Under ten minutes for all checks.

## Result

Not yet run.
