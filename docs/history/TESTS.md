# The test situations, the runner and the baselines (specification, 27 Nov 2026)

Step 3 of `PROGRAMME.md` section 8. Written by the lead; second version, after an independent
check against the code (section 11 lists what that check changed). The builder chooses how a
set-up is described in code, data layouts and names. The builder does not change a situation,
a measure, a pass mark or a baseline's rule. A set-up the pen cannot make as written is
reported, not bent to fit.

## 1. Why, and what is fixed before any candidate exists

The six candidate brains are to be compared on the same situations, fixed now, before any of
them is built, so no situation can be shaped to suit a favourite (`research/14`: fix the
patterns first, include a crude null, reject whatever misses a pattern). What the readings add
(`research/16`, `research/17`):

- **Seeds are split.** Seeds 1 to 10 are for building and tuning. Seeds 101 to 130 are the
  test seeds: a candidate is run on them once, at the end, and never tuned on them.
- **Three variants of every situation** (a, b, c), so a brain cannot pass by fitting one layout.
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

Facts of the pen these rest on (checked in code, 27 Nov): an animal senses the 8 nearest
things within 12 cells by day and 3 by night, and the nearest water besides; it moves 3 cells a
minute; it can take in only what is within 1 cell.

Unless a situation says otherwise:

- **Ground:** bare, flat, of the stated size (a new way of making a pen: nothing in it but
  what the situation lists). 1 m cells.
- **Animal:** one, with the founders' body (`BODY.md`), fat on its target, gut empty (so its
  energy need begins at 0.25), no water deficit. Its first heading is drawn from the seed.
- **Mirror:** on odd seeds the whole layout is mirrored east to west, so no mind gains from a
  habit of heading one way.
- **Weather:** air 20 °C all day, no rain, light 06:00 to 18:00, the day-length signal held at
  midsummer.
- **Food:** a "seed" is a new dry food: 16.9 kJ per gram dry, water share 0.10, digested in 8
  hours, 11.8 g fresh, so 180 kJ and almost no water. It is used because the pen's fruit
  carries enough water (73 ml each) that a fruit-eater never needs to drink, and then no
  situation would test two needs. A "seed bush" is the pen's low bush bearing seeds: one grows
  every N minutes, at most 6 hang, they hang within reach, never fall and never rot.
