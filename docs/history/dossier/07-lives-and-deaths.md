# 7. Lives and deaths

This document answers three questions and nothing else:

1. When and why do animals die? Deaths by day and by cause (thirst, starving, damage, cold,
   other) for each brain run in the present world, with the run named.
2. In the same world, what did the animals that lived do that the dead did not?
3. What happens after day 110 in any life that got there? Who reached day 110, how fat, who
   was alive at day 160 and day 320, and how and when the rest died.

Written 30 Nov 2026 from the saved outputs and logs. No simulation was run for it.

## Terms used here

- **The pen** is the simulated world the project tests brains in. The **present world** is
  "world A" of the pen with the settings of the exam (below). Each world is made from a
  **seed**, a whole number: "world 4" is world A made from seed 4.
- **The year.** World A's year is 160 days: spring days 0 to 34, summer 35 to 74, autumn 75 to
  109, the **hard season** 110 to 159 (`pen/src/world.rs` line 101,
  `CAL_A = Calendar { year: 160, starts: [0, 35, 75, 110] }`). Day 160 starts year two; its hard
  season runs from day 270 to day 320. In the hard season little grows and the animals live
  mostly on their fat.
- **The judge** is the part of the program that runs a mind on a set of worlds and prints the
  result (`pen/src/judge.rs`). For world A it counts the living at fixed days, the **marks**:
  40, 75, 110, 160, 200, 235, 270 and 320 (`A_MARKS`). "Alive at day 110" means alive at the
  first minute of the hard season.
- **Day of death.** The judge writes a death as `cause@dN`, where N is minutes lived divided by
  1,440, plus one. So `energy@d110` is an animal that starved during day 110 of its life, before
  the day-110 mark.
- **Causes.** The judge has five names: **energy** (starved: fat and spare lean used up),
  **water** (thirst), **damage** (injury reached 1.0), **cold**, **other**. In world A the body
  reports only "hunger" or "thirst" and the world adds "damage" (`world.rs` around lines
  3164 to 3176). The judge prints, for world A: "the world records no death by cold: harm from
  cold is counted under damage". So **no animal in world A has ever died of cold by name**, and
  "other" (a removal by the program) never appears in any output read here. For damage
  deaths the judge also prints the largest source of damage over the life (a strike, a wall of
  a comb, a bitter or rotten food, being struck).
- **Fat** is the body's reserve in kilojoules (kJ). A newborn has 22,519 kJ. Lying still
  through the 50-day hard season costs about 64,500 kJ, so an animal needs about 55,000 kJ of
  fat on day 110 to rest through it on fat alone (`docs/LOG.md`, E23 prediction).
- **A brain** is a program that chooses an animal's acts. **Scripted animals** (the record also
  calls them tools) are hand-written measuring animals, not brains.
- **The told finder** (`finder` in the outputs) is a scripted animal that is told the world's
  rules and the true worth of each food, and finds things for itself. **Patient** means it
  limits looking to about 120 minutes a day; that is the setting in all present-world runs.
  **Restless** is the same without the limit.
- **A change** is a rule of the world altered part way through a life, for example a food
  that turns harmful (**harm** worlds) on day 200 or day 45. "None" worlds have no change.
- **The untold finder** (`finder` run with `--told old`, files named `old` or `finder-old`) is
  the told finder left with the old rule after a change: it is told everything except the
  change.
- **The learner family**: `finder-learns` (the told finder, except that it must learn the
  changed food from its own bites), `finder-learns-slow` and `finder-learns-wide` (two
  variants of the same).
- **The resting animal** (`finder-flinch`) is a told finder that rests while hurt.
- **The majority guesser** (`finder-majority`) is a told finder that guesses the changed food
  with one bit.
- **The knower** is told the whole world.
- **Other scripted animals**: the **grazer** and **thrifty grazer** (eat what they find),
  the **idler**, the **random one**, the **sleeper** (a thrifty grazer that lies still from
  autumn), `resty` (a review's variant), and the **table animal** (works from the contract
  alone, with at most 64 numbers set mechanically; `docs/LOG.md`, before E27). The
  **contract** (`docs/CONTRACT.md`) is the fixed list of what a brain is given and may do.
- **Builder A** and **Builder B** are two agents each building a brain that is told nothing
  of the world's rules. **Brain A** is `brain-a`; **Brain B** is `agentb` (run as `agentb-see`
  when the printout of what it saw is on). Each brain is born with an **inborn list** of
  numbers. A's lists: its **own** (hand-set) list, the **physics-only** list (set from body
  numbers only) and **selected** lists. B's: the physics-only list in two shapes,
  **always pays** (`physics-pay`) and **set-point** (`physics-set`), and selected lists.
- **Selection** is breeding inborn lists over generations on survival (document 8).
  **Frozen from birth** means learning switched off; **shuffled** means the list's numbers
  put in the wrong places. Both are checks that a selected list is a tuned learner.
- **Building worlds** are seeds 1 to 40 (builders may use them freely). **Held-back worlds**
  are seeds 41 to 60 (builders are asked not to tune on them).
