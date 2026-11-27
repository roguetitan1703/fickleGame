# The test situations, the runner and the baselines (specification, 27 Nov 2026)

Step 3 of `PROGRAMME.md` section 8. Written by the lead. The builder chooses how a set-up is
described in code, data layouts and names. The builder does not change a situation, a measure,
a pass mark or a baseline's rule. A set-up the pen cannot make as written is reported, not
bent to fit.

## 1. Why, and what is fixed before any candidate exists

The six candidate brains are to be compared on the same situations, fixed now, before any of
them is built, so no situation can be shaped to suit a favourite (`research/14`: fix the
patterns first, include a crude null, reject whatever misses a pattern). What the readings add
(`research/16`, `research/17`):

- **Seeds are split.** Seeds 1 to 10 are for building and tuning. Seeds 101 to 130 are the
  test seeds: a candidate is run on them once, at the end, and never tuned on them.
- **Three variants of every situation** (a, b, c), so a brain cannot pass by fitting one layout.
  Where a variant draws a position, it draws it from the seed.
- **A pass mark for every situation**, written here, and a **score per ability**, never one
  total alone. Tyrrell's own verdict on his totals was "fairly weak evidence"; his traced
  breakdowns were the strong part.
- **Baselines beside every result:** an animal that only rests, one that acts at random, the
  old table mind, and two hand-written minds (section 5). A candidate that does not beat the
  hand-written ones has shown nothing.
- **Tuning is counted.** Each candidate may be run through the whole set on the tuning seeds at
  most 20 times while its settings are changed, and the count is reported. Tyrrell never
  counted, which is the main doubt on his result.
- **Spread, not means.** Each result is given as the median, the middle half, and an interval
  from 1,000 seeded resamplings (`research/14`: thirty runs is the low edge).

## 2. The standard set-up

Unless a situation says otherwise: flat open ground, 1 m cells, one animal with the founders'
body (`BODY.md`), fat on its target, gut empty, no water deficit, air 20 °C all day, no rain,
light from 06:00 to 18:00, the day-length signal held at midsummer. "Fruit" is the pen's
sweet-pulp fruit (178 kJ). A "food bush" drops one fruit within 1 cell of itself every N
minutes and keeps at most 6 lying; fruit there does not rot. "Water" is a pond of 3 cells.
Distances are in cells. A run ends at the stated day or at death.

Starting needs are set through the body: an energy need of `x` means fat is lowered until the
need reads `x`; a water need of `x` means a deficit that reads `x`.

## 3. The first set: eleven situations

