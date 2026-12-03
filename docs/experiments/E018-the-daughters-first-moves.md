# E018. Division: the daughters' first moves

**Written 4 Dec 2026, before anything is built or run. Step 1, part 1b.**

## The question

When a piece divides, are the only moves that law L2 cuts short the first moves of the
daughters, as many as the lead's program gives, and do the daughters then part cleanly?

It serves: law L10 (division). Its test E017 passed 13 of 14: one clause of check 7 ("no move
was cut short") failed, and the failure was the lead's wrong expectation, not the build. That
test stays as it was run and is not reworded. This experiment states what the laws do give,
with a prediction for a case that has not been run. Plan check 5 decides that law L10 is
final for one machine when this passes.

## Why a move is cut at all

Law L10 places the daughters inside the parent's outline, overlapping. Law L2 lets a contact
close at most a quarter of its overlap in a step and lets no piece move more than an eighth
of its radius in a step; a move it shortens is counted. Two equal daughters overlap by
108,580 units and would each move 13,572, against a limit of 11,585. So their first move is
shortened, and they part a little more slowly. Nothing is lost or made by it.

## What is built

Nothing in the engine. One new test file, `engine/tests/e018.rs`, which runs two cases of
law L10 with movement on and reads the count of moves cut short after every step.

## The checks, each with its pass line

Counts are from `docs/spec/worked/L2.py` run by the lead on two pieces with the daughters'
radii, weights and stiffness (law L9). That program has no law L3 and no law L9, so it gives
the counts and the first step exactly and the later gaps only nearly: for the equal halves
it gave the gap at steps 1, 5, 20 and 60 as −85,410, −33,884, −1,050 and 0, where the
engine gave −85,410, −33,855, −998 and +404.

| # | Check | Pass |
|---|---|---|
| 1 | Every earlier test of the engine, and every earlier fingerprint | Unchanged |
| 2 | `halves` with movement on, adhesion of every half 0, 60 steps (the world of E017's check 7) | Exactly 2 moves are cut short, both in step 1, one for each daughter; none in steps 2 to 60. (Known from E017's run; stated here, not predicted) |
| 3 | `quarter` (the front daughter takes a quarter) with movement on, adhesion of every half 0, 60 steps | Exactly 3 moves are cut short: the front daughter's, in steps 1, 2 and 3. No move of the back daughter is cut. None after step 3 |
| 4 | The same run of `quarter` | After step 1 the gap between the daughters' surfaces is −78,960. At 60 steps it is above −1,024, the daughters are not bonded, and the line between their centres is along the parent's axis within 1 part in 1,000 |
| 5 | Checks 2 and 3 on 1, 6 and 12 threads | The same saved bytes |

## Predictions, written before the run

- Checks 1 to 5 pass.
- In `quarter` the front daughter's fourth move is 7,090 against its limit of 8,192 (the
  lead's program): the nearest any figure here comes to changing the count. If the engine
  cuts a fourth move, the lead's program and the engine differ by more than one part in ten
  in that step, which E004 and E007 say they do not.

## What a no would mean

- **A different count in `quarter`:** the engine and the lead's program differ in the first
  steps after a division. The step where they part is found by comparing positions step by
  step, before anything else is concluded.
- **A move cut after step 3, or the daughters still overlapping at 60 steps:** the placing
  of daughters asks more of law L2 than it gives. Then the placing is changed (plan check 5
  names the other option: daughters that begin less overlapped), as a change to law L10 with
  its own test.

## What this does not answer

How many moves are cut in a crowd, where the neighbours are pushed too. In a living world the
count of moves cut short will rise by about 2 to 3 for each division; a run in which it rises
much faster than that is to be looked at.

## Machine time

Under five minutes.

---

## Result, 4 Dec 2026 (branch `engine-1d-circulation`, 4ce9396; merged)

Numbers first. The builder's run and the lead's own run of the tests on the merged code agree.

- **Checks 1 to 5: pass** (4 of 4 new tests; every earlier test as before).
- **`halves`:** 2 moves cut short, both in step 1, one for each daughter.
- **`quarter`:** 3 moves cut short, the front daughter's, in steps 1, 2 and 3; none of the
  back daughter's; none after. The gap after step 1 is −78,960, as the lead's program gave.
  At 60 steps the gap is +614, there is no bond, and the daughters lie exactly along the
  parent's axis.
- **Prediction:** right, for a case that had not been run.

**Verdict: law L10 (division) is final for one machine,** by plan check 5. E017 stays as it
was run, 13 of 14: its failing clause asked for something the laws do not give.
