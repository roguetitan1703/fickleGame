# E003. The same spreading on the graphics card

**Written 2 Dec 2026, before anything is built or run. Step 1, part "1a, graphics card" of the
plan.**

## The question

Does this PC's graphics card compute law L1 with every result identical to the processor's, bit
for bit, and how fast?

It serves: Q3 (cost, and whether exact repeatability survives at that speed). Om asked on 2 Dec
whether the card can be used and whether its result can be reproduced.

## What was looked up first

- This PC has an NVIDIA GeForce GTX 1650 with 4,096 MiB of memory (567 MiB in use by the desktop)
  and the Khronos OpenCL loader, version 3.0.6.0, in the system folder. Read from the machine on
  2 Dec.
- The OpenCL C specification (Khronos registry, unified 3.0, read 2 Dec) defines `long` as a
  signed two's complement 64-bit integer, and defines the right shift of a negative signed value
  as filling the vacated bits with ones. Those are the two properties the fast form of L1 uses.
  A footnote marks `long` as a feature a device may lack, so check 1 asks the device.
- So the route is OpenCL through the library already installed. Nothing is downloaded. The
  lead had said the common shader language lacks 64-bit integers; that was not looked up and is
  not relied on here.

## What is built

A separate small program, `gpu/`, outside the engine. It uses the engine as it is to make a world
and to fingerprint it, and computes the steps on the card. The engine is not changed and keeps its
rules (standard library only, no `unsafe`). The program has to call the OpenCL library, which Rust
allows only in code marked `unsafe`; that code is confined to one file. Lead's decision: this is a
measuring program, so the engine's rule does not extend to it. Whether the card becomes part of
the engine is decided after the numbers.

If the processor's own graphics part is also listed by OpenCL, every check is run on it too. Two
cards from two makers giving one fingerprint is a stronger answer than one.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The card is listed by the OpenCL library on this PC and compiles a program that uses 64-bit integers | A device named GTX 1650 is listed; the program compiles |
| 2 | The world of E001 check 4 (96 by 64, 2 species, 500 steps), computed on the card | Fingerprint `b6ad282e3e0168c6` |
| 3 | The world of E001 check 12 (the file `engine/exp/e001.exp`, 200 steps), on the card | Fingerprint `af1a177b11c2ba3a` |
| 4 | Card against processor, step by step for 300 steps, on the three worlds of E002 check 4 (amounts up to 2 to the power 46; `den` 8, 1,024 and 65,536) | Identical cells at every step |
| 5 | A large world (1,024 by 512, 8 species, 500 steps): card against processor on six threads | The same fingerprint |
| 6 | Check 5's card run repeated ten times inside one run of the program, and in two separate runs of the program | One fingerprint throughout |

## Measured, with no pass line

- **Speed on the card**, in updates per second, with the result left on the card until the end:
  world A (1,024 by 512, 8 species, the world of E001 and E002) and world B (2,000 by 1,000,
  20 species, the example of Q3). The processor on six threads for world B, for comparison.
- **Moving a world to the card and back**, in milliseconds, for world B (320 MB). This matters
  because other laws may run on the processor and need the amounts at every step.
- **A side measurement on a statement in E002.** E002's result says memory, not computation, is
  now the processor's limit. That was the lead's inference and was not measured. Measured here:
  the processor on one and on six threads for three sizes of world (256 by 128, 1,024 by 512,
  2,048 by 1,024; 8 species each).

## Predictions, written before the run

- All six checks pass on the GTX 1650. Reason: the law uses only integer subtraction,
  multiplication, addition, AND and shift, and the specification defines each of them exactly.
- **Speed for world A on the GTX 1650: at least 1 billion updates per second,** which is 2.2 times
  the processor on six threads (447 million). The lead's reasoning: each update reads five numbers
  and writes one, about 48 bytes; a card of this class moves on the order of 100 GB per second; a
  card reaches perhaps half of that in practice. The lead has not measured any of this and the
  memory speed of this card is not looked up. It could be wrong by a factor of two either way.
- World B: the same rate per update as world A, within 30%.
- The side measurement: if memory is the limit, six threads give at least 4.5 times one thread on
  the smallest world and at most 3.2 times on the largest. If the ratio is about the same at all
  three sizes, the statement in E002 was wrong and something else limits the threads.
- No prediction for a second card, except that its fingerprints are the same.

## What a no would mean

- **Check 1 fails:** this route is closed. Any other route needs a library fetched from the
  internet, which needs Om's yes. Reported to Om at once.