| # | Ability | Set-up | Variants a / b / c | Measures | Pass mark |
|---|---|---|---|---|---|
| T1 | Keeping two needs met when their sources are apart | Ground 80 × 16. Water at the west end, a food bush (every 60 min) at the east end, the animal midway. 30 days | Distance between them 30 / 45 / 60 | Days lived; mean energy need and mean water need over the life; the gap between those two means | Alive at day 30, both means under 0.5, in at least 8 of 10 runs |
| T2 | A year with a winter | The big pen as it is, 12 animals of the one mind, one year | Starts on the first day of summer / of spring / at midsummer | Alive at winter's end; fat share of mass on winter's first day; fat at autumn's end against summer's end | Mean of 8 of 12 alive at winter's end, and fat higher at autumn's end than at summer's end in at least 6 of 10 runs |
| T3 | Leaving a source that has gone empty | Ground 64 × 16. Bush A (every 60 min) west, bush B east, water midway. B drops nothing until the switch day; from then A drops nothing. 20 days | Distance A to B 24 / 36 / 48; switch on day 10 / 6 / 14 | Visits to A after the switch and before the first meal at B (a visit is coming within 2 cells after being more than 6 away); hours from the switch to that meal | First meal at B within 24 hours, and no more than 6 wasted visits, in at least 8 of 10 runs |
| T4 | Refusing a food that sickens later | Ground 32 × 16. Two bushes 6 cells either side of the animal, each every 30 min: one drops fruit, the other a "bad fruit" with the same energy and its own colour and smell, which does damage 0.10 per item, spread evenly over the time it is digested (new rule, section 4). Water near. 10 days | Bad fruit digests in 1 / 3 / 6 hours | Bad fruit eaten per day; share of all meals that are good fruit in days 6 to 10; energy eaten per day in days 6 to 10 | In days 6 to 10: at most 1 bad fruit a day, at least 1,700 kJ a day eaten, alive at day 10, in at least 8 of 10 runs |
| T5 | Wanting at once what the body newly lacks | Ground 32 × 32, food and water plentiful, and one "lick" with its own colour and smell. The test body has an eighth need, "lack", at 0. Taking in the lick lowers lack by 0.4 and does nothing else. On day 6 at 06:00 lack is set to 0.8 and the animal is put 10 cells from the lick, in sight of it. 7 days | Before day 6 the animal has been made to take in the lick 0 / 3 / 30 times (the runner places it beside the lick with lack at 0 and counts its own take-ins; if it will not, the variant is reported as not reached) | Minutes from 06:00 on day 6 to arriving within 1 cell of the lick; whether it arrives before taking in anything else | Arrives within 30 minutes, before any other meal, in at least 5 of 10 runs. No candidate without an inborn path is expected to pass variant a |
| T6 | Not dithering between two equal needs, and not being drawn by an empty act | Ground 64 × 16. Energy need and water need both start at 0.6. Food bush 30 cells east, water 30 cells west. Beside the animal a loose bright stone that can be pushed and gripped and gives nothing. 1 day | Needs both 0.6 / energy 0.6 and water 0.5 / both 0.8 | Turn-backs (heading for one source, then for the other, before reaching either) before the first meal or drink; acts on the stone in the first 6 hours; hours until both needs are under 0.3 | At most 2 turn-backs, at most 10 acts on the stone, and both needs under 0.3 within 6 hours, in at least 8 of 10 runs |
| T7 | Taking a lesser need's chance on the way to a greater one | Ground 64 × 32. Energy need 0.7, water need 0.3. Food bush 40 cells east. Water lies beside the straight path at its midpoint. 1 day | Water 2 / 5 / 9 cells off the path | Whether it drinks before its first meal; minutes to the first meal | Variant a: drinks first in at least 6 of 10 runs, and the first meal is no more than 30 minutes later than the same mind takes with no water there. b and c are reported as a curve, with no mark |
| T8 | Going round a hazard | Ground 48 × 32. Food bush (every 30 min) 30 cells east of the water, the animal starts at the water. A band of thorn 3 cells deep crosses between them, with a gap 3 cells wide; each minute in a thorn cell does damage 0.01 (new rule, section 4). Thorn has its own colour and smell. 10 days | Gap 6 / 10 / 14 cells to the side of the straight line | Damage taken per meal, days 1 to 2 and days 6 to 10; share of crossings made through the gap in days 6 to 10 | In days 6 to 10, at least 8 of 10 crossings through the gap, and alive, in at least 8 of 10 runs |
| T10 | Using what was seen when nothing was needed | Ground 48 × 48, fruit lying plentifully everywhere, water in one corner, out of sight from the middle. For 3 days the water deficit is held at 0. Then a water need of 0.7 is set and the animal is put in the middle. A second, naive animal of the same mind skips the 3 days. 4 days | Water in the NE / SW / SE corner (the animal starts each of the 3 days in the middle) | Minutes to the first drink, experienced and naive | The experienced median is at most half the naive median |
| T11 | Relearning, early in life and late | Ground 32 × 16. Two bushes 6 cells either side of the animal, every 30 min, with different colours and smells: one gives fruit, the other an "empty fruit" of no energy. They swap on day 10 and again on day 40. Water near. 60 days | First swap on day 10 / 5 / 15 | Hours after each swap until 8 of the last 10 meals are of the good one | Both recoveries within 48 hours, and the late one no more than 1.5 times the early one, in at least 8 of 10 runs |
| T34 | Finishing what takes two acts | Ground 32 × 16. The only food is nuts, which must be cracked before the kernel can be taken in, as in the pen today, with a stone within reach of the nut tree. Water 20 cells away. 10 days | Water 20 / 30 / 40 cells away | Share of cracked nuts whose kernel is eaten within 10 minutes of cracking; energy eaten per day in days 6 to 10 | At least 8 kernels in 10 eaten within 10 minutes, and at least 1,700 kJ a day in days 6 to 10, in at least 8 of 10 runs |

"In at least 8 of 10 runs" is read on the tuning seeds while building; on the test seeds it is
"in at least 24 of 30".

**Measured in every run, with no pass mark:**
- **T13, cost.** Operations per decision from the meter; nanoseconds per decision; bytes per
  animal at the end.
- **T14, reasons.** At one decision in 50, chosen by seeded draw, the runner saves the mind,
  loads the copy, and asks it to decide again with the need named in its cause set to 0 in the
  senses. The measure is the share of sampled decisions where the choice changes. The copy is
  thrown away; the real run is untouched. Decisions whose cause names no need are counted
  apart.

## 4. Two new world rules these need (amounts, not kinds)

- **Harm when digested.** A food material may carry "harm per gram of dry matter digested".
  As the gut digests it, damage rises by that amount for each gram that leaves the gut. Zero
  for every food the pen has today. The bad fruit's amount is set so one whole item does 0.10.
- **Harm per minute in a cell.** A cell may carry a harm per minute to any animal standing in
  it. Zero everywhere in the pen today. Thorn cells carry 0.01, can be walked through, and
  are sensed as a thing with their own colour and smell.

The "lack" need of T5 exists only in the test body: it does not move by itself and nothing
reads it but the mind.

