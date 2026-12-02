# E011. The chemistry: three accounts that close

**Written 3 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L5 (`docs/spec/laws.md`), built in the engine, keep its three accounts exactly at every
step (each element; the oxidant less reduced and built matter; energy with heat, less what came
in), never go negative, and give the figures the lead worked? Does a piece grow only when it has
energy from outside or an oxidant to use? And what does it cost?

It serves: Q3 (cost), and the check of step 1 "energy and each element conserved". It is what
the budget of one unit on paper needs before it can be set up (review 75, findings 2 and 10).

## What is built

In the engine, by build plan B008. A new process that can be switched off. With it on, the first
eight species of the water are the oxidised and reduced forms of three elements, the oxidant and
heat. A piece gains built matter of each element, usable energy, a rate of decay, a capacity
rate, twelve drives and an income of energy given by hand (light, law L6, replaces the income).
The drives are given by hand: no network sets them yet.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L5.py`, the lead's separate program. Cells hold a thousand
million units where there is dissolved matter; a piece starts with a hundred thousand million
units of built matter of each element unless said.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged: `b6ad282e3e0168c6`, `af1a177b11c2ba3a`, `acb96ebd52d20d83`, `f475c7c1f9712355`, `ce30539dd3caa0a9`, `5cf394fdf1a27dd8`; old saved files load and save byte for byte |
| 2 | Reduced A and oxidant evenly mixed (`rust`) | Reduced A in one cell after 1, 100, 1,000 and 10,000 steps: 999,090,600; 916,571,306; 523,561,514; 99,072,832. Heat in that cell at 10,000 steps 7,207,417,344 |
| 3 | The three reduced forms with rates 4, 1 and 0 and one oxidant (`persist`), 10,000 steps | In one cell: reduced A 275,473,964; B 724,591,559; C 1,000,000,000; oxidant 65,523; heat 7,999,475,816 |
| 4 | Reduced A on the left, oxidant on the right (`front`), 2,000 steps | Reduced 68,514,342,624; oxidised 59,485,657,376; heat 475,885,259,008 |
| 5 | A piece of built matter in empty water (`decay`, rate 64) | Built A, B, C at 10,000 steps: 54,314,976,317; 54,314,976,369; 54,314,976,331 (heat 137,055,070,983). Heat equals the built matter lost, unit for unit |
| 6 | The same with 100 units of each (`decay_small`) | Built at 10,000 steps: 52, 61 and 55; the pool holds the other 48, 39 and 45 |
| 7 | A piece given energy, in water of oxidised forms (`light_fed`), 5,000 steps | Built 271,327,104,791 of each element; oxidant in the water 512,179,016,596; spending cut 1,448 times |
| 8 | The same with no energy (`light_starved`), 5,000 steps | Built matter unchanged; no oxidant and no reduced form anywhere; heat 0 |
| 9 | No energy from outside, in water of reduced forms and oxidant (`dark_fed`), 5,000 steps | Built A unchanged, B and C 146,611,415,920 each; oxidant left in the water 45,390,328 |
| 10 | The same with no oxidant (`dark_no_oxidant`), 5,000 steps | Built matter unchanged; usable energy 0; heat 0 |
| 11 | More energy than the piece can hold (`flooded`), 1,000 steps | Usable energy 1,200,000,000,000 (4 times its built matter); heat 98,702,971,720,824; energy come in 100,000,000,000,000 |
| 12 | A piece with a store and no income that reduces A and oxidises it again (`cycle`), 3,000 steps | Usable energy plus 4 times all reduced and built matter never rises from one step to the next; usable energy 38,810,315,672 at 100 steps and 985,868 at 3,000; heat 97,075,258,468 |
| 13 | A piece decaying while law L2 sinks it 1,024 units a step (`sinking`), 100 steps | Built 67,611,646,504; 67,611,646,504; 67,611,646,510. Heat 97,165,060,482 with check value 13,738,068,515,644 (the heat of each step is in the cell the centre was in at the start of that step) |
| 14 | The three accounts, at every step of every case | None changes: each element; the oxidant less reduced and built matter; energy (8 for each unit of reduced or built matter, 1 more for built, usable energy and heat) less the energy come in. And at every step in which no energy comes in, usable energy plus 4 times all reduced and built matter does not rise |
| 15 | Every amount, at every step of every case | None negative |
| 16 | Every case on 1, 6 and 12 threads; and saved in the middle, loaded and run on | The same saved bytes |
| 17 | The process off, in `light_fed` and `dark_fed` | Built matter and usable energy unchanged; the water and the pools equal, byte for byte, the same world with pieces that have none of the new fields |
| 18 | The lead's own: for every case, `fe case NAME --steps N` against `python docs/spec/worked/L5.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

