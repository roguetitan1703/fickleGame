# E5: a ledger of the big pen, from the code alone (28 Nov 2026)

Read-only audit of the worktree `agent-acf5103d36a9a52e5` (branch pen-a2, with its uncommitted changes).
Nothing was built or run except arithmetic. File:line refers to `pen/src/` unless a doc is named.
"Typical animal" = a founder: parts weigh 6.79 kg (body.rs:51-63), full lean 6.111 kg (world.rs:1239),
M_ref 6.79, basal rate B = 293 x 6.79^0.75 = 1,232.5 kJ/day (body.rs:233-237), heat loss C0 = 34.47 kJ/day/degC,
fat at start 22,519 kJ (body.rs:216), gut room 176.5 g dry (body.rs:243-245).

The pen T2 uses: 96 x 96 cells, 12 animals, 60-day year, start day 15 (variant 0, first day of summer), 0 (v1)
or 22 (v2) (situations.rs:1103-1108). Year days: spring 0-14, summer 15-29, autumn 30-44, winter 45-59
(world.rs:94-96). Ten-day blocks below are run days of variant 0 unless stated:

| Block | Run days | Year days | Season(s) |
|---|---|---|---|
| 1 | 0-9 | 15-24 | summer |
| 2 | 10-19 | 25-34 | summer 5 d, autumn 5 d |
| 3 | 20-29 | 35-44 | autumn |
| 4 | 30-39 | 45-54 | winter (midwinter = run day 37) |
| 5 | 40-49 | 55-59, 0-4 | winter 5 d, spring 5 d |
| 6 | 50-59 | 5-14 | spring |

Time: one tick is one minute (world.rs:12). Walking: 3 cells a minute, diagonal steps count as one
(world.rs:1610-1638); an approach stops within 1 cell of its target (world.rs:1748). Every handling act
(strike, push, grip, take in, release) takes 1 minute (world.rs:1801-1813; mind.rs:1321-1326;
boundary.rs:433-440). Acts can only target a thing within 1 cell (mind.rs:907, 913). A walk of 20 cells
is 19 steps = 7 minutes.

## 1. Foods

### 1a. Per helping (materials.rs:107-124, 155-163; sizes world.rs:581-659; eating meet.rs:508-515)

Energy = fresh kg x (1 - water share) x 1000 x kJ per dry g. Water = fresh kg x water share.
Harm = harm per fresh g x grams, done at the moment of eating (meet.rs:515). No pen food carries later
harm (materials.rs:15-18, 67-74).

| Food (thing, material) | Fresh g | Dry g | kJ | Water L | Harm (damage) | Digestion tau | Seasons it grows |
|---|---|---|---|---|---|---|---|
| fruit (sweet pulp) | 100 | 27.0 | 178.2 | 0.073 | 0 | 240 min | spring-autumn (world.rs:51) |
| rotten fruit (rotten pulp) | 100 | 27.0 | 59.4 | 0.073 | 0.020 | 240 | sweet pulp on the ground 1,440 min (materials.rs:143) |
| berry (bitter pulp) | 50 | 13.5 | 89.1 | 0.0365 | 0.050 | 240 | summer (world.rs:52) |
| nut kernel (inside a nut) | 50 | 45.0 | 760.5 | 0.005 | 0 | 480 | autumn (world.rs:53) |
| grub (grub flesh) | 30 | 10.2 | 190.7 | 0.0198 | 0 | 240 | regrows spring-autumn (world.rs:54) |
| hopper (hopper flesh) | 15 | 5.1 | 95.4 | 0.0099 | 0 | 240 | spring-autumn (world.rs:67) |
| cap (pale flesh) | 20 | 2.0 | 20.0 | 0.018 | 0.300 | 360 | autumn (world.rs:55) |
| leaf | 5 | 1.65 | 19.0 | 0.0034 | 0 | 900 | autumn (world.rs:58-59) |
| tuber (inside a tuft) | 80 | 20.0 | 280.0 | 0.060 | 0 | 480 | all year (world.rs:1448-1462, no season test) |
| comb (inside a hive) | 100 | 80.0 | 1,280.0 | 0.020 | 0 | 120 | hive regrows in summer only (world.rs:77, 1463) |

Not food (pass out unchanged, meet.rs:503): nut case, tough stalk, comb wall, leaf mould, stone, wood,
bark, flesh. A thing with contents (whole nut, tuft, hive) also passes out unchanged (meet.rs:503).
The table matches docs/BODY.md section 6 row for row.

