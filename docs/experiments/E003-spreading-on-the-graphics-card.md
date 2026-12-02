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