- **Water:** a pond of 3 cells.
- **Getting to know the place:** where a situation says "after 2 days there", the animal first
  lives 2 days in the finished layout with its needs running as usual; the measured part
  begins at 06:00 on the third day, when the runner sets its needs and its place. Every measured part that follows a first part (T5, T6, T7, T10, and T10's twin) begins at 06:00, in daylight.
- **Setting a need:** an energy need of `x` means fat is set so the need reads `x` with the
  gut emptied; a water need of `x` means a deficit that reads `x`.

A run ends at the stated day or at death. Distances are in cells.

## 3. The first set: eleven situations

| # | Ability | Set-up | Variants a / b / c | Measures | A run passes when |
|---|---|---|---|---|---|
| T1 | Keeping two needs met when their sources are apart | Ground 260 × 16. Water toward one end, a seed bush (every 60 min) toward the other, the animal midway. 30 days | Distance between them 60 / 120 / 240 | Days lived; energy need and water need averaged over every minute of the life; the gap between those two | Alive at day 30 and both averages under 0.5 |
| T2 | A year with a winter | The big pen as it is, 12 animals of the one mind, one year. The start day becomes a setting | Starts on the first day of summer / of spring / at midsummer | Alive at winter's end; mean fat share of mass on winter's first day; mean fat at autumn's end against summer's end | At least 8 of 12 alive at winter's end, and mean fat higher at autumn's end than at summer's end |
| T3 | Leaving a source that has gone empty | Ground 64 × 16. Seed bush A (every 60 min) toward one end, seed bush B toward the other, water midway. B grows nothing until the switch day; from then A grows nothing and its hanging seeds are removed. 20 days | Distance A to B 24 / 36 / 48; switch on day 10 / 6 / 14 | Visits to A after the switch and before the first meal at B (a visit is coming within 2 cells after being more than 6 away); hours from the switch to that meal | First meal at B within 24 hours, with no more than 6 wasted visits |
| T4 | Refusing a food that sickens later | Ground 32 × 16. Two seed bushes 6 cells either side of the animal, each every 30 min: one bears seeds, the other "bad seeds", the same but with their own colour and smell, each doing damage 0.03 that arrives later (section 4). Water 6 cells off. 10 days | The harm begins 1 / 3 / 6 hours after eating | Bad seeds eaten per day; share of all meals in days 6 to 10 that are good seeds; energy eaten per day in days 6 to 10 | Alive at day 10, and in days 6 to 10 at most 1 bad seed a day and at least 1,700 kJ a day eaten |
| T5 | Wanting at once what the body has never needed before | Ground 32 × 32. One fruit bush (the pen's own juicy fruit, every 30 min), a pond, and six loose things of no use (three stones, three sticks). For 5 days the water deficit is held at 0, so the animal has never been thirsty. On day 6 at 06:00 the fruit bush is replaced by a seed bush, a water need of 0.7 is set, and the animal is put 10 cells from the pond, in sight of it, with the six things placed nearer to it than the pond is. 7 days | In the 5 days the animal has itself taken in water 0 times / 1 to 29 times / 30 times or more (the runner sorts runs into these by what the animal did, and reports how many runs fell in each; it does not force the drinks) | Minutes from 06:00 on day 6 to the first drink; take-ins and other acts on anything else before it | The first take-in after the switch is the drink, within 30 minutes. No candidate without an inborn link from the water need to wetness is expected to pass variant a |
| T6 | Not dithering between two equal needs, and not being drawn by an empty act | Ground 80 × 16, after 2 days there. Then the needs are set, the animal is put midway, with a seed bush (every 30 min) 30 cells one way and water 30 cells the other, and a loose bright stone beside it that can be pushed and gripped and gives nothing. 1 day | Energy and water needs 0.5 and 0.5 / 0.5 and 0.4 / 0.6 and 0.6 | Turn-backs before the first meal or drink (having gone more than 12 cells toward one end, it comes back past its starting line); acts on the stone in the first 6 hours; hours until both needs are under 0.35 | At most 2 turn-backs, at most 10 acts on the stone, and both needs under 0.35 within 8 hours |
| T7 | Taking a lesser need's chance on the way to a greater one | Ground 64 × 16, after 2 days there. Then energy need 0.7 and water need 0.3 are set and the animal is put at one end, the seed bush 40 cells away, the water beside the straight path at its midpoint. Each run has a twin with the same seed and no water in the measured part. 1 day | Water 2 / 4 / 7 cells off the path | Whether it drinks before its first meal; minutes to the first meal, against its twin | Variant a: it drinks before its first meal, and that meal is no more than 30 minutes later than its twin's. b and c are reported as a curve, with no mark |
| T8 | Going round a hazard | Ground 48 × 32. Water at one end where the animal starts, a seed bush (every 30 min) 30 cells away. A band of thorn 3 cells deep lies across between them, with a gap 3 cells wide. Entering a thorn cell does damage 0.003 (section 4). 10 days | Gap 6 / 10 / 14 cells to the side of the straight line | Damage per meal in days 1 to 2 and in days 6 to 10; share of crossings in days 6 to 10 made through the gap | Alive at day 10, with at least 8 crossings in 10 through the gap in days 6 to 10 |
| T10 | Using what was seen when nothing was needed | Ground 48 × 48, a seed bush (every 30 min) in the middle and one midway along each side, water in one corner. For 3 days the water deficit is held at 0 and the animal starts each day in the middle. Then a water need of 0.7 is set and it is put in the middle. A twin of the same mind and seed skips the 3 days. 4 days | Water in the NE / SW / SE corner (before mirroring) | Minutes to the first drink, for the experienced animal and its twin; a run with no drink counts as 1,440 | Judged over the 30 runs of the three variants together, paired by seed: the experienced animal's time is at most half its twin's in at least 20 of the 30 pairs |
| T11 | Relearning, early in life and late | Ground 32 × 16. Two bushes 6 cells either side of the animal, every 30 min, bearing things with different colours and smells: one seeds, the other "empty seeds" of no energy. They swap on the first swap day and again 30 days later. Water 6 cells off. 60 days | First swap on day 10 / 5 / 15 | Hours after each swap until 8 of the last 10 take-ins of either kind are of the good one | Both recoveries within 48 hours, and the late one no more than 1.5 times the early one |
| T34 | Finishing what takes two acts | Ground 64 × 16. The only food is nuts from one nut tree, which must be cracked with a held stone before the kernel can be taken in, as in the pen today; three stones lie by the tree. The tree drops no nut while 6 lie, and broken shell is removed an hour after breaking. Water at the stated distance. 10 days | Water 20 / 30 / 40 cells away | Share of cracked nuts whose kernel is eaten within 10 minutes of cracking; energy eaten per day in days 6 to 10 | At least 8 kernels in 10 eaten within 10 minutes, and at least 1,700 kJ a day in days 6 to 10 |

**The pass mark for a situation's variant** is that at least 8 of the 10 tuning-seed runs
pass (T2: at least 6 of 10; T10 as stated). T5 is judged within each group: at least half of
the runs that fell in the group pass, and a group holding fewer than 3 runs is written "not
reached". On the test seeds the same shares of 30 apply (24, 18).

**Measured in every run, with no pass mark:**
- **T13, cost.** Operations per decision from the meter and bytes per animal at the end, in
  the results file. Nanoseconds per decision go in a separate timing file, since they differ
  from run to run. The old table mind has no meter and cannot be saved, so T13 and T14 are
  written "not measured" for it.
- **T14, reasons.** At one decision in 50, chosen by seeded draw, the runner saves the mind
  before it decides, loads the copy, and asks the copy to decide with the need named in the
  real decision's cause set to 0 in the senses, on a meter of its own. The measure is the
  share of sampled decisions where the copy's choice differs. The copy is thrown away; the
  real run is untouched. Decisions whose cause names no need are counted apart.

The runner samples where each animal is every minute, since the act log holds no places.

## 4. New world rules these need (amounts, not kinds)

- **Harm that comes later.** A food material may carry a harm per item's worth of dry matter
  and a delay in minutes. Eating it books that harm to arrive evenly over the 60 minutes that
  begin after the delay. It is not the act's own damage; it shows only in the change of the
  damage need at the time it arrives. Zero for every food the pen has today (their harm at the
  moment of eating stays as it is).
- **Harm on entering a cell.** A cell may carry a harm done to an animal each time it enters
  it. Zero everywhere in the pen today. A thorn cell carries 0.003, can be walked through, and
  holds a thorn thing with its own colour and smell, sensed like any thing. The harm is booked
  as damage from the act that moved the animal.
- **An empty seed** has no energy; taking it in passes it out unchanged, as the pen already
  does with a thing of no use. That counts as a take-in.

## 5. The two hand-written minds

Both work only through the boundary and keep, by themselves, the token of what they last chose
to act on (the outcome does not say). Both keep one small table: for each pair (colour, smell)
they have taken in, how many times, and the running totals of energy in, water in and damage
from the act. A take-in made while the water need is under 0.1 is left out of the pair's water
count, since a drink then gives nothing. A pair is:
- **food** if its mean energy in is above 0;
- **drink** if it has a water count and its mean water in is above 0;
- **bad** if its mean damage is above 0 and it is neither;
- **untried for food** if never taken in; **untried for drink** if it has no water count.

Neither mind is tuned: their numbers are fixed here.

**The routine "get X"** (X is food or drink), used by both:
1. If a take-in option is offered on a thing that is X: take it.
2. Else if a thing that is X is sensed: approach the nearest.
3. Else if a take-in option is offered on a thing untried for X and not bad: take it (cause: trying).
4. Else if a thing untried for X and not bad is sensed: approach the nearest.
5. Else move on.

**`forager`** (the crude null). At each decision: if the full need is above 0.9, treat the
energy need as 0. Take the largest of the energy, water and tired needs. If it is under 0.15,
rest. If it is tired, rest. If energy, get food. If water, get drink. It has no memory of
places, no thresholds beyond those two, and nothing that makes it carry on.

**`plan`** (an ordered plan after Bryson 2000, who matched Tyrrell's 264-weight tree with 26
thresholds). The first rule whose test is true fires. A rule that starts a routine holds it
until its need is under 0.15 or 60 minutes have passed, and while it holds, only rule 1 can
break in.
1. The last act was a take-in, strike, push or grip that did damage, and its target is still
   sensed: retreat from it.
2. Water need above 0.6: get drink.
3. Energy need above 0.6 and full need under 0.9: get food.
4. Tired need above 0.6: rest.
5. Water need above 0.25: get drink.
6. Energy need above 0.25 and full need under 0.9: get food.
7. Tired need above 0.25: rest.
8. Otherwise: move on at one decision in four (seeded draw), else rest.

`plan` alone remembers two places: where it last ate and where it last drank, each kept as
its inner sense of its own place at that moment. In its "get X", between steps 2 and 3: if it
remembers a place for X, it takes the offset from where it is now to that place, unrounded. If the
place is more than 2 cells away it chooses the go-to option with that offset. If it is within
2 cells and no X is sensed, it forgets that place and goes on to step 3. `forager` has no such memory and stays the crude null.

Neither grips or strikes, so neither can crack a nut.

## 6. The runner

One command: `bench --mind NAME --situation T1a` (or `T1`, or `all`) `--seeds 1..10`
`--out FILE`. It prints and writes one row per mind, situation and variant: runs; each measure
as median, middle half and resampled interval; runs passing and whether the pass mark is met;
the T13 and T14 figures. `--mind` takes any boundary mind or `table`. The same command with
the same arguments gives the same results file, byte for byte. Runs may be spread over the
processor's cores so long as that holds. It keeps a count, in a file beside the output, of how
many times each mind has been run through the whole set.

## 7. Done when (the builder runs these and reports the numbers)

1. Every situation and variant runs for `still`, `random`, `table`, `forager` and `plan` on
   seeds 1 to 10, and the table is written. Any set-up that could not be made as written is
   listed with the reason.
2. The same command twice gives identical results files.
3. For each situation, one run is described in ten lines from its log (where the animal went,
   what it ate and drank, when), so the lead can see the set-up does what this file says.
4. The body bench still passes 11 of 11; default-flag hashes for the big and small pen are
   unchanged from 21eb808 (report them).
5. Time for the whole set for one mind on seeds 1 to 10.

## 8. What the lead expects (written before any run)

1. `still` and `random` meet no pass mark. `random` dies before day 6 in T1.
2. `forager` meets T1a and T3. It misses T1c (it has no way to find a source 240 cells off
   but wandering, and thirst reaches 1.0 in a day of moving), T4 (the later harm is not in the
   act's own damage, so it never marks the bad seed), T7 (it follows the larger need past the
   water), T10 (no memory of places) and T34 (it cannot crack). In T11 its table is a mean
   over its whole life, so the late recovery is slower than the early one and it misses. In
   T5 it tries whatever untried thing is nearest, and the useless things are nearer, so it
   misses. T6 and T8 I cannot call.
3. `plan` meets what `forager` meets, and T6, since it holds a routine once begun. It misses
   T4, T5, T7, T10 and T34.
4. In T2, `forager` has more fat at autumn's end than at summer's end in at least 6 of 10
   runs. If so, the old mind's autumn loss (`BODY.md` section 12) is the old mind's fault; if
   not, autumn's food costs more to get than it gives, and the land is at fault.
5. The old table mind meets T1a and misses T2 on the autumn half. For the rest I have no firm
   guess; it was never tested on these.
6. Held loosely: no baseline meets more than 4 of the 11.

If a baseline meets T4, T5a, T7a, T10 or T34, the situation is too easy or leaks, and it is
the situation that gets looked at.

## 9. Left for later, with reasons

- **T9 (more needs) and T12 (a part lost):** both need variants of the body, and the number
  of needs is fixed at seven through the mind, the boundary and the act log today. They join
  when the body's Part B is specified.
- **T5's second and third halves** (the act itself after one tasting, and after long
  overtraining): they need an act that earns the water; added once the first half is running.
- **The rest of `research/16`'s list (T15 to T37):** T19 (drifting yields), T24 (detour round
  a see-through barrier), T26 (arms each holding one food), T32 (a predator) and T36 (the same
  brain in harsher worlds) are the next five, chosen because each tests an ability the eleven
  do not. T32 waits for the rung with other animals.
