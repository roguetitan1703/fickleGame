# E009. Pieces and the water: matter in the way, and exchange

**Written 2 Dec 2026, before anything is built or run. Step 1, part 1b. Changed 3 Dec, still
before the build, after research note 78 was read: the law now gives each piece a number of its
own for the passage it leaves (not the permeability of its surface) and each species an ease of
passing a surface. Every figure written here on 2 Dec stands; checks 4, 6, 9 and 11 gained
cases.**

## The question

Does law L4 (`docs/spec/laws.md`), built in the engine, give the figures the lead worked by hand,
conserve every species exactly, never go negative, and close a ring of touching pieces
completely? And what does it cost?

It serves: Q3 (cost), and the checks of step 1 "energy and each element conserved" and
"arrangement and dissolved matter".

## What is built

In the engine. Each piece gains three numbers (the passage it leaves and two permeabilities) and
a pool for each species; each species gains an ease. Two new
processes that can each be switched off: matter in the way (part a) and exchange (part b). The
build plan (B007) is written after law L3 is merged, because both change the same files.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L4.py`, the lead's separate program. Cells hold a thousand
million units where there is dissolved matter; the rate of spreading is one eighth.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | A wall of passage 1,024 against no pieces, 2,000 steps | The water identical cell for cell |
| 3 | A wall of passage 0 | Below the wall exactly 0; above 243,809,524,432; under 12,190,475,568 |
| 4 | Walls of passage 512, 410 and 64 | Below: 101,572,157,344; 99,492,311,088; 48,706,854,592 |
| 5 | A closed ring of passage 0 round a patch | Far outside exactly 0 at 500 and at 2,000 steps; near the centre 35,862,069,432 at both |
| 6 | The ring with one piece out; laid flat; of passage 64; of passage 410 | Near the centre at 2,000 steps: 14,381,815,656; 3,577,138,832; 8,704,876,264; 2,229,103,132 |
| 7 | The ring of passage 0 with front halves (inward) of permeability 1,024 and back halves 0 | Far outside exactly 0; pools 26,961,220,688 at 2,000 steps |
| 8 | One piece filling in even water | Pool after 4,000 steps 12,410,248,776; front half only 12,408,465,638; permeability 16: 7,748,356,696 |
| 9 | Two species at an eighth and a sixteenth, 64 steps; two species of ease 1,024 and 64 | Pool 7,351,983,568 and 7,096,089,320; pool 7,351,983,568 and 752,414,408 |
| 10 | A full piece in empty water; the same at the smallest radius | Pool left, in 1,024ths, after 1, 8, 64 steps: 1,008, 907, 424; and 512, 4, 0 with the pool's limit acting 40 times |
| 11 | Nineteen touching pieces (passage 512, permeability 512), with part (a) on and off, 200 steps; then passage 410 and passage 0 with permeability 64, 3,000 steps | Centre pool (piece 9) 6,571,315,396 with it on and 6,893,097,464 with it off. In 1,024ths of the water at 3,000 steps: passage 410 centre 824, outer twelve 852 to 861; passage 0 centre 398 and the six round it 398, outer twelve 620 to 753 |
| 12 | 800 smallest pieces in four cells | The cell's limit acts 12,710 times in ten steps; water 24,936,861 at step 10; no amount negative |
| 13 | A piece sinking 1,024 units a step through water rich above row 16, 1,500 steps (law L2 moves it; weight 2 to the power 25) | Pool 2,795,189,658; with the back half closed 2,372,637,567 |
| 14 | The total of each species, water and pools together, at every step of every case | Never changes |
| 15 | Every case on 1, 6 and 12 threads | The same saved bytes |
| 16 | Save in the middle of a case, load, run on | The same saved bytes as the unbroken run |
| 17 | Part (a) off; part (b) off | The wall of passage 0 with (a) off equals no pieces; the wall with (b) off keeps every pool at 0 |
| 18 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L4.py dump NAME N` | Every line the same |

## Measured

- Spreading in a world of 2,000 by 1,000 cells with 16 species and no pieces, updates per second
  on 1 and 6 threads, with part (a) on and off.
- The same world with 100,000 typical pieces in a heap and 16 species: steps per second on 1 and
  6 threads, and the share of a step spent in spreading, in the factors, in exchange and in
  law L2.

## Predictions, written before the run

- Checks 1 to 18 pass. The lead has worked them and the arithmetic is small. The likeliest
  failure is a difference at the edge of the world or at the wrap, where the lead's program and
  the engine could read the law differently.
- **Spreading with part (a) on, no pieces: between 60 and 80% of its speed with it off.** Reason:
  each update reads up to four factors more and multiplies by them. The lead has not measured
  anything like it and could be wrong in either direction.
