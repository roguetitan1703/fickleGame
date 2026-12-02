# E005. The processor, with each species in its own block of memory

**Written 2 Dec 2026, before anything is built or run. Step 1, part 1a.**

## The question

E003 found that the graphics card computes law L1 up to 16 times faster when each species is held
in its own block of memory. Does the processor gain from the same layout? And does starting the
threads once, in place of at every step, change what six threads give?

It serves: Q3. It also decides the engine's memory layout before more laws are built on it.

## What is built

Inside the measuring program `gpu/`, not the engine: law L1 on the processor with each species in
its own block (index `s × W × H + y × W + x`), the same arithmetic as the engine's fast form, with
threads started once and kept for the whole run. The engine is not changed.

## The checks

| # | Check | Pass |
|---|---|---|
| 1 | E001 check 4 world, 500 steps | Fingerprint `b6ad282e3e0168c6` |
| 2 | E001 check 12 world, 200 steps | Fingerprint `af1a177b11c2ba3a` |
| 3 | The large world of E003 check 5, 500 steps, on 1, 3, 6 and 12 threads | `ce30539dd3caa0a9` each time |

## Measured

Updates per second on 1, 6 and 12 threads, for 2, 8 and 16 species, at 256 by 128, 1,024 by 512
and 2,000 by 1,000; and the engine as it is (`fe bench`) for the same worlds on 1 and 6 threads.
Also the card's third layout on the AMD graphics part, for 8 and 16 species at 2,000 by 1,000.

## Predictions, written before the run

- The three checks pass.
- **One thread: at least 1.3 times the engine's present rate** at 8 species, 1,024 by 512 (at
  least 230 million against 177 million). The lead's reason is thin: neighbouring numbers of one
  species then lie next to each other in memory. The lead does not know whether the compiler can
  compute several cells at once with 64-bit multiplication on this processor.
- **Threads kept running: six threads give at least 4 times one thread on the smallest world**
  (the engine gave 1.7). If so, the engine's poor figure there was the cost of starting threads.
- No prediction for the largest world, where E002's unproven statement about memory would bite.

## What a no would mean

- **A fingerprint differs:** the program is wrong; nothing is concluded.
- **No gain on one thread:** the layout matters on the card and not on the processor. The engine's
  layout is then chosen for the card alone, if the card is used.
- **Six threads still under 4 times one on the smallest world:** starting threads was not the
  cause, and what limits the threads is still unknown.

## Machine time

Under fifteen minutes.

## Result

**Run 2 Dec 2026. Program `gpu/` at commit 61a5843 (branch `gpu-check-e005`), merged into
`pen-a2`. The engine was not changed. Nothing above this line was changed after the run.**

**Verdict: the checks pass; one prediction held and one failed; and the comparison has a flaw the
lead did not foresee, so the cause of the gain is not yet separated.**

| # | Check | Result |
|---|---|---|
| 1 | E001 check 4 world | `b6ad282e3e0168c6` |
| 2 | E001 check 12 world | `af1a177b11c2ba3a` |
| 3 | Large world on 1, 3, 6, 12 threads | `ce30539dd3caa0a9` each time |

The lead reran the checks and three of the speed runs and got the same (372, 1,061 and 1,068
million where the builder had 335, 1,092 and 1,106).

**The new program, in millions of updates per second** (builder's, middle of three; for 2, 8 and
16 species):

| World | 1 thread | 6 threads | 12 threads |
|---|---|---|---|
| 256 by 128 | 341 / 341 / 337 | 875 / 1,106 / 1,087 | 616 / 1,283 / 1,381 |
| 1,024 by 512 | 315 / 335 / 365 | 1,066 / 1,092 / 1,041 | 1,337 / 1,064 / 972 |
| 2,000 by 1,000 | 372 / 369 / 347 | 1,102 / 1,125 / 1,105 | 1,144 / 1,111 / 1,145 |

**The engine as it is** (1 thread, then 6 threads; for 2, 8 and 16 species):

| World | 1 thread | 6 threads |
|---|---|---|
| 256 by 128 | 132 / 175 / 186 | 149 / 307 / 365 |
| 1,024 by 512 | 133 / 174 / 185 | 320 / 462 / 504 |
| 2,000 by 1,000 | 130 / 177 / 186 | 355 / 501 / 536 |

**The card's third layout on the AMD graphics part:** 1,726 million with 8 species and 1,693
million with 16, at 2,000 by 1,000.

**Prediction against result.**

- *The three checks pass:* they do.
- *One thread at least 1.3 times the engine:* 335 against 174 million, 1.9 times. Held.
- *With threads kept running, six threads give at least 4 times one on the smallest world:*
  **failed.** They give 2.6 to 3.2 times (the engine gave 1.1 to 2.0). Keeping the threads
  running helped and did not reach the line. By what the file said: starting threads was part of
  the cause, and what limits the threads is still not known. Six threads give about 1,100
  million at every size, the smallest included, and that world is small enough to stay in the
  processor's own fast memory. So the limit is not the speed of main memory, and the statement
  in E002 that it is, is now contradicted for this program.

**The flaw.** The new program differs from the engine in three ways at once: the layout, the
threads kept running, and one the lead did not ask about. The engine checks every addition and
multiplication for overflow; the new program does not (it cannot overflow inside the limits of
L1, and its results are identical). So the 1.9 times on one thread is not yet evidence for the
layout. One more run separates them: the new program with the checks put back.

**What it means for Q3.**

- On this PC, for spreading: the processor reaches about 1.1 thousand million updates per second
  with results identical to the engine's, twice what the engine gives now. The GTX 1650 gives 9.6
  thousand million and the AMD graphics part 1.7 thousand million, both more than the processor.
- A machine with no separate card still gains from its built-in graphics part, by this one
  measurement.
- The engine's memory layout is the lead's to decide after the one run above.

### The one run that separates them (2 Dec 2026, program 19f0011, merged)

The same program with the engine's overflow checks put back; all three checks pass with the same
fingerprints. Millions of updates per second, 8 species, with checks / without:

| World | 1 thread | 6 threads |
|---|---|---|
| 256 by 128 | 312 / 340 | 989 / 1,068 |
| 1,024 by 512 | 310 / 356 | 1,057 / 1,081 |
| 2,000 by 1,000 | 312 / 342 | 1,065 / 1,126 |

(Builder's figures. The lead's rerun at 1,024 by 512: 369 / 371 on one thread, 1,053 / 1,101 on
six.) The checks cost between nothing and 13%. With them kept, the program still gives 1.8 times
the engine on one thread and 2.2 times on six. So the gain comes from the layout and the kept
threads, not from dropping the checks.

**Decided by the lead.** The engine holds each species in its own block of memory, keeps its
threads running through a run, and keeps its overflow checks. What it saves and fingerprints
stays byte for byte as now. Built and tested as E006.
