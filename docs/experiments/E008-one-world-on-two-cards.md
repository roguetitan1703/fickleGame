# E008. One world divided between the two graphics parts

**Written 2 Dec 2026, before anything is built or run. Step 1, part "1a, graphics card". Om
asked on 2 Dec whether both graphics cards can be used together.**

## The question

Can one world be computed by this PC's two graphics parts together, with results identical to
one of them alone, and is it faster than the GTX 1650 alone?

It serves: Q3.

## A correction first

In E003 the lead wrote that dividing one world between two cards "is not expected to pay",
because moving the amounts costs more than a step. That reasoning was about moving the whole
world. Dividing a world needs only the rows at the join to be exchanged at each step: for a
world 2,000 cells wide with 16 species that is 2 rows, about half a megabyte, against 256
megabytes for the whole. The lead's statement was made without that distinction and is withdrawn
until this is measured.

## What is built

In the measuring program `gpu/`, not the engine. The world is cut across into an upper band on
one device and a lower band on the other. Each device also holds a copy of the other's row next
to the join. At each step both devices compute their band at the same time, then the two rows at
the join are exchanged. The arithmetic of law L1 is untouched, with each species in its own block
of memory as in the follow-up to E003.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | E001 check 4 world, cut at the middle, 500 steps | Fingerprint `b6ad282e3e0168c6` |
| 2 | The large world of E003 check 5, 500 steps, cut at 85%, at 50% and at 15% of its height | `ce30539dd3caa0a9` each time |
| 3 | Check 2 at 85% repeated five times in one run of the program and in two separate runs | One fingerprint throughout |

## Measured

Updates per second for 2,000 by 1,000 with 16 species (600 steps) and for 4,000 by 2,000 with 8
species (300 steps): the GTX 1650 alone; the AMD part alone; the two together with the cut at
85%, 80%, 70% and 50% of the height given to the GTX 1650. Also the time spent exchanging the
rows at the join, per step.

## Predictions, written before the run

- The three checks pass. Reason: each cell reads the same old values wherever it is computed.
- **The most the two together can give is the sum of the two alone, about 11.6 thousand million
  updates per second, 18% above the GTX 1650 alone.** The lead predicts between 0 and 15% above
  for the best cut, and that the cut at 50% is slower than the GTX 1650 alone, because the slower
  part then sets the pace. The lead has not measured what an exchange of two rows costs and could
  be wrong in either direction.

## What a no would mean

- **A fingerprint differs:** the division is wrong; nothing is concluded about speed.
- **No cut is faster than the GTX 1650 alone:** on this PC the second graphics part is better
  used for a separate world, which E003 measured at its full speed. That would not say what two
  cards of equal speed would give.

## What this does not answer

Two cards in two machines: a world cannot be divided between this PC and the laptop at any
useful speed, so those run separate worlds. Pieces of matter on a card: not yet built.

## Machine time

Under fifteen minutes.

---

## Result, 2 Dec 2026

**Identical: yes. Faster than the GTX 1650 alone: no, at any cut tried.** Built on branch
`gpu-check-e008` (only `gpu/` changed), merged the same day. The lead reran the three checks and
one pair of speeds after the merge.

### The checks

| # | Check | Result |
|---|---|---|
| 1 | E001 check 4 world, cut at the middle | Pass, `b6ad282e3e0168c6` |
| 2 | Large world, cut at 85%, 50%, 15% | Pass, `ce30539dd3caa0a9` three times |
| 3 | Cut at 85%, five times in one run and in two separate runs | Pass, one fingerprint throughout |

### Speed, in thousand million updates per second

| World | GTX alone | AMD alone | Cut 85% | Cut 80% | Cut 70% | Cut 50% |
|---|---|---|---|---|---|---|
| 2,000 by 1,000, 16 species, 600 steps | 9.80 | 1.60 | 7.62 | 7.14 | 5.06 | 3.16 |
| 4,000 by 2,000, 8 species, 300 steps | 9.71 | 1.82 | 8.12 | 8.38 | 5.60 | 3.33 |

The exchange of the rows at the join took 0.67 to 0.80 milliseconds per step. It is four
transfers through the processor's memory at each step: the two graphics parts are from different
makers, each has its own context, and OpenCL gives no direct copy between two contexts.

The lead's rerun on the second world: GTX alone 9.33, cut at 80% 7.72, exchange 0.74 ms per step.
The builder of law L3 was compiling at the time, so the lead's figures are the lower ones.

The best cut is 22% below the GTX alone in the first world and 14% below in the second.

### The predictions

- The three checks pass: **right.**
- The best cut between 0 and 15% above the GTX alone: **wrong.** It is 14 to 22% below.
- The cut at 50% slower than the GTX alone: **right** (a third of its speed).