### 1b. How many there are, and how they come back

Counts at the start of each block in a pen where nothing is eaten or moved (my simulation of
world.rs:1294-1345, 1363-1475, 1478-1509, 1519-1588 with plant phase offsets set to 0; the code draws
0-239 min per plant, world.rs:882, which shifts timings by under 4 h). Variant 0.

| Run day | sweet fruit hanging | sweet fruit on ground | rotten fruit | berries | whole nuts | leaves | grubs (log + stone) | hoppers | caps | tubers | combs |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 96 (48 bush + 48 tree) | 0 | 0 | 24 | 0 | 0 | 68 (36+32) | 0 | 0 | 96 | 6 |
| 10 | 152 | 16 | 384 | 48 | 0 | 0 | 104 (72+32) | 30 | 0 | 96 | 6 |
| 20 | 152 | 16 | 864 | 48 | 400 | 960 | 104 | 30 | 24 | 96 | 6 |
| 30 | 152 | 16 | 1,344 | 48 | 1,200 | 2,880 | 104 | 30, gone that minute | 24 | 96 | 6 |
| 40 | 72 (bush only) | 0 | 1,440 | 48 | 1,200 | 2,880 | 104 | 0 | 24 | 96 | 6 |
| 50 | 168 | 80 | 1,552 | 48 | 1,200 | 1,896 | 104 | 30 | 24 | 96 | 6 |

Stock in kJ at those starts (caps left out): 66,776 / 114,282 / 465,210 / 1,138,554 / 1,124,288 / 1,146,494.
From day 20 on, nuts are 304,200 then 912,600 kJ of it.

Rules of return:

| Food | Where | Start | Return rule | Cap | Regrowth ceiling if taken at once |
|---|---|---|---|---|---|
| fruit, low bush | 24 bushes (6 x 4, world.rs:1086), hung at 0.3 m (world.rs:1092) | 2 each (world.rs:1143-1149) | 1 every 120 min while fewer than cap hang (world.rs:47, 1299-1313) | 3; never falls (fall_after 0) and never rots while hanging (world.rs:1546) | 12 a day each, 288 a day, 51,322 kJ |
| fruit, tree | 16 trees, hung at 1.2 m (world.rs:1096) | 3 each | same | 6; falls after 2,880 min hanging (world.rs:1529-1535); all fall when the stem is struck with 40 J or more (meet.rs:214-231) | 12 a day each, 192 a day, 34,214 kJ; untouched, 3 a day each fall (48 a day, 8,554 kJ) |
| rotten fruit | where fruit lay | 0 | sweet pulp on the ground, not in water, 1,440 min (world.rs:1545-1554) | none; never goes away | equals fruit fallen and left |
| berry | 12 bushes at 0.3 m (world.rs:1100) | 2 each, placed whatever the season (world.rs:1143-1149) | 1 per 120 min, summer only | 4; never falls, never rots (bitter pulp has no rot row, materials.rs:143) | 144 a day, 12,830 kJ, summer |
| nut | 8 nut trees, 2 placed beside the ponds so about 3 in 10 drop cells are shallow water (world.rs:1102-1142) | 0 | 1 every 144 min each (world.rs:1086), autumn, on a random cell within 3 m, not deep water (world.rs:1314-1327) | none (drop_cap 0, world.rs:896, 1349-1359); nuts and kernels never decay | 80 a day, 60,840 kJ, autumn |
| grub, flat stone | 32 stones (world.rs:41) | 1 under each (world.rs:611) | 1 per 2,880 min while none is under, spring-autumn (world.rs:610, 1556-1587) | 1 | 16 a day, 3,052 kJ |
| grub, log | 12 logs (world.rs:42) | 3 inside each (world.rs:1166-1168) | 1 per 1,440 min while fewer than 6 inside, spring-autumn (world.rs:624) | 6 | 12 a day, 2,289 kJ |
| hopper | random land cell | 0 | 1 per 60 min while fewer than 30, spring-autumn (world.rs:1381-1389); all removed at winter's first minute (world.rs:1368-1379) | 30 | 24 a day, 2,289 kJ |
| cap | within 2 m of a log | 0 | 1 per log per 1,080 min, autumn (world.rs:1478-1509) | 2 standing per log | 16 a day, poison |
| leaf | within 3 m of the 16 trees and 8 nut trees | 0 | 1 per 180 min each, autumn (world.rs:58, 895, 1329-1343) | none; turns to leaf mould after 30 days on the ground (materials.rs:169) | 192 a day, 3,643 kJ, autumn |
| tuber | 96 root patches (world.rs:62) | 1 tuft with 1 tuber each (world.rs:1171-1177) | a new tuft 2,880 min after the last left its cell, checked hourly, all year (world.rs:63, 1448-1462) | 1 per patch | 48 a day, 13,440 kJ, every season |
| comb | 6 hives on 6 tree cells at 0.5 m (world.rs:73-75, 1178-1186) | 6 | a broken hive returns after 14,400 min counted only in summer (world.rs:76-77, 1463-1473) | 1 per site | at most 6 more per summer (if broken by summer day 5); variant 0: a hive broken after run day 5 is not back within the run |