- **The exam** (also **the sheet**, `docs/ML-TASK.md`) is the test set and its settings:
  contract 2, sizes, shapes, ground and looks dealt per world, supply held, the dead leave
  bodies, 8 animals. All present-world runs below use these unless said otherwise.
- **The old pen** (T2 in the code) is an earlier, smaller world: a 60-day year (winter days
  45 to 59), 12 animals, three starting days a, b and c. Its judge prints deaths summed by
  cause (energy, water, damage, cold, other) and alive at days 30, 45 and 60.

## How the figures were gathered

All saved judge outputs in the worktrees listed in `docs/dossier/00-README.md`, and in the
older experiment worktrees, were read by a small read-only script (Python, run isolated) that
parses every judge printout: 3,042 printouts, none failing to parse. Paths below are relative
to `D:/Work/games/fickleGame/.claude/worktrees/`. The worktree names used:

| short name | worktree | branch | holds |
|---|---|---|---|
| main | `agent-acf5103d36a9a52e5` | pen-a2 | `pen/out/e8` to `e22`, `review3` to `review6d` |
| six | `agent-aba924272caee25ec` | pen-a2-six | `pen/out/e27` to `e38` |
| seven | `agent-a280fea6aee304dd0` | pen-a2-seven | `pen/out/e39`, `e40` |
| floor | `agent-a2b84d7d1eec6c047` | pen-a2-floor | `pen/out/e23` to `e26` |
| A | `agent-a5781f3f600cdd615` | brain-a | `pen/out/a/` |
| B | `agent-a2660f8038b78f530` | brain-b | `pen/out/` |
| E41 | `agent-a34f66f5a8145e7af` | pen-a2-open | `pen/out/e41` (both printouts empty: no numbers) |

Some printouts are copies of others (B's `see/judge4.txt` repeats `r1-pay.txt`; A's held-back
files named `harm` repeat the plain ones exactly, see 1.5). Totals below count each run once.
B's selection `sel3` was still running on 30 Nov, so its count grows. The E33 to E40 runs of
the told finder and its variants use worlds 11 to 14, 21 to 24 and 31 to 34; the builders'
runs use worlds 1 to 12 or 1 to 40 (building) and 41 to 46 (held back).

---

## The record

### 1. When and why animals die

#### 1.1 The told finder, present world

| run | worlds | animals | alive at 110 / 160 / 320 | deaths | source |
|---|---|---|---|---|---|
| no change | 11-14, 21-24, 31-34 | 8 x 12 worlds, several runs | all alive at every mark | none | six `e28`, `e32/none-*`, `e35`, `e37` (unchanged) |
| harm on day 200 | same | 192 lives (6 runs) | 192 / 192 / 2 | energy 190, days 282 to 320 | six `e32/harm-*` |
| harm on day 45, 160-day run | 11-14, 21-24, 31-34 | 288 | 288 / 183 | energy, days 130 to 160 | seven `e39`, `e40` |
| no change, 160-day run | same | 288 | 288 at 160 | none | seven `e39`, `e40` |

The LOG gives a different first day for E32: "dies on days 298 to 320 of hunger"
(`docs/LOG.md`, E32b section). The files give 282 (world set 21, `harm-held-21.txt`, earliest
282; the other files 284 to 290).

Mean fat of the living, told finder, unchanged worlds (world means printed by the judge): at day
110, 88,082 to 108,037 kJ; at day 160, 30,662 to 50,614; at day 320, 18,241 to 60,010. In the
day-45 harm worlds (told finder and learner together): at day 110, 26,238 to 89,973; at day 160,
6,178 to 35,069.

