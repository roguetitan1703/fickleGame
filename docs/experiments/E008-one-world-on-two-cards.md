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