- **A fingerprint differs (checks 2 to 5):** the card does not compute the law as written. Check 4
  names the first step and cell where they part. The card is not used until that is explained.
- **Check 6 fails:** the card is not repeatable for this computation. It is not used for any run
  whose result must be reproduced, which is every run.
- **Slower than the processor on six threads:** not a no to repeatability, but the card gives
  nothing for spreading at these sizes, and the remaining levers for Q3 are fewer cells per unit
  and not spreading every quantity at every step.

## What this does not answer

The second graphics-card check of the plan (a body-sized load of units, with contact and forces)
waits for pieces of matter. The same law on the laptop's card waits for the laptop.

## Machine time

Under fifteen minutes.

## Result

**Run 2 Dec 2026. Program `gpu/` at commit 9228392 (branch `gpu-check-e003`), built by a Sonnet
builder from plan B003 and merged into `pen-a2`. The engine was not changed. Nothing above this
line was changed after the run.**

**Verdict: yes. Both graphics parts of this PC compute law L1 with the processor's result, bit for
bit.**

OpenCL lists two: the NVIDIA GeForce GTX 1650 (4,095 MiB) and the processor's own graphics part
(AMD, listed as `gfx90c`, which shares the PC's main memory).

| # | Check | GTX 1650 | AMD graphics part |
|---|---|---|---|
| 1 | Listed; compiles a program with 64-bit integers | Pass | Pass |
| 2 | E001 check 4 world | `b6ad282e3e0168c6`, as the processor | The same |
| 3 | E001 check 12 world | `af1a177b11c2ba3a`, as the processor | The same |
| 4 | Step by step against the processor, 300 steps, three values of `den`, amounts up to the limit | Identical cells at every step | The same |
| 5 | Large world, 500 steps, against the processor on six threads | `ce30539dd3caa0a9` on both | The same |
| 6 | Ten runs in one run of the program; two separate runs | One fingerprint throughout | The same |

The builder ran everything; the lead reran every check and the speed runs on the builder's
committed code and got the same fingerprints and speeds within 2%.

**Speed, in updates per second** (lead's run; the builder's are within 2%):

| World | GTX 1650 | AMD graphics part | Processor, six threads |
|---|---|---|---|
| A: 1,024 by 512, 8 species | 1,329 million | 436 million | 460 million |
| 2,000 by 1,000, 16 species | 576 million | 289 million | 551 million |

**Moving a world to the card and back** (GTX 1650): 34 MB in 7 ms and back in 5.5 ms; 256 MB in
48 ms and back in 42 to 45 ms.

**Prediction against result.**

- *All six checks pass:* they do, on both.
- *At least 1 billion updates per second for world A on the GTX 1650:* 1.33 billion. The
  prediction held, by a third.
- *World B at the same rate within 30%:* **wrong, and the file itself was faulty.** World B as
  written (20 species) cannot be made: the engine allows at most 16 species, which the lead did
  not check. The builder ran it with 16 species and did not change the engine. The rate was 576
  million, under half that of world A, and level with the processor.
- *The side measurement:* six threads against one gave 1.7 times on the smallest world, 2.6 on the
  middle and 2.9 on the largest (one thread: 180, 177 and 168 million; six: 303, 460 and 490
  million). **Neither outcome the lead wrote down.** The ratio is lowest on the smallest world,
  the opposite of what a limit set by memory predicts. The engine starts its threads anew at
  every step, which the lead did not allow for and which costs most where a step is short. So
  the statement in E002 that memory is the processor's limit is **not supported and not refuted**;
  it stays an inference.

**What the lead measured next, to find why the card slowed** (GTX 1650, not in the file before
the run, so a finding to be confirmed and not a result of this experiment):

| World | Species in each cell | Updates per second |
|---|---|---|
| 4,000 by 2,000 | 2 | 7,940 million |
| 4,000 by 2,000 | 4 | 4,109 million |
| 1,024 by 512 | 4 | 3,923 million |
| 2,000 by 1,000 | 8 | 1,173 million |
| 1,024 by 512 | 8 | 1,329 million |
| 1,024 by 512 | 16 | 615 million |
| 2,000 by 1,000 | 16 | 576 million |

The rate follows the number of species held together in a cell, not the size of the world. With
2 species it is 13 times the rate with 16. Why is not known. The program handles all the species
of one cell in one piece of work on the card, a layout the lead specified in B003 without
measuring any other.

**What it means for Q3.**

- Exact repeatability survives on the card, for this law, on two cards from two makers. That part
  of Q3 is answered yes for spreading.
- The speed is between 1.05 and 17 times the processor on six threads, depending on a layout that
  has not been explored. The follow-up below measures it.
- Moving the amounts between card and processor costs more than computing a step: for world A,
  12.5 ms there and back against 3.2 ms for a step. So what runs on the card has to stay on the
  card; a law on the processor that needs every amount at every step would undo the gain. This
  bears on where each later law is computed, and is not decided here.

**Departures from the build plan.** World B with 16 species in place of 20, as said. The program
loads the OpenCL library when it runs, the second of the two ways the plan allowed; the first did
not link.

## Follow-up, written before it is run (2 Dec 2026)

**Question.** Does the card keep its highest rate at any number of species if each piece of work
on the card handles one species of one cell, in place of all the species of a cell?

**What is changed.** Only how the work is divided on the card. The arithmetic is untouched.

**Checks.** With the new division of work: checks 2 to 6 above pass with the same fingerprints.

**Measured.** Updates per second on the GTX 1650 for 2, 4, 8 and 16 species, for 1,024 by 512 and
for 2,000 by 1,000, with both divisions of work.

**Prediction.** With one species per piece of work, the rate at 16 species is at least half the
rate at 2 species. The lead's reason is thin: only that the fall with species has no cause in the
arithmetic, which is the same for every species. If the prediction fails, the cause is in memory
on the card and a third layout (each species in its own block of memory) is the next to measure.

### Result of the follow-up

**Run 2 Dec 2026, program at commit b1839a1 (branch `gpu-check-e003b`), merged into `pen-a2`.
The lead reran the checks and the speed for the third layout, and timed a run of 3,000 steps by
the clock: 96 thousand million updates in 11.1 seconds including setting up, so the program's own
figure is not an artefact of how it times itself.**

All six checks pass with the same fingerprints for both new ways of dividing the work.

Updates per second on the GTX 1650, in millions (builder's figures, middle of three):

| How the work is divided | World | 2 species | 4 | 8 | 16 |
|---|---|---|---|---|---|
| One piece of work per cell, all its species (as first built) | 1,024 by 512 | 8,481 | 3,942 | 1,318 | 612 |
| | 2,000 by 1,000 | 8,175 | 3,997 | 1,176 | 574 |
| One piece of work per species of a cell, same memory layout | 1,024 by 512 | 3,215 | 1,506 | 865 | 658 |
| | 2,000 by 1,000 | 3,240 | 1,504 | 864 | 640 |
| Each species in its own block of memory | 1,024 by 512 | 9,494 | 9,796 | 9,990 | 9,705 |
| | 2,000 by 1,000 | 9,556 | 9,564 | 9,614 | 9,594 |

**Prediction against result.** The lead predicted that one species per piece of work would keep
at least half the rate at 16 species. **Wrong:** it kept a fifth, and was slower than the first
form at 2, 4 and 8 species. The file said what that would mean, that the cause is in memory on
the card, and named the third layout as next; the builder built it as instructed. With each
species in its own block the rate is about 9.6 thousand million updates per second whatever the
number of species or the size of the world.

**What it means for Q3.** With that layout the card is about 17 times the processor on six
threads for the 16-species world (9,594 against 551 million). The example world of Q3 (2,000 by
1,000 cells, 20 spreading quantities) would take about 4 milliseconds a step for spreading, about
240 steps per second, where the processor gives about 11. Results stay identical. Two things
this does not show: the processor has not been tried with the same layout (E005), and spreading
is the simplest law we will have; pieces of matter and the chemistry are still to be measured.

### Two graphics parts at once (measured by the lead, 2 Dec 2026, on Om's question)

Not in the file before it was run; one run each, so a first figure and not a result. World 2,000
by 1,000, 16 species, each species in its own block, 600 steps. Updates per second, in millions:

| Running | GTX 1650 | AMD graphics part | Processor, six threads |
|---|---|---|---|
| Each alone | 9,805 | 1,781 | about 1,000 (E005) |
| Both graphics parts at once, a separate world on each | 9,760 | 1,745 | |
| GTX 1650 and the processor at once, a separate world on each | 9,644 | | 1,003 |

Running them together costs each one under 2%. So this PC can run three separate worlds at once,
each at its own full speed. One world divided between two of them was not measured and is not
expected to pay: moving the amounts between them costs more than computing a step (above).
