# 3. The body

Written for the dossier on 30 Nov 2026 by a writer working for the lead, from the record only. No
run was made for this document (see section 4.4 for why none was needed). Every figure below was
read from a file named beside it.

Questions answered here, as the brief puts them:

1. How does each reading of the body (energy stores as fat and lean tissue, gut, water,
   tiredness, damage, cold or heat, anything else) change per minute and per act, and what kills?
2. Has anyone worked out the energy budget for a full year? Where, with what sums, and for which
   version of the body?
3. Could an animal that was told what everything is survive to day 160, and by what margin? Has
   any told animal been measured through a whole year (day 320 or beyond)?
4. How long do a pure rester (an animal that only rests) and a random actor last?

The owner's reason for asking, in the owner's words as passed on in the brief: "If an animal that
knows everything can't survive the year, the world is the problem and no brain will fix it."

**Terms used in this document.**

- **The pen**: the small test world. Its ground is 96 by 96 cells of about a metre, and one step
  (a "tick") is one minute. The older **big pen** or **old pen** had a 60-day year. **World A** is
  the pen as rebuilt on 28 Nov with a 160-day year: spring is days 0 to 34, summer 35 to 74,
  autumn 75 to 109 and the **hard season** (the winter) 110 to 159 (`pen/src/world.rs`, `CAL_A`).
  So "day 160" is the end of the first year and "day 320" the end of the second.
- **A world** (or seed): one numbered map and draw of food. Worlds 1 to 40 are the **building
  worlds** a brain's makers may use; worlds 41 to 60 are **held back** for judging
  (`docs/LOG.md`, "First results from both brains").
- **The present world**: world A with every setting the exam uses switched on. The exact flags,
  copied from the E41 run script (`agent-a34f66f5a8145e7af/pen/out/e41/run.sh`), are
  `--world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt
  --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body`, with eight
  animals to a world. In plain words: things rot by what they are made of, food grows at fixed
  rates, an animal can act on everything within its reach, the body reports plain amounts,
  tiredness has a cost, colours, smells, sizes, shapes and pond places are dealt afresh for each
  world, and a dead animal leaves a body. Results under fewer of these flags are marked.
- **The founder**: the hand-made animal every run starts with (seed body in `pen/src/body.rs`).
- **Basal rate**: what the body spends lying still in comfort, kJ a day.
- **Fat line**: the amount of fat below which the body starts burning lean tissue fast.
- **A brain**: the code that chooses an animal's next act. **Scripted animals** are brains written
  by hand as measuring tools; none of them learns.
- **The told finder** (also "patient finder", `pen/src/finder.rs`, mind name `finder` with
  `--look-limit 120`): a scripted animal that is told the world's rules and the truth about every
  thing it has itself perceived (what it is, what it is worth, what opens it), and remembers
  where it saw things. It does not know where things are until it has seen them. It looks about
  for at most 120 minutes a day; without that limit it is the **restless finder**. It reads the
  world's clock and truth, so it is "not inside the contract" (`LOG.md` E21): no brain can be
  given what it is given.
- **Untold finder** (`--told old`): the same animal, but if a rule of the world changes during the
  run (a food made harmful) it keeps believing the old rule. In a world where nothing changes it
  is the told finder, to the kilojoule (section 3.6).
- **The knower** (`pen/src/knower.rs`): a scripted animal told the whole world, including where
  everything is. In the runs used here it also passes over food that another animal is nearer
  to, which needs the place of every animal in the pen; the record calls that an **oracle**
  (`LOG.md` E14).
- **Grazer, thrifty grazer, idler, sleeper, random**: scripted floor animals, defined where they
  appear in section 4.
- **Builder**: a worker model that built and ran experiments for the lead. "Builder's numbers"
  means the lead did not rerun them unless said.

## The record

### 1. The body: what changes each minute and each act, and what kills

#### 1.1 Which body, and where its rules are

