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

## Result

**Run 2 Dec 2026. Engine at commit c20bbb5 (branch `engine-1a-planes`), built by a Sonnet builder
from plan B005 and merged into `pen-a2`. Nothing above this line was changed after the run.**

**Verdict: yes, with one fault to fix before the kept threads are relied on.**

| # | Check | Result |
|---|---|---|
| 1 | Every test of E001, E002 and E004 | All pass (11, 4 and 17); no existing test was edited |
| 2 | E001 checks 4 and 12 | `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, unchanged |
| 3 | E004 check 13 | `acb96ebd52d20d83`, `f475c7c1f9712355`, unchanged |
| 4 | The large world of E003 check 5 | `ce30539dd3caa0a9` on 1 and 6 threads |
| 5 | One run of 500 steps against 500 single steps, 1, 3, 6, 12 threads, dissolved matter and the heap of 54 together | One fingerprint, `5cf394fdf1a27dd8` |
| 6 | Two files saved before the change (one with dissolved matter, one with the heap of 54), loaded and saved again | Byte for byte the same (8,252 and 17,184 bytes) |

The builder ran everything. The lead reran every test, and compared the engine's pieces with the
lead's own program again, since pieces are now stepped inside the kept threads: identical in all
six comparisons, the heap of 54 at 20,000 steps among them.

**Speed, in millions of updates per second** (builder's, middle of three; 1 / 6 / 12 threads):

| World | 2 species | 8 species | 16 species |
|---|---|---|---|
| 256 by 128 | 237 / 814 / 609 | 257 / 1,025 / 1,330 | 374 / 1,073 / 1,528 |
| 1,024 by 512 | 367 / 1,038 / 1,276 | 265 / 1,017 / 1,150 | 369 / 1,031 / 1,022 |
| 2,000 by 1,000 | 259 / 950 / 958 | 254 / 967 / 991 | 254 / 1,060 / 1,081 |

The lead's rerun at 1,024 by 512 with 8 species: 311 on one thread, 1,013 on six.

**Prediction against result.**

- *All six checks pass:* they do.
- *At least 280 million on one thread:* 265 by the builder, 311 by the lead. The one-thread
  figures vary between 237 and 374 across the table for no reason the lead can name, so this
  prediction is neither clearly met nor clearly missed.
- *At least 950 million on six threads:* 1,017. Held.

**The fault.** The engine checks every multiplication and addition for overflow and stops with a
message if one occurs. With threads kept running, an error in one thread leaves the others
waiting for it, so the run would hang where it should stop. The builder reported this. Until it
is mended the overflow checks cannot be relied on to stop a run. A mend is with the builder, with
a test that a deliberate error ends the run with a message.

**What it means for Q3.** The engine itself now spreads dissolved matter at about 1,000 million
updates per second on six threads, about twice what it did, with every result identical; and its
memory is in the form the graphics card computes fastest. The example world of Q3 (2,000 by
1,000 cells, 20 spreading quantities) would take about 40 milliseconds a step on the processor,
about 25 steps per second, and about 4 milliseconds on the card.

### The fault mended (2 Dec 2026, engine e8af6a1, merged)

An error in one kept thread now stops the run and is passed on with its own message. The new test
makes law L1 overflow on purpose on 1, 6 and 12 threads; each time the run ends at once with
"attempt to multiply with overflow". The lead reran the whole suite under a time limit: all pass,
every fingerprint unchanged, nothing hangs. Speed after the mend (builder): 285, 1,003 and 1,062
million updates per second on 1, 6 and 12 threads at 1,024 by 512 with 8 species, so the mend
costs nothing measurable. The overflow checks can be relied on again.