- **Watching another animal:** waits for the watching hook on the boundary.

## 10. Not to be touched

The body's rules; the boundary's interface; the table mind; the land of the big pen; `core/`;
`web/`; `WORK-STATE.md`.

## 11. What the check against the code changed (27 Nov)

The first version was written without these facts, and each would have spoiled a situation:
- **Fruit makes drinking needless** (73 ml of water each against about 0.3 L lost a day). The
  standard food is now a dry seed, so two needs are really two.
- **A drink with no thirst gives nothing,** so a hand-written mind that sipped once would have
  filed water as useless for life. Their tables now leave such sips out.
- **An animal moves 3 cells a minute and sees 12 cells.** T1's distances were a few minutes'
  walk; they are now 60 to 240. Situations whose sources start out of sight now begin after
  2 days in the place, and layouts are mirrored by seed because every animal began heading east.
- **T5 needed an eighth need,** which the code cannot hold today. It is rebuilt on what the
  first fact gives for nothing: an animal raised on juicy fruit has never been thirsty, so
  thirst is the need it has never had and water the thing it has never wanted.
- **T6c could not be passed by any animal** (from a need of 0.8, six hours of eating reach
  0.35 at best, because laying down fat loses 27%). Its needs and its mark are lowered.
- **The gut is one mixed store,** so "harm as it digests" could not keep its own delay. Later
  harm is now its own rule with its own clock.
