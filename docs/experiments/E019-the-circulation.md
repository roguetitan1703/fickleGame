# E019. The circulation of the water

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L11 (`docs/spec/laws.md`), built in the engine, carry what is dissolved round a
given flow with nothing made or lost, leave an even field even, move a piece with the water
round it exactly as the lead's program does, and hold slowly sinking pieces in a roll while
losing fast ones?

It serves: the fourth and last of the four laws the first living unit needs (check 3). Check
4 found that without it every lineage sinks out of the light.

## What is built

In the engine, by build plan B015. One new process that can be switched off. With it on,
every 16th step the water passes a share of what is dissolved across each side that has a
flow, and every step each piece is moved with the water round it through the place law L2
left for that.

## The checks, each with its pass line

Every figure is from `docs/spec/worked/L11.py`, the lead's separate program. The small world
is 32 by 16 cells with two rolls of 16 by 16 (`cs = 4`, `cq = 13`, `nc = 4`). The full flow
is two rolls of 250 by 256 cells (`cs = 16`, `cq = 17`, `nc = 4`) in a world 500 cells wide and
320 deep, with no dissolved matter and only movement and the circulation on. Positions are
in units (65,536 to a cell), across then down. The typical piece has radius 131,072 and
weight 1,048,576.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged, as in E016; old saved files load and save byte for byte |
| 2 | A flow faster than a 128th of a cell a step; a cell that would give up more than half; a roll width that does not divide the world into an even number of rolls; a roll deeper than the world | Each is refused with a message when the world is made |
| 3 | An even field (`uniform`), 4,000 steps | Every cell of oxidised A holds between 999,999,979 and 1,000,000,020; every total unchanged |
| 4 | A blob with spreading off (`blob_still`) | Its centre, in 1,024ths of a cell, after 160, 800, 1,600 and 3,200 steps: (9257, 2619), (11051, 3268), (12132, 4767), (11382, 7885). The fullest cell after 160 steps holds 34,764,351,117 |
| 5 | The same with spreading on, carried every 16 steps (`blob`) and every step (`blob_each`, `cq = 17`, `nc = 0`) | Centre after 160 steps (11728, 5519) and (11726, 5520) |
| 6 | Matter in the two lowest rows, with the flow (`sunk`) and without (`sunk_still`) | The top four rows after 200 steps hold 5,716,980,158 and 5,645,232,224 |
| 7 | One piece of no weight in the full flow, from (3932160, 8388608) | After 1,000 steps at (3845905, 8256620); after 165,000 steps at (4011235, 8500816): back within two cells of its start. No move cut short |
| 8 | The typical piece from the same place | After 1,000 steps at (3845739, 8288784); after 158,000 steps at (3973559, 8438619). No move cut short |
| 9 | A piece of the least radius (4,096) and no weight from the same place, 20,000 steps | At (3144443, 5072258). No move cut short |
| 10 | The typical piece from (15204352, 15728640), near the edge where water sinks, 40,000 steps | At (14966439, 17058538): below the roll, and lost to it |
| 11 | A piece of the typical radius that rises (weight −1,048,576) from (983040, 8388608), 300,000 steps | At (16383999, 130988): at the surface, on the line where the water goes down |
| 12 | Which pieces a roll keeps: 64 pieces, one at a time, started at columns 15, 46, 77, 108, 139, 170, 201, 232 and rows 16, 48, 80, 112, 144, 176, 208, 240 of the first roll, each run until it is below row 256 or for 600,000 steps | Kept, of 64: the typical piece (sinking 32 units a step) 43; radius 262,144 and weight 4,194,304 (sinking 64) 31; typical radius and weight 4,194,304 (sinking 128) 16; weight 8,388,608 (256) 2; weight 16,777,216 (512) none. For the typical piece, by row from the top, K kept: `KKKKKK..`, `KKKKKKK.`, `KKKKKKK.`, `KKKKKKK.`, `KKKKKKK.`, `KKKKKK..`, `KKK.....`, `........` |
| 13 | At every step of every case | The three accounts of law L5 hold; no amount is negative |
| 14 | Every case on 1, 6 and 12 threads; saved in the middle, loaded and run on; the same run twice | The same saved bytes |
| 15 | The process off, in `blob` | The water is as law L1 alone leaves it; a piece of no weight does not move |
| 16 | Two touching pieces of no weight, side by side, carried 2,000 steps in the full flow from the place of check 7 | They still touch (the gap between their surfaces is within 256 units of nothing); no move is cut short |
| 17 | The bonded clump of seven of E007, with no weight, carried once round (165,000 steps) from the place of check 7 | No bond breaks; no move is cut short; every bond is within its resting length by a hundredth of a radius at the end |
| 18 | The lead's own: for `uniform`, `blob`, `blob_still`, `blob_each`, `sunk`, `sunk_still`, `fe case NAME --law 11 --steps N` against `python docs/spec/worked/L11.py dump NAME N` at 1, 30 and 700 steps; and three single pieces of the lead's choosing against `python docs/spec/worked/L11.py alone full X Y R W N` | Every line the same |

