# E024. The last units of a dead piece

**Written 5 Dec 2026, before anything is built or run. Step 1. It tests a correction to law
L5, part (b), that E022 made necessary. Build plan B019.**

## The question

Law L5 part (b) held the decay of an element in a step to an eighth of what is there,
`b >> 3`. In whole numbers that is nothing where fewer than 8 units are left. So a dead
piece stopped at 7 units of each element, law L10 never removed it, and in E022 no piece
was removed in any run: at the end of the two fast runs 89% and 93% of all pieces were
such remains. The law's own page said a small piece "is never stuck" and that a piece goes
"in the end completely". The arithmetic did not do what the law says.

The correction is one clause: where 1 to 7 units of an element are left, decay may take 1.

**With it, does a dead piece go completely and get removed, with every account exact, and
is anything else changed?**

It serves plan check 8. It changes a law that was final for one machine, so every result
of a world in which an element of a piece fell under 8 units changes with it; those are
listed below.

## What is built

By build plan B019, in the engine: the one clause. The card's program gets the same clause
afterwards, when stage F is accepted, and until then the engine's branch is not merged.

## The checks, each with its pass line

Figures are from the lead's program (`docs/spec/worked/L7.py` with the clause in `L5.py`).

| # | Check | Pass |
|---|---|---|
| 1 | The engine against the lead's program: `fe case NAME --steps N` against `python docs/spec/worked/L7.py dump NAME N` for the nine cases of law L7 at 1, 30 and 700 steps, and `dead_small` at 10,000 | Every line the same. `dead_small` holds 4, 9 and 8 of A, B and C at 10,000 steps (7, 9 and 8 before the correction) |
| 2 | `dead_small` to its end | The last unit of A, B and C goes at step 14,462, 17,433 and 14,433. With law L10 on, the piece is removed in the step after, the world holds no piece, and 100 units of the reduced form of each element are in the water |
| 3 | One piece of 1, 3, 7, 8, 9 or 100 units of one element and no energy | Reaches nothing in every case; never loses more than 1 in a step while under 8; accounts exact; nothing negative |
| 4 | Every earlier test of the engine | As before, except tests that fix a figure of a world in which an element of a piece falls under 8 units. The lead expects one: check 5 of E013. Each is listed with old and new figures and checked against the lead's program |
| 5 | The accounts and the counts in the two worlds below | Checks 1 and 3 of E022 |
| 6 | The dead are removed, in E022's world at the rates 4608 and 2304 (seed 1, 84,000 steps) | There are removals. At the end the pieces not living are fewer than the pieces that fell under the living line in the last 30,000 steps (4608) and the last 50,000 steps (2304) |
| 7 | Repeatable | The world at 4608, its first 4,000 steps: the same saved bytes and recorder files on 1 and 6 threads |

## Predictions, written before the build

- **Checks 1 to 7 pass.**
- **How long a dead unit of thirds takes to go**, worked from the law's rate and not from
  a run: at the rate 4608 a piece with no energy loses a 683rd of each element a step, so
  from the living line (a thousand million) to 8 units of an element takes about 12,000
  steps and the last units about 1,800 more: 13,800 steps. At 2304: 27,600.
- **Pieces at the end.** 4608: 350 to 600 (2,109 before), of which 100 to 250 living.
  2304: 1,300 to 2,200 (3,863 before), of which 300 to 600 living and still falling. The
  worlds differ from E022's from the first step in which an element of a piece is under
  8, so the living are compared as numbers of the same kind, not unit for unit.
- **The living are not much changed by the correction** (the remains held 21 units each
  and a radius of a sixteenth of a cell): at 4608 the living matter at the end is between
  10,000 and 25,000 thousand million (15,288 before).
- **Cost.** The run at 4608 takes under 25 minutes on 4 threads (31 before), because
  there are fewer pieces. As a lower bound.

## Results that change with the correction, and what is done about each

- **Check 5 of E013** (7, 9 and 8): replaced by 4, 9 and 8, the lead's figure above.
- **Every saved world and fingerprint of a run in which a piece wasted to under 8 units of
  an element:** E020's, E021's and E022's populations, and the reference files of stage W
  of E014 (`8472618d40a382c5` among them). Their findings stand: they are about the
  living. Stage W's check is made again with new reference files from the corrected
  engine when the card has the clause.
- **E022's count of pieces and its finding 2** are what this corrects.

## What a no would mean

- Check 1 or 2 fails: the engine and the lead's program differ; found before anything is
  read.
- Check 4 changes a test that holds no piece under 8 units of an element: the clause has
  been put in the wrong place.