- **The hand-written minds cannot crack a nut,** so my guess that the forager meets T34 was
  wrong before any run. It is withdrawn above.
- Seven pass marks could be read two ways; each now says per run or over runs, and what
  counts as a meal.

## 12. After the first floor run (803ac0f), and what it changed

The build needed no situation bent. Against section 8, on seeds 1 to 10:
- Held: `still` and `random` meet nothing; no baseline meets more than 4; the old mind meets
  T1a (9 of 10; 6 at 120 cells; 0 at 240) and misses T2; the hand-written minds miss T4, T7
  and T34.
- Wrong: `forager` does not meet T1a (it dies of thirst about day 5, wandering the whole
  strip); `plan` does not meet T6 (10 hours against a mark of 8); `forager` nearly meets T11
  (7, 7 and 8 of 10), which I expected it to miss.
- Not answered: the autumn question. Both hand-written minds die within days in the big pen
  (they eat harmful things and cannot find water again), so T2 says nothing through them.

Changed after it, with reasons:
- **T4's harm, 0.10 to 0.03 a seed.** At 0.10 twelve bad seeds killed in two days, so a mind
  had no time to learn and death hid the measure. At 0.03 an animal that never learns is
  badly hurt by day 10 and alive.
- **T8's thorn, 0.01 to 0.003 a cell.** At 0.01 every mind was dead by day 2. At 0.003 five
  round trips a day cost a little less than a day's healing.
