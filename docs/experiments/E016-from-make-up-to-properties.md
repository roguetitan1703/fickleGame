# E016. From what a piece is made of to its properties

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L9 (`docs/spec/laws.md`), built in the engine, give every piece the radius, weight,
stiffness, surface, passage and light numbers the lead worked from its built matter, its water
and its levels, keep every account exact while a piece's size changes, and move pieces by the
weight it gives?

It serves: the second of the four laws the first living unit needs (check 3). Until it is in,
every property of a piece is a number given by hand.

## What is built

In the engine, by build plan B013. One new process that can be switched off. With it on, at
the start of each step each piece that holds built matter has its properties worked from what
it holds.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L9.py`, the lead's separate program.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | The properties of the fifteen make-ups of `python L9.py table` | Every number equal. Among them: thirds radius 131,072, weight 810,623; walled weight 1,263,618, surface 680; all C weight −286,103, stiffness 64, surface 0; floater radius 143,583, weight −61,989; twice the water radius 185,363, light 23, 4, 15; sealed passage 0; shut permeability 64; nothing: radius 4,096, no light |
| 3 | Six units growing in full light (`thirds`, `worker`, `walled`, `storer`, `swollen`, `shut`) | Built A in millions after 1,000 and 2,000 steps: 104,552 and 116,095; 63,338 and 73,885; 190,697 and 186,415; 60,278 and 76,346; 105,027 and 121,619; 110,174 and 122,763. Radius at 2,000 steps: 141,219; 128,400; 134,843; 145,834; 204,404; 145,220 |
| 4 | At every step of every case | The three accounts of law L5 hold; light is accounted for; no amount is negative; every radius is within law L2's limits |
| 5 | Every case on 1, 6 and 12 threads; and saved in the middle, loaded and run on | The same saved bytes |
| 6 | The process off, in `thirds` | Radius, weight and every other property stay as first given |
| 7 | With movement on and nothing else acting (no light, no dissolved matter, self-digestion off): the thirds piece alone, and the floater alone, 1,000 steps | The thirds piece is 24,738 units lower. The floater is 1,726 units higher |
| 8 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L9.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

100,000 pieces with every law on: steps per second on 1 and 6 threads with the process off
and on. How many pieces changed the cells they cover in a step, on average.

## Predictions, written before the run

- Checks 1 to 8 pass. The likeliest difference: the engine keeps the paths and places of
  pieces from one step to the next and does not work them again when a radius changes.
- **Cost: 5 to 15% of a step,** almost all of it from working the paths and places of every
  piece every step, which until now was done once for pieces that do not move. The law's own
  arithmetic is six divisions and a square root for each piece and will not be seen. A lower
  bound, as the lead's predictions of cost have been.

## What a no would mean

- **An account changes:** something reads a radius from before the step where the law says
  the new one. The law's text decides which.
- **Check 7 fails with the properties right:** the weight is not reaching law L2 in the units
  L2 expects.
- **Cost above 25%:** paths and places are worked again only for pieces whose radius or
  position changed by a whole unit of a cell.

## What this does not answer

Whether the constants are right: they are trial values, and three ways of living come out
too easy (check 4). What swelling costs. Rupture.

## Machine time

Under fifteen minutes.

---

## Result, 4 Dec 2026 (branch `engine-1b-makeup`, 5a0e965 for this law; merged)

Numbers first. The builder's run and the lead's own run of the tests on the merged code agree.

- **Checks 1 to 7: pass.** 7 of 7 new tests; every earlier test passes; the six fingerprints
  are unchanged; old saved files load and save byte for byte.
- **Check 8, the lead's own: pass.** The table of fifteen make-ups from `fe props --table`
  equals `L9.py table`. `fe case` against `L9.py dump`: all 8 cases the same at 1 and 30
  steps (the builder: the same at 700 too).
- **Predictions:** the checks pass as predicted; the difference named as likeliest (paths
  and places not worked again when a radius changes) did not occur.
- **Cost: not measured,** by the lead's order, so that the builder did not wait for a quiet
  machine. The prediction (5 to 15% of a step) is open.

**Verdict: law L9 passes in the engine on one machine.** Final for one machine; its
constants are trial values and three ways of living are known to be too easy (check 4).

Choices made in the build, accepted by the lead: a piece is under this law only if it is
flagged so (the lead's program does the same); cases of this law are named with `--law 9`
because two names were already in use.

**Cost, measured by the lead 4 Dec on a quiet machine:** 6 to 7% of a step (8.4 against 9.0 steps a second on 6 threads; 3.24 against 3.44 on 1), with pieces that do not grow. The prediction of 5 to 15% is met for that case; growing pieces are not timed. Table in E014.