Season ceilings, whole pen, kJ a day (sums of the last column): spring 106,606; summer 119,436 (+ up to
7,680 of comb once a summer); autumn 171,089 (caps excluded); winter 13,440 (tubers only).

### 1c. Acts needed, their chance, and their time

Part strengths (body.rs:22-42, 51-63): push = mover x wid x thick x 300,000 N; strike energy =
push x (len + held length) x freedom; reach = len + 0.3 + held length. Bare: jaw 576 N, 17.3 J, reach
0.40 m; forelimb 135 N, 30.4 J, 0.55 m; hindlimb 450 N, 67.5 J, 0.60 m; tail 36 N, 14.4 J, 0.70 m.
Only the jaw can take in (lined, body.rs:56; meet.rs:477). Strength is multiplied by lean / full lean,
reset at each day's first minute (world.rs:1696-1703).

Break rule (meet.rs:184-271): depth = E x hs/(hs+ht) x (1+edge) / (ht x 1e6 x area); the target gives way
if depth > its skin (or thickness). Back-depth into a bare part costs damage back_depth / part
thickness x 0.05 (hurt_share, world.rs:188; meet.rs:261-268). Outcomes are deterministic: no draw.

| Food | Acts (each 1 min) | Which parts work, and the self-damage | Notes |
|---|---|---|---|
| fruit, low bush | take in (1) | jaw; take-in does not test whether it is attached (meet.rs:491-541) | 0.3 m is within the jaw's 0.40 m |
| fruit, tree | wait 48 h for the fall, or strike the stem (1) then take in each (1 each) | stem shake needs 40 J: hindlimb 67.5 J bare (damage 0.009), forelimb + stick 127.6 J (stick breaks, back-depth 45.6 mm > 20 mm); jaw 17.3, forelimb 30.4, tail 14.4 J fail | fruit hangs at 1.2 m, above every bare reach (max 0.70 m); fruit falls on the tree's cell, within reach of the striker |
| rotten fruit, berry, leaf, cap | take in (1) | jaw | |
| nut kernel | break the nut (1 strike), take in kernel (1); with a tool add grip (1) | Dry case (hardness 8, skin 3 mm, materials.rs:114, world.rs:594-598): no bare part breaks it (jaw 0.67 mm, hindlimb 0.67, forelimb 1.02, tail 0.90 mm). Any held stone breaks it (forelimb + small stone 21 mm). Soaked: hardness falls from 8 to 2 over 480 min in a water cell, back over 1,440 min out of it (materials.rs:144; world.rs:1536-1544). Jaw breaks it once wetness >= 0.861 (413 min in water), forelimb >= 0.615 (295 min), tail >= 0.667, hindlimb >= 0.774. Jaw damage 0.0004 | the kernel drops on the nut's cell (meet.rs:98-100) |
| grub, log | strike the log (1), take in (1) | log is fixed bark (1.5, skin 5 mm): every bare part breaks through; one grub comes out per break (meet.rs:41-56). Damage: jaw 0.0003, hindlimb 0.0058, forelimb 0.0146, tail 0.0193 | |
| grub, flat stone | push the stone (1), take in (1) | needs 35.3 N (6 kg x 9.8 x 0.6, meet.rs:379): jaw, forelimb, hindlimb yes, tail no. No damage | the grub is freed only if the stone moves; a blocked push frees nothing (meet.rs:389-401) |
| hopper | approach, take in (1) | each minute a hopper within 1 cell of an animal moves 2 cells away with chance 0.5, else 1 random cell with chance 0.2 (world.rs:645-647, 1393-1446); hoppers move before animals act each tick (world.rs:1284-1290) | my estimate: about 0.45 chance it is still within reach when the animal decides, so about 1.2 extra approach minutes per catch |
| tuber | grip a stone or stick (1), strike the tuft (1), take in (1) | tuft: tough stalk, hardness 3, skin 10 mm (world.rs:639-643, materials.rs:158). No bare part breaks it (jaw 2.8 mm, hindlimb 3.6, tail 4.8, forelimb 5.4 mm). Held small stone: forelimb 68.7 mm, jaw 48.8 mm. Held stick: works but the stick breaks (forelimb) | a jaw holding a stone drops it when it takes in (meet.rs:159-162) |
| comb | strike the hive (1), take in comb (1) | hive at 0.5 m: jaw cannot reach (0.40). A strike of 1 J or more detaches it (meet.rs:209-213), then it breaks (skin 10 mm, hardness 1): hindlimb 18 mm, forelimb 27 mm, tail 24 mm. Guard: 0.08 damage to any strike, push or grip whose reach is under 0.9 m while the hive still holds its comb (meet.rs:117-130, 168-176). Hindlimb bare: 0.08 + 0.0045. Tail + stick (reach 1.5 m): no guard, stick survives (back-depth 7.2 mm) | grip, push and take in of a guarded thing also take the guard damage |