Checks 16 and 17 are conditions and not figures, since the lead's program moves only a
piece alone.

## Measured

- A world of 500 by 256 cells, spreading only, a thousand million of oxidised A in each cell
  of rows 240 to 255: the share held by the top 64 rows after 20,000 and 60,000 steps,
  without the flow and with it. Without it the lead's program gives 113,316,497 and
  1,741,098,029 of 16,000,000,000 for each column (0.7% and 10.9%); the engine must give
  exactly those.
- The full world of 2,000 by 1,000 cells with 4,000 pieces, 8 species and every law on:
  steps per second on 1 and 6 threads with the process off and on.

## Predictions, written before the run

- Checks 1 to 18 pass. The likeliest difference: the order of the circulation and the end
  of a piece (law L10) within a step, which the law fixes (the circulation first).
- Check 17 is the one the lead is least sure of: the flow shears a body slowly (the
  greatest difference of the water's move across one cell is 8 units a step), and the lead
  has not worked what a bonded clump does under it.
- With the flow, the top 64 rows hold between 1% and 4% after 20,000 steps and over 13%
  after 60,000. An estimate without a program: the fastest water rises 90 cells in 20,000
  steps, and it rises slowly near the bottom of the roll, where the matter starts.
- **Cost: under 2% of a step.** A lower bound, as the lead's predictions of cost have been.

## What a no would mean

- **A total changes, or an even field drifts:** the build takes a transfer from one cell and
  gives a different amount to the other. Corrected in the build.
- **A single piece differs from the lead's program:** the water's move is not entering law
  L2's movement as written. The law's text decides.
- **Check 17 fails:** the flow tears bodies that law L3 should hold. Then either the flow is
  made slower or smoother (a constant), or bodies need the turning the law leaves out. That
  goes to a plan check and is not answered in the build.
- **The flow adds nothing to the return of sunk matter:** then its work is on pieces only,
  as the law already expects inside a roll, and a deeper, slower flow is considered when the
  constants are set.

## What this does not answer

Whether a living population stays in the light: that is the first living world. Whether
holding units for ever makes life too easy. The constants.

## Machine time

Under thirty minutes; check 12 is most of it.

---

## Result, 4 Dec 2026 (branch `engine-1d-circulation`, bb758ea; merged)

Numbers first. The builder's run and the lead's own run on the merged code agree.

- **Checks 1 to 17: pass** (19 of 19 new tests; every earlier test as before; the six
  fingerprints unchanged).
- **Every figure of checks 3 to 12 came out exactly as written,** among them: the even
  field between 999,999,979 and 1,000,000,020; the single pieces at the positions given;
  the pieces kept by a roll 43, 31, 16, 2 and 0 of 64, with the same pattern for the
  typical piece.
- **Check 16** (two touching pieces carried): gap −16 after 2,000 steps, no move cut short.
- **Check 17** (the bonded clump of seven carried once round): 12 bonds, none broken, no
  move cut short; the greatest stretch of a bond 14 units against a limit of 1,310. The
  check the lead was least sure of passes with room.
- **Check 18, the lead's own:** the engine equals `L11.py` in 18 comparisons of the water
  (6 cases at 1, 30 and 700 steps) and in 3 single pieces of the lead's choosing (place
  across, place down, radius, weight, steps, then where it ends and its steps at rest):
  `6553600 3276800 131072 1048576 30000` ends at `10315898 4819919 0`;
  `13107200 1310720 262144 4194304 20000` at `14675832 6201921 0`;
  `1966080 13107200 4096 -500000 25000` at `2106213 307200 25000`.
- **Matter from the bottom of a roll** (the top 64 rows' share of what began in rows 240 to
  255): without the flow 0.7% after 20,000 steps and 10.9% after 60,000, exactly the lead's
  figures; with the flow 1.31% and 18.6%. Predicted: 1 to 4%, and over 13%.
- **Cost:** with the process on the full world runs at 9.15 steps a second against 9.38 on
  6 threads, and 3.24 against 3.32 on 1: 2.3 to 2.5% of a step. The 6-thread runs had a
  card check running beside them. **Predicted under 2%: not met,** by a little; the lead's
  sixth prediction of cost to come out too low.

One thing in the build the plan did not say: in check 12 a piece's carried remainders are
set to nothing every 10,000 steps, because the lead's program does so (it runs each piece
in stretches of 10,000). The figures are the program's.

**The card program against this engine** (by the lead; it needed one line, since the
engine's step now takes the flow): every check passes on the GTX 1650, 26 of 26 for water
and pieces and 72 of 72 for the whole step. The first such run was void: the card program
had not built and an old one ran.

**Verdict: law L11 (the circulation) passes in the engine on one machine.** Final for one
machine; its constants are trial values, to be set by E020.