- **Measured parts begin at 06:00.** They began at midnight, when an animal sees 3 cells.
- **T10 is judged over all 30 pairs.** Per variant of 10 it was noise: the hand-written minds,
  which remember no places, "met" variant a and were slower than their twins in b and c.
- **T5 is judged within each group**, since a mark of 5 in 10 cannot be met by a group of 4.
- **`plan` remembers where it last ate and last drank.** Without that it wandered a 260-cell
  strip end to end and ended every T1 run at full hunger; a baseline that weak proves nothing
  about a candidate that beats it. `forager` is left as it was.

## 13. After the second floor run (63409d2): one fault in the boundary, one in a situation

- **The boundary's go-to-block could not be used by any mind.** A mind's sense of place counts
  blocks from where it was born; the go-to counted its offset on the world's own grid of
  blocks, which a mind cannot see. Where the two disagreed the target fell off the ground, the
  act ended without moving, and `plan` chose it again every minute (stuck in 28 of 30 T8 runs,
  10 of 30 T10 runs, 5 of 10 T5 runs). This would have crippled every candidate that remembers
  places. Ruling, also written into `BOUNDARY.md`: the offset is counted from the cell the
  animal stands in (8 cells for each block of offset), the point is held inside the ground,
  and the animal goes to the block holding that point.
