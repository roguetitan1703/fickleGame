# E013. Self-digestion: the dead return, and the store does not keep

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L7 (`docs/spec/laws.md`), built in the engine, return all the built matter of a piece
with no usable energy to the water, leave a piece with a full store and an income alone, keep
the three accounts of law L5 exact, and give the figures the lead worked?

It serves: the condition for a closed world to keep running (choice 3; Om's decision of 3 Dec
that the dead go back to what they are made of), and the check of step 1 "energy and each
element conserved".

## What is built

In the engine, by build plan B010. One new process that can be switched off. With it on, the
rate at which law L5 breaks a piece's built matter down is worked from the piece's own make-up
and the usable energy it holds, and a piece's usable energy loses one part in 4,096 a step as
heat.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L7.py`, the lead's separate program. A piece has a
hundred thousand million units of built matter of each element unless said. Figures are the
built matter of element A.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | A piece with no usable energy (`dead`) | Rate 255. After 1, 1,000, 3,000 and 10,000 steps: 99,975,681,304; 78,410,171,747; 48,207,789,190; 8,784,641,672. At 10,000 steps 88,964,665,104 of reduced A is in the water |
| 3 | A piece of wall only, 300 thousand million of A (`dead_wall`) | Rate 24. After 1,000 and 10,000 steps: 293,211,452,353; 238,626,130,452 |
| 4 | A piece with twice the B and no C (`dead_rich`) | Rate 511. After 1,000 and 10,000 steps: 61,419,282,178; 763,919,095 |
| 5 | A piece of 100 units of each element (`dead_small`) | After 10,000 steps: 7, 9 and 8 of A, B and C |
| 6 | A piece with a full store and nothing coming in (`full`) | Rate 0 in the first step. After 1,000, 3,000, 10,000 and 30,000 steps: 97,515,828,410; 83,430,898,482; 30,143,849,472; 560,007,393. Usable energy at 30,000 steps: 790,544,320 |
| 7 | A unit growing in full light (`lit`) | After 1,000, 2,000 and 4,000 steps: 105,113,194,766; 117,690,464,065; 147,276,709,690 |
| 8 | The same in a sixteenth of that light, and in none (`dim`, `dark`) | After 1,000 and 2,000 steps: 80,396,298,492 and 65,017,750,094. In none, after 1,000: 78,410,171,747 |
| 9 | At every step of every case | The three accounts of law L5 hold; light is accounted for; no amount is negative |
| 10 | Every case on 1, 6 and 12 threads; and saved in the middle, loaded and run on | The same saved bytes |
| 11 | The process off, in `dead` and `full` | Built matter and usable energy never change |
| 12 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L7.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

100,000 pieces with water, chemistry and light: steps per second on 1 and 6 threads with the
process off and on.

## Predictions, written before the run

- Checks 1 to 12 pass. The likeliest difference from the lead's program: the rate must be
  worked from the usable energy held before the step's loss from the store is taken.
- **No measurable cost:** under 2% of a step. It is two divisions and a shift for each piece,
  where the chemistry of the pieces is 1 to 2% of a step.

## What a no would mean

- **An account changes or an amount goes negative:** the law as written is wrong; corrected in
  `laws.md` and worked again.
- **A piece with no energy keeps matter for ever:** the least rate or the draw for small amounts
  is wrong.
- **A figure differs with the accounts exact:** the engine and the lead's program read the law
  differently; the law's text decides.

## What this does not answer

Whether a population of living units keeps its matter with these rates: the constants are set
later, and the trial unit already loses a third of its growth to this law. Whether a closed
world then keeps running: that is the first living world. Damage by light and by activity.

## Machine time

Under ten minutes.

---

## Result, 4 Dec 2026 (branch `engine-1b-digest`, ccc104c; merged)

Numbers first. The builder's run and the lead's own run of the tests on the merged code agree.

- **Checks 1 to 11: pass.** 109 tests of the engine pass, 11 of them new (E013). Every figure
  of the table is met exactly: rates 255, 24 and 511; `dead` 8,784,641,672 at 10,000 steps;
  `full` 560,007,393 and usable energy 790,544,320 at 30,000; `lit` 147,276,709,690 at 4,000.
  The six fingerprints are unchanged and old saved files load and save byte for byte.
- **Check 12, the lead's own: pass.** `fe case` against `L7.py dump`: all 9 cases the same at
  1 and 30 steps, and `dead`, `lit` and `full` at 700 (the builder compared all 9 at 700: the
  same).
- **Predictions:** both checks predictions right. The likeliest difference named (the rate
  worked from the energy before the loss) did not occur.
- **Cost: not measured.** The builder's timings were taken while the lead's card runs were
  going and are not usable (6 threads read faster with the process on than off). A clean
  timing is ordered with the heat build. The prediction (under 2%) is neither confirmed nor
  refuted.

**Verdict: law L7 passes in the engine on one machine.** Final for one machine; the
second-machine check is owed, as for L1 to L6.

**Cost, measured by the lead 4 Dec on a quiet machine:** none that can be seen (9.3 against 8.8 steps a second on 6 threads, 3.63 against 3.64 on 1; full world, 4,000 pieces). The prediction of under 2% is met. Table in E014.