- Spreading in a world of 2,000 by 1,000 cells with 16 species and no pieces, steps per second on
  1 and 6 threads, with the chemistry on and off.
- The same world with 100,000 pieces in a heap, exchange on, every piece acting with all twelve
  drives: steps per second on 1 and 6 threads with the chemistry on and off, and the share of a
  step in the chemistry of the cells and in the chemistry of the pieces.

## Predictions, written before the run

- Checks 1 to 18 pass. The arithmetic is small and has no geometry in it. The likeliest
  difference from the lead's program: the order in which a step applies its parts (every part
  must read the state at the start of the step), or the step number given to the draw.
- **Spreading with the chemistry on runs at 60 to 80% of its steps per second with it off.**
  Reason: part (a) reads four of the sixteen blocks of the water and writes eight, against
  sixteen read and sixteen written by spreading, and the work is limited by memory. The lead's
  last prediction of this kind (matter in the way, E009) was too hopeful by about fifteen points
  and this one is set lower for that.
- **The chemistry of the pieces is under 5% of a step** for 100,000 pieces: about a dozen
  divisions and eleven numbers for each piece, against eight places times sixteen species for
  exchange.
- **The whole step with 100,000 pieces runs at 75 to 90% of its speed with the chemistry off.**

## What a no would mean

- **An account changes:** the law as written, or the build, loses or makes matter or energy. It
  is found by the first step and piece or cell where it happens, and nothing is built on the law
  until it is exact. This is the failure that evolving creatures have exploited in other
  simulations (research note 79).
- **An amount goes negative:** the limits in the law do not hold together with spreading and
  exchange as the lead worked by hand; the law is corrected and worked again.
- **A piece grows with no energy from outside and no oxidant:** the same, and worse.
- **A figure differs with the accounts exact:** the engine and the lead's program read the law
  differently; the law's text decides which is wrong.
- **The cost is far above the prediction:** part (a) is looked at first (it need not visit cells
  with no oxidant); nothing in the law is changed for speed before that.

## What this does not answer

Whether a unit can live on these numbers: the constants are trial values and are set once,
later, against the criteria of research notes 78 and 79. Whether a closed world keeps running:
dead matter here decays only at a rate given by hand, and that question is open (law L5, "Dead
matter"). Heat's own movement and its leaving at the surface: until that law is written heat
only accumulates, so no long run with light is meaningful. The secondary compounds and
degradation. Whether the law computes identically on a graphics card. The second machine.

## Machine time

Under twenty minutes.

---

## Result, 3 Dec 2026 (night)

**Yes on one machine.** Built on branch `engine-1b-chemistry` (98a0ddd), merged after the lead
ran the tests, its own comparison and every card check on the merged code.

- **Checks 1 to 17 pass:** 81 tests of the engine, none failing (16 for this experiment; checks
  14 and 15 share one). The six fingerprints are unchanged.
- **Check 18, the lead's:** `fe case` equals `L5.py dump` in all 12 cases at 1, 30 and 700 steps:
  36 comparisons, none differing. The builder found the same, and the same on six threads.
- The first build gave no difference from the lead's program. `L5.py`, the law and the build
  plan did not disagree anywhere.
- `fg all-checks` on the merged code: all pass. The pieces kept their fields; the chemistry is
  held beside them.

### Speed (the builder's figures, middle of three)

| | Off | Chemistry on | |
|---|---|---|---|
| Spreading, 2,000 by 1,000, 16 species, 1 thread (million updates a second) | 350.4 | 246.2 | 70% |
| The same, 6 threads | 1,189 | 867 | 73% |
| 100,000 pieces with water and 16 species, 1 thread (steps a second) | 3.243 | 2.815 | 87% |
| The same, 6 threads | 6.753 | 5.910 | 88% |

Share of a step with the chemistry on, one thread: spreading 43%, factors 9%, exchange 26%,
chemistry of the cells 10%, chemistry of the pieces 1%, movement 7%. With the chemistry on,
spreading goes through a different runner than with it off, so the first two rows also differ
in how spreading is done.

### The predictions

- Checks pass: **right.**
- Spreading at 60 to 80% of its speed: **right** (70 and 73%).
- Chemistry of the pieces under 5% of a step: **right** (1 to 2%).
- The whole step at 75 to 90%: **right** (87 and 88%).

### What it means

Law L5 is final for one machine. Each element, the oxidant less reduced and built matter, and
energy with heat are exact at every step in the engine as in the lead's program. A piece grows
only with energy from outside or with oxidant. The check of step 1 "energy and each element
conserved" is done for one machine, as far as the laws written go (light is next).