Drinking: take in at the nearest water cell within 1 cell, at most 0.2 L and never more than the deficit
(body.rs:363-368; meet.rs:483-490). 1 minute.

## 2. Water

- Two ponds of 60 cells each, in the corners (95,95) and (0,0); edge cells shallow and walkable, the
  rest deep and not walkable (world.rs:1021-1064). Founders start within 48 m of the first pond
  (world.rs:1194-1203).
- Amount: unlimited; nothing in the code changes the ponds over the year (only the test situations
  add or remove water, world.rs:536-553). Rain wets, it does not water (world.rs:1850-1852).
- An animal standing in a water cell is wet for 60 min after it leaves (world.rs:25, 1850-1851). Drinking
  from a land cell beside the pond does not wet it.
- Water need = deficit / (0.10 x M_ref) = deficit / 0.679 L, held to 0..1 (body.rs:271-276).
- Water from food (released as the food is digested, body.rs:374-386, 428): ml per kJ of food:
  fruit and berry 0.41, rotten 1.23, cap 0.90, tuber 0.21, leaf 0.18, grub and hopper 0.10, comb 0.016,
  kernel 0.007. The body loses 0.18 ml per kJ spent (body.rs:130-131, 427). So a fruit diet brings more
  water than any activity uses (docs/TESTS.md section 2 says the same); a kernel or comb diet needs drinking.

## 3. Costs

### Energy (body.rs:295-312; world.rs:1722-1800)

| Minute | k | kJ per minute | kJ per day rate | Water lost (L/day rate) |
|---|---|---|---|---|
| resting | 1 | 0.856 | 1,232 | 0.222 |
| handling act | 2 | 1.712 | 2,465 | 0.444 |
| moving (approach, go-to, move on, retreat) | 3 x (mass + held)/M_ref | 2.565 at founder mass (0.855 per cell) | 3,694 | 0.665 |

Moving scales with total mass including fat and anything held (body.rs:297): at the midwinter fat target
(f 0.33) moving costs 1.197 times as much, at the fat cap 1.62 times.

Cold (body.rs:299-311, 391-395): heat needed H = C0 x coat x 1.5 (unless resting) x 1.5 (if wet) x
(1 - 0.12 x huddlers, resting only) x (38 - T); spending = max(activity, min(H, 5B)); cold need =
(H - activity)/B. T = air + 4 x cover within 1 m, cover capped at 0.9 (world.rs:756-769, 793-795).
Air: season means 12/22/10/2 degC at each season's middle day, straight lines between, +-6 over the
day, coldest 05:00 (world.rs:21, 24, 103-119; body.rs:440-447). Coat moves from 1 toward 1 - 0.32 s
by at most 0.053 a day (body.rs:339-348).

Where cold starts (H > activity), founder: resting dry, summer coat, below 2.2 degC; resting wet, summer
coat, below 14.2 degC; resting dry, winter coat 0.68, below -14.6; wet, winter coat, below 3.0; acting
dry below -9.7; moving dry below -33.4. Cold damage (H > 5B) needs air below -81 degC: never in this
pen. The coldest air in the year is -4.0 degC.

