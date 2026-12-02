# 6. The inherited numbers

This document answers three questions and nothing else:

1. What is each inherited number? For Builder A's brain and each of Builder B's brains: every
   slot, its name, what the code does with it, its value in the physics-only list, in the
   builder's own hand-set list, and after selection. Also the earlier bred constants of the
   brains C3c and C3d, hand value against bred value.
2. Which numbers were ignored?
3. Do separate selection runs arrive at the same values?

How selection itself works (population, score, worlds, machine time) is document 8. This
document gives the numbers.

## Terms used here

- **The pen**: the small simulated world, in the folder `pen/`, in which the animals of this
  work live. A **world** is one generated map, named by its seed number (1, 2, 3 ...). Eight
  animals are put in each world. A pen year has 160 days; the hard season starts on day 110.
- **The judge**: the command (`fickle-pen judge`) that runs animals in worlds and reports how
  many are alive, what they died of and the **share of animal-days lived** (each animal counts
  the days it was alive, up to the length of the run, over the most possible).
- **Brain**: the program that chooses an animal's acts. It may learn during the animal's life.
- **Inherited numbers, inborn list, list**: the numbers a brain is born with, at most 64,
  handed to it by the judge from a text file (`--inborn FILE`). The judge rounds every number
  to a multiple of 1/256 and holds it between -8 and 8 (`docs/ML-TASK.md` section 4.4). A
  **slot** is one place in the list, counted from 0.
- **Physics-only list**: a list derived only from the body's own facts on the page
  `docs/BODY-NUMBERS.md` (sizes, costs a minute, death lines), handed to both builders alike.
  Where a slot has no body meaning, the rules allowed 0, 1, 2 or a half.
- **Own list, hand-set list**: a list the builder set by hand or by small trials.
- **Builder A, Builder B**: two Claude agents, each building one brain on its own git branch
  (`brain-a`, worktree `agent-a5781f3f600cdd615`; `brain-b`, worktree `agent-a2660f8038b78f530`).
  Neither saw the other's work. Their figures are as they reported them unless said otherwise;
  the lead did not rerun them, except where noted.