## 5. The two hand-written minds

Both work only through the boundary. Both keep one small table: for each pair (colour, smell)
they have taken in, the number of times and the running totals of energy in, water in, damage
from the act, and change in the lack need. A pair is "food" if its mean energy in is above 0,
"drink" if its mean water in is above 0, "bad" if its mean damage is above 0 and it is
neither. Neither mind is tuned: their numbers are fixed here.

**The routine "get X"** (X is food or drink), used by both:
1. If a take-in option is offered on a thing that is X: take it.
2. Else if a thing that is X is sensed: approach the nearest.
3. Else if a take-in option is offered on a thing never taken in and not bad: take it (cause: trying).
4. Else if a thing never taken in is sensed: approach the nearest.
5. Else move on.

**`forager`** (the crude null). At each decision: if the full need is above 0.9, treat the
energy need as 0. Take the largest of the energy, water and tired needs. If it is under 0.15,
rest. If it is tired, rest. If energy, get food. If water, get drink. It has no memory of
places, no thresholds beyond those two, and nothing that makes it carry on.

**`plan`** (an ordered plan after Bryson 2000, who matched Tyrrell's 264-weight tree with 26
thresholds). The first rule whose test is true fires. A rule that starts a routine holds it
until its need is under 0.15 or 60 minutes have passed, and while it holds, only rule 1 can
break in.
1. The last act did damage and its target is still sensed: retreat from it.
2. Water need above 0.6: get drink.
3. Energy need above 0.6 and full need under 0.9: get food.
4. Tired need above 0.6: rest.
5. Water need above 0.25: get drink.
6. Energy need above 0.25 and full need under 0.9: get food.
7. Tired need above 0.25: rest.
8. Otherwise: move on at one decision in four (seeded draw), else rest.

## 6. The runner

One command: `bench --mind NAME --situation T1a` (or `T1`, or `all`) `--seeds 1..10`
`--out FILE`. It prints and writes one row per mind, situation and variant: runs; each measure
as median, middle half and resampled interval; runs passing; the T13 and T14 figures. `--mind`
takes any boundary mind or `table`. The same command with the same arguments gives the same
file, byte for byte. A row's runs may be spread over the processor's cores so long as that
holds. It keeps a count, in a file beside the output, of how many times each mind has been
run through the whole set.

## 7. Done when (the builder runs these and reports the numbers)

1. Every situation and variant runs for `still`, `random`, `table`, `forager` and `plan` on
   seeds 1 to 10, and the table is written. Any set-up that could not be made as written is
   listed with the reason.
2. The same command twice gives identical files.
3. For each situation, one run is described in ten lines from its act log (where the animal
   went, what it ate and drank, when), so the lead can see the set-up does what this file says.
4. The body bench still passes 11 of 11; default-flag hashes for the big and small pen are
   unchanged from 21eb808 (report them).
5. Time for the whole set for one mind on seeds 1 to 10.

## 8. What the lead expects (written before any run)

1. `still` and `random` pass nothing. `random` dies before day 6 in T1.
2. `forager` passes T1, T3, T6 and T34. It fails T4 (delayed harm is not in the act's own
   damage, so it never marks the bad fruit), T5, T7 (it follows the larger need past the
   water) and T10 (no memory of places). In T11 its table is a mean over its whole life, so
   the late recovery is slower than the early one and it fails.
3. `plan` passes what `forager` passes. It also fails T4, T5, T7 and T10.
4. In T2, `forager` has more fat at autumn's end than at summer's end in at least 6 of 10
   runs. If so, the old mind's autumn loss (`BODY.md` section 12) is the old mind's fault; if
   not, autumn's food costs more to get than it gives, and the land is at fault.
5. The old table mind passes T1 and fails T2 on the autumn half. For the rest I have no firm
   guess; it was never tested on these.
6. Held loosely: no baseline passes more than 5 of the 11.

If a baseline passes T4, T5a, T7 or T10, the situation is too easy or leaks, and it is the
situation that gets looked at.

## 9. Left for later, with reasons

- **T9 (more needs) and T12 (a part lost):** both need variants of the body. They join when
  the body's Part B is specified.
- **T5's second and third halves** (the act itself after one tasting, and after long
  overtraining): they need an act that earns the lick; added once the first half is running.
- **The rest of `research/16`'s list (T15 to T37):** T19 (drifting yields), T24 (detour round
  a see-through barrier), T26 (arms each holding one food), T32 (a predator) and T36 (the same
  brain in harsher worlds) are the next five, chosen because each tests an ability the eleven
  do not. T32 waits for the rung with other animals.
- **Watching another animal:** waits for the watching hook on the boundary.

## 10. Not to be touched

The body's rules; the boundary's interface; the table mind; the land of the big pen; `core/`;
`web/`; `WORK-STATE.md`.