Resting cost per day by block (variant 0, no cover, no huddle): dry 1,232 in every block (the coat
thickens fast enough that a dry resting animal is never cold); wet all day: 1,236 / 1,281 / 1,428 /
1,344 / 1,363 / 1,324. Rain: chance per day 0.4/0.2/0.4/0.3 by season, 3 to 6 h, wets an animal whose
cell cover is under 0.3 (world.rs:70-71, 913-934, 1850).

Overheating (body.rs:396-402): the surplus leaves as water, 1 ml per 2.43 kJ. Moving pants above
21.4 degC (no cover), acting above 26.9, resting above 29.7. Moving all day in block 1 would lose
0.085 L a day this way; later blocks under 0.02.

### Tiredness, damage, alone (world.rs:1819-1846, 1882-1892)

- Tired: +1/960 per minute not resting (0 to 1 in 16 h), -1/360 per resting minute (1 to 0 in 6 h).
  It changes nothing in the body; it is only a need.
- Damage: heals 0.1 a day, continuously (world.rs:14, 1882). Death at 1.0 (world.rs:1912).
  Sources in this pen: food harm, strike back-damage, hive guard, being struck by another animal
  (meet.rs:293-294). Cold damage never occurs. No cell harm in the pen (world.rs:438-439).
- Alone: +1/720 per minute when no animal is within sense range (12 m by day, 3 m at night), -1/60 per
  minute when one is within 6 m (mind.rs:182; world.rs:1822-1846). No effect on the body.

### Fat and lean (body.rs:86-112, 404-425)

- Fat is a store in kJ: 33.5 kJ a gram. Founder 22,519 kJ (0.672 kg). Cap 163,775 kJ (0.8 x full lean x
  33,500); surplus beyond the cap is lost. Line 6,142 kJ.
- Gain: digested minus spent; if lean is below full, lean is rebuilt first at 13 kJ a gram, at most 1%
  of full lean a day (61 g, 794 kJ); 73% of what remains becomes fat.
- Spend: 6% of a shortfall comes from lean (4 kJ a gram) while fat is above the line; below the line
  the lean share rises to 1 as fat goes to 0.
- Fat target: f_now x full lean x 33,500, f_now 0.11 except while days shorten, rising to 0.33 at
  midwinter, by at most 0.044 a day (body.rs:339-348). Variant 0: target 22,519 kJ to run day 22,
  then rising 3,003 kJ a day from run day 23 to 43,537 at run day 29 and 67,557 at run day 37, back to 22,519 by run day 42.
- Energy need = (target + B - fat - gut energy) / (4B) = ... / 4,930 kJ, held to 0..1 (body.rs:257-266).

### Body and gut limits

- Gut room 176.5 g dry; eating is refused when the item's dry matter does not fit (body.rs:351-361;
  meet.rs:511-513). Items per full gut: fruit 6.5, kernel 3.9, tuber 8.8, comb 2.2, grub 17, leaf 107.
- Each minute 1/tau of the gut leaves it, tau being the dry-weighted mean of what is inside (body.rs:356, 374-386).
- Most digested per day with the gut kept full of one food: fruit or berry 6,991 kJ; kernel 8,951;
  tuber 7,415; leaf 3,248; rotten 2,330; grub or hopper 19,808; comb 33,896; cap 7,062.

## 4. Net energy per food (founder; walk of 20 cells = 7 min at 2.565 kJ; each act 1.712 kJ)

Net = energy in minus the gross spending of the minutes used. Damage is listed beside it, not priced.

| Food and method | Minutes | Net kJ | Net kJ/min | Without the walk: net/min | Damage |
|---|---|---|---|---|---|
| comb: hindlimb strikes hive, take in | 9 | 1,258.6 | 139.9 | 638 | 0.085 |
| comb: grip stick (tail), strike, take in | 10 | 1,256.9 | 125.7 | 425 | 0 |
| kernel: soaked nut, jaw strike, take in | 9 | 739.1 | 82.1 | 379 | 0.0004 |
| kernel: dry nut, stone at hand, grip, strike, take in | 10 | 737.4 | 73.7 | 252 | 0 |
| fruit x6: hindlimb shakes a full tree, 6 take-ins | 14 | 1,039.3 | 74.2 | 151 | 0.009 |
| fruit x3: shake a tree holding 3 | 11 | 509.8 | 46.4 | 132 | 0.009 |
| kernel: dry nut, stone fetched 20 cells away | 17 | 719.5 | 42.3 | 74 | 0 |
| tuber: stone at hand, grip, strike tuft, take in | 10 | 256.9 | 25.7 | 92 | 0 |
| fruit: one, off a low bush or the ground | 8 | 158.5 | 19.8 | 176 | 0 |
| grub: jaw strikes log, take in | 9 | 169.4 | 18.8 | 94 | 0.0003 |
| grub: push flat stone, take in | 9 | 169.4 | 18.8 | 94 | 0 |
| tuber: stone fetched 20 cells away | 17 | 239.0 | 14.1 | 26 | 0 |
| berry | 8 | 69.4 | 8.7 | 87 | 0.05 |
| hopper (estimated chase) | 9.2 | 72.6 | 7.9 | 41 | 0 |
| rotten fruit | 8 | 39.7 | 5.0 | 58 | 0.02 |
| cap | 8 | 0.3 | 0.04 | 18 | 0.30 |
| leaf | 8 | -0.7 | -0.09 | 17 | 0 |

