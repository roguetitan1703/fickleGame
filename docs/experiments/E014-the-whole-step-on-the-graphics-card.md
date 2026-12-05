# E014. The whole step on the graphics card

**Written 4 Dec 2026, before anything is built or run. Step 1, the check "cost at body size".
Decided in checks 2 and 3 against the plan; Om asked on 2 Dec that the graphics card be the
target of the engine's design.**

## The question

Can a graphics card compute one whole step of the world as it stands (laws L1, L2 and L4 to L7:
spreading with matter in the way, pieces, exchange, the chemistry, direct light,
self-digestion) with results identical to the engine, with nothing leaving the card during a
run? And how many steps a second does that give for a full world?

It serves: Q3. It decides whether runs of thousands of generations are hours or weeks.

## What is built

In the measuring program `gpu/`, not the engine. Built in three stages, each checked against
the engine before the next is begun, so that a difference is found where it enters.

| Stage | Laws on the card together | New on the card |
|---|---|---|
| A | L1 and L4 with pieces that do not move | Factors of the paths; the eight places of each piece; exchange |
| B | Stage A with L5 and L7 | The chemistry of cells and of pieces; heat into cells; the draw |
| C | Stage B with L2 and L6 (direct light) | Pieces moving; cover of cells; lines of light |

Bonds (L3) and scattered light are left out: bonds need a fixed number of places for each piece
first, and scattered light is off by default (check 3).

Decided by the lead:

- **Every amount a kernel writes is a function of values at the start of the step,** as in the
  engine. Sums into a cell from several pieces are sums of integers and are made with atomic
  adds or by gathering through the bins; either gives the same total in any order.
- **No floating point in any kernel.** 64-bit integers; division rounds as the laws say.
- **Nothing moves between the card and the processor during a run.** The world is read back
  once at the end.
- **Every run is made twice and the two fingerprints compared** before it counts, because the
  AMD part has twice given a wrong result under load with no cause found (E008). A run whose
  two fingerprints differ is reported and not used.
- **Each line of light is worked by one thread** from the surface to the floor.
- Limits of size are fixed and checked: a run stops with an error if one is passed, and nothing
  is dropped.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | Stage A: every case of E009 that has no moving piece, for the steps its test uses, on both devices | The saved bytes equal the engine's, case by case |
| 2 | Stage B: every case of E011 and E013 but `sinking`, on both devices | The same |
| 3 | Stage C: every case of E012 without scattered light, `sinking`, and the two `sink` cases of E009, on both devices | The same |
| 4 | A world of 2,000 by 1,000 cells with 16 species and 100,000 pieces in a heap, every law of stage C on, 300 steps, on both devices | The engine's fingerprint, computed in the same session |
| 5 | Check 4 five times in one run of the program and in two separate runs, and once while the other device and the processor are loaded | One fingerprint throughout |
| 6 | The counters the engine keeps (places held to a limit, spending cut, moves cut short) | Equal to the engine's in checks 1 to 4 |
| 7 | `fg all-checks` | Still all pass |

## Measured

Steps per second for the world of check 4 on device 0, on device 1, and in the engine on 6 and
on 12 threads in the same session; the same for a world of 500 by 250 cells with 6,000 pieces;
the share of a step in each law on the card; the memory used on the card.

## Predictions, written before the run

- Checks 1 to 7 pass on the GTX 1650. On the AMD part they pass when the machine is quiet; the
  lead does not predict check 5 under load there.
- **The world of check 4 runs at 40 to 100 steps a second on the GTX 1650,** against 3 to 6 in
  the engine with the same laws. Reason: on the card spreading takes 3.3 ms and 100,000 pieces
  2.5 ms (E003, E010); exchange, the chemistry and light each pass over the grid or the pieces
  once more, and the lead's estimates of work on the grid have been too low three times, so the
  range is set wide and low.
- **The small world runs at more than 500 steps a second.**
- It fits in the card's 4 GB with room: 16 species of 2 million cells are 256 MB for one copy.

## What a no would mean

- **A difference in one stage:** found by the first step and cell or piece where it appears;
  the next stage waits. Laws are not changed to suit the card.
- **Under 20 steps a second for the full world:** the share of each law says which one; the
  lead looks at that law's form before anything else. Runs of thousands of generations then
  need a smaller world or fewer steps in a generation.
- **Check 5 fails under load:** the cause of the wrong results has to be found before any long
  run is made on a card, or long runs are made on the GTX 1650 alone, twice each.

## What this does not answer

Bonds on the card. A network in each unit. The laptop's graphics card. Whether the engine
itself should become the card program: that is decided after this result.

## Machine time

Under one hour.

---

## Result of stage A, 4 Dec 2026 (branch `gpu-whole-step-a`, 5be2f9e; merged)

Numbers first. The builder's figures; the lead reran `fg all-checks` on the merged code.

- **Check 1 (stage A): pass.** 24 cases of E009 with no moving piece (the two `sink` cases
  are left for stage C), each for its test's steps and for 60 steps: saved bytes and both
  counters equal the engine's, on device 0 in 3 runs of 3 and on device 1 in 3 of 3. The
  lead's own run: 24 of 24 on each device.
- **Check 6, so far: pass.** Places held to a limit: 12,710 on the card and in the engine
  (`crowd`); pools held: 40 and 40 (`empty_small`).
- **Check 7: pass.** `fg all-checks`: all pass (the builder's run and the lead's).
- No wrong result on the AMD part in these runs. They were not made under load.

**Measured** (100,000 pieces held still, 16 species, world of 1,024 by 1,361 cells, 100
steps, middle of three, the card's bytes equal to the engine's in every run):

| | Steps a second | Engine, 6 threads, same session |
|---|---|---|
| GTX 1650 | 58.9 | 6.3 |
| AMD part | 13.4 | 6.2 |

On the GTX 1650 a step is 3.9 to 4.5 ms of spreading and 12.5 to 14.7 ms of exchange:
exchange is 73 to 78% of the step. Working the factors and the places again every step
would add 0.7 ms.

**Reading, by the lead.** Stage A is correct on both devices and nine times the engine. The
split is not what the lead expected: exchange touches 12.8 million place-and-species pairs
against spreading's 22 million cell-and-species pairs, yet takes three times as long. The
cause is not known; the builder is timing its parts. With exchange as it is, the whole step
cannot reach the upper half of the predicted 40 to 100 steps a second: water and exchange
alone are 59. The prediction's lower half stands until the chemistry and light are on.

---

## Result of stage B, part 1, 4 Dec 2026 (branch `gpu-whole-step-b`, 8285d85; merged)

Law L5 on the card, pieces held still. Self-digestion (L7) is not yet in: its engine build is
not merged. The builder's figures; the lead reran `fg all-checks` on the merged code (all pass,
174 lines).

- **Check 2, for law L5: pass.** 11 cases of E011 (all but `sinking`), each for its test's
  steps and for 60: saved bytes and every counter equal the engine's, on each device in 3 runs
  of 3; the lead's run 11 of 11 on each device. Spending cut: 1,448 and 1,448 (`light_fed`),
  2,837 and 2,837 (`cycle`).
- **Check 7: pass.**

