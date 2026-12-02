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