Damage-neutral intake (healing 0.1 a day): berries 2 a day (178 kJ), rotten fruit 5 a day (297 kJ),
caps 0.33 a day (7 kJ).

## 5. The year's budget (variant 0)

Supply per animal per day = (season ceiling of regrowth, averaged over the block + untouched standing
stock at the block's start / 10) / 12. "Take-in only" counts food needing no strike, push or grip:
low-bush fruit at its ceiling, tree fruit as it falls untouched (3 a day a tree), berries, leaves,
hoppers; caps excluded.

Demand per animal per day: (a) resting all day, dry: 1,232 kJ (wet all day up to 1,428).
(b) the recorded old mind, taken as 3 cells per moving minute and the rest resting:
low = 1,000 cells (333 min) + 100 acts = 1,887 kJ; high = 2,300 cells (767 min) + 300 acts = 2,800 kJ
(at founder mass; at the autumn fat target moving costs 9 to 20% more: 1,966 to 3,194).

| Block | Run days | Regrowth ceiling, per animal | Take-in-only regrowth, per animal | Untouched stock at start, per animal / 10 | Supply per animal (ceiling + stock/10) | (a) 1,232 | (b) 1,887 to 2,800 |
|---|---|---|---|---|---|---|---|
| 1 | 0-9 | 9,953 | 6,250 | 556 | 10,509 | above | above |
| 2 | 10-19 | 12,105 | 5,867 | 952 | 13,057 | above | above |
| 3 | 20-29 | 14,257 | 5,484 | 3,877 | 18,134 | above | above |
| 4 | 30-39 | 1,120 (tubers, tool needed) | 0 | 9,488 (80% whole nuts) | 10,608 | regrowth below | regrowth below |
| 5 | 40-49 | 5,002 (days 40-44: 1,120) | 2,590 (days 40-44: 0) | 9,369 | 14,371 | regrowth below on days 40-44 | regrowth below on days 40-44 |
| 6 | 50-59 | 8,884 | 5,180 | 9,554 | 18,438 | above | above |

Where supply is below demand: by regrowth, in all of winter (run days 30-44): 1,120 kJ per animal per
day against 1,232 resting, and that only through tool use on tufts; food that needs only a take-in grows
not at all. The standing stock carries winter only if it was not eaten: in an untouched pen 912,600 kJ
of it is whole nuts (strike needed; soaked nuts only from the 2 pond trees, about 6 of the 80 a day).
Take-in-only stock left for winter in an untouched pen, per animal per day over its 15 days: low-bush
fruit 71 + berries 24 + leaves 304 + rotten fruit at the damage-neutral rate 297 = about 696 kJ, below
(a). Over the whole year the regrowth ceiling is 8,553 kJ per animal-day, about 3 to 7 times demand.

Other start days: the season ceilings above apply to any block by its season. Variant 1 (start in
spring) has winter in run days 45-59; variant 2 (start at midsummer) has winter in run days 23-37.

## 6. Delays and chance

| Act | Need it changes | When the change shows |
|---|---|---|
| take in food | energy | at once, by kJ/4,930 (gut energy counts, body.rs:257). Later partial reversal: during digestion 27% of any surplus is lost laying fat (body.rs:412) and lean rebuilding takes 13 kJ a gram out of the count (body.rs:407-411), so the need creeps back up over the next hours (tau 2 to 15 h) |
| take in food | full | at once, +dry g/176.5; falls as the gut empties (1/tau a minute) |
| take in food | water | not at once: food water lowers the deficit only as digested; half is in after 0.69 tau (fruit 166 min, kernel and tuber 333, leaf 624, comb 83), and tau is the mean of everything in the gut, so one item's delay depends on what else was eaten (body.rs:356) |
| take in food | damage | at once (meet.rs:515); no later harm in the pen |
| drink | water | at once, by up to 0.2/0.679 = 0.29 (body.rs:363-368) |
| strike/push/grip | damage | at once (back-damage, guard) |
| stand in water (to drink or reach a nut) | cold (if it then rests) | the wetness lasts 60 min after leaving the water (world.rs:1850-1854) |
| rest, move to cover, huddle | cold, tired | that minute (world.rs:1853-1857, 1888-1892) |
| any act | energy, water | spending each minute: energy need +spent/4,930, water +0.18 ml per kJ |
| a day passes | energy | the fat target moves at the day's first minute (up to 3,003 kJ, i.e. +0.61 of raw need, in autumn) |
| soaking a nut | (the strike outcome) | breakable by the jaw after 413 min in water; dries back over 1,440 |
| fruit on the ground | (food value) | turns rotten after 1,440 min |

Random draws (all seeded, rng.rs): rain per day (chance by season; starts at a whole hour 0-18; lasts
3-6 h) (world.rs:913-923); hopper birth cell, and each minute shy (0.5) or wander (0.2) to a random
neighbour (world.rs:1385-1437); nut and leaf drop cells, uniform within 3 m (world.rs:1314-1343); cap
cells within 2 m of a log (world.rs:1505-1507); push direction only when the pusher stands on the
thing's cell (meet.rs:336-341, 383-388); move-on drift of -1, 0 or +1 heading step at its start
(world.rs:1788-1793); plant phases 0-239 min (world.rs:882) and cap phases 0-1,079 min (world.rs:1481);
the map. Strike, push, grip, take in and the body have no random draw.

## 7. Deaths (body.rs:429-433; world.rs:1907-1921)

- Hunger: lean below 0.6 of full (3.667 kg).
- Thirst: deficit at or above 0.15 x M_ref (1.019 L at full lean; M_ref follows lean daily, so a
  starving animal dies of thirst sooner).
- Damage: at or above 1.0.
- Cold: no death of its own; its damage needs air below -81 degC.

How long, with no food (my minute-by-minute run of body.rs, 15 degC, dry, with water):

| Fat at the start | Resting | Old-mind low day | Old-mind high day |
|---|---|---|---|
| founder, 22,519 kJ (fat line reached day 14.1) | 27.7 days | 18.4 | 12.6 |
| autumn target at run day 29, 43,537 | 45.8 | 30.0 | 20.3 |
| midwinter target, 67,557 | 67.4 | 43.1 | 28.7 |
| fat cap, 163,775 | 158.3 | 90.1 | 57.0 |

With no water and no food: 4.55 days resting, whatever the fat; moving all day 0.95 to 1.54 days (more
fat, heavier, faster). Winter lasts 15 days: an animal entering it at founder fat survives it resting
on fat alone with water; at the old mind's high activity it does not (12.6 days).

## 8. Rules that look unintended or unlearnable (facts only)

1. The energy need the table and net minds read is held to 0..1 (mind.rs:940-945; body.rs:264-266). It
   reads 1 whenever fat + gut energy is more than 3B (3,697 kJ) below the target. In autumn the target
   rises 3,003 kJ a day (variant 0, run days 23-37); an animal at founder fat with an empty gut reads 1
   from run day 24 and stays at 1 unless it lays down more than 3,003 kJ of fat a day. While it reads 1, eating shows
   no change at all in that need (a kernel moves the raw need by 0.15, a fruit by 0.036). Boundary minds
   read the raw value (boundary.rs:580).
2. A meal's effect on the energy need partly reverses hours later, during digestion (27% of a surplus
   lost in laying fat, body.rs:412; lean rebuilt at 13 kJ a gram, body.rs:407-411). Water from food
   arrives over hours, with a delay set by the whole gut's mean tau (body.rs:356, 374-386).