### The arithmetic of why

One step of the first world is 32 million updates: 3.27 ms on the GTX alone, 20.0 ms on the AMD
part alone. If the bands are sized so both finish together (86% to the GTX), a step takes 2.81 ms.
The most the second part can save is therefore 0.46 ms per step, and the exchange costs 0.7 ms.
No cut of that world can gain.

One step of the second world is 64 million updates: 6.59 ms and 35.2 ms. Balanced (84% to the
GTX) it is 5.55 ms, a saving of 1.04 ms, less the exchange: 0.34 ms, 5%, was possible on paper.
It was not measured. This arithmetic gives the measured step at 80% and below to within 5%. At
85% the measured step is longer than it by 0.5 ms (first world) and 1.6 ms (second world). That
excess is **not explained**. The lead's guess, not measured: when the GTX sets the pace, waiting
for both parts at every step costs it time that it does not lose alone.

### What it means

- **On this PC a world runs on the GTX 1650 alone, and the AMD part runs a second, separate
  world.** The addendum to E003 measured that the two keep their full speeds when each has its
  own world (9.76 and 1.74).
- **Dividing a world between cards is correct**: the results are identical at every cut. It is
  available when there are two cards of similar speed. With two equal cards the saving would be
  half of every step and the same exchange would be small against it. That was not tested: there
  are not two equal cards here.
- **No law changes.** The division touches where a cell is computed, not what is computed.
- The lead's first statement in E003, that it "is not expected to pay", turns out true on this
  PC, for a measured reason and not the one given then: the cards are unequal (the second adds at
  most 16 to 19%), and the fixed cost of a step shared between two makers' cards is larger than
  that.

### Added 3 Dec: one wrong result, not explained

On 3 Dec, in one run of every card check (`fg all-checks`), the divided world cut at 15% gave
fingerprint `48514eb3dffdc035` where `ce30539dd3caa0a9` is right. The cuts at 85% and 50% in the
same run were right, and so were the five repeats at 85%. Another program was computing on both
graphics parts at the time (the build of E010). Eight more runs of the divided-world check with
nothing else on the cards all passed, as had every run before.

So "identical at every cut" stands only for runs made with the cards otherwise free: about
fifteen such runs, none wrong. One run under load was wrong. **The cause is not known.** The
lead's guess, not tested: the program does not wait correctly for one device before it reads the
row at the join, and that only shows when the device is slowed by other work. The division is
not used for anything, but the same fault could sit in any program that waits on two devices,
so a builder is to reproduce it under load and find the cause.

### A fault found on the way

`fg check`, `fg hash` and `fg bench` (the older, one-device commands of the measuring program)
give wrong fingerprints since E006 was merged: `fg check --device 0 --kernel planes` gives
`dcc89c81705f4bfb` for check 2 and `613c8c68f4d63295` for check 3. Cause: E006 changed the order
in which the engine holds its cells (one block for each species), and these commands still
convert as if it were the old order. The engine is not at fault and its own tests pass. The
division code of this experiment reads the new order and passes. **The lead did not rerun the
card checks after merging E006; that is how it went unseen.** The repair is ordered, with every
card check rerun on both graphics parts after it.

### Added 3 Dec, late: the hunt for the wrong result (branch `gpu-split-fault`, 067e3e8)

A builder tried to make the divided world fail again and read the code for a cause.

- **The divided world did not fail again:** 20 runs with the cards free and 64 under load (both
  cards and the processor busy), 0 wrong.
- **No fault of ordering was found by reading:** each band's kernel is finished before its edge
  rows are read; every return code on the path is checked.
- **But a second wrong result appeared, on one card alone.** In one of three runs of
  `fg all-checks` under load, check 6 (ten runs of spreading in one process) on the AMD part
  gave three wrong fingerprints out of ten, close together in time (`e4308f629ba2aa34`,
  `fc9315ea3043e310`, `984dfbfd156e3192` for `ce30539dd3caa0a9`). 34 further runs on that part
  under load were all right. The load during the failing run is not certain.
- So the fault is **not in dividing a world**. It is rare, has been seen twice, both times with
  the machine under load, and the one time it could be placed it was on the AMD part, which
  shares the PC's memory. **Cause not known.** The lead's guess, not tested: the AMD part's
  driver or shared memory under load.
- The program now reports the first step and cell that differ when a cut is wrong.

**What this means.** "Identical on both graphics parts" (E003, E010) holds for every quiet run
made, well over a hundred. It does not yet hold under load on the AMD part. Until the cause is
known, a result computed on a card is trusted only if it was computed twice with one
fingerprint.