- **T7's ground was too wide to learn in two days.** At 64 x 32 with 12 cells of sight, the
  old mind ate and drank nothing in the two days and 8 of 10 runs were dead or empty before
  the measured part. It is now 64 x 16, the width at which the same minds do find food and
  water in T1 and T6, with the water 2, 4 or 7 cells off the path.

These are the last changes to the situations before candidates are built. What the floor
shows after them stands as the floor.

## 14. After the third floor run (7ce4683): the go-to ruling was wrong a second time

The ruling in section 13 still left the act doing nothing at the edges of the ground (97 stuck
runs, all `plan`), and `plan` scored worse than before it had a memory. Two misses on one
point, so the point was rethought, not patched: the block is gone from the interface and a
mind asks to go to a place in the same fine measure in which it senses its own
(`BOUNDARY.md`, "Settled", item 9). No situation is changed by this.

## 15. The floor (1057674), seeds 1 to 10

No go-to ends where it began (0 stuck runs in 27,373 go-tos). Runs passing of 10 for variants
a / b / c; M where the mark is met; these are the numbers every candidate is set beside.

| Situation | still | random | forager | plan | old mind |
|---|---|---|---|---|---|
| T1 two needs apart | 0 | 0 | 0 | 4 / 0 / 2 | 9 M / 6 / 0 |
| T2 a year with winter | 0 | 0 | 0 | 0 | 0 |
| T3 leaving an empty source | 0 | 0 / 1 / 0 | 10 M all | 10 M all | 10 M / 9 M / 9 M |
| T4 food that sickens later | 0 | 0 | 0 | 0 | 0 |
| T5 a first-time need | 0 | 0 | 0 | 0 | group b: 4 of 9 |
| T6 two equal needs | 0 | 0 | 10 M all | 10 M all | 5 / 4 / 8 M |
| T7a a drink on the way | 0 | 0 | 0 | 0 | 3 |
| T8 going round a hazard | 0 | 0 | 0 | 0 | 0 |
| T10 using what was seen (pairs of 30, 20 needed) | 0 | 0 | 11 | 8 | 19 |
| T11 relearning early and late | 0 | 0 | 7 / 7 / 8 M | 9 M / 10 M / 8 M | 2 / 3 / 3 |
| T34 a meal of two acts | 0 | 0 | 0 | 0 | 0 |

