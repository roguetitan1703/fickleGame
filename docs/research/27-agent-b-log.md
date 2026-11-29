# 27: Agent B's log (from 29 Nov 2026)

Branch `brain-b`. Each run: the prediction written here first, then the result. Wrong predictions stay.
The brain is `pen/src/brains/agentb.rs` (name `agentb`). Inborn lists are in `docs/research/agentb/`.

## The physics-only list (ruling 7), line by line

Every number is from `docs/BODY-NUMBERS.md` or is one of the allowed constants (0, 1, 2, a half). Rounding is to the judge's 1/256.
Times are given as the square root of days, and a day is DAYQ^4 minutes.

| # | name | value | where it comes from |
|---|---|---|---|
| 0 | reserve set-point | 0 (`physics-pay`) or 1 (`physics-set`) | 0: the reserve always pays, less each time (ruling 2). 1: a founder reads 1.0 (BODY-NUMBERS "Stores": 22,519 kJ fat + 9,778 kJ lean above the line make the founder's 1.0) |
| 1 | water death line | 1.5 | "Thirst: water owed reaches 0.15 x mass. The water reading is owed / (0.10 x mass)": 0.15 / 0.10 |
| 2 | damage death line | 1 | "Damage: reaches 1.0" |
| 3 | weight of tiredness | 0.0078 | a moving minute costs 1 + 0.3 x tired times 3 x basal (2.57 kJ), and a unit of tiredness takes 360 minutes of rest to clear: 0.3 x 2.57 x 360 / 32,297 kJ (the founder's reserve) = 0.0086, which rounds to 2/256 |
| 4 | weight of cold | 0 | cold kills only through damage ("Cold: ... damage of 0.5 a day"), which read-out 2 already predicts |
| 5 | fourth root of a day's minutes | 6.1602 | basal 293 x 6.79^0.75 = 1,232 kJ a day, which is 0.856 kJ a minute, so a day is 1,440 minutes. 1440^(1/4) = 6.1601 |
| 6 | discount horizon | 2.1445 | how long the body lasts at rest without drinking: 0.15 x 6.79 = 1.0185 l owed at death, at 0.18 ml/kJ x 0.856 kJ/min = 0.154 ml a minute, gives 6,610 min = 4.59 days. sqrt = 2.1425 |
| 7 | trace length | 0.0820 | the longest act, 10 minutes ("Acts last: approach, move on, go to, rest 10 minutes"): 10/1440 days. sqrt = 0.0833, rounded to 21/256 (9.7 min) |
| 8 | forgetting horizon | 5.1172 | how long the founder's reserve lasts at rest: 32,297 kJ / 0.856 kJ a minute = 37,730 min = 26.2 days. sqrt = 5.119 |
| 9 | fit's starting spread (P0) | 1 | no body meaning: the allowed constant 1 |
| 10 | surprise cap | 2 | no body meaning: the allowed constant 2 |
| 11 | jitter width | 0.5 | no body meaning: the allowed half |
| 12 | bonus for an untried pair | 1 | no body meaning: the allowed constant 1 |
| 13 | memory's least rate | 0.1953 | the largest share of the thirst line one act can move: a drink is at most 0.2 l, against 1.0185 l: 0.196 |
| 14 | reservoir input scale | 1 | no body meaning: 1 |
| 15 | reservoir loop scale | 1 | no body meaning: 1 (the loop's links are drawn in -1/8 to 1/8, so its gain is below 1) |
| 16 | reservoir fastest time | 0.0273 | the shortest act, 1 minute: sqrt(1/1440) = 0.0264, rounded to 7/256 (1.08 min) |
| 17 | reservoir slowest time | 2.1445 | as 6 |
| 18 | hidden layer input scale | 1 | no body meaning: 1 |
| 19 | look memory on | 1 | a switch (0 = empty, for E-B2) |
| 20 | place memory on | 1 | a switch |
| 21-36 | priors per act number 0-15 | 0 | none |

Ten numbers have no body meaning (9 to 12, 14, 15, 18 and the switches). They are set to 0, 1, 2 or a half. They were not chosen by
any run.

## Run 0: smoke run (world 1, 10 days, 8 animals, physics-pay)

Purpose: the brain runs, cost per decision, saves and loads.

Prediction: it runs without a panic. The meter shows 80k to 200k per decision. At least 6 of 8 animals drink by day 3.
At least 7 of 8 are alive at day 10, because the founder's reserve lasts 26 days at rest.

Result: it ran (3 s for the pen-10-days). 5 of 8 alive at day 10 (**wrong**). 3 died of thirst on days 3 and 4. The living
had a mean reserve of 2,598 kJ of fat, down from 22,519, because they moved 680 minutes a day. "drinks 3013 tried, 220 paid".

## Building on world 1 (10 days each), what was wrong and what changed

I watched each animal's decisions through a printout that a list number past the inborn list turns on. It is off in every
judged run. Each step below came from reading those decisions. All runs were on world 1 only.

1. **Drinks that teach nothing.** Drinks taken while not thirsty lowered the water reading by about 0.0005, so the record
   said drinking does nothing. At thirst 1.3 the animal pushed things beside the water. *Change:* a record keeps each
   followed reading's rise and its fall apart. The fall is kept as mean fall over mean level before the act, a share,
   since a reading cannot fall below 0. The share is then times the level now.
2. **One read-out for everything.** A six-hour discounted change swamped the small differences between acts. *Change:*
   two read-outs. One is the act's own change, fitted straight by least squares, which is low in noise. The other is the
   change after the act, by RLS-TD(lambda) toward the next act's predicted own change plus its after-change.
3. **Horizon.** The thirst-at-rest horizon (4.6 days) gave values too noisy to compare. *Change:* the horizon is now 6
   hours (list place 6 = 0.5): a unit of tiredness takes 360 minutes of rest to clear (BODY-NUMBERS).
4. **Squashed record features cannot be carried from a low level to a high one.** *Change:* the record features go
   straight into the read-out, over that reading's root mean square change. They are squashed only for the hidden layer.
5. **Thirsty animals out of sight of water rested until they died.** *Change:* the place memory became a map of up to
   256 places. Every act is filed under the place where it was made, and a walk under the place walked to. Eight walks
   (2 blocks, list place 21) are offered along eight headings, plus walks to the 8 nearest places where the reserve rose
   or the water reading fell.
6. **Short acts looked better for being short.** One animal took in a thing that gave nothing 3,000 times. A one-minute
   act changes the readings less than a ten-minute rest. *Change:* the act's own change is learned beyond each reading's
   average change a minute (forgetting as list place 8) times its minutes, as in average-reward semi-Markov learning.
7. **The bonus for a pair never tried was the same whatever was wrong.** *Change:* a trial never made carries a hope
   for each of three kinds: a look never met, an act never made on a look, a place never tried. The hope is the mean of
   what the trials of that kind already made would give now, weighted by the drive. Its prior is one trial that puts
   everything right, counted as one in two (the rule of succession). A first version used a single hope with no count,
   and walks then won every decision.
8. **Sipping water at zero thirst.** The thirst slope was 1/1.5 at zero thirst, so keeping water at exactly 0 looked
   worth more than the reserve it cost. *Change:* water's and damage's slope is the derivative of u^2/(1-u), u the
   reading over its death line. It is 0 at comfort and steep near the line. The reserve keeps 1/r^2 less the set-point.

After step 8, world 1 at 10 days: 4 of 8 alive. All 4 deaths were of thirst on days 3 to 6, all of animals that saw
water in under 75 decisions of their lives. The living ate 1,160 kJ a day.

**Still wrong, found but not fixed: resting when water is out of sight.** Water's worth is its slope now times the
predicted change over 6 hours. Resting is below the average rate of water use, so it looks good. An untried place's
hope is the chance of water learned from about 40 dry places, so it looks small. The linear weighing misses that the
drive is convex near the line, where a gamble on relief is worth taking. Fixing it changes how worth is weighed (design),
so it waits for E-B1's numbers.

Four further changes to the list (all from BODY-NUMBERS or allowed constants, none tuned on a run's score): place 6, the
horizon, 2.1445 to 0.5 (step 3); place 21, walk length, 2 blocks (the allowed constant 2, because cells per block is
not on the body page); the priors moved to places 22 to 37.

## E-B1: first year from nothing (worlds 1 to 12, 160 days, 8 animals, exam settings, physics-only list, both shapes)

Predictions written in 26 before any build: all eight drink by day 3 in at least 10 worlds; take-ins giving nothing
fall from over half (days 1 to 5) to under 15% (day 30); set-point shape none alive at day 160; always-paying shape at
least half alive at day 110 where fruit drew above 1, fatter than the thrifty grazer on the same world; 15 to 40 s a
pen-year.

Revised prediction after the world-1 building runs (written before E-B1): about half the animals die of thirst by day
6 in at least 9 of 12 worlds, under both shapes. No animal alive at day 160 under either shape. Mean alive at day 30:
2 to 4 of 8. Always-paying shape fatter at day 30 than the set-point shape by at least 10% where both have animals
alive. Cost 20 to 60 s a pen-year at one thread.

Command: `judge --mind agentb --seeds 1..12 --threads 4 --world a --decay on --food rate --reach on --readings plain
--tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on
--days 160 --animals 8 --inborn docs/research/agentb/physics-{pay,set}.txt`. Outputs `pen/out/eb1-pay.txt`, `eb1-set.txt`.

### Result

| | always pays (`physics-pay`) | set-point (`physics-set`) |
|---|---|---|
| share of animal-days lived, mean (lowest, highest) | 0.104 (0.041, 0.224) | 0.088 (0.029, 0.177) |
| alive at day 40 / 75 / 110 / 160, all 12 worlds | 6 / 5 / 3 / 0 | 3 / 3 / 2 / 0 |
| deaths of thirst (median day) | 47 (4) | 48 (4) |
| of those by day 6 | 30 of 96 animals | 36 of 96 |
| deaths of hunger (median day, range) | 47 (16, 9 to 112) | 47 (16, 9 to 135) |
| deaths by a strike | 2 | 1 |
| fat of the living at day 40 / 75 / 110 (kJ) | 13,553 / 30,705 / 27,940 | 13,746 / 14,654 / 17,998 |
| drinks tried, paid (12 worlds) | 12,269, 2,858 | 15,776, 3,047 |
| wall at 4 threads; one world's year, mean | 278 s; 64 s | 227 s; 58 s |

Against the predictions in 26: all eight drink by day 3 in at least 10 worlds, **wrong** (a third of all animals died of
thirst by day 6). Empty take-ins falling to under 15%: not measured this run. Set-point none alive at day 160, right.
Always-paying half alive at day 110, **wrong** (3 of 96). Cost 15 to 40 s, **wrong** (58 to 64 s).

Against the revised prediction: half dying of thirst by day 6 in 9 of 12 worlds, **wrong**: four or more died so in 2
worlds under each shape; the usual count was 2 or 3 of 8. None alive at day 160 under either shape, right. Mean alive at
day 30 of 2 to 4 of 8, **wrong**: at day 40 it was 0.5 (always pays) and 0.25 (set-point) a world. Always-paying fatter by
10%: **wrong** at day 40 (1% leaner), right at days 75 and 110 (2.1 and 1.6 times), but on 3 worlds of a handful of
animals. Cost 20 to 60 s, **wrong** by a little (58 to 64 s).

What the numbers say. The two shapes differ little. Two ways of dying take nearly every animal: thirst in the first
week by those that never find water or rest out of its sight (the fault found on world 1), and hunger between days 9
and 30 by those that move 600 to 900 minutes a day and eat too little for it. The few that pass day 30 then live long,
and under the always-paying shape they grow fat (30,000 kJ at day 75). So the brain can keep an animal once it has
found water and food; it fails at the search and at spending. Drinks tried were 4 to 5 for each that paid.

Machine time so far: about 1.0 hour of wall (E-B1 8.4 minutes at 4 threads, the building runs and builds the rest).