- Check 6 fails: dead pieces are held up by something else (a store that refills in the
  light, or pools that do not empty). That goes to plan check 8 as a finding, not mended
  here.

## What this does not answer

Whether the remains mattered to the living (the worlds differ in their draws, so only a
large change would show). The rate of self-digestion.

## Machine time

In the predictions.

## Result, 5 Dec 2026 (build B019, 87b33d3, merged as 5f9c0c7; the card's clause a53534e)

The builder built the clause and ran the two worlds. The lead compared the case outputs
with his program, read the two worlds from their saved records with his own scripts, and
ran the engine's tests and the card's checks on the merged code himself.

**Checks 1 to 7 pass.**

| # | Check | Seen |
|---|---|---|
| 1 | The engine against the lead's program | 29 of 29 outputs the same line for line. `dead_small` holds 4, 9 and 8 at 10,000 steps |
| 2 | `dead_small` to its end | The last units go at steps 14,462, 17,433 and 14,433; the piece is removed in step 17,434; the world then holds no piece and 100 of the reduced form of each element in the water |
| 3 | One piece of one element and no energy | Reaches nothing from 1, 3, 7, 8, 9 and 100 units, at steps 23,222, 50,204, 50,204, 71,747, 73,991 and 325,968; never more than 1 a step under 8; accounts exact; nothing negative |
| 4 | Every earlier test | 186 pass on the lead's run of the merged engine, and the one known failure of E017. One test's figure changed, the one expected: check 5 of E013, from 7, 9 and 8 to 4, 9 and 8 |
| 5 | Accounts and counts in the two worlds | The accounts never changed; `living` equals what `fe units` counts in 13 of 13 saves of each world; no amount negative |
| 6 | The dead are removed | 4608: 1,408 removals; 550 pieces not living at the end against 713 that fell under the living line in the last 30,000 steps. 2304: 870 removals; 2,565 against 3,214 in the last 50,000 steps |
| 7 | Repeatable | The same saved bytes and recorder files on 1 and 6 threads |

**The two worlds** (E022's world, seed 1, 84,000 steps; amounts in thousand millions).

| Rate | Step | Pieces | Living | Removals so far | Living matter |
|---|---|---|---|---|---|
| 4608 | 70,000 | 952 | 157 | 917 | 14,709 |
| 4608 | 77,000 | 782 | 137 | 1,196 | 13,502 |
| 4608 | 84,000 | 679 | 129 | 1,408 | 13,381 |
| 2304 | 70,000 | 3,203 | 609 | 252 | 44,044 |
| 2304 | 77,000 | 3,145 | 510 | 529 | 36,892 |
| 2304 | 84,000 | 2,985 | 420 | 870 | 31,996 |

- Pieces less living equals wastes less regains less removals: 550 = 2,018 − 60 − 1,408 at
  4608, and 2,565 = 3,806 − 371 − 870 at 2304.
- **From falling under the living line to removal**, in steps. 4608: least 12,681, a
  quarter by 16,890, half by 20,225, three quarters by 27,059, greatest 61,915. 2304:
  least 24,975, half by 36,024, greatest 60,653 (the run is too short for the slow ones
  at this rate).
- At 4608: C2 1.099 at the last three marks, a mean life of 8,006 steps.

### The card

On the merged code with the same clause in `gpu/src/chem.cl`, on the lead's runs:
`fg all-checks` ALL PASS (water 26, chemistry 72, flow 18 and 15, bonds 25 on each
device); `life-check` 33 of 33 and `bond-check` 25 of 25 on the GTX 1650. The chemistry
check `dead_small` at 10,000 steps, where the clause acts, gives one fingerprint on the
card and in the corrected engine (`99af44ee35f2226e`).

Stage W's world Q3 run again for 28,000 steps on the card, twice, and in the corrected
engine: one fingerprint, **`8472618d40a382c5`, the same as before the correction**. No
piece is removed in that run and none falls under 8 units of an element by step 28,000,
so Q3's reference file stands as it was. This page said above that it would change; it
does not. The other three reference files of stage W were not run again.

**A whole world with removals on the card** (added the same day, the lead's run). E024's
world at the rate 4608, from its start for 84,000 steps, twice on the GTX 1650: one
fingerprint, `6f8660c582aea1b6`, 679 pieces, 2,071 divisions, 1,408 removals, and the
file the card writes equals the engine's end save byte for byte. 247 and 251 seconds a
run (406 steps a second at the start, 327 at the end, an engine job beside it) against
1,967 seconds in the engine.
