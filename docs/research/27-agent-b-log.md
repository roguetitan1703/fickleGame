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
