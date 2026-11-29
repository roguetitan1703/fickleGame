# 26: Agent B, first hand-in: what I understood, what I think is wrong, my plan (29 Nov 2026)

Branch `brain-b`, cut from `pen-a2` at 9b72c67. Reading only: nothing built or run.

## 1. What I understood

A way of learning, with at most 64 inborn numbers, that keeps eight animals alive in unseen worlds. Pass line, twelve
admitted worlds: alive at day 320, summed, above the restless finder's and at least half the patient finder's (about
12 and 48 of 96); the learning item passed; the lead's reading finds no hand-written behaviour and no table of kinds.
The learning item poisons one of the animals' own main foods between day 180 and 220; over 50 days its share of
take-ins must fall to a tenth while other foods stay at half and animal-days at nine tenths. Only tying the harm to
that food passes. Forbidden: the world's truth; edits beyond added lines in `brains.rs`; platform randomness;
operations beyond + - x / sqrt min max abs and x/(1+|x|); numbers in code other than sizes; inborn tables of the known
keys; seeds 101 to 130.

## 2. What I think is still wrong

1. **Pass line and item 2 disagree.** Item 2 passes "if at least 8 of the 12 worlds count and it passes five sixths of
   those"; the pass line asks it to pass "in at least 10 of the 12 worlds". Which is the bar?
2. **Survival at day 320 cannot be learned in a life; it tests the inborn start.** The hard season first comes at day
   110, when banking time is over, and lying still through it needs about 55,000 kJ of fat already (LOG E23; the
   patient finder holds 105,000). No first-year experience precedes that need, so whatever lives to day 160 was born
   wanting to fatten far past comfort. A drive with a set point at the founder's reserve (`18` 1.1) stops eating when
   comfortable and dies, as the thrifty grazer and sleeper do. The least specific inborn form I know is a reserve term
   that always pays, less each time, with no calendar in it. **Ruling wanted now:** is that drive shape "written in by
   hand" under item 5? If so, no learner meets the survival clause. Experiment 1 runs both shapes.
3. **Item 2 rests on item 1.** The change falls in year two; no contract-only animal has reached day 200 (E30). A brain
   that ties harm to food perfectly but cannot bank fails both. For building I will put the open `harm` change at day
   60: please confirm, and say how a world whose animals are dead by the change day is scored.
4. **A look may not be one food.** Colours and smells are permuted separately per world (`deal_looks`), shared numbers
   stay shared, and what is seen of a fruit may be its skin while what hurts is its pulp. A brain that ties harm to a
   look (mine will) then also leaves a look-alike and pays on the other-foods clause. To get it: one probe run listing
   each take-in's row look against the material eaten.
5. **Rulings I need.** (a) Are structural constants (the 1 in x/(1+|x|), 1,440 minutes a day, 8 cells a block, a
   guard against division by zero) sizes? (b) The physics-only list. (c) Is a one-number-at-a-time sweep on worlds 1 to
   40, frozen and checked on 41 to 60, "breeding on a score we write"? (d) `Draws` depend on the minute, so a newborn
   copy gets a different random piece than at birth.

## 3. My plan

**Design.**
- *Short state.* The eight readings, their change over the last act, the last act and what it gave (energy, water,
  damage, changed, share, cut short), light and day length feed 64 leaky units with fixed random links drawn at birth
  (a reservoir: a fixed tangle of fading traces keeping "what happened lately"), time constants from ten minutes to
  five days. Colour and smell never enter as amounts: they are names.
- *Long memory, written at once.* A look memory: per look met (exact colour-and-smell pair) and act sort, a count and
  the mean of what the act gave; 64 looks. A place memory: 16 places where water or food was last got.
- *Chooser.* Every offered act, plus a walk toward each remembered place, is scored from the state, the target's row
  (amounts only), the part, the act and the look memory's record for that target, mixed by a fixed random layer of 128
  units (worked per row, part and act, then added: about a thousand operations an act). The read-out predicts, per
  reading, its discounted change over the coming hours; an act's score is these six weighted by how much each reading
  matters now (the drive's slope). Soft maximum, plus a bonus for an act never tried on a look.
- *Drive, inborn.* Each reading's distance to its death line (thirst 1.5, damage 1, reserve 0), steep near the line;
  reserve always paying, less each time.
- *Learning.* After each act the read-out moves toward what the readings did plus its own next prediction, discounted
  by the act's minutes (temporal-difference learning), with fading traces carrying credit back to earlier acts. Fitted
  by recursive least squares (the best straight-line fit to all data so far, kept one sample at a time, slowly
  forgetting); one matrix serves all six read-outs. No replay: least squares does not lose a rare meal among common
  rests. Surprising samples weigh more, to a cap (`18` 3.4's brake).

**Departures from 4.0.** Value per reading, weighed by the present drive when choosing, so thirst or a wound revalues
every remembered act at once (`09` 3.2). What a food did lives in a store keyed by look, not in activity (`18` 4.5).
Memory proposes acts the body does not offer. The reservoir's job is small; experiment 3 tests it.

**Inborn numbers, about 35.** Drive (8) from the physics-only list; discount, traces, forgetting, learning scale (8)
and reservoir scale and time constants (4) written down before any run; exploration (3); a prior per act number (up
to 10, zero in the physics-only list). None keyed to a look or amount band; no known key enters any.

**Experiments** (building worlds, eight animals, exam flags).
1. *E-B1, first year from nothing* (worlds 1 to 12, 160 days, physics-only list, both reserve shapes). Predicted: all
   eight drink by day 3 in at least 10 worlds; take-ins giving nothing fall from over half (days 1 to 5) to under 15%
   (day 30); set-point shape, none alive at day 160; always-paying shape, at least half alive at day 110 where fruit
   drew above 1, fatter than the thrifty grazer on the same world.
2. *E-B2, learning item early* (worlds 13 to 24, F drawn as in the exam, change at day 60, `learn-check`). Predicted:
   passes at least 10 of 12, other foods at least 90%; with the look memory off, fails at least 10 of 12.
3. *E-B3, two years* (worlds 1 to 12, 320 days; again with the reservoir zeroed). Predicted: half the animals open a
   guarded food (crack a nut, dig a tuber) by day 110 in at least 6 worlds; at least 3 of 8 alive at day 160 in half
   the worlds. Zeroed reservoir: alive at day 160 falls by a third or more; if not, I drop the state and say so.

**Drop line.** If after E-B3 and three remedies tried one at a time no animal in any building world opens guarded food
untold, or none lives to day 160 anywhere, this design cannot meet the survival line; I report the failing part and
its measurement.

**Cost.** About 60,000 operations a decision, 400,000 decisions a pen-year (eight animals, 160 days): 15 to 40 s at
one thread, two to five times a scripted animal. A 12-world two-year run in 3 to 6 minutes at four threads. Measured
first.

## 4. Behaviour fixed by me (item 5), and what "off" means

1. The drive: its readings, death lines, shape, reserve always paying; it decides that the animal fattens (off: flat).
2. Scoring by the drive's slope (off: one plain value).
3. Look memory keyed on exact look, "same look, same thing" (off: empty).
4. Place memory and the walks it offers (off: empty).
5. Bonus for untried act-and-look pairs; the soft maximum (off: greedy, no bonus).
6. Discount per minute and trace length (off: only the act's own effect).
7. Surprise weighting and its cap (off: equal weights).
8. Input coding: colour and smell kept out of the amounts (off: as amounts).
9. Priors per act number (off: zero).
10. The reason written to the act log (no effect on behaviour).
