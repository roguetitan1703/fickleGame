# E017. Division, and the end of a piece

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

Does law L10 (`docs/spec/laws.md`), built in the engine, turn one piece into two with every
amount shared to the last unit, place the daughters as the law says, part them by law L2 and
join them by law L3 only when their facing halves adhere, and remove a piece that holds no
built matter?

It serves: the third of the four laws the first living unit needs (check 3).

## What is built

In the engine, by build plan B013, together with law L9. One new process that can be switched
off. The number of pieces in a world can now rise and fall during a run.

## The checks, each with its pass line

Figures are from `docs/spec/worked/L10.py`, the lead's separate program, which does not move
pieces. Checks 7 and 8 have movement on and are stated as conditions, since the lead has no
program for them.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged, as in E016; old saved files load and save byte for byte |
| 2 | The typical piece dividing in equal halves (`halves`), at the moment of division | Two pieces of radius 92,681, their centres 38,391 above and below the parent's; each 50,000,000,000 of each element and 200,000,000,000 of usable energy; the front daughter has the parent's number |
| 3 | A quarter and three quarters (`quarter`); the front sideways (`sideways`) | Radii 65,536 and 113,511, centres 65,536 ahead and 17,561 behind. Sideways: the same halves as check 2, 38,391 to the right and left |
| 4 | A piece too small (`tiny`); a piece told to divide whenever it holds 10 thousand million (`again`) | No division and 1 refusal a step. 2, 4, 8, 16, 32 pieces after steps 1 to 5 and 32 after step 6 |
| 5 | A piece with pools and no built matter (`empty`) | Removed in step 1; the water holds all it held; its number is given to the next piece made |
| 6 | The growing unit dividing at 315 thousand million (`growing`) | One division between steps 1,000 and 1,500; 2 pieces at 2,000 steps |
| 7 | `halves` with movement on, adhesion of every half 0, 60 steps | The daughters do not overlap and are not bonded; the line between their centres is along the parent's axis within 1 part in 1,000; no move was cut short |
| 8 | The same with adhesion of every half 1,024 | The daughters are joined by one bond and their surfaces are within a sixteenth of a radius of touching |
| 9 | At every step of every case, across every division and removal | The three accounts of law L5 hold; no amount is negative |
| 10 | Every case on 1, 6 and 12 threads; saved in the middle, loaded and run on; the same run twice | The same saved bytes, and the same number on every piece |
| 11 | A world at its limit of pieces | No division; refusals counted; nothing dropped |
| 12 | The lead's own: for every case, `fe case NAME --steps N` with movement off against `python docs/spec/worked/L10.py dump NAME N` at 1, 30 and 700 steps | Every line the same |

## Measured

A world of 100,000 pieces in which one piece in a thousand divides each step and as many are
removed: steps per second on 1 and 6 threads against the same world with the process off.

## Predictions, written before the run

- Checks 1 to 12 pass. The likeliest difference: the order in which free numbers are given
  out when several pieces divide in one step.
- Check 8 is the one the lead is least sure of: the daughters start overlapped by more than
  half a radius, and whether law L3 forms its bond at that moment or only once they have
  moved apart to touching is not something the lead has worked.
- **Cost: under 2% of a step** when division is rare.

## What a no would mean

- **An account changes across a division:** the sharing is not exact; corrected in the build.
- **Check 8 fails:** law L3's rule for forming a bond needs a statement for surfaces that
  begin overlapped. That is a change to a final law and is put to a plan check, not made in
  the build.
- **Numbers differ between two runs:** the order of work is not fixed; the build is wrong.

## What this does not answer

The genome. Shedding. Whether the unit placed at the start can make a living by dividing:
that is the first living world.

## Machine time

Under fifteen minutes.