3. What an animal sees of a thing has no sign of its contents (mind.rs:618-630: size, motion, colour,
   smell, felt hardness after touching, reachable or not). A flat stone with or without a grub, a log
   with 0 to 6 grubs, a whole tuft and its broken halves (same material, half length) look the same or
   nearly. Things inside or under another are never sensed (only things on the ground are in the
   blocks, world.rs:698-715; mind.rs:651-688). Grubs return on hidden timers (2 days under a stone,
   1 day in a log). Seen from the animal, a push or log strike pays at random.
4. Whether a strike breaks a nut depends on two hidden quantities: the nut's wetness (felt only after it
   has been touched, mind.rs:621) and the animal's lean share (strength rescaled daily,
   world.rs:1696-1703). The jaw needs wetness 0.861 at full lean, 0.935 at 0.8 lean, and cannot break a
   fully soaked nut at 0.6 lean.
5. No bare part can break a tuft (deepest 5.4 mm against a 10 mm skin). Tubers are the only food that
   regrows in winter (world.rs:1448-1462). In winter the only renewing food therefore needs a tool held,
   a 3-act chain.
6. Winter regrowth is 13,440 kJ a day for the pen, 1,120 per animal, below the 1,232 of a resting animal
   (section 5).
7. docs/BODY.md section 10a item 4 says "Winter offers no food on this land". The code has tubers
   regrowing all year; nuts, kernels, grubs, tubers, combs, berries and rotten fruit never decay; low-bush
   fruit never falls or rots while hanging (world.rs:1092, 1529-1535, 1546); leaves last 30 days
   (materials.rs:169). Doc and code disagree.