- **Exchange is the costly part for pieces.** 100,000 pieces with 16 species are 12.8 million
  place-updates a step, each reading a cell far from the last one read. The lead predicts 20 to
  50 million place-updates a second on one thread, so a third to two thirds of a second for a
  step, several times slower than law L2 for the same pieces (3.5 million piece-updates a second,
  35 steps a second). If so, exchange need not run at every step: a piece's pool moves a
  sixty-fourth of the way in a step. That is a decision for when the constants are set.

## What a no would mean

- **A figure differs:** the engine or the lead's program is wrong; found by the first step and
  cell where they differ.
- **A total changes or an amount goes negative:** the law as written is wrong; it is corrected in
  `laws.md` and worked again before anything else is built on it.
- **Anything passes the closed ring:** the argument in the law (every way out crosses a line of
  centres) has a hole, most likely at the wrap or where a path ends exactly on a surface.
- **The cost is far above the prediction:** the form of part (b) is reconsidered for the
  processor; on a graphics card the same work is small.

## What this does not answer

Whether a body's inside is starved: that needs units that use what they take (L5). Whether the
law computes identically on a graphics card: pieces are not on the card yet. The second machine.

## Machine time

Under twenty minutes.

---

## Result, 3 Dec 2026

**Yes on one machine: all eighteen checks pass. Of the two predictions on speed, one was at the
bottom of its range or below and one was wrong on the cautious side.** Built on branch
`engine-1b-water` (engine 450f629), merged 3 Dec after the lead reran every test and check 18.

### The checks

- Checks 1 to 17: the 17 tests of `engine/tests/e009.rs` pass, each with the figure written
  above; with them the 48 earlier tests (E001 11, E002 4, E004 17, E006 4, E007 12). Every
  earlier fingerprint is unchanged and both old saved files load and save byte for byte.
- Check 18, the lead's: `fe case NAME --steps N` on six threads against `L4.py dump NAME N` for
  all 26 cases at 5 and at 250 steps: 52 comparisons, every line the same. The builder compared
  the same 26 cases at 1, 30 and 700 steps on one thread and at 30 on six: no difference.
- After the merge every card check passes (`fg all-checks`: 100 lines pass, none fail), once the
  card program was given law L4's three new fields of a piece at their defaults.

### Speed

Spreading in a world of 2,000 by 1,000 cells with 16 species and no pieces, in million updates
per second. Another builder was using the machine during both sets, so neither is a clean figure.

| | 1 thread, off | 1 thread, part (a) on | 6 threads, off | 6 threads, part (a) on |
|---|---|---|---|---|
| The builder (middle of three) | 322 | 156 (48%) | 726 to 889 | 470 to 488 (57 to 65%) |
| The lead (one run each) | 246 | 146 (59%) | 731 | 450 (61%) |

100,000 typical pieces in a heap with 16 species, both parts on, steps per second:

| | 1 thread | 6 threads |
|---|---|---|
| The builder | 2.45 | 4.92 |
| The lead | 2.00 | 4.63 |

The share of a step on one thread, by the engine's own count: spreading 46%, the factors and the
places 10%, exchange 34%, the movement of pieces 8%. On six threads: 28, 23, 40, 6.

### The predictions

- Checks pass: **right.**
- Spreading with part (a) on at 60 to 80% of its speed without: **48 to 59% on one thread, 57 to
  65% on six.** At the bottom of the range or below it. The lead counts it as wrong on one
  thread.
- Exchange at 20 to 50 million place-updates a second on one thread: **wrong, on the cautious
  side.** A step on one thread takes about half a second and exchange is a third of it, so about
  75 million place-updates a second (the lead's division of 12.8 million places by a third of
  half a second; not measured directly).
- "Several times slower than law L2 for the same pieces": **right in kind.** The whole step runs
  at 2 a second on one thread where law L2 alone runs at 37. But nearly half of that step is
  spreading in the water round the heap, not exchange.

### What is not shown

- **That spreading with both parts off kept its speed.** The plan required it. The builder did
  not measure it, and the lead's figures with the parts off (246 and 731 million) are below
  those of E006 (310 and about 1,000) but were taken with another builder at work. It is to be
  measured on a quiet machine before the claim is made either way.
- Six threads give only about twice one with both parts on (2.0 to 4.6 steps a second).

### What it means

- **Law L4 is final for one machine.** The second-machine check is owed, as for L1 to L3.
- **A world with life in it will be slow on the processor as built:** two to five steps a second
  for 100,000 pieces and 16 species. Spreading and exchange take four fifths of that, and both
  are the kind of work the graphics card did 17 times faster (E003). This is the measured reason
  to put the whole step on the card, and the next work on speed is that, not tuning the
  processor's code.
- Exchange need not run at every step (a typical pool moves a sixty-fourth of the way in one);
  that stays a decision for when the constants are set.
