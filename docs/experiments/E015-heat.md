# E015. Heat: spreading in blocks, leaving at the surface, and changing rates

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L8 (`docs/spec/laws.md`), built in the engine, move heat between blocks and out at the
surface with nothing lost, let heat past a wall of pieces that stops dissolved matter, change
the three rates as written, and give the figures the lead worked?

It serves: the check of step 1 "energy and each element conserved" (the world is now open for
energy at both ends: light in, heat out), and the first of the four laws the first living unit
needs (check 3).

## What is built

In the engine, by build plan B012. One new process that can be switched off. With it on, heat
is held for blocks of 8 by 8 cells, spreads between blocks, leaves from the top row, and the
temperature of a place multiplies oxidation by itself, a piece's capacity and the rate of
self-digestion.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L8.py`, the lead's separate program. Heat is in units; a
"block" holds the heat of 64 cells.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | 64,000,000,000 of heat in one block of 16, dark and closed (`still`) | After 10 steps least 848,250,385 and most 8,160,734,181; after 100 steps 3,996,597,230 and 4,003,402,770; after 1,000 steps 3,999,999,984 and 4,000,000,016. Total 64,000,000,000 at every step |
| 3 | The same with blocks of one cell in a world of 4 by 4 cells (`still_one`) | The same figures as check 2 |
| 4 | Blocks of 2 by 2 cells, 2 across and 4 deep (`still_two`) | After 10 steps least 2,052,320,478 and most 14,854,170,802; after 1,000 steps 7,999,999,987 and 8,000,000,013 |
| 5 | A column 8 blocks deep, heat in the top block, `ks = 16` (`column_open`) | Heat that has left after 1, 10, 100, 1,000 and 3,000 steps: 1,000,000,000; 6,324,241,248; 21,039,223,296; 53,253,829,280; 63,478,938,656 |
| 6 | Light on a column of water, `ks = 16` (`sun`) | Heat leaving in step 100: 2,052,252,816; in step 1,000: 12,412,060,208; in step 4,000: 15,961,691,696, against 16,000,000,000 entering |
| 7 | The wall of law L4 with heat and dissolved matter above it (`walled`), 2,000 steps | Dissolved matter below the wall: 0. Heat of each of the three rows of blocks within 1 part in 1,000 of the others |
| 8 | A dead piece one doubling warm and one cold (`dead_warm`, `dead_cold`) | Rate 510 and 127 in the first step. Built A after 1,000 and 2,000 steps: 61,338,054,065 and 37,456,296,887; 88,592,412,164 and 78,468,041,075 |
| 9 | Reduced A and oxidant, warm and cold (`rust_warm`, `rust_cold`) | Reduced A in one cell after 1 and 100 steps: 997,271,800 and 779,193,607; 999,886,325 and 988,758,663 |
| 10 | The growing unit with temperature changing no rate (`alive_plain`), at `t0` (`alive`), a doubling warmer (`alive_warm`) and colder (`alive_cold`) | Built A after 1,000 and 2,000 steps: 105,113,194,766 and 117,690,464,065; 102,248,695,157 and 102,984,998,947; 77,251,123,243 and 63,345,001,929; 106,649,320,962 and 123,226,029,421 |
| 11 | At every step of every case | Energy held, plus light and heat that have left, less what has entered, does not change; the accounts of the elements and the oxidant hold; no amount is negative; no cell holds heat at the end of a step |
| 12 | Every case on 1, 6 and 12 threads; and saved in the middle, loaded and run on | The same saved bytes |
| 13 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L8.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

100,000 pieces with water, chemistry, light and self-digestion: steps per second on 1 and 6
threads with the process off and on.

## Predictions, written before the run

- Checks 1 to 13 pass. The likeliest difference from the lead's program: a shift of a negative
  number that rounds toward zero where the law rounds down, in the multiplier below `t0`.
- **Cost: under 3% of a step.** The blocks are a sixty-fourth of one species. The multiplier is
  worked for every cell in oxidation by itself, which is where the cost will be if there is
  any. The lead's predictions of cost on the grid have been too low three times; this one is a
  lower bound.

## What a no would mean

- **Energy not accounted for, or a block negative:** the law as written is wrong; corrected in
  `laws.md` and worked again.
- **A figure differs with the accounts exact:** the engine and the lead's program read the law
  differently; the law's text decides.
- **Cost above 10% of a step:** the multiplier is worked once for a block and looked up.

## What this does not answer

What `ks`, `t0` and the size of a doubling should be: set once with the other constants
before step 2. Whether a living population does better warm or cold: the trial unit does
better cold, and that is one unit by hand. Heat carried by moving water.

## Machine time

Under fifteen minutes.

---

## Result, 4 Dec 2026 (branch `engine-1b-heat`, 700272b; merged)

Numbers first. The builder's run and the lead's own run of the tests on the merged code agree.

- **Checks 1 to 12: pass.** 121 tests of the engine pass, 12 of them new (E015); every
  figure of the table is met exactly. The six fingerprints are unchanged; old saved files
  load and save byte for byte.
- **Check 13, the lead's own: pass.** `fe case` against `L8.py dump`: all 16 cases the same
  at 1 and 30 steps, and five of them at 700 (`still_one`, `column_open`, `sun`,
  `rust_cold`, `alive_warm`). The builder compared all 16 at 700: the same.
- **Predictions:** the checks pass as predicted. The difference named as likeliest (a shift
  of a negative number) did not occur.
- **Cost: not measured.** The lead's card runs kept the machine busy while the builder
  waited. The lead takes the timing. The prediction (under 3%) is open.

**Verdict: law L8 passes in the engine on one machine.** Final for one machine; the
second-machine check is owed.

Not covered, found in the build: the engine's slow reference stepper does not know the
processes added since law L6. It is being made to refuse such worlds (build B013).

**Cost, measured by the lead 4 Dec on a quiet machine:** 3% of a step on 6 threads (9.0 against 9.3 steps a second) and 5% on 1 (3.44 against 3.63). The prediction of under 3% is not met on 1 thread. Table in E014.