There have been two bodies. The **old body** (before 27 Nov) had "one energy store capped at
24,000 kJ, cold felt below a fixed 18 °C, a rest below basal rate ... food that turns to energy at
once, and water unrelated to food or heat" (`docs/BODY.md` section 1). The **present body** was
specified in `docs/BODY.md` (27 Nov) and built in commit 7b9626c on 27 Nov ("The new body: lean
and fat, basal rate, heat and cold, overheating, coat, day-length clock, gut and digestion, water,
starvation"). Its hunger reading was changed the same day (9a38873; `BODY.md` section 7, "Changed
27 Nov after the first run"). Tiredness was given a cost on 28 Nov (`LOG.md` E15 step 2b).

The energy, gut, water and heat rules are in `pen/src/body.rs`. Tiredness, damage, healing,
wetness and the death check are in `pen/src/world.rs` (the creature's minute, lines about 3095 to
3183). `docs/BODY-NUMBERS.md` (29 Nov) is the page of the body's numbers handed to the brain
builders; it says "Where this page and the code differ, the code wins".

#### 1.2 The founder's starting numbers

From `pen/src/body.rs` (seed body, `Body::new`) and `docs/BODY-NUMBERS.md`; the arithmetic is the
one those files give.

| Quantity | Value | Rule |
|---|---|---|
| Whole body (parts' weights) | 6.79 kg | sum of length x width x thickness x 1000 over seven parts |
| Full lean mass | 6.111 kg | 0.9 x 6.79 |
| `M_ref`, the mass most costs scale with | 6.79 kg | lean now / 0.9, worked again at the first minute of each day |
| Basal rate | 1,232 kJ a day (0.856 kJ a minute) | 293 x M_ref^0.75 |
| Heat lost per degree, at rest | 34.5 kJ a day per °C | 13.23 x M_ref^0.5 |
| Fat at birth | 22,519 kJ | 0.11 x full lean x 33,500 |
| Fat line | 6,142 kJ | 0.03 x full lean x 33,500 |
| Fat cap (most fat it may hold) | 163,775 kJ | 0.8 x full lean x 33,500 |
| Lean tissue above the death line | 9,778 kJ | (6.111 - 0.6 x 6.111) kg x 4,000 kJ/kg (`docs/CONTRACT.md` reading 0) |
| Gut room | 176.5 g of dry matter | 0.026 x M_ref |
| Body temperature | 38 °C | fixed |

#### 1.3 What one minute does (`Body::minute`, `pen/src/body.rs` lines 390 to 465)

The order inside one minute, as the code runs it:

1. **The gut empties a little.** The share 1/tau of the gut's dry matter, energy and water leaves
   it, where tau is the mean digestion time of what is inside, weighted by dry matter. The energy
   that leaves counts as "digested" this minute and the water lowers the water deficit. Digestion
   times are per food: fruit and berry 4 hours, nut kernel 8, grub 4, leaf 15, tuber 8, cap 6,
   comb 2 (`BODY.md` section 6; `pen/src/materials.rs`).
2. **Spending is worked out.** Activity `A = k x basal`, with `k = 1` resting, `2` for any act that
   is not moving, `3` for moving. A moving minute is further multiplied by (total mass + weight
   held) / M_ref and by an effort factor for tiredness. Heat needed is
   `H = C x (38 - local temperature)`, where `C` is the resting heat loss times the coat (0.68 to
   1), times 1.5 unless resting, times 1.5 if wet, times (1 - 0.12 x n) for n other animals
   resting within one cell (at most 3). Energy spent this minute is `max(A, min(H, 5 x basal))`
   divided by 1,440.
3. **Cold.** The cold reading is `(H - A) / basal`. If `H` passes 5 times basal, damage rises by
   0.5 a day for each basal rate of shortfall.
4. **Overheating.** If `A` is more than `4.3 x C x (38 - T)`, the surplus heat leaves as water,
   1 ml for each 2.43 kJ.
5. **The budget.** `net = digested - spent`.
   - If `net` is positive: lean tissue below full is rebuilt first, at most 1% of full lean a day,
     each gram costing 13 kJ; of what is left, 73% becomes fat and 27% is lost; fat above the cap
     is lost.
   - If `net` is negative: a share `p` comes from lean tissue at 4 kJ a gram and the rest from
     fat. `p = 0.06` while fat is above the fat line; below it `p = 1 - 0.94 x fat / fat line`, so
     the closer fat gets to nothing, the more of the shortfall is taken from lean.
6. **Water.** The water deficit rises by 0.21 ml per kJ spent less 0.03 ml per kJ (water made by
   burning fuel), plus any water lost to overheating, less water digested from food. It never
   goes below 0. A drink takes at most 0.2 L and never more than the deficit.
7. **Death by hunger or thirst** is checked last (section 1.7).

Constants as they stand in `pen/src/body.rs` (marks such as "[tune]" are the code's own: a tuned
number with no source).

| Constant | Code value | Meaning |
|---|---|---|
| `FAT_KJ_PER_KG` | 33,500 | kJ in a kg of fat |
| `LEAN_BURN_KJ_PER_KG` | 4,000 | kJ yielded by burning a kg of lean |
| `LEAN_BUILD_KJ_PER_KG` | 13,000 | kJ to build a kg of lean [tune] |
| `LEAN_REBUILD_DAY` | 0.01 | most lean rebuilt a day, share of full lean |
| `FAT_LAID` | 0.73 | share of a surplus that becomes fat |
| `FAT_CAP_SHARE` | 0.8 | fat cap, share of full lean (in kJ/33,500) |
| `P_LO`, `FAT_LINE_SHARE` | 0.06, 0.03 | lean share of a shortfall above the line; the line [tune] |
| `LEAN_DEATH` | 0.6 | dies of hunger below this share of full lean |
| `KLEIBER`, `C0_PER_ROOT_KG` | 293, 13.23 | basal rate and heat loss rules |
| `K_ACT`, `K_WET`, `HUDDLE` | 1.5, 1.5 [tune; no source read], 0.12 | heat loss multipliers |
| `COLD_CEILING`, `COLD_DAMAGE` | 5.0, 0.5 [tune] | heat-making stops at 5 x basal; damage per basal of shortfall a day |
| `C_MAX`, `PANT_KJ_PER_ML` | 4.3 [tune], 2.43 | most heat shed per degree; kJ shed per ml evaporated |
| `GUT_ROOM` | 0.026 | kg of dry matter per kg of M_ref |
| `WATER_PER_KJ`, `WATER_FROM_FUEL` | 0.21e-3, 0.03e-3 | litres per kJ spent, and made by burning |
| `WATER_NEED_SHARE`, `THIRST_DEATH`, `DRINK_MAX` | 0.10, 0.15, 0.2 | water reading's scale; thirst death line (share of M_ref, in litres); largest drink |
| `COVER_WARMTH` | 4.0 [tune] | local temperature is the air plus 4 x the cell's cover |
| `D_C`, `D_W`, `COAT_DROP`, `COAT_RATE`, `FAT_TARGET_RATE` | 720, 240, 0.32, 0.32/6, (0.33 - 0.11)/5 | the day-length clock, coat and fat target |

**The hunger reading** is `(fat target + basal - fat - energy in gut) / (4 x basal)`, held between 0
and 1 (`energy_need`). The fat target rises in autumn by the day-length clock. Under the present
world's "plain readings" a brain is not given this; it is given a **reserve** reading,
`(fat + energy in gut + lean above the death line x 4 kJ/g)` over a founder's value of the same
sum (`pen/src/boundary.rs`, `reserve_sum`, `readings2`). The judges' reports print "reserve" as
fat only, in kJ.

#### 1.4 What each day does

At the first minute of each day (`Body::new_day`): M_ref, basal rate and heat loss are worked
again from the lean mass now; the fat target moves toward its day-length value by at most 0.044
of full lean a day; the coat moves toward `1 - 0.32 x s` by at most 0.053 a day. Each part's
strength as a mover is reset to its full strength times lean now over full lean (`BODY.md`
section 7; ruled "strength is rescaled once a day", `BODY.md` section 10a).

#### 1.5 Readings kept outside `body.rs` (`pen/src/world.rs`)

| Reading | Per minute | Source |
|---|---|---|
| Tiredness, 0 to 1 | +1/960 each minute not resting; -1/360 each minute resting | world.rs lines 3141 to 3145 |
| Tiredness cost (present world, `--tired cost`) | strength of every part x (1 - 0.3 x tiredness); a moving minute's activity x (1 + 0.3 x tiredness) | world.rs `TIRED_COST`; off by default in code (`TIRED_OLD`) |
| Damage, 0 to 1 | rises by each hurt as it happens; heals 0.1 a day, continuously (`HEAL = 0.1 / 1440` a minute) | world.rs lines 14, 3115 to 3135 |
| Wetness | wet for 60 minutes after standing in water, or in rain on a cell with cover under 0.3 | world.rs `WET_TICKS`, `RAIN_COVER`, lines 3097 to 3102 |
| Loneliness | +1/720 a minute with no animal within sense range; -1/60 a minute with one within 6 cells. No effect on the body. Not a reading under "plain readings" | `pen/src/mind.rs` `ALONE_RISE_TICKS`; `docs/research/19-pen-ledger.md` section 3 |

Sources of damage in the present world: food harm per gram eaten (bitter pulp 0.001 a gram, rotten
pulp 0.0002, pale flesh 0.015, `pen/src/materials.rs`); the back-damage of a strike, (depth driven
back into the part / the part's thickness) x 0.05 (`pen/src/meet.rs` line 459, `hurt_share`
0.05); a guarded thing such as a hive hurting a part that reaches it with too short a reach
(`meet.rs` `guard_calc`); cold beyond 5 times basal; being struck by another animal; and, in a
world where a food is poisoned on purpose, 0.05 of the killing damage per ordinary bite of that
food (`world.rs` `HARM_BITE`).

#### 1.6 What each act costs (founder, at birth weight)

From `docs/BODY-NUMBERS.md` "What a minute costs" and `docs/research/19-pen-ledger.md` section 3.

| Act | Minutes | kJ a minute | Water lost a minute | Other effects |
|---|---|---|---|---|
| Rest | 10 | 0.856 | about 0.15 ml | tiredness falls; huddling cuts cold |
| Strike, push, grip, take in, let go | 1 | 1.712 | about 0.31 ml | a strike may hurt the striking part; a take-in of harmful food adds damage |
| Approach, go to, move on | 10 | 2.565, times (mass + load) / M_ref, times (1 + 0.3 x tiredness) | about 0.46 ml | up to 3 cells a minute; tiredness rises |
| Retreat | 5 | as moving | as moving | |
| Drink | 1 (a take-in of water) | 1.712 | lowers the deficit by up to 0.2 L | |

`research/19` (section 3) adds: at the midwinter fat target moving costs 1.197 times as much, and
at the fat cap 1.62 times. A gut kept full of one food yields at most, per day: fruit or berry
6,991 kJ; kernel 8,951; tuber 7,415; leaf 3,248; grub or hopper 19,808; comb 33,896.

#### 1.7 What kills

| Death | Line | Where checked |
|---|---|---|
| Hunger (reported as "energy" by the judges) | lean below 0.6 of full lean (3.667 kg for the founder) | `body.rs` line 459 |
| Thirst (reported as "water") | water deficit at or above 0.15 x M_ref litres (1.02 L for the founder; M_ref falls with lean, so a starving animal dies of thirst sooner) | `body.rs` line 461 |
| Damage | damage at or above 1.0 | `world.rs` line 3168 |

Cold has no death of its own; it kills only through damage, and `research/19` worked that the
damage needs air below -81 °C, "never in this pen" (old pen; world A uses the same season
temperatures, 12, 22, 10 and 2 °C, `world.rs` `SEASON_MEAN`, swinging 6 °C over the day).

How long the founder lasts with nothing coming in, worked minute by minute from `body.rs` by the
author of `research/19` (28 Nov, present body, 15 °C, dry):

| Fat at the start | Resting, with water | Old-mind low day | Old-mind high day |
|---|---|---|---|
| founder, 22,519 kJ | 27.7 days (fat line on day 14.1) | 18.4 | 12.6 |
| 43,537 kJ | 45.8 | 30.0 | 20.3 |
| 67,557 kJ | 67.4 | 43.1 | 28.7 |
| fat cap, 163,775 kJ | 158.3 | 90.1 | 57.0 |

"With no water and no food: 4.55 days resting, whatever the fat; moving all day 0.95 to 1.54
days" (`research/19` section 7).

#### 1.8 The body bench (measured)

`pen/out/bench.txt` (the program's `body` command, run after the 27 Nov build) runs a reference
animal of 5.4 kg lean (6 kg whole, not the founder) with no brain through fixed scripts. All 11
rows passed. Rows bearing on survival:

| Row | Script | Got |
|---|---|---|
| 4 | fasting at rest, 15 °C, water given | fat at the line on day 14; death by hunger on day 27; 45.6% of 5.994 kg lost |
| 5 | no water, no food, at rest, 15 °C | death by thirst on day 5 |
| 6 | no water, moving 12 h a day | death by thirst on day 3 |
| 9 | 15-day winter, no food, 6 h moving a day, starting at 25% fat | mean spending 1,758 kJ a day; alive at 17.5% fat |

#### 1.9 Where documents and code differ

| Point | Document | Code |
|---|---|---|
| Cost of a moving minute | `BODY.md` section 5: `3 x basal x (mass + held) / M_ref` | also times (1 + 0.3 x tiredness) when tiredness costs (`body.rs` `MinuteIn.effort`, `world.rs` line 3106); given in `BODY-NUMBERS.md` and `LOG.md` E15, not in `BODY.md` |
| Tiredness | `BODY.md` section 3: "Tired, alone and damage keep today's rules"; `research/19` (28 Nov): tiredness "changes nothing in the body; it is only a need" | since E15, under `--tired cost`, it takes up to 0.3 off strength and adds up to 0.3 to moving; off by default |
| What "mass" is | `BODY-NUMBERS.md`: basal rate "293 x mass^0.75", gut room "0.026 x mass = 0.1765 kg" | both use M_ref = lean now / 0.9, not the whole mass; fat does not enlarge the gut, and losing lean shrinks it |
| Worked figures in `BODY.md` | 1,123 kJ a day basal, gut 156 g | those are the 5.4 kg reference animal; the founder is 1,232 kJ and 176.5 g |
| Reserve reading | `world.rs` comment on `Readings`: (fat + gut energy) / 22,519 | under contract 2, `boundary.rs` `readings2` adds lean above the death line and divides by the founder's same sum (`CONTRACT.md` reading 0 agrees with the code) |
| Winter food (old pen) | `BODY.md` section 10a: "Winter offers no food on this land" | tubers regrow all year (`research/19` item 7: "Doc and code disagree") |

No difference was found between `BODY.md` and `body.rs` in any formula or constant of the energy,
gut, water or heat rules; `BODY.md` section 10a says the same of an independent review of the
first build.

### 2. Energy budgets for a year: every place one was worked or measured

#### 2.1 Worked by hand or estimated, in date order

| Date | Body | World | Where | The sums as written |
|---|---|---|---|---|
| 26 Nov | old | old pen, 60-day year | `BODY.md` section 1 | "lying still cost 1,750 kJ a day against a store of 12,500" (measured) |
| 27 Nov | old | a 6 kg animal, 15-day winter | `research/12` section 3.7 | sheltered, winter-coated at 2 °C about 1.4 MJ a day; "A 15-day fast at that rate needs 21 MJ"; "Our cap of 24,000 kJ ... covers about 17 days at 1.4 MJ/d but only 8 days at field rate" |
| 28 Nov | present | old pen, 60-day year | `research/19` section 5 (E5) | demand resting 1,232 kJ a day; old mind 1,887 to 2,800; winter regrowth "1,120 kJ per animal per day against 1,232 resting"; "Over the whole year the regrowth ceiling is 8,553 kJ per animal-day, about 3 to 7 times demand" (supply worked per 10-day block for 12 animals; no animal eating) |
| 28 Nov | present | world A, on paper before it was built | `HAND-DAY.md` sections 1 to 6 | rest 1,232 a day; "Energy to death with no food about 32,300 kJ (fat, then lean): 26 to 28 days resting"; open food 12,560 kJ a day for the ground, guarded 18,850 in the growing seasons and 4,700 in the hard season; knower spends 1,300 to 1,450 a day, reserve at day 110 60,000 to 125,000; "Hard season: 390 a day in, about 1,280 out, 50 days: needs about 42,000 kJ beyond what it eats" |
| 28 Nov | present | world A | `LOG.md` E10 prediction | the grazer can "eat about 2,800 kJ a day for 110 days and lay down some 70,000 kJ" (measured afterwards: its reserve rose "only from 22,500 to about 38,000 kJ") |
| 28 Nov | present | world A | `LOG.md` E14 result | 70,700 kJ at day 110 "is more than a resting animal spends in a 50-day hard season (about 61,600)" (1,232 x 50) |
| 28 Nov | present | world A | `LOG.md` "Review four" and `research/23` C1 | "A body may hold 163,775 kJ of fat: 133 days of rest against a 50-day hard season" |
| 28 Nov | present | world A, fat limit 0.2 | `LOG.md` E18 prediction | limit 40,900 kJ, "about 33 days of rest"; "the ground's hard-season guarded food is 4,700 kJ a day against about 2,900 needed" |
| 29 Nov | present | world A, contract 2 | `research/24` section 5 (review five), accepted in `LOG.md` | the finder's hard-season day: 1,293 minutes resting, 11 handling, 136 moving; 280 kJ taken in; fat falling 1,263 kJ a day; "a day of lying still 1,289 kJ"; "The finder spends about 254 kJ to find 280"; "Lying still costs about 1,290 kJ a day, 64,500 for the season"; "Today the finder's net is about 26 kJ a day" |
| 29 Nov | present | world A | `LOG.md` E23 prediction | "Lying still for 50 days costs about 64,500 kJ; a body has 9,778 kJ of lean above the death line, so it needs about 55,000 kJ of fat on day 110" |
| 29 Nov | present | world A | `LOG.md` E26 prediction | "Resting costs about 1,250 kJ a day with the walks to water" |
| 30 Nov | present | present world | `LOG.md` E41 prediction | "the told finder about 105,000; lying still through the season needs about 55,000" |

Searched and not found: any line copied from Work OS into `LOG.md` with a year budget (searched
`docs/` for "Work OS", "budget", "full year", "whole year"); a section 12 of `BODY.md` with a year
budget (section 12 of `BODY.md` is the measured run of the changed hunger reading in the old
60-day pen, 2.2 below).

`HANDOVER.md` (25 Nov), assumption 6: "No budget was worked by hand. Every expectation was a guess
about a population. Nobody wrote one body's income and costs for one day on paper and checked the
program against it." `HAND-DAY.md` (28 Nov) was the answer to that, for one day and the hard
season, before world A was built.

#### 2.2 Measured over a year, old pen (60-day year), for context

`BODY.md` section 10a and 12, 12 table minds (the "old mind"), seeds 1 to 5:

| Body | Alive at winter's end, of 60 | Other measured |
|---|---|---|
| old body | 2 | (section 10a, "the old body 2") |
| present body, first build | 13 | summer day's spending 1,805 kJ; cold 16 to 19 kJ a day |
| present body, changed hunger reading (21eb808) | 47; 28 after spring | summer eating 2,269 kJ a day; moving 1,815 kJ a day in autumn against 918 in summer; fat fell from summer to autumn on 5 of 5 seeds |

#### 2.3 Measured over a year, present body and present world: the told finder's account

The judge prints, for each world, intake and minutes per animal-day and the mean fat of the living
in 20-day blocks. File `agent-aba924272caee25ec/pen/out/e32/none-asis-11.txt` (branch
`pen-a2-six`, experiment E32, eight told finders, present world, 320 days; builder's run, read
for this dossier). World 11, first year:

| Days | kJ eaten a day | Minutes resting / handling / moving | Fat at block's end, kJ |
|---|---|---|---|
| 1-20 | 2,489 | 1,237 / 43 / 160 | 32,760 |
| 21-40 | 2,238 | 1,249 / 35 / 156 | 39,230 |
| 41-60 | 2,384 | 1,247 / 39 / 154 | 47,806 |
| 61-80 | 2,477 | 1,252 / 39 / 149 | 57,544 |
| 81-100 | 3,506 | 1,255 / 60 / 125 | 84,189 |
| 101-120 | 1,923 | 1,284 / 32 / 124 | 86,110 |
| 121-140 | 232 | 1,293 / 11 / 136 | 62,132 |
| 141-160 | 171 | 1,299 / 8 / 134 | 38,943 |

The second year repeats the pattern (d281-300: 223 kJ a day; d301-320: 186; fat 36,492 at day
320). Worlds 12, 13 and 14 in the same file differ by under 15% in every intake figure.

Worked out here from the table: food eaten per animal in world 11's first year is
(2,489 + 2,238 + 2,384 + 2,477 + 3,506 + 1,923 + 232 + 171) x 20 = 308,400 kJ, a mean of 1,928 kJ
a day. In days 121 to 160 it ate (232 + 171) x 20 = 8,060 kJ in 40 days while its fat fell by
86,110 - 38,943 = 47,167 kJ. The judge does not print spending in kJ, so a spending side of the
year is not in the file.

A second account, for six told finders (not eight), world 11, two years, without shape dealt:
`agent-a2b84d7d1eec6c047/pen/out/e24/books-patient6-11.txt` (E24, builder's run). It gives intake
by food per block (hard-season blocks: 250 and 216 kJ a day, from stand fruit and tubers only) and
the pen's food books per season summed over both years, in kJ:

| Season | Grown | Eaten by the six | The file's own "check" column |
|---|---|---|---|
| spring | 1,239,981 | 1,220,671 | 8,966.4 |
| summer | 1,502,086 | 1,388,986 | 7,689.8 |
| autumn | 1,806,720 | 1,710,407 | 13,991.3 |
| hard season | 142,331 | 202,004 | -33,985.9 |

The file says the check column is "0 when the books close"; it is not 0 here and the record does
not say why. In the hard season the only food that grew was stand fruit (75,195) and tubers
(67,136).

#### 2.4 What does not exist

No full-year energy budget, income against costs summed over 160 days, has been worked by hand
for the present body in the present world. The pieces that exist are: the body's costs per minute
(section 1); the paper day and hard season of `HAND-DAY.md`, written before world A was built and
corrected after E11 for the grazer only; the hard-season sums of review five and E23 (lying still
costs about 1,290 kJ a day, 64,500 for the season, so about 55,000 kJ of fat is needed on day 110);
and the measured intake and fat of the told finder by 20-day block (2.3), which has no spending
column in kJ.

### 3. Animals that are told: can they live to day 160 and beyond?

#### 3.1 Which told animals exist

- **The told finder** is the animal the brief means. It is told what everything is, not where it
  is.
- **The knower** is told everything including where things are, and in these runs also yields to
  nearer animals (an oracle).
- **`docs/HAND-DAY.md` is not a played day.** It is a day and a year worked on paper (28 Nov),
  with paper predictions; its knower prediction was "12 alive at day 160" with reserve at day 110
  between 60,000 and 125,000 kJ.

#### 3.2 The told finder, eight to a world, present world

Three runs give the same numbers to the kilojoule: E25 (`agent-a2b84d7d1eec6c047/pen/out/e25/
patient8-*.txt`, 29 Nov, branch `pen-a2-floor`), E32 (`agent-aba924272caee25ec/pen/out/e32/
none-asis-*.txt`, 29 Nov, branch `pen-a2-six`) and the unchanged-world runs of E40
(`agent-a280fea6aee304dd0/pen/out/e40/finder-s1-none-*.txt`, 29 Nov, branch `pen-a2-seven`,
160 days; the code of E40 is merged into `pen-a2`). All are builder's runs; the lead reran the
fingerprints and checks for E26 to E40, not these figures.

Alive (of 8) and mean fat of the living (kJ) at each mark, per world. No animal died in any of the
12 worlds; alive is 8 at every mark from day 40 to day 320 (E32 marks 40, 75, 110, 160, 200, 235,
270, 320).

| World | Fruit size factor | Fat d40 | d75 | d110 | d160 | d200 | d235 | d270 | d320 |
|---|---|---|---|---|---|---|---|---|---|
| 11 | 0.829 | 39,230 | 52,119 | 96,930 | 38,943 | 44,656 | 50,307 | 93,884 | 36,492 |
| 12 | 0.747 | 39,896 | 52,289 | 94,687 | 37,388 | 42,599 | 51,183 | 93,585 | 36,697 |
| 13 | 1.217 | 42,880 | 59,470 | 104,894 | 48,435 | 57,592 | 68,640 | 112,642 | 54,896 |
| 14 | 1.150 | 44,016 | 60,372 | 108,037 | 50,614 | 60,906 | 72,215 | 117,669 | 60,010 |
| 21 | 0.706 | 37,191 | 47,784 | 88,082 | 31,202 | 36,351 | 42,126 | 81,980 | 25,159 |
| 22 | 1.346 | 43,910 | 60,396 | 106,527 | 50,089 | 55,975 | 64,911 | 109,414 | 53,440 |
| 23 | 0.932 | 40,414 | 53,787 | 97,752 | 40,782 | 49,151 | 57,840 | 100,653 | 43,631 |
| 24 | 0.993 | 44,227 | 58,271 | 103,246 | 45,626 | 54,558 | 62,868 | 106,118 | 47,439 |
| 31 | 1.076 | 44,131 | 61,625 | 106,216 | 48,965 | 58,535 | 69,402 | 113,470 | 55,459 |
| 32 | 1.381 | 43,137 | 56,612 | 100,435 | 41,283 | 48,506 | 57,058 | 100,929 | 41,931 |
| 33 | 0.784 | 38,593 | 50,498 | 90,359 | 30,662 | 34,876 | 38,728 | 78,285 | 18,241 |
| 34 | 1.165 | 44,511 | 60,046 | 103,865 | 47,541 | 57,246 | 68,510 | 113,107 | 55,771 |

Totals: 96 of 96 alive at days 40, 110, 160 and 320. Cause of death: none. (Fruit size factor from
the E25 files: how large this world's fruit kind was dealt.)

**The hard season's cost, measured** (worked out here: fat at day 110 minus fat at day 160, per
world, from the table above): 57,987; 57,299; 56,459; 57,423; 56,880; 56,438; 56,970; 57,620;
57,251; 59,152; 59,697; 56,324 kJ. Range 56,324 to 59,697. The second hard season (day 270 minus
day 320) costs 55,974 to 60,044. These are mean figures per world; the files give no figure for
the poorest single animal.

**The margin in the record's terms:**

| Measure | Value | Source |
|---|---|---|
| Alive at day 160 | 96 of 96 | E32 |
| Fat at day 110 against the hard season's measured cost | 88,082 to 108,037 against 56,324 to 59,697 | table above |
| Fat left at day 160 (world means) | 30,662 (world 33) to 50,614 (world 14) kJ; plus 9,778 kJ of lean above the death line each | table above; `CONTRACT.md` |
| The same in days of lying still at 1,290 kJ a day (worked out here) | 30,662 / 1,290 = 23.8 days to 50,614 / 1,290 = 39.2 days | review five's rate |
| Lowest fat at day 320 | 18,241 kJ (world 33) | E32 |

#### 3.3 Other measurements of the told finder in the present world

| Run | Worlds | Animals | Result | Source |
|---|---|---|---|---|
| E26 admission | 11 to 14, 21 to 24, 31 to 44 (22 worlds, of which 41 to 44 are held back) | 8 | patient finders 8 of 8 alive at day 160 and at day 320 in all 22 worlds (176 of 176); fat not printed | `agent-a2b84d7d1eec6c047/pen/out/e26/admit8-*.txt` |
| E26 admission at six | the same 22 | 6 | 6 of 6 at days 160 and 320 everywhere | `e26/admit6-*.txt` |
| E24/E25 at six | 11 to 14, 21 to 24, 31 to 34 | 6 | 6 of 6 at 320 everywhere; fat at day 110 137,007 to 163,164, at day 160 79,670 to 105,822, at day 320 98,847 to 106,272 | `e25/patient6-*.txt` |
| Review six (outside reviewer) | 41 to 44 | 8 | "8 of 8 throughout; fat at day 110: 108,305; 106,492; 103,996; 105,021; at day 320: 64,517; 60,876; 52,970; 57,158" | `research/25-review-six.md`, file list |
| Review six | 2, 9, 19, 58 (the worlds with the smallest fruit) | 8 | "8 of 8; fat at day 110: 86,713 to 88,674; at day 320: 13,324; 21,223; 23,883; 20,730" | same |
| Agent A's reference | 1 to 4, 30 days only | 8 | 32 of 32 alive at day 30; fat 12,096 to 29,930. This is the restless finder (no look limit in the run's header) | `agent-a5781f3f600cdd615/pen/out/a/ref-finder.txt` |

#### 3.4 Twelve to a world: the told finder does not live

| Run | Worlds | Alive at day 110 | Alive at day 160 | Source |
|---|---|---|---|---|
| E24, present world but shape not dealt | 11 to 14, 21 to 24, 31 to 34 | 144 of 144, fat 23,991 to 38,358 | 9 of 144; 8 of 144 at day 320. All deaths hunger, days 132 to 161 | `agent-a2b84d7d1eec6c047/pen/out/e24/patient12-*.txt` |
| Review five (outside reviewer), contract 2 without supply held | 31 to 34 | all, fat 16,460 to 68,353 | "12, 5, 2 and 0 of 12" | `research/24-review-five.md` section 6 |

#### 3.5 The knower (oracle) in nearly the present world

E24 files (`agent-a2b84d7d1eec6c047/pen/out/e24/knower6-*.txt`, `knower12-*.txt`; present flags
except shape dealt; builder's runs):

| Animals | Alive at day 110 / 160 / 320 | Fat at day 160 | Fat at day 320 |
|---|---|---|---|
| 6 a world, 12 worlds | 72 / 72 / 72 of 72 | 118,526 to 126,182 | 116,303 to 124,821 |
| 12 a world, 12 worlds | 144 / 144 / 131 of 144 | 8,882 to 32,616 | 1,638 to 35,166; 13 deaths, all hunger, days 308 to 320 |

Agent A reports that the "told knower on worlds 1 to 4 eats 2155 to 2953 kJ a day" and keeps all 32
alive for 30 days (`27-agent-a-log.md`; builder's report).

#### 3.6 Told animals in worlds where a food is poisoned

The exam's learning item poisons one food partway through a run. These are told animals in a
changed present world.

| Run | Change | Animal | Alive | Source |
|---|---|---|---|---|
| E40 (change on day 45, bite 0.05) | drawn food made harmful, 3 draws x 12 worlds | told finder (told the new rule) | at day 160: 63, 56 and 64 of 96 by draw; whole worlds of 8 die where the staple food was poisoned, all of hunger, days 130 to 160 | `agent-a280fea6aee304dd0/pen/out/e40/finder-s*-harm-*.txt`; `LOG.md` E40 |
| E40 | the same | untold finder | 0 of 96 at day 160; dead of damage by day 47 or 48 (staple) and 55 to 65 (grub or hopper flesh) | same; `LOG.md` E40 |
| E32 (change on day 200) | sweet pulp made harmful | told finder | 96 of 96 at day 270; 1 of 96 at day 320; 95 deaths by hunger, days 284 to 320 | `agent-aba924272caee25ec/pen/out/e32/harm-asis-*.txt` |
| E32b (change on day 200) | the same | untold finder | 96 of 96 at day 200, 0 at day 235: "all eight dead by day 202 to 204 in every world" | `e32b/harm-asis-11.txt`; `LOG.md` E32b |

In a world where nothing changes, the untold finder's run equals the told finder's to the
kilojoule (`e32b/none-asis-old-11.txt` against `e32/none-asis-11.txt`).

Other told variants in the unchanged present world (E40, 160 days, 12 worlds; each is the told
finder with one rule added): the learning finders (learner, slow, wide) 96 of 96 at day 160, same
fat as the told finder; the finder that rests while hurt, 96 of 96; the **staple-guesser** (a
told finder that, once hurt by any food, leaves the most common look in view), 94 of 96 at day 110
and 85 of 96 at day 160, deaths by hunger on days 55 to 160 (`e40/finder-majority-s1-none-*.txt`).

#### 3.7 Has a told animal been measured through a whole year?

Yes. The told finder has been measured to day 320 (two full years) in the present world: 96 of 96
alive at day 320 on 12 worlds (E32, E25), 176 of 176 on 22 worlds (E26, alive counts only), and 32
of 32 on the reviewer's worlds 2, 9, 19, 58, 41 to 44, at eight to a world. At six to a world, all
alive at day 320 in 22 worlds. At twelve to a world, 8 of 144 alive at day 320. The knower at six:
72 of 72 at day 320; at twelve, 131 of 144. Nothing has been run past day 320.

#### 3.8 E41: the rerun that was cut off

E41 (`LOG.md` last section, 30 Nov) was to run a told finder that never grips, strikes, pushes or
lifts (`finder-open`) against the told finder, worlds 1 to 12, eight animals, 320 days. Its
prediction: "fat at day 110 between 40,000 and 70,000 kJ a head (the told finder about 105,000;
lying still through the season needs about 55,000); alive at day 160, 30 to 60 of 96 (told finder
about 80); alive at day 320, 15 to 45."

What is on disk (`agent-a34f66f5a8145e7af/pen/out/e41/`, branch `pen-a2-open`, commits c3a6801
and 7cfe9ac): `finder-open.stdout` and `finder.stdout`, both 0 bytes; no `.txt` result file for
either; `walls.txt` holds one line, "finder-open wall 131 s"; the builder's note
`docs/research/30-e41-open-food.md` says "Running at the time of writing; results pending." There
are no numbers from E41.

Earlier runs that cover its told-finder half: none on worlds 1 to 12 as a set. Worlds 2 and 9 were
run by review six (8 of 8 at day 320, fat 13,324 and 21,223). Worlds 1 to 4 were run by Agent A
for 30 days only, with the restless finder. The present-world runs of 3.2 and 3.3 cover 26 other
worlds. Its `finder-open` half has never been run anywhere, and the program on `pen-a2` does not
contain `finder-open` (it was added on `pen-a2-open`).

The E41 prediction's figure "told finder about 80" of 96 alive at day 160 does not match any
measured told-finder run in the present world; every such run at eight to a world has all alive
at day 160. Its "about 105,000" at day 110 lies within the measured 88,082 to 108,037.

#### 3.9 Earlier worlds, for context (not the present world)

| Experiment (date) | World | Told animal | Alive at day 160 | Fat at day 160 | Source |
|---|---|---|---|---|---|
| E12 (28 Nov) | world A, act only on 8 nearest things | 12 knowers | 0.4 of 12 (mean of 10 worlds) | | `LOG.md` E12 |
| E13 (28 Nov) | world A, reach on, knower yields (oracle) | 12 knowers | 12 of 12 in 10 worlds | 20,700 | `LOG.md` E13 (withdrawn as an oracle result) |
| E14 (28 Nov) | world A, old list order | 4 / 6 / 8 / 12 finders (restless) | 4 / 6 / 0 / 0 | 61,600 / 30,300 | `LOG.md` E14 |
| E15 (28 Nov) | the same, looking limited | 6 / 8 / 12 patient finders | 6 / 8 / 0; at day 320 6 / 7.25 / 0 | 82,100 / 28,500 | `LOG.md` E15 |
| E22 (29 Nov) | contract 2, sizes and ground dealt | 6 / 8 patient finders | 6 / 8 (worlds 11-14), 6 / 8 (21-24); at day 320 6 / 8 and 6 / 6.25 | fat at 320: 104k / 59k, 98k / 50k | `LOG.md` E22 |
| E22 | the same, fat limit 0.2 | 6 patient finders | 1, then 0.75 | | `LOG.md` E22 |

### 4. The pure rester, the random actor and the other floor animals

#### 4.1 The pure rester

The program has a mind called `still` that always rests and never drinks or eats
(`pen/src/brains.rs`; described in `pen/src/e29.rs` as "always rest, never drink").

| Measurement | Result | Source |
|---|---|---|
| `still`, present world (exam flags, shape dealt), worlds 11 to 14, 21 to 24, 31 to 34, 8 a world (96 animals) | all died of thirst between minute 6,356 and 6,558: day 4.41 to 4.55 | `agent-aba924272caee25ec/pen/out/e29/probe-*.txt` (E29, builder's run); `LOG.md` E29: "An animal that never drinks dies on day 4.4 to 4.6" |
| The body alone, resting, no water, no food | 4.55 days, whatever the fat | `research/19` section 7 (worked minute by minute from `body.rs`) |
| The body alone, resting with water, no food, founder | 27.7 days (starving) | `research/19` section 7 |
| Body bench row 4, reference 6 kg animal, water given | death by hunger on day 27 | `pen/out/bench.txt` |

An animal that rests and drinks but never eats, inside a world, has never been measured; no such
mind exists in the program (the `idler` below eats and drinks).

#### 4.2 The random actor

The program's `random` mind picks acts at random.

| Run | Result | Source |
|---|---|---|
| E22 (29 Nov): present world without supply held and shape dealt, worlds 11 to 14 and 21 to 24, 6 a world (48 animals) | 0 alive at day 110; deaths days 1 to 3: 32 by damage (largest source "strike", its own strikes) and 16 by thirst; share of animal-days lived 0.008 to 0.013 | `agent-acf5103d36a9a52e5/pen/out/e22/r6-s11.txt`, `r6-s21.txt` |
| E17 (28 Nov): world A, every setting then on, 12 a world, worlds 11 to 14 | "0 (all dead by day 4)" | `LOG.md` E17 |
| E10, E11, E13 (28 Nov): world A in its earlier forms, worlds 11 to 20 | 0 alive at day 40 | `LOG.md` E10, E11, E13 |
| E9 (28 Nov): old pen, present body, worlds 11 to 20 | 0 alive at day 60; dies of "its own strikes, within 4 days" | `LOG.md` E9 |

The random actor has not been run with exactly the present flags (supply held and shape dealt
on); the nearest is E22.

#### 4.3 The other floor animals and the meaning of "floor"

"Floor" is used in two senses in `LOG.md`. In E9 it means the simple scripted animals against
which a brain is read. In E32 and E32b it means the noise level of the learning item (0.34, then
5.6 harmful take-ins per animal), which is not a survival figure.

| Animal (what it does) | World | Alive | Deaths | Source |
|---|---|---|---|---|
| Idler (stays near its birthplace, eats harmless food in reach, walks to water when thirsty) | E22 flags, 6 a world, 8 worlds | 0 of 48 at day 110 | hunger, days 28 to 63 | `pen/out/e22/i6-*.txt` |
| Grazer (walks to the nearest harmless food it can eat as it is, drinks, rests at night; never handles) | E24 flags, 6 a world, 12 worlds | 64 of 72 at day 110, 0 at day 160 | hunger, mostly days 119 to 135 | `e24/grazer6-*.txt` |
| Sleeper, mended (grazes, then lies still from the first day of the hard season, walking to water when thirsty) | present world, 6 and 8 a world, 12 worlds | none alive at day 160 | at six "days 125 to 132 where fruit drew small ... and days 139 to 156 where it drew large"; at eight all dead by day 141 | `LOG.md` E26 |
| Restless finder (told, no look limit) | E24 flags, 8 a world, 12 worlds | 96 of 96 at day 110; 10 of 96 at day 160 | hunger, days 143 to 161 | `e24/restless8-*.txt` |
| Untold finder | unchanged world | as the told finder (3.6) | | |
| Staple-guesser | unchanged present world | 85 of 96 at day 160 | hunger | 3.6 |
| Table animal two (works from what a brain may be given, no learning) | present world, 8 a world, 12 worlds | none at day 160; at day 110 3, 3, 4, 3, 3, 3 and 1 of 8 in the seven worlds where it found water | hunger and thirst | `LOG.md` E30 |
| Agent B's brain, body numbers only, unselected | present world, 12 worlds | 6 of 96 at day 40, 0 at day 160; "Half die of thirst by day 4, half of hunger about day 16" | | `LOG.md` "First results from both brains" |

#### 4.4 Why no run was made for this document

The brief allowed short runs only if items 3 or 4 had no measured answer in the record. Both have
one: the told finder to day 320 in the present world (3.2), the `still` mind in the present world
(4.1) and the random mind in nearly the present world (4.2). A told-finder run on worlds 1 to 12
(E41's worlds) would be new evidence but is not missing from the answer, so it was not made; it
is listed under **Not known**.

## Reading

This part is the writer's reading of the record above, not part of the record.

1. **On the owner's question, the record says the world can be lived through by an animal that
   knows what everything is, at eight to a world.** In every present-world run at eight, every
   told finder lived through the first hard season and the second (96 of 96 on 12 worlds, 176 of
   176 on 22). The poorest world's animals ended the first hard season with about 30,700 kJ of fat
   on average, roughly 24 days of lying still in hand. So the owner's test, as phrased, is passed:
   the world is not the problem for a told animal at this density.
2. **But the pass depends on how many share the ground, and it is not wide.** At twelve to a world
   the same animal starves in the hard season (9 of 144 alive at day 160). At eight the margin in
   the poorest world is about half the season's cost; in the worlds with the smallest fruit the
   reviewer found 13,000 to 24,000 kJ left at day 320. The density of eight was chosen because the
   scale tells tools apart there (`LOG.md` E24 to E26), not from a budget.
3. **The told finder lives by one strategy only: bank about 100,000 kJ by day 110, then rest.** Its
   hard season is a fast: it eats about 200 kJ a day, rests about 1,295 minutes a day and loses
   about 57,000 kJ of fat. Review five's sum (it spends about 254 kJ looking to find 280) means
   nothing it does in the hard season matters. What it needs is the rich autumn food behind two
   or three acts (kernels struck with a held stone or stick, tubers, grubs, tree fruit struck
   down); `LOG.md` E41 notes that "every animal that has lived through the hard season used the
   told finder's full set of acts". Whether an animal limited to one-act foods can live is exactly
   what E41 was to measure, and it has no numbers.
4. **A told animal can be killed by the world when a staple food turns harmful.** In E40, where the
   staple was poisoned on day 45, whole worlds of told finders, which know the new rule at once,
   starved in the hard season. That is the world's thin margin showing again: lose the staple and
   no amount of knowing saves the year.
5. **The full-year budget the owner's question asks for does not exist as a sum on paper for the
   present body and world.** The nearest are a paper hard season (`HAND-DAY.md`, written before
   world A existed), review five's hard-season sum, and the told finder's measured intake and fat
   by 20-day block. The measured account answers the survival question directly; a hand budget
   would say why the margin is what it is and how it moves with density and fruit size.
6. **On the floor:** an animal that only rests dies of thirst in four and a half days; an animal
   that acts at random hurts itself to death or dies of thirst within three. Neither has ever
   come near the hard season. Every scripted animal that does not handle food (idler, grazer,
   sleeper) dies before or during the first hard season.
7. **One inconsistency in the record:** E41's prediction gives the told finder "about 80" of 96
   alive at day 160, while every measured run at eight has 96 of 96. The record does not say where
   80 came from; worlds 1 to 12 have not been run as a set, and two of them (2 and 9) are among
   the poorest worlds known.

## Not known

| Question | What would answer it |
|---|---|
| A full-year energy budget worked by hand for the present body and world (income, spending by kind, fat laid and lost, per season) | A paper sum of one founder's 160 days at eight to a world, then checked against the told finder's 20-day blocks; or a judge report that prints spending in kJ by block |
| The told finder on worlds 1 to 12 (E41's worlds) for 320 days | `target/release/fickle-pen.exe judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on --look-limit 120 --threads 4 --mind finder --seeds 1..12 --days 320 --out <file>` (about 4 minutes on four threads, judging from the E24 wall times) |
| E41's open-only told finder (`finder-open`), alive and fat at days 110, 160, 320 | rerun E41's script on branch `pen-a2-open` |
| The poorest single told finder's fat at day 160 and 320 (the files give means per world) | a per-animal fat line in the judge's output, or the act log |
| The told finder at densities between 8 and 12 (where the margin closes) | the same judge command with `--animals 9`, `10`, `11` |
| A rester that drinks but never eats, inside the world | no such mind exists; it would have to be written |
| The random actor with exactly the present flags | `judge` with the present flags and `--mind random --animals 8 --days 10` |
| The told finder past day 320 | the same judge command with `--days 480` or more |
| Why the season "check" column in the E24 food books is not zero | reading `knower_books.rs` against that file |
| The knower with shape dealt (the present world exactly) | `admit --tool knower --animals 8 --seeds <set> --days 320 --shape dealt --supply held` |
