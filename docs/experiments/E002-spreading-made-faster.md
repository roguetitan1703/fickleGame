# E002. The same spreading, computed faster

**Written 2 Dec 2026, before anything is changed or run. Step 1a of the plan.**

## The question

Can law L1 be computed several times faster with every result unchanged, bit for bit?

It serves: Q3 (cost). E001 measured 19 million updates per second on one core, which is too slow
for the worlds we need (see the result of E001).

## What is changed

Only how the engine computes L1, not what L1 says. E001 used 128-bit arithmetic and a division for
every neighbour, and made a new copy of the world at every step. The change:

- 64-bit arithmetic, which the two limits now written into L1 make safe;
- a shift in place of the division, which gives the same rounding toward zero when written with
  care;
- two copies of the world kept and swapped, not one made new each step.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | Every check of E001 | All pass |
| 2 | The fingerprint of E001 check 4 | Still `b6ad282e3e0168c6` |
| 3 | The fingerprint of E001 check 12 | Still `af1a177b11c2ba3a` |
| 4 | The old and the new computation, step by step for 300 steps, on a world with amounts up to the limit (2 to the power 46) and `den` at each of 8, 1,024 and 65,536 | Identical cells at every step |
| 5 | A world outside the limits (`den` not a power of two, or an amount above the limit) | The engine refuses it with a message; it does not compute a wrong answer |

## Predictions, written before the run

- All five checks pass.
- **Speed on one core at least 3 times that of E001:** at least 57 million updates per second for
  the same world (1,024 by 512, 8 species). The lead's reason: a 128-bit division costs several
  times more than a 64-bit shift. The lead has not measured this and could be wrong about how much
  of the time the division takes.

## What a no would mean

- **A fingerprint changes:** the faster computation is not the same law. It is not used.
- **Faster by less than 3 times:** not a no. It says the division was not the main cost, and the
  next thing to measure is where the time goes.

## Machine time

Under ten minutes.

## Result

**Run 2 Dec 2026. Engine at commit 7f4f9b0 (branch `engine-1a-fast`), built by a Sonnet builder
from plan B002 and merged into `pen-a2`. Nothing above this line was changed after the run.**

**Verdict: yes.**

| # | Check | Result |
|---|---|---|
| 1 | Every check of E001 | All pass, with the test file unchanged |
| 2 | The fingerprint of E001 check 4 | `b6ad282e3e0168c6`, unchanged |
| 3 | The fingerprint of E001 check 12 | `af1a177b11c2ba3a`, unchanged |
| 4 | Old and new computation step by step for 300 steps at three values of `den`, with amounts up to the limit | Identical cells at every step |
| 5 | A world outside the limits | Refused, in all three cases tried |

The builder ran everything; the lead reran everything on the builder's committed code and got the
same fingerprints.

**Speed, in updates per second, for the same world as E001** (lead's run; the builder's figures
are within 10% of these):

| | E001 | E002 | Times faster |
|---|---|---|---|
| One core | 19.1 million | 149.5 million | 7.8 |
| Six threads | 83.4 million | 446.8 million | 5.4 |
| Twelve threads | 98.4 million | 496.3 million | 5.0 |

**Prediction against result.** At least 3 times faster on one core was predicted; it is 7.8 times.
The lead's estimate was too cautious, and the lead had not predicted the next point at all: six
threads are now only 3.0 times one thread, where in E001 they were 4.4 times. The computation is
no longer the limit; moving the numbers through memory is.

**What it means for Q3.** The world used as an example in E001 (2,000 by 1,000 cells, 20
quantities spreading: 40 million updates per step) would now run at about 11 steps per second on
six threads, where it was 2. If a generation takes a thousand steps, a thousand generations of
spreading alone would take about a day. That is workable for small worlds and still too slow for
large ones. What remains to try, each to be measured: fewer cells per unit; not spreading every
quantity at every step; the graphics card.

**Departures from the build plan:** none.