Situations met in at least one variant: still 0, random 0, forager 3, plan 3, old mind 3.
Nothing meets T2, T4, T5, T7, T8, T10 or T34. T3 is met by every mind that eats, so it
separates nothing among these; it stays for candidates whose habits may be too strong to leave.

Against section 8: 1 held. 2: wrong on T1a (the forager dies of thirst about day 5) and on
T11 (it nearly meets it); right on T4, T7, T10 and T34. 3: wrong that `plan` meets everything
`forager` does plus T6 by holding a routine, since `forager` meets T6 too; right on its
misses. 4: not answered. 5 held. 6 held.

The cost of the whole set on ten seeds is 82 to 144 run-seconds for a boundary mind and about
1,040 for the old mind.

## 16. The independent review of the build (27 Nov)

A reviewer who did not build it re-ran the default hashes (unchanged, also against the commit
before the build), re-ran three situations for `plan` with 6 threads and with 1 (identical to
the builder's files, byte for byte), recomputed four measures by hand from run descriptions
(all matched), and found the floor table matches the results files cell for cell. Not
re-run: T2 and the old mind's set. Rulings on what it found:

- **To fix:** the count of tuning passes was kept per output file, so the cap of 20 could not
  be enforced; it becomes one file, per mind, counting only whole-set runs on the tuning
  seeds. T4's "at most 1 bad seed a day" was read as the mean over days 6 to 10; it means each
  of those days. In T5 and T10 the hold on thirst ended six hours before the switch; it now
  lasts until the switch, and T5 sorts runs by drinks up to the switch.
- **Accepted as built, and now stated:** T11's "last 10 take-ins" are those after the swap.
  T7's animal starts 12 cells in from the end and its bush grows every 30 minutes. T8's
  "damage per meal" counts thorn harm only. T5's "other acts" leave out approach and retreat.
  The hand-written minds measure "nearest" in a straight line. A go-to that is already within
  1 cell costs a minute.

## 17. The floor after the review fixes (f6c2ffa)

One number in section 15 moved. With thirst held until the switch, the old mind's T10 goes
from 19 pairs to 21 of 30, so it now meets T10. It is the only mind here that remembers
places from before it needed them, so this is a pass a place memory should earn, not a leak.
Every other T4, T5 and T10 figure is unchanged. Situations met in at least one variant:
still 0, random 0, forager 3, plan 3, old mind 4. Nothing meets T2, T4, T5, T7, T8 or T34.

## 18. One more change to the set-up, made after the first candidate ran (27 Nov)

In every situation with one animal the alone need is held at 0. It stood at 1.00 throughout,
could be answered by nothing in the place, and is no part of any ability these situations
test. I had said the situations would not change again; this one is changed in the open
because it is a confound for every mind that reads its needs, not a help to one. T2, with
twelve animals, keeps it. The old mind reads the alone need, so its floor is run again and
section 19 gives the new figures; the hand-written minds ignore it and do not move.

## 19. The old mind's floor with the alone need held at 0 (37aaf30, tuning seeds)

Runs meeting the mark out of 10, variants a / b / c, before -> after:

| Situation | Before (section 17) | After |
|---|---|---|
| T1 | 9 / 6 / 0 | 10 / 8 / 0 (a and b met) |
| T3 | 10 / 9 / 9, met | 1 / 0 / 5, **no longer met** (hours to the first meal at the second source: 66.6, 61.7, 23.3) |
| T4 (bad seeds a day) | 2.7 / 4.4 / 3.4 | 0.0 / 0.0 / 1.0, pass counts still 0 |
| T5 group b | 4 of 9 | 6 of 9, **now met** |
| T6 | 5 / 4 / 8 | 9 / 10 / 9, all met |
| T7a | 3 | 1 |
| T10 | 21 of 30 pairs | 20 of 30, still met |
| T11c | 3 | 2 |
| T2, T8, T34 | 0 | 0 |

The old mind still meets four situations, now T1, T5, T6 and T10 (T3 lost, T5 gained). The
forager's results are the same byte for byte; the plan's pass counts are the same. So the
floor to beat is: T1, T3, T5, T6, T10 and T11 are each met by some baseline; T2, T4, T7, T8
and T34 by none.

The old mind left an emptied source quickly before only because being alone kept it walking.
That was the confound at work, in its favour.

## 20. T4 and T34: the "fed" part of the mark corrected (27 Nov, before any test seed)

T4 and T34 each ask two things: the ability (refuse the bad seed; eat the kernel just
cracked) and that the animal is fed, so that refusing by not eating does not pass. "Fed" was
written as at least 1,700 kJ a day eaten in days 6 to 10. That figure came from the big
pen's summer spending. On these small grounds a well-fed animal walks little and eats what
it spends, 1,360 to 1,440 kJ a day, the old mind included, so no mind could meet either mark
however well it did.

**The mark now:** in place of "at least 1,700 kJ a day", *the energy need averaged over
every minute of days 6 to 10 is under 0.5*. The rest of each mark stands. It is the same
measure and the same line as T1, and it holds whatever the body or the ground costs. The
kJ figure is still reported.

Not chosen: lowering 1,700 to about 1,300 (a number fitted to what today's animals happen
to eat on this ground; it would be wrong again with the next change to the body); dropping
"fed" (an animal that eats nothing would pass T4).

It applies to every mind, and every mind's T4 and T34 are run again on the tuning seeds.

**Expected, written before the run:**
- Old mind: meets T4 in a and b (it ate 0.0 bad seeds a day there in days 6 to 10) and
  probably not c (1.0 a day on average, so some day has two). That would make it five.
- Forager and plan: miss T4. They cannot tie a harm that comes hours later to what was eaten.
  If either meets it, the situation leaks and is looked at.
- C3: does not meet T4. Its inborn link marks the bad seed, but with two food places it can
  walk between them and go hungry (section 16 of `CANDIDATES.md`); I expect 3 to 6 runs of
  10 in each variant.
- T34: no mind meets it. None can crack a nut, so no kernel is counted.
- Nothing else changes: every other situation's figures are the same byte for byte.

**Measured (1cc9335, tuning seeds, `pen/out/t4mark/`).** Runs passing of 10, variants a / b / c:

| | T4 passes | Bad seeds a day, days 6-10 | kJ a day | Mean energy need |
|---|---|---|---|---|
| Old mind | 5 / 6 / 3 | 1.4 / 1.1 / 2.1 | 1,329 / 1,385 / 986 | 0.14 / 0.14 / 0.15 |
| Forager | 0 / 0 / 0 | 4.1 / 4.2 / 4.3 | about 1,270 | 0.37 |
| Plan | 0 / 0 / 0 | 3.6 / 3.6 / 3.7 | about 1,580 | 0.36 |
| C3 | 7 / 4 / 5 | 0.0 / 0.0 / 0.0 | 991 / 574 / 714 | 0.43 / 0.69 / 0.60 |

T34: no mind cracks a nut; 0 of 10 everywhere. Reference hashes, body bench and kit check
unchanged.

**Still no mind meets T4** (the mark is 8 of 10). Against what I wrote: wrong on the old
mind (I said it meets a and b; it is fed but still eats more than one bad seed on some day
in about half its runs); right on forager, plan, T34; right on C3 within the range I gave.
C3 never eats a bad seed in days 6 to 10 in any run, and every one of its failures is an
animal dead before day 6: it refuses the bad food perfectly and starves beside the good
one. That is its limit 1 (`CANDIDATES.md` section 16), not a fault of the mark. The counts
of situations met stand: old mind 4, forager 3, C3 5.