**Measured** (100,000 pieces held still, 16 species, 100 steps, middle of three, bytes equal
to the engine's in all six runs):

| | Steps a second | Engine, 6 threads, same session |
|---|---|---|
| GTX 1650 | 56.1 | 6.5 |
| AMD part | 13.9 | 7.5 |

GTX 1650, ms a step: spreading 3.7 to 4.3; exchange 11.7 to 12.6; chemistry of cells 1.2 to
1.8; chemistry of pieces 0 to 1.1.

**Where exchange's time goes** (GTX 1650, ms): the whole 13.7 to 15.3. Without the atomic adds
into cells 5.4; also without reading the count of places 2.7; also without reading the cell
0.9. So about 10 is the adds, 2.6 the count, 2.4 the cell, 0.9 the arithmetic.

**Reading, by the lead.** The chemistry costs the card little, as predicted. Exchange is slow
because each place writes to 16 arrays at scattered addresses, not because of its arithmetic.
Ordered next, with results to stay identical: one buffer of the step's changes laid out by
cell and then species, added to the cells in a second pass; the same layout for what exchange
reads. Branch `gpu-whole-step-b2`.

---

## Added 4 Dec 2026: the species count, and the simple levers (Om: go at the largest part with the simplest fix)

**Measured by the lead** on the merged code (GTX 1650, 100,000 pieces held still, water,
exchange and chemistry, 100 steps, runs alternated so the card was awake; bytes equal to the
engine's in every run):

| Species | Steps a second | ms a step | Engine, 6 threads |
|---|---|---|---|
| 16 | 58.4, 61.5 | 17.1, 16.3 | 7.1, 6.7 |
| 8 | 100.5, 108.0 | 10.0, 9.3 | 12.4, 12.7 |

The laws as written use 8 species, and 7 once heat is law L8's. Every figure before this in
this file was for 16, the count of the full world with the eight secondary compounds, which
are not written. **The first bench of a session is slow** (38 steps a second at 8 species,
twice): the card is waking. Earlier single figures may include that.

**The lead's prediction was "about twice"; measured 1.75 times.**

**Levers in order of simplicity,** largest part first. Exchange is still the largest part at
8 species (about 6 of 10 ms).

| Lever | Code | Expected | State |
|---|---|---|---|
| Run the species the laws use (8, then 7) | None | 1.75 times, measured | Done: a choice of world |
| Do no work for a species that cannot pass a surface or cannot spread | A test in two kernels | A seventh to an eighth of exchange | Ordered |
| The step's changes laid out by cell and then species | One buffer, one pass | Most of the 10 ms of adds at 16 species | Ordered |
| A world no larger than the question needs | None | In proportion to cells and pieces | For each run of step 2: the lead states the size and why |
| Paths and places worked only for pieces that moved or grew | Small | Not yet measured; matters once law L9 changes radii every step | Named in E016 |
| Scattered light off | None | Half of a step with light | Done (check 3) |

---

## Result of the exchange work, 4 Dec 2026 (branch `gpu-whole-step-b2`, 4983d3a; merged)

The builder's figures; the lead reran `fg all-checks` on the merged code: all pass.

- **Correct:** water-check 26 of 26 (two cases added for a species that cannot pass a surface
  and one that cannot spread) and chem-check 11 of 11, on each device twice.
- **Exchange, GTX 1650, ms** (100,000 pieces). As before: 12.2 at 16 species, 6.0 at 8. The
  step's changes laid out by cell and then species, with an adding pass: 9.0 and 6.4. Also
  reading from a copy laid out the same way: 10.8 and 6.9. Places sorted by cell, no atomic
  adds: 16 at 16 species.
- **Steps a second, before and after** (the first layout is now the default): GTX 1650, 16
  species 55.7 and 67.7; 8 species 99.0 and 100.9. AMD part: 12.3 and 15.4; 23.0 and 32.2.

**The lead's prediction failed.** "Most of the 10 ms of adds": about 3 ms went at 16 species
and nothing at 8. The fifth cost prediction of the lead's that was too hopeful.

## The number of pieces, 4 Dec 2026 (measured by the lead)

GTX 1650, 8 species, 200 steps, bytes equal to the engine's. This bench makes its world just
large enough for its heap, so the worlds differ in size as well as in pieces.

| Pieces | World, cells | Steps a second | ms a step | Exchange, ms | Engine, 6 threads |
|---|---|---|---|---|---|
| 4,000 | 1,024 by 62 | 2,126 | 0.47 | 0.24 | 75 |
| 20,000 | 1,024 by 280 | 496 | 2.0 | 1.2 | 42 |
| 100,000 | 1,024 by 1,361 | 105 | 9.6 | 5.9 | 13 |

**Reading, by the lead.** Exchange costs about 0.06 ms for each thousand pieces. The budget
on paper says light in a world of 2,000 by 1,000 cells feeds about 4,000 units; at that
number exchange is a quarter of a millisecond, and the step is the work on the cells:
spreading and the chemistry of cells, which were 3.3 ms for 1.4 million cells here. That
points to a full-size world with 4,000 pieces at well over 100 steps a second with these
laws. This is arithmetic from the table, not a measurement: the builder is ordered to
measure that world, and worlds of 20,000 pieces and of a sixteenth the size, with pieces
spread through the lit layer. Light and moving pieces are not yet on the card and will add.

**So the largest part was never exchange for the world we mean to run.** The bench held 25
times the pieces light can feed.

---

## Result of stage B, part 2, 4 Dec 2026 (branch `gpu-whole-step-b3`, b4124fc; merged)

Law L7 on the card. The builder's figures; the lead reran `fg all-checks` on the merged code:
all pass (water-check 26 of 26 and chem-check 18 of 18 on each device).

- **Check 2: pass for 18 of 20 cases; 2 not yet run.** Of E013's nine cases seven equal the
  engine (`dead`, `dead_wall`, `dead_rich`, `dead_small`, `full`, `half`, `dark`); `lit` and
  `dim` need light, which is stage C. `full` was run to 10,000 steps, not 30,000.

**Measured on worlds we would run** (8 species, water, exchange, chemistry and
self-digestion; pieces held still, spread through the top 280 rows; 200 steps; middle of
three; bytes equal to the engine's in every run):

| World, cells | Pieces | GTX 1650 | AMD part | Engine, 6 threads |
|---|---|---|---|---|
| 2,000 by 1,000 | 4,000 | 162.7 | 33.4 | 17.7 |
| 2,000 by 1,000 | 20,000 | 141.5 | 31.3 | 16.7 |
| 500 by 250 | 1,000 | 1,800 | 487 | 76 |

GTX 1650, full world with 4,000 pieces, ms a step: spreading 2.7, exchange 1.25, chemistry
of cells 2.2, self-digestion and chemistry of pieces under 0.1 each.

**Reading, by the lead.** The lead's arithmetic from the earlier table said "well over 100";
measured 163. With pieces at the number light can feed, the step is the work on cells:
spreading and the chemistry of cells are 4.9 of 6.1 ms. Exchange at 4,000 pieces is 1.25 ms,
five times the lead's 0.25: spread-out pieces touch more separate cells than a heap does.
In generations (a doubling is about 3,100 steps with the trial constants): 19 seconds for
the full world, 1.7 seconds for the small one. Light, heat and moving pieces are not yet on
the card.

**Ordered next:** heat (L8) and direct light (L6) on the card, pieces still; branch
`gpu-whole-step-c1`.

---

## Result: heat and direct light on the card, 4 Dec 2026 (branch `gpu-whole-step-c1`, 23dc1bd; merged)

Laws L1, L4, L5, L6 (direct light), L7 and L8 on the card, pieces held still. The builder's
figures; the lead reran `fg all-checks` on the merged code: all pass (water-check 26 of 26 and
chem-check 58 of 58 on each device).

- **Checks 2 and 3, for pieces that do not move: pass.** 58 cases (E011, all nine of E013,
  22 of E012 with scattered light off in both programs, 16 of E015): saved bytes and counters
  equal the engine's on each device, twice. Cut: `sun` and `sun_closed` to 3,000 steps; the
  E012 cases run for 1 and 30 steps (`day` to 200, `grow` to 1,000).
- **A fault found and corrected in the build, seen on the AMD part only:** a sum left
  unwritten when a count was a multiple of 1,024 read as garbage on the AMD part and as zero
  on the GTX 1650, in four cases of 3,072 cells. **This is a candidate for the class of the
  two wrong results of E008 that were never explained** (both on the AMD part): memory read
  before it is written. Not established. The older kernels have not been searched for it.

**Measured** (8 species; water, exchange, chemistry, self-digestion, heat, direct light;
pieces spread through the top 280 rows, held still; 200 steps; middle of three; bytes equal
to the engine's in all 18 runs):

| World, cells | Pieces | GTX 1650 | AMD part | Engine, 6 threads | A generation of 3,100 steps, GTX 1650 |
|---|---|---|---|---|---|
| 2,000 by 1,000 | 4,000 | 120.0 | 26.3 | 8.4 | 26 s |
| 2,000 by 1,000 | 20,000 | 104.4 | 23.2 | 7.9 | 30 s |
| 500 by 250 | 1,000 | 799 | 289 | 56 | 4 s |

GTX 1650, full world with 4,000 pieces, ms a step: spreading 2.6; chemistry of cells 2.1;
light 2.1 (the lines 1.8, adding its heat 0.3); exchange 1.2; heat 0.4; the rest under 0.1.
The cover of cells by pieces is made once (6 ms), since pieces do not move.

**Against the prediction** (40 to 100 steps a second for the full world, written for 100,000
pieces and 16 species with every law): 120 at 4,000 pieces and 8 species, without movement.
The world measured is not the world predicted, so the prediction is neither met nor failed;
the comparable figure will be stage C's.

## The engine, law by law, 4 Dec 2026 (measured by the lead, machine otherwise idle)

Full world of 2,000 by 1,000 cells, 4,000 pieces spread through the top 280 rows and held
still, 8 species, 100 steps. Steps a second; 6 threads is the middle of three.

| Laws on | 6 threads | 1 thread |
|---|---|---|
| Water, exchange, chemistry | 19.2 | 7.05 |
| With light | 8.8 | 3.64 |
| With self-digestion | 9.3 | 3.63 |
| With heat | 9.0 | 3.44 |
| With make-up | 8.4 | 3.24 |
| With division (no piece dividing) | 8.3 | 3.29 |
| With the recorder | not measured | not measured |

- **Light is 54% of the engine's step** on 6 threads and 48% on 1.
- **Self-digestion:** no cost that can be seen. Prediction (under 2%): met.
- **Heat:** 3% on 6 threads, 5% on 1. Prediction (under 3%): not met on 1 thread.
- **Make-up:** 6 to 7%. Prediction (5 to 15%): met.
- **Division with none dividing:** within the spread of the runs. Prediction (under 2%):
  not contradicted.
- Two of the eighteen 6-thread runs had another process starting beside them (the third of
  make-up and the first of division); the middle values do not rest on them.
- **The recorder gave no figure: its save could not be written because the C: drive of
  this PC is full** (203 MB free of 176 GB). The lead's scratch folder is on C:.
- **Not understood:** the engine's own split prints 12% of the step under "light,
  scattered" in a run said to have scattered light off. Either that counter covers other
  work, or scattered light is on in this bench. Not checked. If it is on, the engine's
  figures with light are too low and the card's ratio to the engine is overstated.

---

## The engine's dead scattered-light work removed, 4 Dec 2026 (branch `engine-1c-light-skip`, 0028f58; merged)

The question left open above is answered: scattered light was off in those timings, but the
engine still built its buffers and added zeros over every cell for each waveband. That work
is now skipped when the process is off.

- **Unchanged results:** 148 tests pass as before (the lead's run on the merged code; the one
  failing clause of E017 is unchanged); the six fingerprints are unchanged; four cases with
  scattered light **on** (`one`, `stack`, `bed`, `ring`) equal the lead's program at 30 steps.
- **Measured by the builder,** full world, 4,000 pieces, runs alternated before and after,
  the card builder working throughout (one run of twelve clean): 6 threads 6.8 before and
  8.4 after; 1 thread 2.8 and 3.4. The gain, about a quarter, is the reading; the figures
  themselves are low for a busy machine (the lead's quiet figure before was 8.3).
- **So the card's ratio to the engine was overstated by about a quarter** in every table
  above that has light on.
- **Owed:** the lead's rerun of `fg all-checks` on this engine (held while the card builder
  works), and a quiet timing.

**The recorder's cost, by the builder, not clean:** 6.95 steps a second without it; 6.3 with
a record every 100 steps; 6.6 with one every 10: within the noise. A record of the full
world is about 25 kB (depth 22 kB, pieces 3 kB); a save of it is 130 MB.


---

## Result of stage C, 4 Dec 2026 (branch `gpu-whole-step-c2`, 3499cce; merged)

Numbers first. The card now computes the whole step with pieces that move: laws L1, L2, L4,
L5, L6 without scattered light, L7 and L8.

- **Check 3 and check 6: pass.** `chem-check` has 72 cases (the 58 of before, 11 of E004,
  `sink`, `sink_closed`, `sinking`), each at its test's steps and at 60 steps. The saved
  bytes and every counter (places held, spending cut, moves cut short, light, heat) equal
  the engine's in 72 of 72 on each device, each run twice by the builder, and again with
  every new buffer first filled with a marker value. Five long cases were cut to 3,000
  steps. No case has a bond; a world with bonds or adhesion is refused.
- **Check 7, the lead's own run on the merged code,** with the engine that no longer does
  scattered-light work: 148 engine tests pass, the one clause of E017 fails as before;
  `fg all-checks` ends ALL PASS (water 26 of 26 and chemistry 72 of 72 on each device).
- **Check 4 as first written (100,000 pieces in a heap, 16 species): not run in this
  stage.** It was run on the world we would run (2,000 by 1,000 cells, 4,000 pieces, 8
  species, every law of stage C, 300 steps; engine's fingerprint `23d4f397da22fd25`). The
  check as written is ordered with stage D.
- **Check 5, on that world.** GTX 1650: two programs of 5 runs, and 15 traced runs: every
  one the engine's fingerprint. **AMD part: 1 run of 30 gave another fingerprint
  (`ee74cffce9cbfbc2`)**, and 1 traced run of 25 had one cell of one species one unit high
  between steps 200 and 250. In 180 more traced runs it did not come back, so the step
  where it starts was not found.
- **Buffers read before they are written** (the lead's order, as a possible cause of the
  old wrong results): one found and mended (a sum left unwritten when the number of cells
  is a multiple of 1,024; it changed results on the AMD part only); one harmless (light
  captured by each half, read if no step is run), now set at the start. No other, in any
  kernel.

**Speed** (8 species, self-digestion, heat, light and movement on, pieces scattered, 200
steps, the middle of 3 runs; every run equal to the engine). Steps a second:

| World | Engine, 6 threads | GTX 1650 | AMD part |
|---|---|---|---|
| 2,000 by 1,000 cells, 4,000 pieces | 7.8 | 87.0 | 21.7 |
| 2,000 by 1,000 cells, 20,000 pieces | 7.0 | 77.2 | 19.7 |
| 504 by 248 cells, 1,000 pieces | 45.2 | 615.9 | 202.4 |

With the pieces still, the same world ran at 120 and 104 steps a second: movement costs a
quarter. Milliseconds of a step on the GTX 1650 at 4,000 and at 20,000 pieces: movement,
with the paths, places and cover of every piece worked again each step, 3.17 and 3.36;
spreading 2.54 and 2.58; the chemistry of cells 2.06 and 2.07; light 2.04 and 2.33;
exchange 1.24 and 2.05; heat 0.38 and 0.38; everything else under 0.11. Memory on the
card: 486 MiB, 497 MiB and 31 MiB for the three worlds.

**Predictions.** Checks pass on the GTX 1650: right. The AMD part "when the machine is
quiet": not right; it gave a wrong result in a run the builder made with nothing else
loading it. 40 to 100 steps a second for the full world: 87, but on a world with 4,000
pieces and 8 species, not the 100,000 and 16 the prediction was made for. Over 500 for
the small world: 616.

**Reading, by the lead.** The largest part of a step is now the work done again for every
piece each step because pieces move. A generation of about 3,100 steps takes 36 seconds
on the GTX 1650 for the full world and 5 seconds for the small one.

**Verdict: stages A to C pass on the GTX 1650.** The wrong results of the AMD part are
not explained. By the line written above before any run ("long runs are made on the GTX
1650 alone, twice each"), and by plan check 5, results come from the GTX 1650, each
computed twice, and the AMD part is not used for results.

**Not on the card:** bonds; make-up and division (stage D, below); the circulation;
scattered light.

---

## The engine timed again on a quiet machine, 4 Dec 2026 (by the lead; engine of pen-a2 4e54727)

Owed since the scattered-light work was removed. The full world of 2,000 by 1,000 cells,
4,000 scattered pieces that do not move, 8 species, 100 steps. No other build, test or
bench was running before or after any run. Steps a second, three runs each:

| Laws on | 6 threads | Before the removal |
|---|---|---|
| Water, exchange, chemistry | 18.9, 19.3, 19.0 | 19.2 |
| With direct light | 11.4, 11.4, 11.2 | 8.8 |
| Every law (light, self-digestion, heat, make-up, division) | 9.80, 9.77, 9.76 | 8.3 |

On 1 thread with every law: 4.14 (one run), against 3.29 before.

- **The removal made the whole step 18% faster on 6 threads and 26% on 1,** not the quarter
  and more that the builder's runs on a busy machine suggested for 6 threads.
- **Light is now 40% of the engine's step** on 6 threads (it was 54%).
- **The recorder** (two runs each, every law on): 9.61 and 9.57 with a record every 100
  steps, 9.25 and 9.24 with one every 10, against 9.78 without. **A record every 100 steps
  costs 2% and every 10 steps 5%.** The prediction (under 2% and under 15%) is met for
  the second and is at its edge for the first. Each of these runs also wrote two saves of
  the world, 124 MB each.

---

## Stage D, added at plan check 5 (4 Dec 2026), before it is built: make-up and division on the card

Stages A to C leave out what a living world needs. Stage D adds laws L9 (from make-up to
properties) and L10 (division, and the end of a piece) to the whole step on the card, with
pieces that move. Bonds (law L3) and the circulation (law L11) follow as stages E and F. A
world with bonds or adhesion is still refused.

**Checks, each with its pass line.**

| # | Check | Pass |
|---|---|---|
| D1 | Every check of `fg all-checks` as it stands | ALL PASS |
| D2 | The 8 cases of E016 and the 7 cases of E017, as the engine's tests run them, each at its test steps and at 60 steps; and `halves` and `quarter` with movement on and adhesion 0 for 60 steps (the worlds of E018) | The card's saved bytes equal the engine's; the counts of divisions, refusals, removals and moves cut short are equal; on both devices, each run twice |
| D3 | A world at its limit of pieces, and a world where pieces divide and are removed in the same step | Equal to the engine; nothing dropped |
| D4 | The full world of 2,000 by 1,000 cells, 8 species, 4,000 pieces made as the case `growing` makes its piece (the same make-up, drives and amount at which it divides), scattered, with light, self-digestion, heat and movement on, 3,000 steps | The card's fingerprint equals the engine's, and the number of pieces at the end is equal, in 5 runs of 5 on the GTX 1650. The AMD part is run and recorded but its result is not a pass line (plan check 5) |
| D5 | Nothing leaves the card during a run except what is asked for | No read of piece or cell buffers between the first and last step of D4 |

**Measured.** The world of D4 on the GTX 1650 and in the engine on 6 threads: steps a second
over the first 200 steps and over the last 200; milliseconds for the make-up and for
division; the number of pieces at the start and the end.

**Predictions, written before the run.**

- D1 to D5 pass. The likeliest difference: the numbers given to back daughters when several
  pieces divide in one step (law L10 takes pieces in the order of their numbers and gives the
  lowest free number).
- The make-up adds under half a millisecond to a step, because the card already works the
  paths and places of every piece again each step for movement. Division adds under a third
  of a millisecond when few pieces divide.
- The full world runs between 60 and 85 steps a second at 4,000 pieces. The lead's
  predictions of cost have been too hopeful five times; the lower figure is the one to plan
  with.

---

## The AMD part again, 4 Dec 2026 (the lead's check of the circulation merge, `pen-a2` 0a1389c)

Numbers first. `fg all-checks` on the engine with law L11 merged, while the card builder's
job for stage D used the machine beside it:

- **GTX 1650:** every check passes (water and pieces 26 of 26, the whole step 72 of 72).
- **AMD part:** water and pieces 26 of 26, the whole step 72 of 72, and **one check
  failed**: the plain spreading kernel run ten times in one process gave the right
  fingerprint `ce30539dd3caa0a9` eight times and two others (`7c9be7b8e1593396`,
  `2317b55fe87b21`) twice. The same check passed on the GTX 1650 in the same run, and on
  the AMD part in the two runs before this one.

**Reading, by the lead.** This is the simplest program the card runs, unchanged since E003,
so the fault is not in the newer kernels. With E008 (one wrong result under load) and the
1 wrong result in 30 full-world runs of stage C, the AMD part has now given wrong results
three times, each time while something else used the machine. The cause is still not
known. The decision of plan check 5 stands and is strengthened: results come from the GTX
1650 only, each computed twice with one fingerprint.

---

## Stage E, written 4 Dec 2026 before it is built: the circulation on the card

**The order is changed, and why.** Stage D's text has bonds as stage E and the circulation
as stage F. The worlds that are run next (E020's, and the first living world of step 2)
have the flow on and adhesion 0: no bond ever forms in them. So the circulation is what
stands between the card and those worlds, and it is the smaller piece of work. Bonds become
stage F. A world with bonds or adhesion is still refused.

Stage E adds law L11 to the whole step on the card: part (a), every `2^nc` steps before
every other law, each cell passes a share of each dissolved species across each side by
the flow given; part (b), every step, the water's move at a piece's centre cell enters
law L2. Heat is not carried. The flow is read from the world as the engine holds it.

**Checks, each with its pass line.** Results from the GTX 1650, each computed twice.

| # | Check | Pass |
|---|---|---|
| E1 | Every check of `fg all-checks` and of `fg life-check` as they stand | ALL PASS; 33 of 33 |
| E2 | The 8 cases of law L11 in the engine (`uniform`, `blob`, `blob_still`, `blob_each`, `sunk`, `sunk_still`, `deep`, `deep_still`) at 1, 30 and 700 steps | The card's saved bytes equal the engine's |
| E3 | Single pieces carried by the flow: the worlds of E019's checks 7 to 11 and the three of its check 18, with the engine's own step (pieces in a world, not the command `fe alone`), for the steps given there | The card's saved bytes equal the engine's |
| E4 | E019's check 16 (two touching pieces carried, 2,000 steps) | Equal to the engine; the gap −16; no move cut short |
| E5 | A world whose flow is at the law's limits (every flow at `2^(cq+nc−7)` where the law allows, the leaving flows of a cell summing to `2^(cq−1)`), 8 species, 64 by 64 cells, 200 steps | Equal to the engine; no product that would not fit in 64 bits |
| E6 | The world of D4 with the full flow of law L11 on (`cw=250, cd=256, cs=16, cq=17, nc=4`), 3,000 steps | The card's fingerprint and number of pieces equal the engine's in 5 runs of 5 |
| E7 | Nothing leaves the card during a run except what is asked for | No read of piece or cell buffers between the first and last step of E6 |

**Measured.** The world of E6 on the GTX 1650 with the flow on and with it off: steps a
second over the first 200 steps and the last 200; milliseconds for part (a) in a step in
which it runs, and for part (b).

**Predictions, written before the run.**

- E1 to E7 pass. The likeliest difference: the order of part (a) against the other laws in
  a step whose number is a multiple of 16, and which amounts it reads (the amounts at the
  start of the step, for every side).
- The flow costs under 3% of a step on the card (2.3 to 2.5% in the engine). The lead's
  predictions of cost are lower bounds.

**What it does not do.** Bonds. The three constants that build B016 makes values of the
world (`kt`, `kd`, `kl`): the card takes them, and then runs the worlds of E020, in a stage
written when B016 is merged.

---

## Result of stage D, 4 Dec 2026 (branch `gpu-whole-step-d`, 880cb81; merged)

Numbers first. The builder's runs and the lead's own runs on the merged code agree. All
figures are from the GTX 1650 unless the AMD part is named.

- **D1: pass.** `fg all-checks` ends ALL PASS (water and pieces 26 of 26, the whole step 72
  of 72, on both graphics parts in the lead's run).
- **D2: pass.** The new `fg life-check`: 33 of 33 cases, each run twice on the card with one
  fingerprint and equal to the engine in saved bytes and in every count; the lead ran it
  twice more. Moves cut short with movement on: 2 for equal halves, 3 for the unequal
  split, as E018.
- **D3: pass.** A world at its limit of pieces (limits 1 to 5, and 100), removals and
  divisions in one step, and later ends with the free numbers out of order: all equal.
- **D4: pass.** The full world, 4,000 growing pieces, 3,000 steps: engine fingerprint
  `d4cebeb153a66080`, 4,200 pieces at the end (200 divisions, 400 moves cut short). The
  card gave the same in 25 of 25 runs by the builder and 2 of 2 by the lead.
- **D5: pass.** 0 bytes read or written between the first and last step.
- **Check 4 as first written** (100,000 pieces, 16 species): cannot be built as written.
  The heap of 100,000 pieces is 1,360 rows deep and the world is 1,000. Run in a world of
  2,000 by 1,400 instead: the engine and both graphics parts gave `fbe56afe9478ee52`, twice
  each.
- **The AMD part:** quiet machine, 5 of 5 runs of D4 equal; with another job beside it, 4
  of 5 gave other fingerprints. Not a pass line.

**Speed** (the world of D4; the lead's run, with an engine job running beside it, so not
quiet):

| | Engine, 6 threads | Card (GTX 1650) |
|---|---|---|
| Steps a second, first 200 | 6.4 | 98.5 |
| Steps a second, last 200 | 7.0 | 97.3 |

Make-up 0.05 ms a step; division 0.22 ms a step (both include the wait for the card). The
builder's figures: 98 and 89 to 97 on the card, 8.5 and 6.8 in the engine.

**Predictions.** D1 to D5 pass: right. Make-up under half a millisecond and division under
a third: right (0.05 and 0.22). The full world between 60 and 85 steps a second: wrong, and
for once too low: 97 to 98. The lead does not know why it is faster than stage C's 87 with
more work in a step, and has not looked.

**Limits kept by the card, each stopping the run with an error:** pieces up to the world's
limit; 64 pieces to a bin; 64 neighbours; no free number for a daughter. Only the exchange
of law L4 in its first form runs with make-up and division.

**Verdict: stage D passes on the GTX 1650.** The card now computes every law of the
engine's step except bonds (law L3) and the circulation (law L11), for pieces that move,
grow, divide and end.

---

## Result of stage E, 5 Dec 2026 (branch `gpu-whole-step-e`, 4e9e1cf; merged as c054582)

Numbers first. The builder's runs and the lead's own runs on the merged code agree. All
figures are from the GTX 1650 unless the AMD part is named. The engine is the mended one
(30be78a).

- **E1: pass.** `fg all-checks` ends ALL PASS in the lead's run (water and pieces 26 of 26
  and the whole step 72 of 72 on both graphics parts). `fg life-check`: 33 of 33.
- **E2: pass.** The 8 cases of law L11 at 1, 30 and 700 steps: the card twice and the engine
  give one fingerprint in each (the new `fg flow-check`, 18 of 18 with E3 to E5).
- **E3: pass.** The eight single pieces carried by the flow, up to 300,000 steps: equal to
  the engine, each twice. The piece of check 18 c has 25,000 moves cut short in the engine
  and on the card alike.
- **E4: pass.** Two touching pieces, 2,000 steps: equal; the gap −16; no move cut short.
- **E5: pass.** Flow at the law's limits, 64 by 64 cells, 8 species, 200 steps: equal. The
  greatest flow 65,536 and the greatest outflow 131,072.
- **E6: pass.** The world of D4 with the full flow on, 3,000 steps: engine fingerprint
  `1c50efae8a8c10f9`, 4,272 pieces at the end (272 divisions, 544 moves cut short). The card
  gave the same in 5 of 5 runs by the builder and 2 of 2 by the lead.
- **E7: pass.** 0 bytes read or written between the first and last step.
- **The AMD part:** the short set of `fg flow-check` (the runs of more than 100,000 steps
  left out) 15 of 15. Not a pass line.

**Speed** (the world of E6; the lead's run, with an engine job beside it, so not quiet):
96.8 and 96.9 steps a second over the first 200 steps, 92.4 and 91.7 over the last 200. The
builder's figures, also not quiet: 91.6 to 96.6 and 89.4 to 92.5. Part (a) of law L11:
2.72 ms in each of the 188 steps in which it ran (2.80 by the builder), so 0.17 ms a step
taken over the run. The movement of pieces with part (b) in it: 0.25 ms a step (0.22
without the flow, by the builder). No speed with the flow off was taken in the same run.

**Predictions.** E1 to E7 pass: right. The flow under 3% of a step: by the kernels' own
times about 2% (0.17 and 0.03 ms of a step of about 10.5 ms); the steps a second cannot
confirm it, since no run was on a quiet machine.

**Done differently from the plan, each by the builder and read by the lead:**

- The card carries every species the engine carries, the oxidant among them, as the
  engine's circulation does.
- The bins of pieces are made wider when they would pass 256 MB (pieces of the greatest
  radius).
- The world of E5 is made by hand, with a flow that alternates from corner to corner, since
  no rolls reach the law's limits.
- Part (b) is not timed alone: it is inside the movement kernel.

**Verdict: stage E passes on the GTX 1650.** The card now computes every law of the
engine's step except bonds (law L3). It does not yet take `kt`, `kd` and `kl` as values of
the world, so it cannot run the worlds of E020 and E021 until a stage gives it those.

---

## Stage W, written 5 Dec 2026 before it is built: the card runs a saved world with the world's own constants

**Why now.** E021 showed that a population of units multiplies in worlds the engine makes
with `fe new-world`. Those worlds carry `kt`, `kd` and `kl` as values of the world (build
B016), and the card still has them written into its kernels as the trial numbers. Until
the card reads them, and can start from a file the engine saved, no world we mean to run
can run on it. Bonds stay stage F and come after.

**What is built.**

- The card takes `kt`, `kd` and `kl` from the world, wherever a kernel now holds the trial
  value as a number (capacity in make-up, the rate of self-digestion, the store's leak).
- A new command, `fg run --device N --in FILE --steps N --out FILE`, with `--times T`
  (the whole run made T times from the same file, the results compared), `--save-every M
  --record DIR` (a save of the engine's form in `DIR` every M steps, named as `fe run`
  names them, so `fe units`, `fe hash` and `fe picture --in` read them) and `--timing`. It
  loads a save written by the engine, computes every step on the card, and writes a save
  the engine can load. A world the card cannot compute (bonds or adhesion above nothing,
  more pieces than a limit allows) is refused or stopped with an error that says which.
- Nothing in the engine changes.

**Checks, each with its pass line.** Results from the GTX 1650, each computed twice.

| # | Check | Pass |
|---|---|---|
| W1 | Every check of `fg all-checks` and of `fg life-check` as they stand | ALL PASS; 33 of 33 |
| W2 | The cases `growing`, `again_move`, `mixed_move` and `late_kill` of `fg life-check` with the constants of scale 3 (`kt` 6, `kd` 2304, `kl` 3) and of scale 10 (20, 7680, 10) | The card's saved bytes equal the engine's in each, twice |
| W3 | `fg run` from E021's saved starts: world E of part 1 (4,000 steps), part 2 at scale 10 with seed 1 (1,200 steps), and P10 (8,000 steps) | The file written is byte for byte the engine's `end.fkw` of that run, twice |
| W4 | `fg run` from Q3's start, 28,000 steps | The fingerprint of the file written equals the engine's (`p3Q3/hash.txt`) and it holds 1,214 pieces, twice |
| W5 | The saves `fg run --save-every 7000` writes for Q3 | Each equals the engine's save of the same step, byte for byte |
| W6 | Nothing leaves the card during a run except what is asked for | With no `--save-every`: no read of piece or cell buffers between the first and last step |

**Measured.** Q3 on the GTX 1650: steps a second over the first 1,000 steps and the last
1,000, with and without a save every 7,000; milliseconds a step for each law, as
`--timing` gives them now. Say whether the machine was quiet.

**Predictions, written before the run.**

- W1 to W6 pass. The likeliest fault: a kernel that still holds 2, 768 or the leak's shift
  as a number (`life.cl` sets `kt[i] = 2` after a division).
- Q3's world is an eighth of the full world's cells, and the full world runs at about 95
  steps a second. The card's cost does not fall in proportion to cells (each kernel has a
  cost to start): between 200 and 500 steps a second, against 25 in the engine on two
  threads. The lead's predictions of cost are lower bounds.

**What it does not do.** Bonds. The recorder's tables (`totals.tsv` and the rest): a world
run on the card is read through its saves until a later stage. Temperature changing rates
is as stage C1 left it and is not tested here: every world of E021 has `tds = 0`.

---

## Result of stage W, 5 Dec 2026 (branch `gpu-whole-step-w-build`, 55a52e1; merged as 63f5348)

Numbers first. Every figure below is from the lead's own runs on the merged code, on the
GTX 1650, unless the builder is named. The builder's runs agree with them. An engine job
(E022's runs) ran beside every run, so no speed here is from a quiet machine.

- **W1: pass.** `fg all-checks` ends ALL PASS: water and pieces 26 of 26 and the whole step
  72 of 72 on each graphics part, the flow 18 of 18 on the GTX 1650 and 15 of 15 (the short
  list) on the AMD part. `fg life-check`: 33 of 33.
- **W2: pass.** `fg life-check` with the constants of scale 3 and again with those of
  scale 10: 33 of 33 each, the cases `growing`, `again_move`, `mixed_move` and `late_kill`
  among them; the card twice and the engine give one fingerprint in every case.
- **W3: pass.** World E of part 1 (4,000 steps, 1 piece), part 2 at scale 10 with seed 1
  (1,200 steps, 64 pieces) and P10 (8,000 steps, 16 pieces to 121): the file `fg run` wrote
  is byte for byte the engine's `end.fkw`, each run made twice with one result.
- **W4: pass.** Q3's start, 28,000 steps: fingerprint `8472618d40a382c5`, the engine's;
  1,214 pieces (1,198 divisions, 2,403 moves cut short), 990 of them over a thousand
  million. The file is also byte for byte the engine's. Twice.
- **W5: pass.** The saves at steps 0, 7,000, 14,000, 21,000 and 28,000 each equal the
  engine's save of that step, byte for byte.
- **W6: pass.** With no `--save-every`: 0 bytes read before the last read and 0 written
  during the run, in all ten such runs. With a save every 7,000 steps: 148,743,624 bytes
  read for the three saves inside the run, 0.12 s in all.

**Speed, Q3's world (504 by 504 cells, 16 pieces to 1,214), not quiet.**

| Run | Steps a second, first 1,000 | Last 1,000 | Whole run |
|---|---|---|---|
| No saves, run 1 | 415.3 | 324.7 | 78.7 s |
| No saves, run 2 | 416.2 | 320.7 | 79.3 s |
| A save every 7,000, run 2 | 410.1 | 316.0 | 80.5 s |
| The engine on two threads (E021) | | about 25 | |

Over the whole run 356 steps a second, 14 times the engine. The builder's figures for the
same world: 325 to 410. The other worlds: 420 and 418 (1 piece), 402 and 385 (64 pieces),
412 and 375 (121 pieces). `--timing` gives, in milliseconds a step with the card waited
for around each: make-up 0.036, division 0.110, movement 0.415, and part (a) of law L11
0.394 in each of the 1,750 steps in which it ran. It does not time the other laws.

A generation at scale 3 is about 1,400 steps (E021), so it takes 3.4 to 4.4 seconds on the
card in this world.

**Predictions.** W1 to W6 pass: right. The likeliest fault (a kernel still holding 2, 768
or the leak's shift as a number): those were the places the builder changed, and no check
found one left. Between 200 and 500 steps a second: right, 316 to 416.

**Done differently from the plan, or to be known, each read by the lead:**

- `fg run` refuses a world with scattered light on, as well as one with bonds or adhesion.
  Every world we run has scattered light off (Om, 4 Dec); the card has never computed it.
- With `--times` above 1, the saves of `--save-every` are written on the last run only.
- The builder ran `fg all-checks` from outside `gpu/` (7 cases could not find their files)
  and did not run the whole of it again from `gpu/`. The lead's run above is from `gpu/`.
- The speed falls by a fifth as the pieces go from 16 to 1,214. The cost by number of
  pieces is not separated here.

**Verdict: stage W passes on the GTX 1650.** The card runs the engine's saved worlds with
the world's own constants and gives the engine's bytes. Every world of step 1 without
adhesion can now run on it. Left: bonds (stage F, below), and the recorder's tables.

---

## Stage F, written 5 Dec 2026 before it is built: bonds and turning on the card

**Why.** Bonds (law L3) are the one law the card does not compute. Step 2's genome gives a
unit its adhesion, so a world of step 2 can hold bonds from its first division. Until the
card computes them, any such world is refused. This stage follows stage W and is not begun
until stage W is accepted.

**What is built**, in `gpu/` only. Nothing in the engine changes.

- The card computes law L3 as the engine does, operation for operation
  (`engine/src/pieces.rs`: `try_form`, `bond_effect`, `apply_bonds`, and the turning in
  `update_piece`): forming, the force and torque of each of a bond's two places, breaking,
  and the turning of a piece's axis with its remainder and the exact whole-number root.
- The card computes what law L10 does to bonds as `engine/src/divide.rs` does: a bond of a
  dividing piece goes to the daughter in whose half it is recorded, with its places written
  again from that daughter's centre; a bond of a removed piece is removed; when two ends
  change order the two ends and the two places change places.
- A world with bonds or adhesion is no longer refused, by the checks or by `fg run`. A save
  the card writes holds the bonds in the engine's order (lower piece, then higher).

**Decided by the lead.**

- **Each piece holds its own copy of each of its bonds, in a fixed number of places.** A
  bond's forming, force and breaking are functions of the two pieces at the start of the
  step, so both ends compute the same thing and no kernel writes into another piece's
  places. The layout is the builder's.
- **The number of places for bonds on a piece is a fixed limit, 16 to start with (a marked
  constant the builder may change).** Law L3 has no limit on bonds per piece, so the card's
  limit must never change a result: a piece that would pass it stops the run with an error
  that names the piece and the step, and nothing is dropped. Every run reports the greatest
  number of bonds any piece held, so the limit is set from what is measured.
- **A new bond acts from the next step,** as in the law; a bond that breaks exerts nothing
  in the step it breaks.

**Checks, each with its pass line.** Results from the GTX 1650, each computed twice.

| # | Check | Pass |
|---|---|---|
| F1 | Every check of `fg all-checks`, `fg life-check` and `fg flow-check` as they stand after stage W | ALL PASS; every case of each |
| F2 | The nine worlds of E007 (`seven_bonded`, `seven_loose`, `pull50`, `pull90`, `pull110`, `pull200`, `chain`, `ring_bonded`, `ring_loose`), each with its schedule of weights, at 1, 30, 700 and 3,500 steps and at the steps the engine's tests read | The card's saved bytes equal the engine's, the bonds among them; bonds formed and broken are equal in number; `pull110` and `pull200` break at steps 22 and 8 |
| F3 | The two worlds of E007's check 11 (front adhesion 1,024, back adhesion 0, touched at the front and at the back), 60 steps | Equal to the engine: one bond in the first, none in the second |
| F4 | Division with bonds, as the engine's tests of E017 make them: `again`, `halves` and `quarter` with movement on and adhesion 1,024 for 60 steps; the bonded parent that divides (a neighbour on each half) and the bonded parent that is removed; `mixed_move` and `late_kill` with adhesion 1,024 on every piece | The card's saved bytes equal the engine's at every step read; divisions, removals, refusals, moves cut short, bonds formed and broken are equal |
| F5 | A save with bonds (`ring_bonded` after 700 steps) loaded by `fg run` and run 500 steps | Byte for byte the engine's file after the same 500 steps |
| F6 | The full world of stage E's check E6 (2,000 by 1,000 cells, 4,000 growing pieces, the flow on) with adhesion 1,024 on both halves of every piece, 3,000 steps | The card's fingerprint equals the engine's; pieces and bonds at the end are equal in number; 2 runs of 2 |
| F7 | Q3's world of E021 (504 by 504 cells, scale 3, 16 units in the top 60 rows, seed 1) with adhesion 1,024 on both halves of every unit, 14,000 steps | The file written equals the engine's byte for byte, twice |
| F8 | A world made to pass the limit of bonds on a piece (the limit set to 2 for this check, `seven_bonded`) | The run stops with the error; no file is written as if it had finished |
| F9 | Nothing leaves the card during a run except what is asked for | No read of piece, bond or cell buffers between the first and last step of F6 |

The worlds of F6 and F7 are made through the engine's own library, with the adhesion set
on each piece before the first step, so the engine's side of the comparison needs no new
command.

**Added 5 Dec 2026, after stage W's result and before the build.** F1 also holds what
stage W gave: `fg run` from Q3's saved start of E021 (no adhesion), 28,000 steps, still
writes the engine's file byte for byte (fingerprint `8472618d40a382c5`, 1,214 pieces),
twice, and its steps a second over the first and last 1,000 steps are reported beside
stage W's 415 and 321, so that what bonds cost a world without bonds is seen.

**Measured.** F6 on the GTX 1650 and in the engine on 6 threads: steps a second over the
first 200 steps and the last 200, beside stage E's figures for the same world without
adhesion; the kernel times of bonds and turning; bonds at the end; the greatest number of
bonds on one piece in F6 and in F7. Say whether the machine was quiet.

**Predictions, written before the run.**

- F1 to F9 pass. The likeliest faults, in order: the two places of a bond changing places
  when its two ends change order after a division; a bond handed to the wrong daughter when
  both of its pieces divide in one step; the whole-number root in the turning of the axis.
- **Cost.** Bonds make the engine's step 3.0 times slower on one thread (E007), because the
  engine searches a list. On the card a piece reads its own fixed places, and the search for
  touching neighbours is already made for contact. The full world with adhesion runs at 70
  to 95 steps a second, against 92 to 97 without (stage E). The lead's predictions of cost
  are lower bounds on cost: 70 is the figure to plan with.
- **The greatest number of bonds on one piece is 8 or under** in F6 and F7. Rests on: discs
  of one size touch at most six others; a daughter of the unequal split has 0.58 of its
  sister's radius, and about eight such fit round the larger. Pressed pieces can pass that,
  which is why the limit is 16 and is measured.
- **Not a pass line, but said now so that it is not a surprise.** Law L3's worked clump of
  seven sinks 2.3 times as fast as one piece (76,063 against 32,768 units in 1,024 steps;
  typical pieces of law L2, no chemistry). In F7 daughters stay joined, so clumps grow and
  sink faster than the single units of E021, whose gain ends near row 55. The lead expects
  fewer living pieces at step 14,000 than E021's 341. What a bonded population does is not
  this stage's question; it is read in its own experiment when step 2 gives units their
  adhesion.

**What it does not do.** Scattered light (off in every world). The recorder's tables for a
world run on the card. Any change to law L3: a limit on bonds per piece, a unit changing
its own adhesion and resistance to sliding stay where the law's page lists them.

## Result of stage F, 5 Dec 2026 (program c820a77 and 9840756, merged as 6904102)

**F1 to F9 pass, on the builder's runs and on the lead's own runs of the merged code.**
Results are from the GTX 1650; each card result below was computed at least twice with one
fingerprint. The lead's figures are given; the builder's were the same wherever both ran.
The machine was not quiet in either set of runs (an engine job on 4 threads ran beside
the lead's), so the speeds are lower bounds.

| # | Result |
|---|---|
| F1 | **Pass.** `fg all-checks` ALL PASS: water 26 of 26, chemistry 72 of 72, flow 18 of 18, and the new `fg bond-check` 25 of 25 (it is now part of `all-checks`); `fg life-check` 33 of 33. The dated addition: Q3's saved start of E021 without adhesion, 28,000 steps, twice: fingerprint `8472618d40a382c5`, 1,214 pieces, and the file equals the engine's byte for byte. 416 and 418 steps a second over the first 1,000 steps and 325 and 322 over the last 1,000, beside stage W's 415 and 321: bonds cost a world without bonds nothing that can be measured |
| F2 | **Pass.** The nine worlds of E007 at the steps listed and at the steps the engine's tests read: card, card again and engine give one fingerprint in each; bonds formed and broken equal; `pull110` breaks at step 22 and `pull200` at step 8 |
| F3 | **Pass.** One bond with the front touching, none with the back |
| F4 | **Pass.** `again`, `halves` and `quarter` with movement and adhesion 1,024 for 60 steps (and `again` to 300); the three ways of dividing with the drive stopped after one division; the bonded parent that divides; the bonded parent that is removed; `mixed_move`, `mixed_move_limit` and `late_kill` with adhesion: equal to the engine at every step read, with divisions, removals, refusals, moves cut short, bonds formed and broken equal |
| F5 | **Pass.** `ring_bonded` after 700 steps (12 bonds in the save), loaded by `fg run` and run 500 steps: the engine's file byte for byte |
| F6 | **Pass.** Fingerprint `0dd2cf84112d4b41` in the engine and in 4 of 4 card runs (2 runs of 2): 4,272 pieces, 272 divisions, 272 bonds formed, none broken |
| F7 | **Pass.** Fingerprint `8a1b33a41a103519`, 496 pieces, 580 bonds (694 formed, 114 broken), 480 divisions; the card's file equals the engine's byte for byte in 2 of 2 runs |
| F8 | **Pass.** With the limit set to 2, `seven_bonded` stops with "limit passed: piece 0 would hold more than 2 bonds at step 0 ... nothing was dropped, the run is stopped", from the check and from `fg run`; no file is written |
| F9 | **Pass.** 0 bytes read and 0 written between the first and last step in every run of F6 |

**One more world, run by the lead's mistake and kept because it is a harder case.** The
lead first ran F6's command without the switch that spreads the pieces, so the 4,000 pieces
started in a heap with adhesion on. 3,000 steps: fingerprint `6b586d729356bf50` in the
engine and in 4 of 4 card runs; 4,000 pieces, no division, 7,766 bonds formed, 277 broken,
7,489 at the end, at most 6 on one piece. It is not F6 and is not counted as it.

**Measured.**

| | Card, steps a second: first 200; last 200 | Engine |
|---|---|---|
| F6, the full world with adhesion (4,272 pieces at the end) | 95.8; 91.9. 95.8; 89.2. 93.2; 87.5. 91.7; 86.9 | 8.0; 8.1 on 6 threads |
| The same world without adhesion (stage E) | 96.8; 92.4. 96.9; 91.7 | 7 |
| The heap with adhesion (7,489 bonds) | 100.1; 100.2. 100.4; 97.8 | 8.7; 8.9 on 6 threads |
| F7, Q3's world with adhesion (first 1,000; last 1,000) | 399; 341. 407; 341 | 40.4 on 4 threads over the run |

The movement of pieces with bonds in it takes 0.31 ms a step in F6 (0.25 without
adhesion in stage E; the builder: 0.303 against 0.280) and 0.57 ms in the heap. The
greatest number of bonds on one piece: 1 in F6, 5 in F7, 6 in the heap and in
`seven_bonded`. In the engine's test worlds that divide every step with nowhere to go
(`halves` and `quarter` with adhesion) one piece holds up to 88 and 73.

**Predictions.**

| Predicted | Seen | |
|---|---|---|
| F1 to F9 pass | Pass | Right |
| The full world with adhesion at 70 to 95 steps a second | 87 to 96 | Right, at the top of the range |
| At most 8 bonds on one piece in F6 and F7 | 1 and 5 | Right |
| Not a pass line: fewer living pieces in F7 at step 14,000 than E021's 341 | 495 of the 496 pieces hold over a thousand million; 448 of them in the top 48 rows, over columns 84 to 419 | **Wrong.** Joined daughters did not sink out of the light in 14,000 steps. Not read further here |

**Done differently from the plan, each by the builder and read by the lead:**

- The places for bonds on a piece stay 16, the plan's starting value, except in the checks
  `halves` and `quarter`, which are given 96 so that their pressed pieces (88 and 73 bonds)
  can be compared with the engine. A world of step 2 that presses pieces as hard would
  stop with the error; nothing would be dropped.
- A piece that would pass the limit is seen at the end of the run, not at the step it
  happens: the run goes on to its last step, then reports the error with the piece and
  the step and writes no file. No result is given either way.
- The movement kernel with bonds holds up to 128 neighbours of a piece and 256 pieces to
  a bin (64 and 128 without bonds).
- `fg bond-check` holds F2 to F5 and F8. F6 and F7 are separate commands because they
  take minutes.

**Where this leaves the card.** It computes every law the engine does. Left: scattered
light (off in every world), the recorder's tables for a world run on the card, and the
correction to law L5 part (b) of 5 Dec (test E024), which the card gets with the engine.

## The correction to law L5 on the card, 5 Dec 2026 (a53534e)

One line of `gpu/src/chem.cl`, the same clause as the engine's (test E024): decay may take
1 where 1 to 7 units of an element are left. On the lead's runs of the merged code:
`fg all-checks` ALL PASS on both devices, with the chemistry check `dead_small` at 10,000
steps (where the clause acts) giving one fingerprint on the card and in the corrected
engine, `99af44ee35f2226e`; `life-check` 33 of 33 and `bond-check` 25 of 25 on the GTX
1650. Stage W's world Q3, 28,000 steps, twice on the card and once in the corrected
engine: `8472618d40a382c5`, unchanged, because no piece in it falls under 8 units of an
element by then. Q3 ran at 323 to 412 steps a second with an engine job beside it.
The other three reference worlds of stage W were not run again.

A whole world in which the dead are removed (E024's world at the rate 4608, 84,000 steps,
1,408 removals), twice on the card: `6f8660c582aea1b6`, 679 pieces, the card's file equal
to the engine's end save byte for byte; 247 and 251 seconds against 1,967 in the engine.

## Stage R, written 5 Dec 2026 before it is built: the recorder for a world run on the card

**Plan check 8, decision 6, and plan check 9, decision 4.** Step 2's worlds will be run on
the card, and their criteria cannot be read from a card run as it stands: the length of
life needs the record of wastes, and the breeding population needs the record of who each
piece came from. The engine's recorder gives both. This stage gives the same files for a
world run on the card.

**The design, which is the lead's.** No law changes, no kernel's arithmetic changes, and
the saved world keeps its form, so every fingerprint recorded so far stays comparable.

- The engine's recorder already works in chunks of `--every` steps: it runs the world for
  a chunk, takes the events of that chunk (each division, removal and refusal, with its
  step), finds the wastes and regains by comparing each piece's state with the record
  before, and writes its tables from the world. **Only "run the world for a chunk" is
  replaced.** The recorder is given the runner as a parameter. With the engine's own
  runner it is what it is now. With the card's runner, a chunk is run on the card, the
  world is read back into the engine's form, and the events of the chunk are read back
  with it. Every table and file is then written by the engine's own code.
- **The card keeps the events of a chunk in a buffer on the device**, written by the
  kernels that divide, refuse and remove, holding for each event what the engine's event
  holds (for a division: the step, the parent's number, the new piece's number, the step
  the parent was made, the place and the built matter of the two; for a removal: the
  step, the number, the place, the age; for a refusal: the step and the number). It is
  read once at the end of a chunk and handed to the recorder **in the engine's order**.
- **A limit, stated:** the buffer has a fixed number of places. If a chunk would pass it
  the run stops with an error that names the step; nothing is dropped and no result is
  given, as with the places for bonds in stage F.
- Without `--every`, `fg run` is what it is now: nothing is read from the card during a
  run, and `--save-every` with `--record` writes the saves alone, as in stage W.

**The command.** `fg run --device 0 --in FILE --steps N --record DIR --every E
[--save-every M] --out FILE` writes into `DIR` the files `fe run --record DIR --every E
[--save-every M]` writes. `fe observe DIR` then reads either.

**The checks, each with its pass line.**

| # | Check | Pass |
|---|---|---|
| R1 | The engine's recorder after the change, with its own runner | Every earlier test of the engine as before (193 and the one known failure). For stage W's world Q3 over 2,000 steps with a record every 100 and a save every 1,000, every file of the record equals the file the engine wrote before the change, byte for byte |
| R2 | Q3 on the card with the record: 28,000 steps, `--every 100 --save-every 7000` | Every file of the record equals the engine's for the same switches, byte for byte, in two card runs. `run.txt` is compared too; if a line of it can differ by its nature (a count of threads, a time), the builder names the line and it alone is left out |
| R3 | A world with removals: E024's world at the rate 4608, 84,000 steps, the same switches | The same, against the engine's record (2,071 divisions, 1,408 removals) |
| R4 | A world with bonds: stage F's F7 (Q3 with adhesion 1,024), 14,000 steps | The same |
| R5 | The limit | With the buffer made too small for Q3's busiest chunk, the run stops with the error, names the step, and writes no end file |
| R6 | Without the record nothing has changed | Q3 for 28,000 steps: `8472618d40a382c5`, 1,214 pieces, 0 bytes read before the final read, and steps a second within 5% of the same command on the program before this stage, measured in the same hour |
| R7 | The cost of the record, reported | Steps a second for Q3 with `--every 100` and with `--every 1000`, beside R6's |
| R8 | The card's own checks | `fg all-checks` ALL PASS; `life-check` 33 of 33 and `bond-check` 25 of 25 on the GTX 1650 |

A result of the card counts only if it is computed twice with one fingerprint, on the GTX
1650.

**Predictions, written before the build.**

- R1 to R8 pass.
- Q3 with a record every 100 steps runs at 230 to 300 steps a second (320 to 410 without;
  a read of the world costs about 0.06 seconds and comes once in about 0.3 seconds of
  steps; the engine's tables are a small part beside it). As a lower bound on the cost:
  at least 15% slower than without the record.
- With a record every 1,000 steps: within 5% of the speed without.
- The order of events is where the first attempt fails: the card divides many pieces in
  one step in no fixed order, and the engine writes them in the order of its pieces.

**What a no would mean.** R2 to R4 failing only in the order of events within one step:
the order is made the engine's and the check stands. Failing in an event's content: the
card's division or removal differs from the engine's in something the saved world does
not show, which would be a finding about stage D, and is reported before anything is
mended. R6 failing: the buffer costs a run that does not use it, and it is made to cost
nothing there.

**What this does not give.** Tables computed on the card itself (every table is computed
by the engine's code from the world read back). Scattered light (off in every world).

## Result of stage R, 5 Dec 2026 (branch `card-r-recorder`, 689491c; merged as 074294e)

Numbers first. Every figure below is from the lead's own runs of the merged code (which
also holds engine build B022), on the GTX 1650, 5 Dec 01:32 to 03:52 and 04:53 onward
(`r-out.log`, `r2-out.log`). The builder's own runs are not used.

| # | Check | Seen | |
|---|---|---|---|
| R1 | The engine's recorder with its own runner | The engine's tests: 207 pass and the one known failure of E017 (the plan's 193, the tests of builds since, and this stage's own, which runs the recorder with a given runner and with its own and compares every file). In R3 the card's record equals a record the engine wrote on 4 Dec, before the change, file for file | Pass |
| R2 | Q3 on the card with the record, 28,000 steps | Every file of the record (11) and the end file equal the engine's, in 2 of 2 card runs; the engine's own end file equals the reference of E021 | Pass |
| R3 | E024's world at the rate 4608, 84,000 steps | Every file of the record (19) and the end file equal the engine's, in 2 of 2 runs: `6f8660c582aea1b6`, 679 pieces, 2,071 divisions, 1,408 removals | Pass |
| R4 | Q3 with adhesion 1,024, 14,000 steps | Every file of the record (9) and the end file equal the engine's, in 2 of 2 runs: `8a1b33a41a103519`, 496 pieces, 480 divisions (stage F's F7) | Pass |
| R5 | The limit | With 4 places for events the run stops with "limit passed: the record of events holds 4 places and an event at step 390 found none", and writes no end file | Pass |
| R6 | Without the record nothing has changed | `8472618d40a382c5`, 1,214 pieces, 0 bytes read before the final read, in 4 of 4 runs. Seconds for 28,000 steps, the two programs in turn within six minutes: before this stage 86.84 and 86.15, after it 85.44 and 87.98 (means 86.50 and 86.71, a difference of 0.2%) | Pass |
| R7 | The cost of the record | Steps a second: 292.3 and 291.7 with a record every 100 steps; 321.7 and 325.7 with one every 1,000; about 323 without | Reported |
| R8 | The card's own checks | `life-check` 33 of 33 and `bond-check` 25 of 25 on the GTX 1650. `fg all-checks`, first run (02:35, an E029 run using four threads beside it): every check on the GTX 1650 passes, and **1 check fails on the AMD part**: the spreading kernel `spread_planes`, run ten times in one process, gave `ce30539dd3caa0a9` nine times and `ab7408ff63ead62` once. Rerun with nothing else running (05:01 to 06:15; the lead ran a one-second script once during it): that check by itself passes in 3 of 3 runs, and `fg all-checks` whole is ALL PASS on both parts | Pass on a quiet machine; failed once on the AMD part under load |

Two of the timings were disturbed for a few seconds by a reading script of the lead's (at
01:33, beside the first run of R6's older program, and at 01:42, beside the second run with
a record every 100 steps). The figures of each pair agree to under 3%, so nothing is
changed by it; it is said because the pass line asked for a quiet machine.

**The predictions.**

| What | Predicted | Seen | |
|---|---|---|---|
| R1 to R8 | pass | R1 to R7 pass; R8 as above | Pass on a quiet machine; failed once on the AMD part under load |
| Q3 with a record every 100 steps | 230 to 300 steps a second | 292 | Right |
| ... as a lower bound on the cost | at least 15% slower than without | 9.6% slower | **Wrong**: the record costs less than the bound |
| With a record every 1,000 steps | within 5% of the speed without | 322 and 326 against 323 | Right |
| The order of events is where the first attempt fails | | Not known to the lead. The merged code hands the events over sorted by step, kind and piece, and R2 to R4 pass | Not scored |

**The AMD part.** This is the fourth time it has given a wrong result while something else
used the machine (E008; stage C; the circulation merge of 4 Dec; now). The kernel is the
plain spreading program, which this stage does not touch (the stage changes `chem.cl`,
`life.cl`, `water.rs`, `main.rs` and `bondchk.rs`). No result of the project is taken from
that part (plan check 5). The cause is still not known.

**What stage R gives.** A world run on the card now writes the engine's own record: the
tables, the saves, the wastes and the descent, byte for byte the engine's, at about nine
tenths of the speed with a record every 100 steps. So the criteria of choice 7 and the
breeding population can be read from a card run.

**What it does not give.** Build B022's direction of the first units needs nothing on the
card (it only sets axes in the start file). Law L11's part (c) (the turning of a free
piece, plan check 11) is not on the card: build B023 makes the card program refuse such a
world until the card has a stage of its own for it.