8. Only sweet pulp (to rotten, 1 day) and leaves (to mould, 30 days) change on the ground
   (materials.rs:143-144, 169). Berries never rot; rotten fruit is never removed and piles up under
   trees (1,440 by run day 40 untouched). Initial berries are placed whatever the season
   (world.rs:1143-1149).
9. A cap never pays: 20 kJ for 0.30 damage (3 days of healing). A leaf fetched from 20 cells away costs
   more than it gives (-0.7 kJ); leaves pay only when within a cell or two.
10. A fruit eater needs no drink: fruit brings 0.41 ml per kJ against 0.18 lost per kJ spent. Drinking
    then rarely changes the water need, and a drink is capped at the deficit (body.rs:363-368).
11. Only the 8 nearest things and animals are sensed, within 12 m by day and 3 m at night (18:00-06:00,
    world.rs:157-160) (mind.rs:651-688). Stems, shelters (56, world.rs:32-33, 1066-1073), stones,
    sticks, case halves, tuft halves, leaves (192 a day in autumn within 3 m of the 24 trees) and rotten
    fruit all take places among the 8, so food near trees can go unseen in the season it falls.
12. Dry, resting animals are never cold in this pen (section 3). The cold need arises only from being
    wet, i.e. from rain (random, world.rs:913-923) or from having stood in a pond up to 60 min before.
    The cost appears while resting, after the act that wet it.
13. Cover adds 4 degC in every season (body.rs:137-138; world.rs:793-795); in summer it brings panting
    sooner for a moving animal (threshold 21.4 degC in the open).
14. A struck hopper splits into two halves that keep wandering (meet.rs:63-84 keeps `wander`) and are
    added to the movers (world.rs:684-689), counting toward the cap of 30.
15. Taking in drops whatever the jaw holds (meet.rs:159-162); a blocked push of a flat stone frees no grub
    (meet.rs:389-401).
16. Hives return only after 10 days counted in summer (world.rs:1463-1473); in variant 0 a hive broken
    after run day 5, and in variant 1 every hive broken after year day 20, does not return within the run.
17. Comment world.rs:45-46 counts 300 kJ a fruit ("86,000 kJ within reach"); the code gives 178.2 kJ a
    fruit, so 24 bushes x 12 x 178.2 = 51,322 kJ.
18. The fixed test "hindlimb on a dry nut" (meet.rs:576-582) passes only if the limb damage is within 0.01
    of 0.05; with hurt_share 0.05 (world.rs:188) the arithmetic gives 0.0108 (it gave 0.054 at the old
    0.25, world.rs:185-187). I did not run it.

## What the code alone does not settle

- Real standing stocks: the stock columns assume no animal eats or moves anything; actual T2 stocks
  depend on the minds. Plant phase offsets were set to 0 in my count.
- The hopper catch chance (about 0.45 a try) is my estimate from the shy and wander rules, not measured.
- How the old mind's 1,000 to 2,300 "cells" map to moving minutes (I took 3 cells a minute, the least
  spending); its real moving, acting and resting minutes, and how often it is wet, are in its logs,
  not the code.
- Whether minds other than the table and net minds face the 8-nearest limit (boundary minds have their own
  senses in boundary.rs, not audited here).
- Exact pond-edge geometry, shelter and tree positions, and so the real walking distances, depend on the seed.