- **Selection**: the procedure the owner directed on 29 Nov (`docs/LOG.md`, "First results
  from both brains, and the owner's direction on instinct"): a population of lists, each run
  on **building worlds** (seeds 1 to 40) that change every generation, ranked by animal-days
  lived and nothing else; the better lists kept and varied. Worlds 41 to 60 are **held back**
  and never used in selection. A **generation** is one round of scoring and breeding.
- **Breeding**: the earlier, different procedure (26 to 28 Nov) run by the tool `evolve`
  (`pen/src/evolve.rs`) on the brains C3c, C3d, N1, N2 and the old "table" mind, scored on
  small one-animal test grounds ("small situations", named T1 to T11) and, later, the big
  pen. See document 8 for its score.
- **Remedy**: Builder B's name for each successive change to its brain's design.

---

## The record

### 6.1 Where the lists are

| list | file | as read for this document |
|---|---|---|
| A, physics-only | `agent-a5781f3f600cdd615/docs/research/27-inborn-physics.txt` | 61 numbers |
| A, own | `agent-a5781f3f600cdd615/docs/research/27-inborn-own.txt` | 61 numbers |
| A, best of generation 9 (end of 40-day stage) | `agent-a5781f3f600cdd615/pen/out/a/best-g09.inb` | 61 numbers; identical to list L10 of `pen/out/a/sel/g09.json` (checked here) |
| A, best of generation 14 (end of 110-day stage) | `agent-a5781f3f600cdd615/pen/out/a/best-g14.inb` | 61 numbers; identical to list L01 of `sel/g14.json` (checked here) |
| A, every list of every generation | `agent-a5781f3f600cdd615/pen/out/a/sel/g00.json` to `g14.json` | 16 lists each |
| B, physics-only (remedy-1 brain) | `agent-a2660f8038b78f530/docs/research/agentb/physics-pay.txt`, `physics-set.txt` | 38 numbers each; they differ only in slot 0 (0 or 1) |
| B, physics-only (remedy-3 and remedy-4 brains) | `docs/research/agentb/b3-physics-pay.txt`, `b3-physics-set.txt` | 40 numbers each |
| B, best of the remedy-1 selection (generation 11) | `docs/research/agentb/sel40-best.txt` | 38 numbers; identical to `pen/out/sel40/best.txt` and to `pen/out/sel40/g11-11.txt` (checked here) |
| B, every list of the remedy-1 selection | `agent-a2660f8038b78f530/pen/out/sel40/gGG-KK.txt` (generation GG, list KK), `population.txt` (the next population, generation 12, never scored) | 16 lists a generation, 12 generations |
| B, every list of the remedy-3 selection | `pen/out/sel3/gGG-KK.txt`, `population.txt` | generations 0 and 1 complete, 7 lists of generation 2 written (6 scored) when read on 30 Nov 02:19; no file had been written since 01:53 |

Builder B kept **no hand-set list apart from its physics-only list**. Its log says of the ten
slots with no body meaning: "They are set to 0, 1, 2 or a half. They were not chosen by any
run" (`27-agent-b-log.md`, "The physics-only list"). It did change four places by hand while
building on world 1 (same log, "Building on world 1"): "place 6, the horizon, 2.1445 to 0.5
(step 3); place 21, walk length, 2 blocks ...; the priors moved to places 22 to 37", all
"from BODY-NUMBERS or allowed constants, none tuned on a run's score". So B's log table of
the list (slot 6 = 2.1445, priors at 21 to 36) is not the file that was run (slot 6 = 0.5,
walk length at 21, priors at 22 to 37).

### 6.2 Builder A's brain (`brain-a`)

Source: `agent-a5781f3f600cdd615/pen/src/brains/brain_a.rs`, branch `brain-a` at 17ff609. The
brain reads slot `k` through `fn n(&self, k: usize) -> f64 { self.inb.get(k).copied().unwrap_or(0.0) }`
(line 619), so a slot missing from the file reads 0. `sq(k)` is the slot squared. In brief,
the brain predicts what each offered act will do to the body (a slow, general part and a fast
memory per look of a thing) and chooses the act whose predicted changes, weighed by present
need, are worth most per minute.

**Table 6.1. What each of A's slots does.** "Line" is the line number in `brain_a.rs`.

| slot | name in code | what the code does with it (quoted) | line |
|---|---|---|---|
| 0 | `I_A_RES` | weight of a predicted change of reserve: `s * self.n(I_A_RES) * (b[O_RES] + af * b[O_FRES]) / mr` (mr = reserve now) | 912 |
| 1 | `I_A_WAT` | weight of a change of water owed: `self.n(I_A_WAT) / (self.n(I_L_WAT) - x).max(guard())` | 877 |
| 2 | `I_A_DMG` | weight of predicted damage: `-s * self.n(I_A_DMG) * dmg / md` | 912 |
| 3 | `I_A_TIRED` | `let at = self.sq(I_A_TIRED); let tired = -s * at * at * b[O_TIRED];` (weight = slot to the fourth power) | 913-914 |
| 4 | `I_A_COLD` | `let cold = -s * self.sq(I_A_COLD) * b[O_COLD];` (weight = slot squared) | 915 |
| 5 | `I_L_WAT` | the water reading at which the brain counts death, in the line of slot 1 | 877 |
| 6 | `I_L_DMG` | `let md = (self.n(I_L_DMG) - body[2]).max(g);` | 908 |
| 7 | `I_S_ROOT` | value units: `let x = self.sq(I_S_ROOT); x * x` (S = slot to the fourth power), multiplies every body term but not the novelty, optimism or place terms | 627-628 |
| 8 | `I_H_ROOT` | horizon of the learned future: `let h = self.sq(I_H_ROOT).max(1.0); let gamma = (1.0 - 1.0 / h).max(0.0);` | 1036-1037 |
| 9 | `I_ALPHA` | step of the slow part: `let step = alpha / norm.max(guard());` | 926, 932 |
| 10 | `I_KB` | `let trust_slow = if n + kb > 0.0 { kb / (n + kb) } else { 1.0 };` | 837 |
| 11 | `I_KAPPA` | `if miss[c] > kappa * (m.dev[c] + guard()) { m.n = c0;` (a surprise resets the fast memory's count) | 992-993 |
| 12 | `I_C0` | the count kept after a surprise, same line | 980, 993 |
| 13 | `I_FLOOR_ROOT` | `let floor = 1.0 / self.sq(I_FLOOR_ROOT).max(1.0);` then `let rate = (1.0 / m.n).max(floor);` | 981, 999 |
| 14 | `I_BETA` | novelty bonus: `self.n(I_BETA) / (d * d)` (d = 1 + times met) | 850 |
| 15 | `I_V_CHANGED` | `self.n(I_V_CHANGED) * b[O_CHANGED] / (d * d)` | 919 |
| 16 | `I_EPS_ROOT` | `let pick = if self.learning && d.f(0) < self.sq(I_EPS_ROOT) {` (chance of a random act = slot squared) | 1568 |
| 17 | `I_DIS` | `+ self.n(I_DIS) * unc` (weight of the two slow copies' disagreement) | 919 |
| 18 | `I_TRUNK` | `held_len_m = h[P_LEN].max(0.0) * self.n(I_TRUNK);` | 679 |
| 19 | `I_R_EXTRA` | reach beyond a part: `... - (x.plen + self.n(I_R_EXTRA) + held_len_m)` | 690 |
| 20, 21 | `I_DAY_A`, `I_DAY_B` | minutes in a day: `(a * a * a * self.n(I_DAY_B)).max(1.0)`; used only for the damage trace's time (line 1198) and the 5-day blocks of the build prints (line 645) | 632 |
| 22 | `I_W_PLACE` | `if worth <= self.n(I_W_PLACE) { return; }` (a place is remembered only above this worth) | 1084 |
| 23-32 | `I_SCALE_T + k` | square roots of the scales of the ten target amounts (reach gap, length, width, hardness, weight, edge, end area, wet, still, distance): `amount(out, cnt, F_T + k * NS, v, self.sq(I_SCALE_T + k));`; slots 24 to 29 also scale what a part holds (line 754) | 748 |
| 33-34 | `I_SCALE_P`, `+1` | scales of the part's length and strength | 761-762 |
| 35-46 | `I_SCALE_B + k` | scales of the twelve body amounts (reserve, water, damage, tiredness, fullness, light, day length, temperature, intake trace, damage trace, best water on offer, best reserve on offer): `let sc = self.sq(I_SCALE_B + k);` | 768 |
| 47-49 | `I_SCALE_PL + k` | scales of a remembered place's distance, water got there, energy got there | 777 |
| 50 | `I_T_HOUR` | `let th = self.sq(I_T_HOUR).max(1.0);` time of the intake trace | 1195-1197 |
| 51 | `I_OPT` | optimism for the untried: `self.n(I_OPT) * drive / (d * d)` | 897 |
| 52 | `I_G_RES` | in the drive: `let r = s * self.n(I_A_RES) * self.n(I_G_RES) / body[0].max(g);` | 889 |
| 53 | `I_G_WAT` | in the drive: `let w = s * self.n(I_G_WAT) * self.water_w(body[1]);` | 890 |
| 54 | `I_A_F` | `let af = if walk { 0.0 } else { self.n(I_A_F) };` (weight of the learned future in every value) | 910 |
| 55 | `I_X0_W` | `if x < self.n(I_X0_W) { return 0.0; }` (water owed below this counts nothing) | 874 |
| 56 | `I_FRONT` | `let fr = (self.n(I_FRONT) + 0.5).max(0.0) as i32;` (blocks out for walks to unvisited blocks, rounded to a whole number) | 1462 |
| 57 | `I_A_PROM` | `pr = su * (self.n(I_A_PROM) * self.water_w(body[1]) * x.pl[1] + ...` (water a remembered place promises) | 1552 |
| 58 | `I_V_RATE` | `1.0 + self.n(I_V_RATE) * (self.act_min[...].max(1.0) - 1.0)` (1: value per minute of the act; 0: per act) | 882 |
| 59 | `I_A_LOOK` | `v = (v0 + op + a_look * (vh + oh)) / (self.mins(0) + a_look * self.mins(ACT_TAKEIN));` (an approach valued with the take-in it allows) | 1512 |
| 60 | `I_A_PROM_E` | `... + self.n(I_A_PROM_E) * self.n(I_A_RES) * x.pl[2] / body[0].max(g)` (energy a place promises) | 1552 |
| 61 | `I_A_MAKE` | added after selection (build 2.1): weight of what an act was seen to make takeable, line 1543. No list used in selection has this slot; it reads 0 | 1519, 1543 |

**Table 6.2. A's values.** File values (several slots hold a root; Table 6.1 gives the
power). The range columns are the smallest and largest value of that slot among the 16 lists
of a generation, read from `sel/gNN.json` here. "Ratio" is (range in generation 14) over
(range in generation 0), worked out here; "-" where generation 0 had no spread.

| slot | name | physics | own | best g9 | best g14 | g0 range | g9 range | g14 range | ratio |
|---|---|---|---|---|---|---|---|---|---|
| 0 | A_RES | 1 | 1 | 1 | 1 | 0.8867..1.0234 | 0.8242..1 | 1..1 | 0.00 |
| 1 | A_WAT | 1 | 1 | 1.0273 | 1.1328 | 0.8164..1.0742 | 1.0273..1.3203 | 1.0273..1.332 | 1.18 |
| 2 | A_DMG | 1 | 1 | 1.0703 | 0.7656 | 0.8984..1.1484 | 0.9062..1.3008 | 0.7656..1.0703 | 1.22 |
| 3 | A_TIRED root | 0.2109 | 0.2461 | 0.2461 | 0.2461 | 0.2109..0.2461 | 0.1797..0.2461 | 0.2461..0.2852 | 1.11 |
| 4 | A_COLD root | 0.1445 | 0.1406 | 0.1094 | 0.0703 | 0.1172..0.1445 | 0.0742..0.1094 | 0.0703..0.082 | 0.43 |
| 5 | L_WAT | 1.5 | 1.5 | 1.1289 | 1.3477 | 1.2812..1.7695 | 1.1289..1.5 | 0.9492..1.3477 | 0.82 |
| 6 | L_DMG | 1 | 1 | 1.1602 | 1.2852 | 1..1.1953 | 0.8516..1.2578 | 1.1602..1.332 | 0.88 |
| 7 | S_ROOT | 7.1602 | 7.1602 | 8 | 8 | 5.9688..7.1602 | 6.4336..8 | 6.8555..8 | 0.96 |
| 8 | H_ROOT | 8 | 7.75 | 7.2227 | 7.082 | 7.082..8 | 6.4609..8 | 7.082..8 | 1.00 |
| 9 | ALPHA | 0.5 | 0.25 | 0.2383 | 0.2383 | 0.2461..0.5 | 0.2031..0.2891 | 0.2305..0.2812 | 0.20 |
| 10 | KB | 1 | 2 | 1.8672 | 1.5273 | 1..2.2148 | 1.5273..2.2148 | 1.5273..1.8867 | 0.30 |
| 11 | KAPPA | 2 | 3 | 4.6094 | 4.2617 | 1.7109..3.0117 | 2.5977..4.6094 | 3.1211..4.6094 | 1.14 |
| 12 | C0 | 1 | 1 | 1.0742 | 1.0742 | 0.8516..1.2344 | 0.8438..1.2734 | 0.8047..1.2852 | 1.26 |
| 13 | FLOOR_ROOT | 2 | 4 | 4.8828 | 3.5586 | 2..4.25 | 3.1172..4.8828 | 3.5586..4.8008 | 0.55 |
| 14 | BETA | 3 | 3 | 3 | 3 | 3..3.3633 | 2.8164..3.2891 | 3..3.2891 | 0.80 |
| 15 | V_CHANGED | 1 | 1 | 0.8281 | 0.8672 | 0.9219..1.1953 | 0.8281..1.1328 | 0.8672..1.0312 | 0.60 |
| 16 | EPS_ROOT | 0 | 0.125 | 0.1484 | 0.1484 | 0..0.1289 | 0.1289..0.1758 | 0.1484..0.2109 | 0.48 |
| 17 | DIS | 1 | 1 | 1.0039 | 1.0039 | 0.8281..1.0508 | 0.8281..1.1953 | 0.9102..1.0547 | 0.65 |
| 18 | TRUNK | 0.3516 | 0.3516 | 0.3711 | 0.375 | 0.332..0.4375 | 0.3125..0.4375 | 0.3594..0.4023 | 0.41 |
| 19 | R_EXTRA | 0.3008 | 0.3008 | 0.2617 | 0.2109 | 0.2773..0.3711 | 0.2344..0.3008 | 0.1836..0.2617 | 0.83 |
| 20 | DAY_A | 8 | 8 | 8 | 8 | 6.4531..8 | 6.8086..8 | 6.9414..8 | 0.68 |
| 21 | DAY_B | 2.8125 | 2.8125 | 2.5312 | 3.4609 | 2.8125..2.9102 | 2.5312..3.375 | 2.0703..3.7109 | 16.80 |
| 22 | W_PLACE | 3 | 2 | 1.7773 | 1.7773 | 1.8125..3.0312 | 1.6875..1.7773 | 1.6367..2.1016 | 0.38 |
| 23 | scale: reach gap | 0.5469 | 0.5469 | 0.5469 | 0.4492 | 0.457..0.6406 | 0.4375..0.6406 | 0.375..0.5469 | 0.94 |
| 24 | scale: length | 1.0703 | 1 | 0.8008 | 0.8008 | 0.832..1.207 | 0.6875..1 | 0.6484..1.1094 | 1.23 |
| 25 | scale: width | 0.4766 | 0.4805 | 0.3867 | 0.3867 | 0.3867..0.5664 | 0.3867..0.3867 | 0.375..0.4805 | 0.59 |
| 26 | scale: hardness | 1.4141 | 1.4141 | 1.4141 | 1.4141 | 1.168..1.7461 | 1.1445..1.4336 | 1.1445..1.5859 | 0.76 |
| 27 | scale: weight | 0.2656 | 0.2656 | 0.2656 | 0.2461 | 0.2617..0.2812 | 0.2305..0.2852 | 0.2461..0.2969 | 2.60 |
| 28 | scale: edge | 0.7734 | 0.7734 | 0.6914 | 0.6953 | 0.6914..0.9414 | 0.6914..0.8242 | 0.6914..0.7734 | 0.33 |
| 29 | scale: end area | 0.0703 | 0.0703 | 0.1016 | 0.0742 | 0.0586..0.0859 | 0.0664..0.1016 | 0.0742..0.1016 | 1.00 |
| 30 | scale: wet | 1 | 1 | 1.1484 | 0.8867 | 0.8672..1 | 0.8711..1.1484 | 0.7461..1.0625 | 2.38 |
| 31 | scale: still | 1 | 1 | 1.3516 | 1.7461 | 0.8594..1.2188 | 0.9766..1.3516 | 1.3516..2.1641 | 2.26 |
| 32 | scale: distance | 1 | 1 | 1.082 | 0.9141 | 0.9727..1.082 | 0.9141..1.082 | 0.8906..1.1289 | 2.18 |
| 33 | scale: part length | 0.5469 | 0.5469 | 0.5625 | 0.5234 | 0.5469..0.6641 | 0.5469..0.6953 | 0.5117..0.6836 | 1.47 |
| 34 | scale: part strength | 0.707 | 0.707 | 0.8359 | 0.8359 | 0.707..0.8711 | 0.707..0.9336 | 0.707..0.9648 | 1.57 |
| 35 | scale: reserve | 1 | 1 | 1.1133 | 1.0859 | 0.8398..1 | 1.0547..1.1133 | 0.9727..1.2695 | 1.85 |
| 36 | scale: water | 1.2266 | 1.2266 | 1.2266 | 1.2266 | 1.0312..1.2266 | 1.1133..1.2266 | 0.9297..1.2266 | 1.52 |
| 37 | scale: damage | 1 | 1 | 1.1445 | 1.1445 | 1..1.2422 | 1.082..1.2383 | 0.9688..1.3477 | 1.56 |
| 38 | scale: tiredness | 1 | 1 | 1 | 1 | 1..1 | 0.6914..1 | 0.8789..1.0586 | - |
| 39 | scale: fullness | 1 | 1 | 1.0273 | 1.418 | 0.8555..1 | 1.0273..1.3086 | 1.0742..1.5273 | 3.14 |
| 40 | scale: light | 1 | 1 | 0.9492 | 0.9609 | 1..1 | 0.9492..1 | 0.8281..1.1602 | - |
| 41 | scale: day length | 1 | 1 | 1 | 1 | 0.8516..1.2383 | 0.8711..1.1289 | 0.9219..1.1875 | 0.69 |
| 42 | scale: temperature | 0.9766 | 1 | 0.9297 | 0.7891 | 0.7852..1.125 | 0.8984..1.0742 | 0.7891..0.9297 | 0.41 |
| 43 | scale: intake trace | 1 | 1 | 0.7227 | 0.8867 | 0.8594..1.1172 | 0.7227..1.4844 | 0.8867..1.3672 | 1.86 |
| 44 | scale: damage trace | 0.3164 | 1 | 0.9648 | 1.0117 | 0.2812..1 | 0.7422..1.1953 | 0.8945..1.0117 | 0.16 |
| 45 | scale: best water on offer | 0.543 | 0.5469 | 0.5859 | 0.5859 | 0.543..0.6641 | 0.5352..0.668 | 0.5586..0.5859 | 0.23 |
| 46 | scale: best reserve on offer | 0.0195 | 0.0312 | 0.0391 | 0.043 | 0.0156..0.0312 | 0.0312..0.043 | 0.0391..0.0508 | 0.75 |
| 47 | scale: place distance | 1 | 1 | 0.9922 | 0.9141 | 0.9297..1.082 | 0.75..0.9922 | 0.7734..0.9922 | 1.44 |
| 48 | scale: place water | 0.543 | 0.5469 | 0.5117 | 1.1172 | 0.4375..0.6211 | 0.5117..0.9453 | 0.4492..1.1172 | 3.64 |
| 49 | scale: place energy | 0.0195 | 0.0312 | 0.0273 | 0.0273 | 0.0195..0.0312 | 0.0234..0.0352 | 0.0273..0.043 | 1.33 |
| 50 | T_HOUR | 8 | 7.75 | 7.0586 | 6.7305 | 6.2734..8 | 6.2227..7.4648 | 6.7305..8 | 0.74 |
| 51 | OPT | 0.0117 | 0.0312 | 0.0391 | 0.0312 | 0.0117..0.0352 | 0.0312..0.043 | 0.0273..0.0547 | 1.17 |
| 52 | G_RES | 0.0078 | 0.0117 | 0.0156 | 0.0156 | 0.0078..0.0156 | 0.0117..0.0156 | 0.0078..0.0156 | 1.00 |
| 53 | G_WAT | 0.293 | 0.293 | 0.3672 | 0.3672 | 0.25..0.3164 | 0.2383..0.375 | 0.3672..0.4492 | 1.24 |
| 54 | A_F | 0 | 0 | 0 | 0 | 0..0 | 0..0 | 0..0 | - |
| 55 | X0_W | 0.293 | 0.293 | 0.293 | 0.293 | 0.2695..0.293 | 0.2617..0.293 | 0.2383..0.3086 | 3.00 |
| 56 | FRONT | 2 | 2 | 2 | 1.7969 | 1.6406..2.4531 | 2..2.2734 | 1.7969..2.5039 | 0.87 |
| 57 | A_PROM | 1 | 1 | 1 | 1 | 0.9023..1 | 0.9922..1.0742 | 0.9102..1.1445 | 2.40 |
| 58 | V_RATE | 1 | 1 | 1 | 1 | 0.9023..1.2422 | 0.918..1.1016 | 0.5898..1 | 1.21 |
| 59 | A_LOOK | 1 | 1 | 1.0859 | 1.0859 | 1..1.2109 | 0.9258..1.0859 | 0.9258..1.0859 | 0.76 |
| 60 | A_PROM_E | 0 | 0 | 0 | 0 | 0..0 | 0..0 | 0..0 | - |

How A derived the physics-only values and its own, line by line, is its log
(`27-agent-a-log.md`, "The two inborn lists (56 numbers each)"; slots 56 to 60 were added
later, "The lead's rulings on experiment 1"). Examples of its derivations: slot 7, "22,519 /
8.56 = 2,631; root of root 7.160"; slot 20-21, "1,440 = 8^3 x 2.8125"; slot 51 (optimism),
"2 x 3 / 516 = 0.0117" in the physics list against 0.03125 in its own; slots 9 to 13, "no body
number" (0.5, 1, 2, 1, 2 in the physics list). Slot 60 was set to 0 in both lists by measured
remedy ("Remedy 1 ... both lists now carry A_PROM_E = 0").

Counts, worked out here from the files: the best list of generation 9 differs from A's own
list in 45 of 61 slots (A's log says "differs from my own list in 45 numbers"); the best of
generation 14 differs from own in 47 and from the best of generation 9 in 33.

Two places where A's log names a slot differently from the code, found here:
- Log: "the reserve weight in the place memory 1.5 to 1.13". The only slot that is 1.5 in
  A's own list and 1.1289 in the generation-9 best is slot 5, `I_L_WAT`, the water death line
  used in the water weight (line 877), not a reserve weight.
- Log: "the scale of one target 1 to 0.72". The slot that goes from 1 to 0.7227 is slot 43,
  the scale of the intake trace, a body amount, not a target amount.

### 6.3 Builder B's brains (`agentb`, three versions, and `agentb-ep`)

B built four versions of one brain; three have lists and code:
- **Remedy 1** (with per-act place records): `pen/src/brains/agentb.rs` at commit 9a690ed,
  38 slots. In brief: a memory per look and act of what the act did, read-outs that predict
  each reading's discounted change, worth = read-outs times the drive's slope now, and a
  chooser with a bonus, a seeded jitter and an inborn leaning per act number. **The only
  B brain selected to the end.**
- **Remedy 3** (critic and doer): `agentb.rs` at the branch tip 09caab9, 40 slots. No
  prediction of outcomes; one bounded measure of the body; a critic and preferences moved by
  surprise. Its selection was started and is unfinished.
- **Remedy 4** (episodic worth): `pen/src/brains/agentb_ep.rs`, 40 slots, "coded but not yet
  built or run" (`27-agent-b-log.md`, "Where I am"). No list was ever run in it.

(Remedy 2 was built, failed and was taken out; its code is kept as
`pen/out/agentb-remedy2.rs.txt`. It had no selection.)

All three read a slot through the same `fn n(&self, k)` with `unwrap_or(0.0)`. A time is
stored as the square root of days: `fn minutes(&self, k)` returns `q * q * q * q * v * v`
with q = slot 5 (remedy 1 lines 266-270; remedy 3 lines 220-224).

**Table 6.3. What each of B's slots does.** R1 = remedy 1 (9a690ed `agentb.rs`), R3 =
remedy 3 (09caab9 `agentb.rs`), R4 = remedy 4 (`agentb_ep.rs`). Line numbers are of the file
named.

| slot | R1 name and use (quoted) | R3 (and R4 where different) |
|---|---|---|
| 0 | `I_SET` reserve set-point: `let w0 = (1.0 / (r * r) - self.n(I_SET)).max(0.0);` (320) | `(1.0 / (1.0 + r) - self.n(I_SET) / 2.0).max(0.0)` (R3 274; R4 234) |
| 1 | `I_LW` water death line: `-Self::toward_line(needs[1], self.n(I_LW))` (321) | `let uw = unit(needs[1], self.n(I_LW));` (R3 276; R4 236, also 251) |
| 2 | `I_LD` damage death line, same line (321) | `unit(needs[2], self.n(I_LD))` (R3 277; R4 237) |
| 3 | `I_WT` tiredness weight: `-self.n(I_WT)` (321) | `self.n(I_WT) * needs[3].max(0.0)` (R3 278; R4 238) |
| 4 | `I_WC` cold weight: `-self.n(I_WC)` (321) | `self.n(I_WC) * needs[4].max(0.0)` (R3 278; R4 238) |
| 5 | `I_DAYQ` fourth root of a day's minutes, in `minutes()` (267) | same (R3 221; R4 190) |
| 6 | `I_HOR` discount: `let gamma = hor / (hor + m);` (777-778); trace fade (981-983) | same (R3 530-531, 688-690; R4 424, 609-611) |
| 7 | `I_TRACE` trace length: `let fade = (hor / (hor + m)) * (tr / (tr + m));` (982-983) | same (R3 689-690; R4 610-611) |
| 8 | `I_FORGET` forgetting: `let keep = fg / (fg + m);` (414-415), `let mu = (fg / (fg + m)).max(G);` (779-780) | same (R3 532-533; R4 426) |
| 9 | `I_P0` the fit's starting spread: `p[i * NF + i] = p0;` (303-306) | same (R3 257, 534; R4 219, 428) |
| 10 | `I_SURP` surprise cap: `let omega = (e / (self.surp + G)).max(1.0).min(self.n(I_SURP).max(1.0));` (799) | R3 `I_ALPHA`, preferences' step: `let step = alpha * dn / (1.0 + zz);` (593, 598). R4 `I_WIDTH`, width of nearness: `let k = 1.0 / (1.0 + d2 / (wd * wd)); k * k` (360-367) |
| 11 | `I_TEMP` jitter: `let jitter = temp * (2.0 * self.draw(d) - 1.0) / (1.0 + cd.n).sqrt();` (963) | same (R3 671, 677; R4 595) |
| 12 | `I_BONUS`: `let nov = bonus / (1.0 + cd.n) + bonus * h / scale;` (958) | `let nov = bonus / (1.0 + cd.n);` (R3 675) |
| 13 | `I_MRATE` memory's least rate: `let floor = self.n(I_MRATE);` used in `self.lrec[i][pend.act].add(&v, floor)` (433, 460); spread rate (943) | R3 and R4 `I_WRES`, reserve drive weight: `-(self.n(I_WRES) * d[0] + self.n(I_WWAT) * d[1] + self.n(I_WDAM) * d[2] + d[3] + d[4])` (R3 284; R4 243) |
| 14 | `I_RIN` reservoir input scale: `let rin = self.n(I_RIN) / (NU as f64).sqrt();` (281) | same (R3 235; R4 203) |
| 15 | `I_RRHO` reservoir loop scale: `let rho = self.n(I_RRHO) / (NR as f64).sqrt();` (280) | same (R3 234; R4 202) |
| 16 | `I_RTLO` fastest unit time: `let lo = self.minutes(I_RTLO).sqrt().sqrt();` (296) | same (R3 250; R4 212) |
| 17 | `I_RTHI` slowest unit time (297) | same (R3 251; R4 213) |
| 18 | `I_HSCALE` hidden layer scale: `let hs = self.n(I_HSCALE) / (NIN as f64).sqrt();` (282) | R3 same (236). R4 `I_DOUBT`: `(sw / (sn + self.n(I_DOUBT) + G), sn)` (383) |
| 19 | `I_MEM` look memory switch: `if self.n(I_MEM) > 0.0 {` (434) | R3 and R4 `I_WWAT`, water drive weight (R3 284; R4 243) |
| 20 | `I_PLACE` place memory switch: `if self.n(I_PLACE) > 0.0 {` (467), `if self.n(I_PLACE) <= 0.0 { return out; }` (664) | R3 and R4 `I_WDAM`, damage drive weight (R3 284; R4 243) |
| 21 | `I_WALK` walk length: `let walk = self.n(I_WALK);` ... `(e + walk * h.0, so + walk * h.1)` (672-675) | same (R3 475; R4 398) |
| 22-37 | `I_PRIOR + act`, inborn leaning per act number 0 to 15: `let sc = worth[c] / scale + self.n(I_PRIOR + cd.act) + nov + jitter;` (964) | same (R3 678; R4 601) |
| 38 | (none) | `I_LINW`, straight-line part of the water drive: `uw * uw + self.n(I_LINW) * uw` (R3 278; R4 238) |
| 39 | (none) | `I_LINR`, straight-line part of the reserve drive: `+ self.n(I_LINR) * (1.0 - r.min(1.0))` (R3 274; R4 234) |

The act numbers of slots 22 to 37, from the contract (`docs/CONTRACT.md` 1f): "0 approach,
1 retreat, 2 move on, 3 rest, 4 strike, 5 push, 6 grip, 7 take in, 8 release, 9 go to", and
"Act numbers up to 15 may appear (new acts are numbered 10 to 15)".

**Table 6.4. Remedy 1: values.** Start = `physics-pay.txt` (the list selection started from;
`physics-set.txt` is the same with slot 0 = 1). Best g11 = `sel40-best.txt`. Mean of best four
= the four highest-scoring lists of generation 11 (B's log reports this mean). Ranges are over
the 16 lists of generation 0 and of generation 11, and over the 16 lists of the unscored next
population (`population.txt`, generation 12), all read here. "Moved" = whether B's harness
was allowed to change the slot.

| slot | name | start (physics) | best g11 | mean of best four | g0 range | g11 range | ratio g11/g0 | g12 range | moved |
|---|---|---|---|---|---|---|---|---|---|
| 0 | SET reserve set-point | 0 | 0.3086 | 0.2314 | 0..0.9258 | 0..0.4023 | 0.43 | 0..0.4023 | yes |
| 1 | LW water death line | 1.5 | 1.5 | 1.5 | fixed | fixed | - | fixed | no |
| 2 | LD damage death line | 1 | 1 | 1 | fixed | fixed | - | fixed | no |
| 3 | WT tiredness weight | 0.0078 | 0.0039 | 0.0039 | 0.0039..0.0117 | 0.0039..0.0039 | 0.00 | 0.0039..0.0039 | yes |
| 4 | WC cold weight | 0 | 0.0039 | 0.0049 | 0..0.0039 | 0.0039..0.0078 | 1.00 | 0.0039..0.0117 | yes |
| 5 | DAYQ day | 6.1602 | 6.1602 | 6.1602 | fixed | fixed | - | fixed | no |
| 6 | HOR discount horizon | 0.5 | 0.1133 | 0.1719 | 0.207..0.6875 | 0.1133..0.2109 | 0.20 | 0.1133..0.1953 | yes |
| 7 | TRACE trace length | 0.082 | 0.0234 | 0.0254 | 0.0156..0.1523 | 0.0156..0.0586 | 0.31 | 0.0156..0.043 | yes |
| 8 | FORGET forgetting | 5.1172 | 6.6836 | 6.6836 | 1.2383..8 | 4.6758..8 | 0.49 | 3.5898..8 | yes |
| 9 | P0 fit's starting spread | 1 | 0.6133 | 0.666 | 0.0312..2.9805 | 0.4805..0.832 | 0.12 | 0.3047..0.832 | yes |
| 10 | SURP surprise cap | 2 | 1.6133 | 1.7109 | 0.6328..4.1172 | 1.2305..4.6016 | 0.97 | 1.2305..4.6016 | yes |
| 11 | TEMP jitter | 0.5 | 1.2148 | 1.209 | 0.0898..0.9922 | 0.7188..1.4102 | 0.77 | 0.9961..1.4766 | yes |
| 12 | BONUS | 1 | 0.6953 | 0.6279 | 0.0039..1.9805 | 0.4258..0.7734 | 0.18 | 0.4258..0.8672 | yes |
| 13 | MRATE | 0.1953 | 0.1562 | 0.165 | 0.0156..0.293 | 0.1211..0.2344 | 0.41 | 0.0977..0.2578 | yes |
| 14 | RIN | 1 | 0.8555 | 0.9092 | 0.0039..1.6836 | 0.6211..1.4023 | 0.47 | 0.3984..1.5117 | yes |
| 15 | RRHO | 1 | 1.4297 | 1.0049 | 0.0781..1.6758 | 0.4727..1.4297 | 0.60 | 0.5586..1.4297 | yes |
| 16 | RTLO | 0.0273 | 0.0391 | 0.0381 | 0.0039..0.043 | 0.0195..0.043 | 0.60 | 0.0195..0.043 | yes |
| 17 | RTHI | 2.1445 | 1.3281 | 1.332 | 0.168..4.5195 | 0.9336..1.5977 | 0.15 | 0.9727..1.6328 | yes |
| 18 | HSCALE | 1 | 0.8633 | 0.8467 | 0.0391..1.8008 | 0.7969..1.3672 | 0.32 | 0.7969..0.9297 | yes |
| 19 | MEM switch | 1 | 1 | 1 | fixed | fixed | - | fixed | no |
| 20 | PLACE switch | 1 | 1 | 1 | fixed | fixed | - | fixed | no |
| 21 | WALK walk length | 2 | 3.4727 | 3.1357 | 0.6094..3.4961 | 2.2422..3.5586 | 0.46 | 1.1172..5.1562 | yes |
| 22 | prior: approach (0) | 0 | 0.5781 | 0.5195 | -0.9648..0.668 | 0.1602..0.8906 | 0.45 | 0.0898..0.6133 | yes |
| 23 | prior: retreat (1) | 0 | 0.0391 | -0.0029 | -1.1602..0.8164 | -0.4219..0.4766 | 0.45 | -0.3438..0.8516 | yes |
| 24 | prior: move on (2) | 0 | -1.2695 | -1.1504 | -1.293..0.6914 | -1.3828..-0.2969 | 0.55 | -1.7969..-0.2383 | yes |
| 25 | prior: rest (3) | 0 | 0.7266 | 0.7822 | -0.7734..0.8086 | 0.707..0.9609 | 0.16 | 0.5703..0.9609 | yes |
| 26 | prior: strike (4) | 0 | 0.1602 | 0.2637 | -1.6992..0.707 | -0.4727..0.375 | 0.35 | -0.1953..0.5859 | yes |
| 27 | prior: push (5) | 0 | 0.293 | 0.3604 | -1.1094..0.5469 | -0.793..0.6406 | 0.87 | -0.5391..0.8281 | yes |
| 28 | prior: grip (6) | 0 | -0.2383 | -0.0557 | -0.2695..0.7812 | -0.2383..0.2266 | 0.44 | -0.3242..0.2266 | yes |
| 29 | prior: take in (7) | 0 | 0.7227 | 0.7227 | -0.7852..0.6758 | 0.375..0.9961 | 0.43 | 0.2617..0.7227 | yes |
| 30 | prior: release (8) | 0 | -1.1055 | -0.9199 | -1.6172..1.0039 | -1.6289..-0.3164 | 0.50 | -1.2891..-0.3164 | yes |
| 31 | prior: go to (9) | 0 | -0.5234 | -0.5156 | -0.7891..0.6367 | -0.9258..-0.1875 | 0.52 | -0.8164..-0.1875 | yes |
| 32 | prior: act 10 | 0 | -0.0273 | -0.3018 | -0.6562..1.043 | -0.5781..-0.0273 | 0.32 | -0.7734..0.3906 | yes |
| 33 | prior: act 11 | 0 | 0.3594 | 0.0928 | -0.7734..1.0547 | -0.4414..1.0742 | 0.83 | -0.4297..0.7422 | yes |
| 34 | prior: act 12 | 0 | 0.4219 | 0.1055 | -0.957..0.4219 | -1.0078..0.4219 | 1.04 | -0.8438..0.4219 | yes |
| 35 | prior: act 13 | 0 | 1.0781 | 0.8623 | -1.25..0.8516 | -0.4102..1.0781 | 0.71 | -0.2305..1.1758 | yes |
| 36 | prior: act 14 | 0 | -0.457 | -0.2539 | -0.8047..1.1914 | -0.457..0.3359 | 0.40 | -0.7031..0.4375 | yes |
| 37 | prior: act 15 | 0 | -1.1758 | -0.5801 | -0.5859..0.9844 | -1.1992..0.1953 | 0.89 | -1.1992..0.1953 | yes |

What B's log says of these moves ("Selection on survival, 40-day stage"): "discount horizon
0.5 -> 0.17 (6 hours -> 42 minutes); trace length 0.082 -> 0.025 (10 minutes -> 1 minute);
forgetting 5.1 -> 6.7"; "jitter 0.5 -> 1.2, bonus 1 -> 0.63, the fit's starting spread 1 ->
0.67, walk length 2 -> 3.1 blocks"; "act priors from 0: rest +0.78, take in +0.72, approach
+0.52, push +0.26, grip +0.36; move on -1.15, release -0.92, go to -0.52"; "set-point 0 ->
0.23 (wandered 0.08 to 0.34); the tiredness weight halved". Checked here against the files:
every figure matches the mean of the best four except two labels. The mean of the best four
is +0.26 for **strike** (act 4) and +0.36 for **push** (act 5); grip (act 6) is -0.06. B's log
put the two values one act number too high.

**Table 6.5. Remedy 3: values.** Start = `b3-physics-pay.txt`. The harness (mode `r3`) may
move only slots 6, 7, 10, 11, 13, 19, 20, 22 to 37, 38 and 39; all others are held at the
start list. Best g1 = the best list of generation 1 (`sel3/g01-08.txt`, the same as
`sel3/best.txt`), the last complete generation when the files were read. No later best exists.

| slot | name (remedy 3) | start (physics) | best g1 | g0 range | g1 range | g2 (next population) range |
|---|---|---|---|---|---|---|
| 0-5, 8, 9, 12, 14-18, 21 | held | 0, 1.5, 1, 0.0078, 0, 6.1602; 5.1172; 1; 1; 1, 1, 0.0273, 2.1445, 1; 2 | same | fixed | fixed | fixed |
| 6 | HOR discount horizon | 0.5 | 0.3359 | 0.1875..1.0234 | 0.1602..0.5469 | 0.1875..0.6992 |
| 7 | TRACE trace length | 0.082 | 0.0195 | 0.0156..0.1328 | 0.0117..0.1328 | 0.0117..0.043 |
| 10 | ALPHA preferences' step | 0.5 | 1.0273 | 0.0039..1.0273 | 0.0273..1.0273 | 0.0273..1.0273 |
| 11 | TEMP jitter | 0.5 | 0.3047 | 0.0977..1.4922 | 0.0977..0.8125 | 0.1797..0.5195 |
| 13 | WRES reserve drive weight | 1 | 1.8203 | 0.043..1.7812 | 0.043..1.8203 | 0.6992..1.8203 |
| 19 | WWAT water drive weight | 1 | 1.6562 | 0.0039..1.6992 | 0.3477..2.125 | 0.3477..1.6875 |
| 20 | WDAM damage drive weight | 1 | 0.8477 | 0.6445..1.5703 | 0.4531..1.1602 | 0.4531..0.9805 |
| 22 | prior: approach | 0 | 0.3594 | -1.2969..0.6836 | -0.5469..0.3594 | -0.4727..0.5 |
| 23 | prior: retreat | 0 | -0.4961 | -0.7734..0.5156 | -0.4961..0.2852 | -0.4961..0.3359 |
| 24 | prior: move on | 0 | -0.2188 | -0.8047..0.7617 | -0.8008..0.4219 | -0.2773..0.4219 |
| 25 | prior: rest | 0 | 0.1484 | -0.625..0.3477 | -0.625..0.5078 | -0.625..0.2656 |
| 26 | prior: strike | 0 | -0.6836 | -1.6992..0.6758 | -1.6992..0.6758 | -1.6992..0.125 |
| 27 | prior: push | 0 | -1.25 | -1.25..0.6875 | -1.4141..0.1055 | -1.3398..-0.0391 |
| 28 | prior: grip | 0 | 0.2617 | -0.5898..0.8516 | -0.9609..0.375 | -0.5898..0.6641 |
| 29 | prior: take in | 0 | 0.5977 | -1.2891..0.5977 | -0.2422..0.5977 | -0.6797..0.5977 |
| 30 | prior: release | 0 | -1.0664 | -1.6172..0.7461 | -1.6172..0.7461 | -1.6172..0.25 |
| 31 | prior: go to | 0 | 0.6016 | -0.3281..0.9805 | -0.3281..0.9805 | -0.8398..0.6016 |
| 32-37 | priors: acts 10 to 15 | 0 | 0.2617, -0.1445, -0.9883, -0.8594, -0.6562, 0.4922 | each about -1 to +1 | each about -1.3 to +1.2 | each about -1.3 to +1.2 |
| 38 | LINW water straight line | 0 | 0 | 0..0.8164 | 0..0.8164 | 0..1.3281 |
| 39 | LINR reserve straight line | 0 | 0.5156 | 0..0.668 | 0..0.668 | 0..0.5156 |

Remedy 4 (`agentb_ep.rs`): its physics-only list is `b3-physics-*.txt` ("place 10 ... is the
width of nearness, 0.5 in the physics-only list; place 18 ... is how many counts' worth of
doubt the estimate starts with, 1", log "Remedy 4"). No other list for it exists.

### 6.4 The earlier bred constants: C3c and C3d

C3c and C3d are "instinct trees": brains of hand-written rules with marked constants
(`pen/src/c3c.rs`, `c3d.rs`). C3d is C3c with one rule changed: the brake on a thing that
hurts is `HARM_K x its believed harm` with no ceiling, and `HARM_K` is bred
(`docs/CANDIDATES.md` 34.1). The order of the list is given in the code comment above
`struct Tune` (c3c.rs lines 124-128): "0..6 GAIN (energy, water, alone, cold, tired, damage,
full), 7 STIM, 8 REST_FLOOR, 9 BORN_GUESS, 10 FULL_K, 11 CUR_NEWNESS, 12 CUR_CELLS, 13
CONSUME_MIN, 14 NOTICE_S_C3B (the sureness of a seen place, set into the kit), 15
DETOUR_COST", and in c3d.rs "16 HARM_K (C3d)".

**Table 6.6. C3c and C3d, hand value against bred value.** Files in `pen/genomes/`; each was
checked here to equal the last generation's best in `pen/out/evo/<run>/`.

| slot | name (code comment) | hand | C3c bred v1 (`c3c-bred.txt`, 170 gens) | C3c v1, curiosity put back by hand (`c3c-bred-curious.txt`) | C3c bred v2 (`c3c-bred-v2.txt`, 145 gens) | C3d bred v3 (`c3d-bred-v3.txt`, 80 gens) | C3d bred year (`c3d-bred-year.txt`, 80 more gens) |
|---|---|---|---|---|---|---|---|
| 0 | GAIN energy | 1.1 | 8.944 | 8.944 | 13.66 | 1.782 | 1.42 |
| 1 | GAIN water | 1 | 11.3 | 11.3 | 17.22 | 1.361 | 2.248 |
| 2 | GAIN alone | 1 | 0.2253 | 0.2253 | 0.4896 | 4.518 | 4.6 |
| 3 | GAIN cold | 1 | 1.152 | 1.152 | 3.544 | 0.4295 | 0.3303 |
| 4 | GAIN tired | 1 | 0.8894 | 0.8894 | 0.6401 | 0.2919 | 0.1589 |
| 5 | GAIN damage | 1 | 0.1772 | 0.1772 | 0.2171 | 0.3894 | 0.6258 |
| 6 | GAIN full ("unused by the rule") | 1 | 0.2902 | 0.2902 | 3.313 | 0.7982 | 0.517 |
| 7 | STIM, factor on a thing's offer | 12 | 66.85 | 66.85 | 25.17 | 23.36 | 9.566 |
| 8 | REST_FLOOR | 0.02 | 0.01983 | 0.01983 | 0.006669 | 0.02313 | 0.01214 |
| 9 | BORN_GUESS, guess for a never-tried thing | 0.6 | 0.2523 | 0.2523 | 0.6847 | 0.3424 | 0.2551 |
| 10 | FULL_K, fullness holding-back | 1 | 0.9762 | 0.9762 | 0.4967 | 0.3123 | 0.1353 |
| 11 | CUR_NEWNESS, curiosity | 0.05 | 0.01904 | 0.05 | 0.02989 | 0.01756 | 0.0123 |
| 12 | CUR_CELLS, curiosity's cost a cell | 0.002 | 0.00801 | 0.002 | 0.0007331 | 0.000611 | 0.006716 |
| 13 | CONSUME_MIN | 0.1 | 0.004972 | 0.004972 | 0.007529 | 0.0341 | 0.01636 |
| 14 | NOTICE_S, trust in a place only seen | 0.9 | 0.2483 | 0.9 | 1.06 | 0.4291 | 0.2396 |
| 15 | DETOUR_COST | 0.02 | 0.04444 | 0.04444 | 0.08188 | 0.01556 | 0.02504 |
| 16 | HARM_K (C3d only) | 10 | - | - | - | 6.354 | 3.634 |

What the breeding life sets were: v1 = six small situations, two seeds each; v2 = v1 plus a
life scored only over the 120 minutes after a water need is set (`CANDIDATES.md` 31); v3 =
v2 plus one 20-day life in the big pen with twelve animals, weighted as 12 lives (34.1);
"year" = the pen life a whole year (35). Score: document 8.

The record's own summaries of these moves: C3c v1, "the pulls of hunger and thirst up eight-
and elevenfold (1.1 to 8.9, 1.0 to 11.3) and the factor on what things offer from 12 to 67
... curiosity cut (0.05 to 0.019, its cost per cell up fourfold) with the trust in a place
only seen cut from 0.9 to 0.25" (`CANDIDATES.md` 29). C3c v2: "curiosity kept (0.05 to 0.030,
its cost per cell cut to a third) and a seen place trusted fully (0.9 to 1.06)" and "Breeding
again cut the pull of damage to a fifth (1.0 to 0.22)" (33). C3d v3: "hunger and thirst
pulls back down near my hand values (1.8 and 1.4, where the small grounds alone had driven
them to 14 and 17); the pull to company up four and a half times; an untried thing worth half
as much a try" (34.1).

Whether "year" started from the hand values or from the v3 result: `CANDIDATES.md` 35 says
"C3d bred 80 more generations". Its generation-1 best (`pen/out/evo/c3d-year/gen-001.txt`) has
GAIN alone 5.161. Worked out here: from a hand value of 1.0 one mutation can reach at most
1 + 0.3 x 1 x 4 / 2 = 1.6 (the rule is in document 8), so that run started from the v3 result,
as the text says.

### 6.5 Which numbers were ignored

**(a) Slots the code never reads, or reads with no effect.** Read from the code here; none of
this was tested by a run.

| brain | slot(s) | why |
|---|---|---|
| B, all three versions | 32 to 37 (leanings for act numbers 10 to 15) | read only as `self.n(I_PRIOR + cd.act)` for an act on offer; the contract offers acts 0 to 8 and the brain names walks as act 9; no act 10 to 15 exists. Both of B's harnesses mutated these slots every generation (`ADD = [0] + list(range(22, 38))`; in mode r3 `ADD = list(range(22, 38))`) |
| C3c, C3d | 6 (GAIN for fullness) | the code says so: "GAIN counts as seven settings (one per need, the full need's is unused by the rule, a(full)=0, and is bred as dead weight)" (c3c.rs 127-128; c3d.rs 131-132) |
| A | 8 (`I_H_ROOT`, horizon of the learned future) | it enters only `future_target` (line 1036), whose outputs reach a choice only multiplied by slot 54, `A_F` (lines 910-919). `A_F` is 0 in every list and was never moved by selection (`FROZEN = {54, 60}` in A's harness). Selection still moved slot 8 (own 7.75; g14 range 7.082 to 8) |
| A | 56 (`I_FRONT`) between 1.5 and 2.5 | the code rounds it: `(self.n(I_FRONT) + 0.5).max(0.0) as i32`. Every value from 1.5 up to (not including) 2.5 gives 2 blocks. In generation 14 every list but one lies in that band (range 1.7969 to 2.5039; only 2.5039 gives 3). A's ablation had already found "off changes nothing measurable (37 against 39)" |
| A | 61 (`I_A_MAKE`) | not present in any list used in selection (61 numbers, slots 0 to 60); reads 0 |
| A | 20, 21 (day length) | used only for the time of the damage trace (line 1198) and for the build prints' 5-day blocks (line 645); not for any clock the brain acts on |

**(b) Slots selection was not allowed to move**, so they stayed where they started:
A: 54 (`A_F`) and 60 (`A_PROM_E`), both 0. B remedy 1: 1, 2, 5, 19, 20 (death lines, day,
the two memory switches). B remedy 3: 0 to 5, 8, 9, 12, 14 to 18, 21.

**(c) Slots selection left where they started although it could move them.** Worked out
here.
- A: the best list of generation 14 equals A's own list in slots 0, 3, 14, 20, 26, 36, 38,
  41, 51, 55, 57, 58 (besides the two frozen ones). Among all 16 lists of generation 14, only
  slot 0 (`A_RES`, 1 in every list) is the same in every list, apart from the frozen 54 and
  60. Slot 0 had a spread at generation 0 (0.8867 to 1.0234) and none at generation 14.
- B remedy 1: in the best list of generation 11 every movable slot differs from the start
  list.
- B remedy 3: two generations only; not judged.

**(d) Slots whose spread at the end is as wide as at the start.** "Ratio" columns of Tables
6.2 and 6.4, worked out here.
- A (59 movable slots): in 29 slots the spread among generation 14's 16 lists is as wide as or
  wider than among generation 0's: slots 1, 2, 3, 8, 11, 12, 21, 24, 27, 29 to 37, 39, 43, 47
  to 49, 51 to 53, 55, 57, 58. In 2 more (38, 40) generation 0 had no spread and generation 14
  has some. 28 slots narrowed. The narrowest: slot 0 (to nothing), 44 (0.16), 9 (0.20), 45
  (0.23), 10 (0.30), 28 (0.33). Note how generation 0 was made: copies of two lists with only
  a fifth of each copy's numbers changed by 0.8 to 1.25 times (document 8), so many slots
  started with almost no spread; slot 21 started at 2.8125 to 2.9102 and ended at 2.0703 to
  3.7109 (ratio 16.8).
- B remedy 1 (33 movable slots; generation 0 had every number of 15 lists moved): spread kept
  at 0.8 or more of the start in slot 4 (1.00; its whole start range was one grid step,
  0 to 0.0039), 10 (0.97), 27 (0.87) and three of the six never-read act slots (33: 0.83,
  34: 1.04, 37: 0.89). Mean ratio for the
  ten act leanings that are read (acts 0 to 9): 0.47; for the six never read (acts 10 to 15):
  0.70. Sums: (0.45 + 0.45 + 0.55 + 0.16 + 0.35 + 0.87 + 0.44 + 0.43 + 0.50 + 0.52) / 10 = 0.47;
  (0.32 + 0.83 + 1.04 + 0.71 + 0.40 + 0.89) / 6 = 0.70.
- The best remedy-1 list carries a leaning of +1.078 for act 13, which never occurs; only
  "move on" (-1.27) and "release" (-1.11) are larger in size among the read leanings.

### 6.6 Do separate selection runs arrive at the same values?

| brain | selection runs in the record | repeated? |
|---|---|---|
| A (`brain-a`) | one population, one draw (generation g draws worlds with seed 7000 + g), generations 0 to 9 at 40-day lives, then the same population continued for generations 10 to 14 at 110-day lives | **run once; never repeated.** The 110-day stage continues the same lineage; it is not an independent run. Its best differs from the 40-day best in 33 of 61 slots (Table 6.2) |
| B remedy 1 | `pen/out/sel40`, one run, 12 generations | **run once; never repeated.** B's planned 110-day stage was skipped (LOG.md, "Agent A's first selection stage") |
| B remedy 3 | `pen/out/sel3`, one run, started 30 Nov 01:37, unfinished | **run once, unfinished; never repeated** |
| B remedy 4 | none | never selected |
| C3c | two breedings from the same hand values, seed 1: v1 (170 generations) and v2 (145 generations, one more kind of life in the score) | different life sets, side by side in Table 6.6 |
| C3d | v3 from the hand values, then "year" continued from the v3 result with a whole-year pen life | not independent; side by side in Table 6.6 |
| N1 (a 289-weight network) | three breedings from random starts, seeds 1, 2, 3, the same command | repeated; see below |
| N2 | one breeding from a copied start | run once; never repeated |
| the old "table" mind | five trainings of the same command, draws 4301, 4311, 4312, 4313, 4314; also one with a 60-day pen life (draw 4302) and four of a new score (draws 4401 to 4404, stopped at generations 21 to 25 of 60, never judged; LOG.md E8 "Not yet in") | repeated; see below |

**C3c v1 against v2** (same brain, same hand start, same seed, different lives in the score),
from Table 6.6: hunger pull 8.94 against 13.66; thirst pull 11.3 against 17.22; the factor on
a thing's offer 66.85 against 25.17; trust in a place only seen 0.25 against 1.06; curiosity
0.019 against 0.030; damage pull 0.18 against 0.22; the unused fullness gain 0.29 against
3.31.

**N1, three breedings** (`CANDIDATES.md` 28):

| N1, 170 generations | score at generation 30 / 100 / 170 | small situations met |
|---|---|---|
| starting draw 1 | 0.59 / 0.60 / 0.60 | 2: T4 (b), T5 |
| starting draw 2 | 0.44 / 0.44 / 0.44 | 1: T4 |
| starting draw 3 | 0.56 / 0.63 / 0.63 | 1: T4 |

The weights themselves, worked out here from `pen/out/evo/n1/gen-170.txt`, `n1-s2/gen-170.txt`,
`n1-s3/gen-170.txt`: correlation between the 289 weights of draws 1 and 2 is -0.021, of 1 and
3 -0.037, of 2 and 3 -0.001. (The twelve hidden units of a network can be put in any order
with the same behaviour, so weight-by-weight comparison of two networks says little; this is
given only because it is the record.)

**The old table mind, five trainings of the same command** (33 settings; files
`pen/genomes/table-bred-v3.txt` = draw 4301, `pen/out/evo/table-r1-best.txt` to
`table-r4-best.txt` = draws 4311 to 4314; the folder `table-r1/state.txt` reads "seed 4311",
and the review `docs/research/20-independent-review.md` C2 checked `table-r1-best.txt` =
`table-r1/gen-060.txt`). Values as the mind uses them: the mind holds each setting inside a
range (`mind.rs` line 136, `v[i] = x.max(TUNE_RANGE[i].0).min(TUNE_RANGE[i].1)`); a value
marked * was outside its range in the file and is shown as held (review M2: "4301's 'fullness
onset' is 2.0 in the file and 0.95 in effect; 4311's go-to discount is 1.813 in the file and
1.0 in effect"). "Max/min" is the largest value over the smallest (by size) across the five,
worked out here.

| # | setting | hand | 4301 | 4311 | 4312 | 4313 | 4314 | max/min |
|---|---|---|---|---|---|---|---|---|
| 0 | w_energy | 1 | 1.256 | 1.869 | 1.106 | 1.932 | 1.73 | 1.75 |
| 1 | w_water | 1 | 0.7345 | 0.7703 | 0.9032 | 1.017 | 0.525 | 1.94 |
| 2 | w_tired | 0.6 | 1.265 | 0.3643 | 0.7576 | 0.8761 | 0.8376 | 3.47 |
| 3 | w_alone | 0.5 | 0.06542 | 0.03345 | 0.2451 | 0.08922 | 0.1817 | 7.33 |
| 4 | w_cold | 1.5 | 3.277 | 0.8369 | 0.5384 | 0.3499 | 3.865 | 11.05 |
| 5 | w_full | 1 | 0.1518 | 1.054 | 0.5388 | 0.4441 | 1.109 | 7.31 |
| 6 | dmg_lin | 0.5 | 0.8536 | 0.9358 | 1.068 | 0.6112 | 1.289 | 2.11 |
| 7 | dmg_sq | 1 | 1.746 | 0.4058 | 1.333 | 1.811 | 0.3932 | 4.61 |
| 8 | full_onset | 0.5 | 0.95* | 0.7165 | 0.95* | 0.95* | 0.8424 | 1.33 |
| 9 | full_scale | 2 | 0.8695 | 2.138 | 0.8755 | 2.059 | 0.3598 | 5.94 |
| 10 | look_prior | 2 | 1.889 | 4.078 | 1.266 | 2.38 | 5.556 | 4.39 |
| 11 | seen_weight | 0.5 | 0.1816 | 0.1292 | 0.4147 | 0.1812 | 0.0658 | 6.30 |
| 12 | evict_dd | 50 | 47.6 | 41.13 | 17.58 | 109.1 | 71.37 | 6.21 |
| 13 | surprise_eps | 0.01 | 0.00835 | 0.02401 | 0.01685 | 0.005512 | 0.006151 | 4.36 |
| 14 | surprise_cap | 3 | 1.33 | 0.4005 | 1.665 | 1.309 | 0.6123 | 4.16 |
| 15 | rate_floor | 0.15 | 0.04723 | 0.05776 | 0.1184 | 0.07416 | 0.04275 | 2.77 |
| 16 | gamma | 0.8 | 0.4841 | 0.3102 | 0.3737 | 0.5062 | 0.6735 | 2.17 |
| 17 | goto_gamma | 0.8 | 0.5519 | 1* | 0.8444 | 1* | 1* | 1.81 |
| 18 | born_eat | -0.05 | -0.02304 | -0.0699 | -0.05032 | -0.08057 | -0.05247 | 3.50 |
| 19 | born_drink | -0.13 | -0.05002 | -0.08181 | -0.1216 | -0.1706 | -0.01833 | 9.31 |
| 20 | born_near | -0.03 | -0.04359 | -0.02041 | -0.04026 | -0.03821 | -0.01811 | 2.41 |
| 21 | born_company | -0.05 | -0.01825 | -0.09836 | -0.0607 | -0.02158 | -0.04616 | 5.39 |
| 22 | curiosity | 0.005 | 0.002885 | 0.00312 | 0.003171 | 0.003651 | 0.004478 | 1.55 |
| 23 | effort | 0.0003 | 0.0001029 | 0.0001478 | 0.0002071 | 0.0003823 | 0.0001053 | 3.71 |
| 24 | search | 0.1 | 0.0119 | 0.01607 | 0.0359 | 0.04853 | 0.02751 | 4.08 |
| 25 | watch_trust | 0.5 | 0.6355 | 0.3176 | 0.3111 | 0.3016 | 0.6836 | 2.27 |
| 26 | watch_rate | 0.3 | 0.177 | 0.5689 | 0.218 | 0.0621 | 0.1181 | 9.16 |
| 27 | watch_ate | -0.03 | -0.02028 | -0.06005 | -0.05718 | -0.06779 | -0.01323 | 5.13 |
| 28 | watch_harm_min | 0.005 | 0.008837 | 0.002341 | 0.0068 | 0.002539 | 0.002471 | 3.78 |
| 29 | hope_rate | 0.2 | 0.08121 | 0.1163 | 0.1813 | 0.08832 | 0.1946 | 2.40 |
| 30 | ease_rate | 0.3 | 0.5022 | 0.1578 | 0.368 | 0.169 | 0.3315 | 3.18 |
| 31 | ease_decay | 0.7 | 0.6016 | 0.6343 | 0.6632 | 0.6141 | 0.482 | 1.38 |
| 32 | ease_thresh | -0.005 | -0.003943 | -0.0007672 | -0.004398 | -0.002264 | -0.002487 | 5.73 |

Outcomes of the same five on worlds 61 to 100 (LOG.md E1, old judge; E8, new judge at day
60, starts a / b / c): 4301: 11.00 / 11.82 / 10.53; 4311: 0.23 / 0.20 / 0.20; 4312: 10.55 /
11.70 / 8.47; 4313: 10.15 / 11.50 / 9.45; 4314: 1.65 / 1.20 / 3.80 (E8 table). "Draws 4311 and
4314 die of damage (400 to 470 of 480), mostly from rotten pulp" (E8).

Counts, worked out here from the table: across all five, 21 of 33 settings differ by more
than three times between the largest and smallest value; 2 (full_onset, held at its bound,
and ease_decay) agree within 1.5 times. Across only the three that keep their animals (4301,
4312, 4313), 13 settings differ by more than three times (largest: w_cold 9.36 times,
evict_dd 6.21 times) and 8 agree within 1.5 times (w_water, dmg_sq, full_onset, surprise_cap,
gamma, born_near, curiosity, ease_decay). dmg_sq is 1.33 to 1.81 in the three that keep their
animals and 0.41 and 0.39 in the two that die.

---

## Reading

What I make of the record above. None of it is measured beyond what the record says.

1. **For the two brains the plan now rests on, nobody knows whether selection's values are
   repeatable.** Each builder ran selection once per brain. The only evidence in the project
   about repeats comes from the earlier breeding, and it says no: five trainings of the old
   mind under one command ended at settings that differ more than threefold in 21 of 33
   numbers, and three of them that all winter their animals still differ threefold in 13.
   C3c bred twice from the same start on two life sets came out with a trust in seen places
   of 0.25 and 1.06. N1 from three draws ended at three different scores. If this carries
   over, a single selected list is one of many lists that live about as well, and its values
   should not be read one by one as "what a newborn needs".
2. **Reading what "each group moved to" is weaker than the logs suggest.** In A's run, half the
   movable slots ended with a spread as wide as or wider than at the start, partly because
   generation 0 was built with little spread. In B's run, leanings for acts that do not exist
   kept 0.70 of their starting spread against 0.47 for those that do, and the best list's
   leaning for the non-existent act 13 is larger than its leanings for rest or take-in. So a
   single best list carries values that selection never tested. The moves that look like
   real choices are those where the whole population moved together and away from both
   starts: in A, `KAPPA` (all g14 lists 3.12 to 4.61, from 2 and 3), the cold weight (root
   0.070 to 0.082 against 0.14), the slow part's step (0.23 to 0.28, near own 0.25 and away
   from physics 0.5); in B, the discount horizon, the trace, the rest and take-in leanings and
   the move-on leaning, which the best four agree on.
3. **Some of what selection was given cannot matter.** B's harness spent mutations on six
   leanings for acts that never occur; A's harness moved a horizon that has no effect while
   `A_F` is 0, and a walk distance that rounds to the same whole number. C3c and C3d bred a
   fullness gain the rule never reads (it went from 1 to 0.29 in one run and 3.31 in the
   other). This costs search and, worse, puts numbers in the hand-in that look meaningful.
4. **Several selected "facts of the body" are no longer facts.** In A, the water death line
   the brain uses moved from the body's 1.5 to 1.13 and 1.35, the brain's day from 1,440
   minutes to between 1,060 and 1,900 (8^3 x 2.07 = 1,060; 8^3 x 3.71 = 1,900, worked out
   here), and the value scale `S_ROOT` went to 8, the top of the judge's grid, where it can
   go no further. Treating these as tunable is allowed by the rules; it means the list is no
   longer "physics plus a few leanings".
5. **Two record errors to correct when these lists are quoted:** B's log labels the strike and
   push leanings one act too high; A's log names slot 5 as a place-memory weight and slot 43
   as a target scale.

## Not known

- Whether a second selection of A's brain, or of B's remedy-1 brain, from a different draw
  of worlds and mutations arrives at the same values. Never run. Answer: rerun each harness
  with a different generator seed (A: replace 7000 + g; B: replace 20261129) and compare the
  final populations slot by slot, with the held-back result of each best list.
- Whether the values that selection moved together (A: KAPPA, cold weight, slow step; B:
  horizon, trace, rest, take-in and move-on leanings) matter, or whether any list in the
  final population would do. Never measured. Answer: run the final population's 16 lists, or
  the best list with one group set back to its start value at a time, on the same held-back
  worlds.
- Whether B's never-read act leanings or A's slot 8 truly change nothing. Read from the code
  only. Answer: run the best list with those slots set to 0 on the same worlds and compare to
  the last digit (the pen is repeatable).
- The final values of B's remedy-3 selection. The run was unfinished when the files were
  read (two of twelve generations scored; nothing written after 01:53 on 30 Nov). Answer: its
  `pen/out/sel3/` folder once finished.
- Values after a 160-day stage, for either builder. Not run: A stopped because no list kept
  animals to day 110; B skipped its 110-day stage.
- Any list for A's slot 61 (`A_MAKE`) or for B's remedy 4. None selected.
- The final values of the old mind's four trainings under the new score (`pen/out/evo/v4-1`
  to `v4-4`). They stopped at generations 21 to 25 of 60 and were never judged.