Older told-finder runs (before today's settings): E14, eight restless finders reached day 110
with about 70,700 kJ and all died on days 144 to 159; E15, eight patient finders, 29 of 32
alive at day 320, 3 dying in the last five days of the second hard season; E18 (a fat limit),
finders died on days 151 to 160 (`docs/LOG.md`, E14, E15, E18; main `pen/out/e14`, `e15`, `e18`).

#### 1.2 The untold finder

| run | animals | alive at 200 / 235 | deaths | source |
|---|---|---|---|---|
| harm on day 200, 320-day run | 192 | 192 / 0 | damage 192, days 201 to 204 | six `e32b/harm-*` |
| harm on day 45, 160-day run (E39) | 288 | 0 at day 75 | damage, days 46 to 50 | seven `e39` |
| harm on day 45 (E40) | 288 | 0 at day 75 | damage, days 46 to 65 | seven `e40`, `e40/old-single` |
| no change (control) | 32 | all alive at 320 | none | six `e32b/none-asis-old-11.txt` |

The LOG: "dead of damage by day 47 to 48" where the staple food is poisoned and "days 55 to 65"
where grub or hopper flesh is (`docs/LOG.md`, E39 and E40 results).

#### 1.3 The resting animal (`finder-flinch`)

| run | animals | alive at 110 / 160 / 320 | deaths | source |
|---|---|---|---|---|
| E39, harm on day 45 | 288 | 136 / 39 | water 94 (days 50 to 97); energy 155 (days 88 to 159) | seven `e39` |
| E40, harm on day 45 | 288 | 223 / 149 | energy, days 90 to 160 | seven `e40` |
| E37/E38, changed worlds, 320 days | (part of 1,152) | see total | energy, days 236 to 320 | six `e37`, `e38` |
| all present-world runs | 2,304 lives | 2,087 / 1,916 / 978 of 1,152 run to 320 | | all four folders |

#### 1.4 The learner family

| animal | run | alive at 110 / 160 / 320 | deaths | source |
|---|---|---|---|---|
| learner | E33 to E38, changed worlds, 320 days | most to 160 | energy, days 283 to 320 | six `e33` to `e38` |
| learner | E39/E40, harm on day 45 | 288 / 184 of 288 | energy, days 128 to 154 | seven |
| slow learner | E39 | 264 / 217 of 288 | damage 24 on day 46; then energy | seven `e39` |
| slow learner | E40 | 576 / 368 of 576 | energy, days 127 to 160 | seven `e40/slow-total` |
| wide learner | E39/E40 | 150 at 160 | energy, days 116 to 160 | seven |
| majority guesser | E40, no change | 255 of 288 at 160 | energy 33, days 55 to 160 | seven `e40` |
| majority guesser | harm worlds | 0 at 160 | | seven |
| majority guesser | E38, unchanged, 320 days | 93 of 288 at 320 | energy, days 55 to 316 | six `e38` |

All learner-family runs: `finder-learns` 4,992 lives, 4,992 at 110, 4,784 at 160, 2,940 of 4,512
at 320; slow 1,992/2,016 at 110, 1,737 at 160; wide 1,728/1,728 at 110, 1,452 at 160; majority
1,197/1,728 at 110, 1,020 at 160, 96 of 576 at 320 (worked out here: sums over every printout
of each mind).

The LOG on E39/E40: where the staple is poisoned, every learner starves in the hard season,
days 127 to 160 (`docs/LOG.md`, E39 and E40 results).

#### 1.5 Builder A's brain

Builder A's own reports: E1, own list, worlds 1 to 12, 30 days: 36 of 96 alive at day 30;
deaths hunger 40 (median day 19), thirst 20. Physics-only list: 6 alive; thirst 50, hunger 40
(A `docs/research/27-agent-a-log.md`, E1; files A `pen/out/a/e1-own-w1.txt`,
`e1-physics-w1.txt`). These are A's runs, not rerun by the lead.

From the files, 40-day runs on worlds 1 to 12, 96 animals each:

| run (A `pen/out/a/`) | alive at 40 | water | energy | damage |
|---|---|---|---|---|
| `base-40.txt` (own list) | 27 | 26, days 3 to 6 | 42, days 10 to 39, median 24 | 1, day 3 |
| `rem1-40` (own list, remedy 1) | 38 | 26 | 31 | 1, day 33 |

Held-back worlds 41 to 46, 40 days, 48 animals each (A `pen/out/a/sel/held/`):

| list | alive at 40 | water | energy | damage |
|---|---|---|---|---|
| selected (`best-g09-s41` to `s46`) | 30 | 1, day 39 | 9, days 17 to 35 | 8: seven on days 2 to 3, one on day 11 |
| own (`own-s41` to `s46`) | 21 | 9, days 3 to 8 | 18, days 13 to 38 | 0 |
| physics-only (`phy-s41` to `s46`) | 3 | 31, days 3 to 11 | 14, days 9 to 35 | 0 |
| selected, frozen from birth | 0 | 47, days 2 to 3 | 0 | 1, day 2 |
| selected, shuffled | 0 | 48, days 2 to 4 | 0 | 0 |
| own, frozen from birth | 0 | 48, days 2 to 3 | 0 | 0 |

The files `g09-harm-s41` to `s46` and `own-harm-s41` to `s46` give numbers identical, world by
world, to `best-g09` and `own`. A's log: of the 8 damage deaths, 7 died on days 2 to 3 after
104 to 199 bare strikes.

Selection, over all lists and generations (A `pen/out/a/sel/g00` to `g14`; worked out here by
summing every printout and sorting deaths into day bands):

| stage | lives | alive at 40 / 75 / 110 | water | energy | damage |
|---|---|---|---|---|---|
| 40 days, generations 0-9, selected lists | 7,680 | 3,668 at 40 | 1,220 (1,008 on days 4 to 7) | 2,257 (821 on days 8 to 20; 1,436 on days 21 to 40) | 535 (368 on days 1 to 3; 144 on days 4 to 7) |
| same stage, own list as reference | 480 | 208 at 40 | 140 (130 on days 4 to 7) | 128 | 4 |
| same stage, physics-only reference | 480 | 35 at 40 | 262 | 183 | 0 |
| 110 days, generations 10-14, selected lists | 3,840 | 2,337 / 688 / 7 | 103 | 3,113 (1,531 on days 41 to 75; 641 on days 76 to 110) | 617 (328 on days 1 to 3; 108 on days 41 to 75) |
| same stage, own list reference | 240 | 1 at 110 | | 172 | |
| same stage, physics-only reference | 240 | 0 at 110 | 142 | 98 | |

Damage deaths by largest source, all of A's runs: strike 936, comb wall 287, pale flesh 3,
rotten pulp 1.

110-day runs after selection, worlds 1 to 12, 8 animals (A `pen/out/a/sel/held/r21-*`):

| run | alive at 40 / 75 / 110 | deaths | note |
|---|---|---|---|
| `r21-off` (build 2.1, the new part off) | 56 / 12 / 0 of 96 | energy 73 (days 21 to 86), damage 22, water 1 | reported in A's log as "run 2.1 off half: 0/96 at day 110" |
| `r21-on` (the new part on) | 32 / 4 / 0 of 64 | mostly energy, days 19 to 87; damage 14; water 2 | only 8 of 12 worlds have printouts (s8, s10, s11, s12 have error files only); not in A's log |

A's log on the 110-day stage: "of 720 animal-lives in these five generations of the best lists
and the two references, 2 reached day 110", and the 160-day stage "is not run". Counting every
list's printouts (not only the best lists), 8 printouts show one animal alive at day 110 (3.5).

#### 1.6 Builder B's brains

The first brain, worlds 1 to 12, 160 days, 96 animals each (B `pen/out/`):

| run | list | alive at 40 / 75 / 110 / 160 | damage | energy (days) | water (days) |
|---|---|---|---|---|---|
| `eb1-pay.txt` (E-B1) | physics-only, always pays | 6 / 4 / 3 / 0 | 2 | 47 (9 to 112) | 47 (2 to 148) |
| `eb1-set.txt` (E-B1) | physics-only, set-point | 3 / 3 / 2 / 0 | 1 | 47 (9 to 135) | 48 (2 to 30) |
| `r1-pay.txt` (remedy 1) | physics-only, always pays | 6 / 5 / 5 / 1 | 1 | 42 (9 to 138) | 52 (2 to 28) |
| `r1-set.txt` (remedy 1) | physics-only, set-point | 6 / 4 / 1 / 0 | 2 | 36 (9 to 128) | 58 (2 to 108) |
| `r2-pay.txt` (remedy 2) | always pays | 3 / 2 / 1 / 0 | 1 | 27 (11 to 125) | 68 (2 to 80) |
| `r2-set.txt` (remedy 2) | set-point | 2 / 1 / 1 / 0 | 0 | 34 (10 to 135) | 62 (2 to 19) |
| `pl2-pay.txt` | always pays | 1 / 1 / 0 / 0 | 1 | 53 | 42 |
| `r3-pay.txt` (remedy 3) | always pays | 0 at every mark | 0 | 45 (14 to 21) | 51 (3 to 10) |
| `r3-set.txt` (remedy 3) | set-point | 0 at every mark | 0 | 44 | 52 |

B's own table (B `docs/research/27-agent-b-log.md`, "Remedy 1, result") gives E-B1 always-pays
as "6 / 5 / 3 / 0". The file `eb1-pay.txt` gives 4 alive at day 75 (worlds 2, 4 and two in
world 8). Its thirst deaths have median day 4 in every run; its hunger deaths median day 16
(E-B1) and 22 to 24 (remedy 1).

Held-back worlds 41 to 46, 40 days, 48 animals (B `pen/out/held40/`):

| list | alive at 40 | water | energy | damage |
|---|---|---|---|---|
| selected (`best.txt`) | 29 | 9, days 5 to 29 | 10, days 27 to 38 | 0 |
| physics-only (`phys.txt`) | 3 | 21 | 23 | 1 |
| selected, frozen from birth | 0 | 48, days 2 to 35, median 3 | 0 | 0 |
| selected, shuffled | 0 | 48, day 2 | 0 | 0 |

Selection, all 40-day printouts on 30 Nov (worked out here by summing):

| stage | lives | alive at 40 | water | energy | damage |
|---|---|---|---|---|---|
| `sel40` (first brain, 192 printouts) | 6,144 | 1,231 | 2,913, median day 5; 2,148 by day 7 | 1,917, median day 24 | 83, median day 2 |
| `sel3` (remedy 3, 38 printouts, still running) | 1,824 | 14 | 783, days 2 to 22, median 5; 682 by day 7 | 1,020, days 13 to 39, median 16 | 7, days 9 to 16 |

Damage deaths by largest source, all of B's runs: strike 89, rotten pulp 8, comb wall 7, struck
by another animal 3. Remedy 4 (`agentb_ep.rs`) was coded but not built; there are no figures.

#### 1.7 The older minds

Scripted animals in world A (all printouts of each, worked out here by summing; settings vary
by experiment):

| animal | lives | alive at 110 | alive at 160 | alive at 320 | how they die (source) |
|---|---|---|---|---|---|
| grazer | 1,820 | 1,156 | 3 (review3, three grazers) | 0 of 24 | E10: starves about 22 days into the hard season, days 119 to 146 (main `e10`) |
| thrifty grazer | 668 | 391 | 0 | 0 of 24 | E11: starves about day 143; E24 thrifty6, days 60 to 157 |
| idler | 768 | 45 | 28 (E10, old food: idlers that began beside a bush) | not run | energy |
| random one | 1,056 | 0 | 0 | not run | |
| resty | 84 | 52 | 6 | not run | review3 |
| sleeper, six (E26) | 72 | 24 / 23 / 23 per world set | 0 | | energy, days 60 to 156 (floor `e24`, main `e26`) |
| sleeper, eight (E26) | 96 | 27 / 21 / 26 | 0 | | energy, days 33 to 141 |
| table animal (E27) | 96 | 0 | 0 | 0 | water on day 3 (five worlds), energy days 14 to 18 (seven worlds) (six `e27`) |
| table animal two (E30) | 528 | 56 | 0 | 0 | water, energy; after day 110 energy up to day 141, water on day 115 (six `e30`) |
| knower | 2,428 | 2,365 | 2,025 | 413 of 480 | E24 knower12: energy days 308 to 320 |
| patient finder, twelve | | 48 of 48 | 2 to 4 | | energy days 132 to 161 |
| restless finder, eight | | 32 | 3 to 4 | 3 | energy days 143 to 161 |

The reviewers' two cheating minds (`cheat`, `cheat2`, which read hidden truth) kept all 640 of
their animals to day 160 in 160-day runs (main `review6c`, `review6d`).

The old pen (T2), worlds 61 to 100, 480 lives per start, alive at day 60 (main `pen/out/e8`):

| mind | start a / b / c alive at 60 | energy | water | damage |
|---|---|---|---|---|
| old "table" mind | 191 / 224 / 192 | 209 / 185 / 216 (days 20 to 60) | 76 / 71 / 71 | 4 / 0 / 1 (comb wall, pale flesh, strike) |
| table mind, bred list v3 | 440 / 473 / 421 | 26 / 2 / 35 | 14 / 4 / 23 | 0 / 1 / 1 |
| C3d, bred list v3 | 109 / 137 / 24 | 178 / 273 / 237 | 193 / 70 / 219 | |
| forager | 0 / 0 / 0 | | 192 / 404 / 228 | 288 / 76 / 252 (mostly bitter pulp) |

Old pen, worlds 11 to 20, 120 lives per start (main `pen/out/e9`): grazer 107 / 115 / 111 (energy
only); idler 23 / 25 / 22 (energy only); random one 0 (damage on days 1 to 4, by strike).
No death by cold appears in any old-pen printout read here.

`docs/CANDIDATES.md` section 32 (old pen, mean alive of 12 at winter's end, three starts): old
mind 8.0 / 4.2 / 10.3; C3c hand-set tree 0.1 / 0 / 0.1; C3c bred tree 0 / 0 / 0. On seed 1
start a, the bred tree was dead of damage by day 4; the hand tree died of thirst (5 animals,
days 3 to 16) and hunger (7, by day 43).

### 2. What the survivors did that the dead did not

#### 2.1 What is recorded per animal

The judge (`pen/src/judge.rs`, `judge_a_c_text`) prints, per world: alive at the marks, share of
animal-days lived, fat at the end, deaths as cause@day, and 20-day blocks of kJ eaten and
minutes resting, handling and moving per animal-day lived (a world's animals together). With
`--measures on` it adds **measure 4**: per animal and season, minutes a day resting, moving,
handling and near another animal, the share of rest taken in long bouts, and the number of
full days lived; and **measure 3**: per world, the ways of acting that pay, which animal
numbers each holds for, and drinks tried and paid "by N animals".

It does **not** print, keyed to the animal: cause and day of death, fat at any mark, kJ eaten,
meals or drinks, the kinds of food eaten, or distance from water. So cause cannot be read off
for an animal. Here, an animal's cause was matched by order: in each world, the dead animals
sorted by full days lived were paired with the deaths sorted by day. Where two animals died on
the same day of different causes the pairing can be wrong.

#### 2.2 Measure-4 comparisons

Season means over the days each animal lived, in minutes a day (rest / move / handle). Only
worlds where some animals lived and some died are used where marked "mixed worlds". Worked out
here from the printouts named.

| run | group | n | season | rest | move | handle |
|---|---|---|---|---|---|---|
| A `base-40` (own list), mixed worlds, at least 10 spring days | alive at day 40 | 27 | spring | 833 | 482 | 125 |
| | starved | 35 | spring | 750 | 559 | 131 |
| A held-back, own list | alive at day 40 | 21 | spring | 800 | 497 | 143 |
| | starved | 18 | spring | 685 | 603 | 152 |
| A held-back, selected (`best-g09`) | alive at day 40 | 30 | spring | 1,021 | 307 | 112 |
| | starved | 9 | spring | 1,024 | 328 | 88 |
| | damage deaths by day 7 | 7 | spring | 568 | 567 | 305 |
| A selection, 110-day stage | alive at day 110 | 8 | spring / summer / autumn | 1,073 / 1,311 / 992 | 262 / 61 / 135 | 105 / 67 / 313 |
| | starved days 41 to 110 | 2,301 | spring / summer / autumn | 1,073 / 1,210 / 874 | 262 / 85 / 141 | 105 / 145 / 426 |
| B held-back, selected (`held40/best.txt`) | alive at day 40 | 29 | spring | 821 | 117 | 502 (near another: 198) |
| | starved | 10 | spring | 730 | 158 | 552 (near another: 308) |
| B `r1-pay`, world 4 | alive at day 160 | 1 | spring / summer / autumn / hard | 557 / 1,014 / 964 / 573 | 570 / 331 / 211 / 135 | 313 / 94 / 265 / 732 |
| B, animals that lived past 110 and died | | | | | 616 to 855 a day moving | |
| E30 table animal, died after day 110 | | 2 | hard season | 1,396 and 1,360 | | (long-rest share 0.94 and 0.88) |
| E30 table animal, all | | | spring | | about 680 for all, living and dead | |
| E40 majority guesser, no change | alive at day 160 | 85 | spring / hard | 1,245 / 1,339 | 158 / 94 | 37 / |
| | died after day 110 | 9 | spring / hard | 1,242 / 1,392 | 161 / 46 | near another 896 |

B's long lives in 20-day blocks, per animal-day (B `pen/out/r1-pay.txt` and `eb1-pay.txt`, block
lines; one animal per world by then):

| run, world | days 81-100: kJ eaten, rest/handle/move, fat at day 100 | days 101-120 | days 121-140 | days 141-160 | end |
|---|---|---|---|---|---|
| r1-pay, 4 | 2,591; 1,014/264/162; 67,383 | 2,483; 946/342/152; 73,197 | 819; 943/323/174; 52,313 | 401; 20/1,344/76; 13,712 | alive at day 160 |
| r1-pay, 7 | 2,346; 55/1,235/150; 20,273 | 2,507; 364/908/167; 19,451 | 612; 544/499/382 | | energy, day 138 |
| r1-pay, 8 | 2,686; 154/573/713; 5,482 | 3,029; 0/830/610; 1,468 | 2,054; 0/141/1,166 | | energy, day 127 |
| r1-pay, 10 | 2,978; 301/746/393; 29,206 | 2,853; 0/1,007/433; 20,656 | 951; 0/417/1,019 | | energy, day 131 |
| r1-pay, 12 | 1,367; 540/724/177; 11,361 | 2,460; 94/449/871 | | | energy, day 120 |
| eb1-pay, 2 | 2,752; 294/514/632; 2,982 | 1,885; 148/329/857 | | | energy, day 112 |
| eb1-pay, 4 | 3,242; 418/716/306; 46,787 | 2,896; 445/733/262; 51,522 | 901; 492/467/481; 20,037 | 320; 241/219/903 | water, day 148 |
| eb1-pay, 8 | 2,820; 243/378/791; 29,829 | 2,684; 385/414/630 | | | water, day 117 |

In world 4 of `r1-pay` the judge's measure 3 prints "drinks 22805 tried, 343 paid, by 8 animals".

#### 2.3 What the record itself says

- Builder A, "Why they starve between days 40 and 100" (A `27-agent-a-log.md`): generation 14's
  best list in world 4 eats 911 to 1,218 kJ a day, resting 1,041 to 1,284 minutes; the told
  knower eats 2,155 to 2,953 kJ a day "with the same resting". A writes: "My animals take in
  only what lies in reach", and that they strike a great deal "but are never paid for a
  strike, since nothing in the brain links a strike to the fruit it brings down".
- The lead on A's selection (`docs/LOG.md`, A's first selection stage): "Selection moved the
  lists toward moving less (129 to 372 minutes a day against 484); one generation's winner
  moved 95. Damage deaths rose from none to 8 of 48."
- Builder B on E-B1 and remedy 1 (B `27-agent-b-log.md`): a third of animals died of thirst by
  day 6; all 51 thirst deaths had water in sight; hunger deaths fell in two groups (19 ate under
  400 kJ a day while moving 595 minutes; 24 ate 1,667 kJ while moving 1,007); "a thirsty animal
  beside water values something else above drinking in 88% of decisions". B also writes that
  "the few that pass day 30 then live long".
- `docs/CANDIDATES.md` section 34 (the old pen, a trace of one world): the bred tree poisoned
  itself on bitter berries (290 of 426 meals; damage 14.5 over 290 events). The hand tree
  walked instead of eating: 9,630 of 17,886 decisions were walks, 2,198 were tries to eat
  another animal, meals fell under 2 a day against the old mind's 20; four of its five thirst
  deaths held a water place they were sure of, 24 to 70 cells away. The old mind ate 20 meals a
  day and kept all twelve.
- `docs/CANDIDATES.md` section 35 (old mind against C3d, days 1 to 6): share of time resting
  0.48 against 0.94; cells walked 1,164 against 212; meals 20 against 5; dead of thirst before day
  30, 0 of 24 against 8 of 24.
- `docs/CANDIDATES.md` section 36: the bred old mind rests 0.88 to 0.98 of the time and walks 18
  to 229 cells; "the written mind walks itself thin". This section is withdrawn in part.
- `docs/LOG.md`, E41 prediction: "Every animal that has lived through the hard season used the
  told finder's full set of acts."

### 3. After day 110

The days: the hard season of year one is days 110 to 159; day 160 is the first day of year two;
the second hard season is days 270 to 319; the last mark is day 320. Most runs of untold brains
are 40, 110 or 160 days long; none of A's runs went past day 110 and none of B's past day 160.

#### 3.1 Every run in which an animal not told the world's rules reached day 110

| brain, run (file) | world | fat at day 110 (kJ) | alive at day 160 | alive at day 320 | death |
|---|---|---|---|---|---|
| A, `sel/g10/L00-s39` | 39 | 2,533 | run ended at 110 | | not known |
| A, `sel/g11/REF-own-s34` (own list) | 34 | 3,298 | run ended at 110 | | not known |
| A, `sel/g12/L04-s7` | 7 | 2,494 | run ended at 110 | | not known |
| A, `sel/g13/L02-s7` (same lineage, identical figures to the line above) | 7 | 2,494 | run ended at 110 | | not known |
| A, `sel/g12/L07-s16` | 16 | 3,319 | run ended at 110 | | not known |
| A, `sel/g13/L14-s7` | 7 | 3,649 | run ended at 110 | | not known |
| A, `sel/g14/L01-s40` | 40 | 3,229 | run ended at 110 | | not known |
| A, `sel/g14/L09-s40` | 40 | 2,344 | run ended at 110 | | not known |
| B, `eb1-pay` | 2 | world means only: 833 to 51,639 over 3 worlds, mean 27,940 | no | not run | energy, day 112 |
| B, `eb1-pay` | 4 | (fat 51,522 at day 120) | no | not run | water, day 148 |
| B, `eb1-pay` | 8 | | no | not run | water, day 117 |
| B, `eb1-set` | 4 | mean 17,998 over 2 worlds | no | not run | energy, day 131 |
| B, `eb1-set` | 8 | | no | not run | energy, day 135 |
| B, `r1-pay` | 4 | 4,631 to 70,867 over 5 worlds, mean 25,188 (73,197 at day 120) | **yes, 13,712 kJ** | not run | alive when the run ended |
| B, `r1-pay` | 7 | | no | not run | energy, day 138 |
| B, `r1-pay` | 8 | (1,468 at day 120) | no | not run | energy, day 127 |
| B, `r1-pay` | 10 | | no | not run | energy, day 131 |
| B, `r1-pay` | 12 | | no | not run | energy, day 120 |
| B, `r1-set` | 5 | 20,574 | no | not run | energy, day 128 |
| B, `r2-pay` | 5 | 13,092 | no | not run | energy, day 125 |
| B, `r2-set` | 2 | 20,750 | no | not run | energy, day 135 |
| table animal two (E30), six and eight animals | 7 worlds | | 0 of 56 | 0 | energy up to day 141; at six animals in worlds 11 and 14, thirst on day 115 "just after lying down" (`docs/LOG.md`, E30) |

All B runs are worlds 1 to 12, which are building worlds. The A runs are building worlds 1 to
40. No held-back run of either builder was longer than 40 days.

Worked out here: the eight A animals had 2,344 to 3,649 kJ of fat at day 110. Lying still costs
about 1,290 kJ a day (64,500 kJ over 50 days, `docs/LOG.md` E23), so this fat lasts about 2 to 3
days without food. The `r1-pay` world-4 animal lost 38,601 kJ over days 140 to 160 (52,313 minus
13,712), about 1,930 a day; at that rate its 13,712 kJ would last about 7 more days. That is a
projection, not a run.

#### 3.2 Told and scripted animals past day 110

| animal | alive at 110 | fat at 110 (kJ) | alive at 160 | alive at 320 | deaths after 110 |
|---|---|---|---|---|---|
| told finder, no change | all | 88,082 to 108,037 (world means) | all | all (96 of 96 in each 320-day run) | none |
| told finder, harm on day 200 | 192 of 192 | | 192 | 2 | energy, days 282 to 320 |
| told finder, harm on day 45 | 288 of 288 | 26,238 to 89,973 (with the learner) | 183 | not run | energy, days 130 to 160 |
| learner, harm on day 45 | 288 of 288 | as above | 184 | not run | energy, days 128 to 154 |
| learner, changed worlds, 320 days | | | most | | energy, days 283 to 320 |
| resting animal, E39 / E40 | 136 / 223 of 288 | | 39 / 149 | not run | energy up to day 159 / 160 |
| majority guesser, no change, E40 | | 47,787 to 106,527 | 255 of 288 (fat 11,729 to 55,758) | not run | energy up to day 160 |
| untold finder, harm on day 200 | 192 of 192 | | 192 | 0 | damage, days 201 to 204 |
| knower, twelve (E24) | 48 | | 48 | 43 to 44 | energy, days 308 to 320 |
| knower, six | all | 163,775 (the body's limit) | all | all | none |
| patient finder, six / eight | all | 137,007 to 163,164 / 88,082 to 111,094 | all | all | none |
| patient finder, twelve | 48 | 23,991 to 38,358 | 2 to 4 | | energy, days 132 to 161 |
| restless finder, eight | 32 | 66,162 to 91,617 | 3 to 4 | 3 | energy, days 143 to 161 |
| thrifty grazer, six | about 23 to 24 | 10,793 to 77,918 | 0 | | energy up to day 157 |
| grazer, six (E24) | 21 to 22 | 13,150 to 29,750 | 0 | | energy up to day 135 |
| sleeper, six (E26) | 23 to 24 per world set | 10,793 to 35,715 | 0 | | energy up to day 156 |
| sleeper, eight (E26) | 21 to 27 | 9,270 to 21,881 | 0 | | energy up to day 141 |
| older finders, E14 | 8 per world | about 70,700 | 0 | | days 144 to 159 |

Sources: six `e28` to `e38`; seven `e39`, `e40`; floor `e23` to `e26`; main `e14` to `e22`,
`e26`, `review3`, `review6`.

Deaths after day 110 by cause, over every printout read: energy in every run except three
thirst deaths (table animal two, day 115; B `eb1-pay`, days 117 and 148) and the untold finder's
damage deaths after a change on day 200. No death after day 110 is from cold, because the
world names no death by cold.

---

## Reading

What I make of the record above. This is opinion.

1. **The two untold brains die young, and of different things at different ages.** Thirst kills
   in the first week (days 2 to 7, median day 4 to 5) and hunger in weeks two to six. Damage is a
   small share except in A's selected lists, where it rose under selection and comes almost
   all from bare strikes on days 1 to 3. With learning frozen or the list shuffled, both
   builders' animals die of thirst by day 3, which says the drinking is learned in the first
   days of life and not packed into the list.
2. **Selection shifts the deaths later; it does not remove them.** A's 110-day stage killed
   most selected animals between days 41 and 110 by hunger (2,172 of 3,113 hunger deaths in that
   band, worked out from the table: 1,531 plus 641). The one figure that compares what
   survivors ate with what the dead ate (A's "why they starve") points at food behind a strike,
   not at time spent.
3. **On question 2 the record is thin.** The measure-4 figures do not separate survivors from
   the dead in any consistent way. Under A's own list survivors moved less in spring (about 80
   to 100 minutes a day less); under A's selected list they did not differ; B's survivors moved
   a little less and stayed further from other animals. The comparison is not like for like:
   an animal that died on day 20 is averaged over a different part of spring than one that
   lived to day 40. Nothing per animal says what it ate or drank, so the obvious question (did
   survivors drink earlier and eat more?) cannot be asked of the outputs.
4. **On question 3, the answer is no, not only told animals reached day 110.** Seven distinct
   A animals (eight printouts), thirteen B lives and 56 table animals did. But none of them
   was fat: A's had about 2,500 to 3,600 kJ against about 55,000 needed, and they were never run
   further. B's had more, up to about 70,000 in one world, and still died between days 112 and
   148, all but two of hunger. The one B animal alive at day 160 was fattest at day 120 (73,197
   kJ), rested the most in days 101 to 140, then spent days 141 to 160 almost all "handling"
   (1,344 minutes a day) while eating 401 kJ a day; by the rate of loss it would have died
   within about a week.
5. **This is awkward for one line of the plan.** `docs/research/28-what-the-first-brains-showed.md`
   lists, under "What nobody has shown", "An animal not told the world's rules alive at day
   160". The file `r1-pay.txt` shows one: B's physics-only list (unselected) with remedy 1, world
   4, alive at day 160 with 13,712 kJ. It is a building world, one animal of 96, at the very end
   of its run, and B's own table records it ("6 / 5 / 5 / 1"). The line in file 28 is right if it
   means held-back worlds or a life through to year two; as written, the record contradicts it.
6. **Past day 160 only told animals have ever lived.** Every life recorded at day 320 is a told
   finder, a learner or resting variant of it, or the knower. Even told animals in the present
   world lose fat steadily in year two, and any extra burden (a harmful food from day 45, more
   animals, the restless setting) kills them by hunger in the hard season.

---

## Not known

- **Cause and day of death per animal, with what it ate and drank.** The judge does not print
  them keyed to the animal. Needed from the judge, per animal: cause and day of death; fat at
  each mark; kJ eaten and meals by material; drinks tried and paid; mean distance to the
  nearest water; and the 20-day blocks per animal, not per world. With these, question 2 can
  be answered by comparing animals in the same world over the same days.
- **What happens after day 110 to any animal of Brain A.** None of A's runs went past day 110;
  the 160-day stage was not run. A 160-day run of the eight lists in section 3.1 on their own
  worlds would answer it.
- **Whether B's world-4 animal would have lived the hard season of year two, or even day 170.**
  The run ended at day 160. A 320-day run of `r1-pay` on world 4 would answer it.
- **Any untold animal past day 110 on held-back worlds.** Every held-back run of either builder
  was 40 days long.
- **The per-animal fat at day 110 in B's runs** where more than one world had a living animal:
  the judge prints only the mean, lowest and highest over worlds.
- **What `r21-on` (A's build 2.1 with its new part on) shows in full.** Four of its twelve worlds
  have no printout and A's log does not report it.
- **Why the table animals at six died of thirst on day 115 just after lying down**, and why B's
  `eb1-pay` animal in world 4 died of thirst on day 148 with about 20,000 kJ of fat at day 140.
  The record gives no cause; a trace of each animal would.
- **Which of the two figures for E32's first hunger death is right in the LOG's sense**: the LOG
  says day 298, the files say day 282. Re-reading which runs the LOG sentence covered would
  settle it.
- **E41 (a told finder limited to one-act foods).** Its printouts are empty; no numbers exist.
- **Death by cold.** Not measurable as named: world A folds harm from cold into damage, and the
  largest-source line has never named cold in any printout read here. Whether cold contributes
  to any damage or hunger death is unknown.
