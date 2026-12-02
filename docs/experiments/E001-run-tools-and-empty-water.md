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

**Run 2 Dec 2026. Engine at commit ca76662 (branch `engine-1a`), built by a Sonnet builder from
plan B001 and merged into `pen-a2`. Nothing above this line was changed after the run.**

**Verdict: yes, on one machine. Check 12 was not run.**

| # | Check | Result |
|---|---|---|
| 1 | Conservation | Pass. The total of each of 3 species identical at each of 1,000 steps |
| 2 | Never negative | Pass |
| 3 | The hand case | Pass. 70, 10, 0 then 63, 16, 1, as worked by hand |
| 4 | Threads | Pass. Fingerprint `b6ad282e3e0168c6` on 1, 2, 3, 6 and 12 threads |
| 5 | Branch | Pass |
| 6 | Turned off | Pass |
| 7 | Coming to rest | Pass. It stopped at step 466, and every pair of neighbours then differed by less than 8 |
| 8 | The edges | Pass |
| 9 | Saving | Pass |
| 10 | No floating-point numbers | Pass |
| 11 | The gate | Pass. An uncommitted file was refused |
| 12 | A second machine | **Not run.** The laptop did not answer on the network. The fingerprint to match there is `af1a177b11c2ba3a` |

**Who ran what.** The builder ran all checks. The lead then reran them on the builder's committed
code and got the same fingerprints. The lead also wrote the law, the random fill and the
fingerprint a second time, separately, in a short Python script, and it gives `af1a177b11c2ba3a`
for the world of check 12: the same as the engine. So the engine does what L1 says, not merely
the same thing twice.

**Predictions against results.**

| Prediction | Result |
|---|---|
| Checks 1 to 11 pass | All passed |
| Check 7 might cycle and never stop | It stopped, at step 466 |
| 10 to 100 million updates per second on one core | 19.0 million (lead's run; the builder measured 19.3 million) |
| At least 3 times that on 6 cores | 83.4 million: 4.4 times. On 12 threads 98.4 million: 5.2 times |

**What the speed means (the first figure for Q3).** One update is one species in one cell for one
step. A world 2,000 cells wide and 1,000 deep, which is 500 by 250 units at four cells to a unit,
with 20 quantities spreading, needs 40 million updates per step. On 6 cores that is about 2 steps
per second for the spreading alone, before any matter, light or life. That is too slow for worlds
of that size run for thousands of generations. The law is computed in the most cautious way
(128-bit arithmetic with a division for every neighbour); it can be made faster without changing
any result, and the fingerprints of this experiment are the test that nothing changed.

**Departures from the build plan**, reported by the builder: a `Cargo.lock` file was committed,
which the plan did not name; temporary files of the tests go in the system's temporary folder.
Neither affects a result.

**Not traced:** nothing needed tracing; every check has a single cause.
