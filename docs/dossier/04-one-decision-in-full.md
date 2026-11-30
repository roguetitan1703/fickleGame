# 4. One decision in full

The brief for this document: "Show three real traces: an ordinary decision, a lucky one and the last few before a
death. Each should show what was offered, what the brain computed, what it chose and what happened."

"Real" here means printed by the program, never written by hand. Every trace below was produced on 30 Nov 2026 by
programs that were already built, with the exact command given. No code was changed and nothing was built.

## Terms used in this document

- **The pen**: the small simulated world the project tests its animals in: a square of ground a few dozen metres
  across, with ponds, plants, fruit, nuts, stones, sticks and a few small creatures, run one minute at a time.
- **World A**: the version of the pen used for the project's exam: a 160-day year from the first day of spring,
  with settings switched on over time (food that rots, food that regrows at a rate, and so on). A **seed** (also
  called a world number) fixes the random layout; the same seed and settings always give the same run.
- **Animal**: one simulated body of about 6 kg with a jaw, four limbs and a tail. It dies of thirst when its water
  reading reaches 1.5, of hunger when its reserve is used up, of injury when damage reaches 1.
- **Brain** (also "mind"): the program that chooses each act of one animal. At each **decision** the world hands it
  what the animal senses and a list of **options** (acts it can make now, such as "take in with the jaw" on a
  thing, "strike with a hindlimb", "rest", "move on", "go to" a remembered place); the brain picks one; the world
  carries it out (a rest or a walk lasts up to 10 minutes, a single act 1 minute) and tells the brain the outcome.
- **Act numbers** (as the program numbers them, `pen/src/mind.rs` lines 11 to 20): 0 approach, 1 retreat, 2 move
  on, 3 rest, 4 strike, 5 push, 6 grip, 7 take in (eat or drink), 8 release, 9 go to.
- **Contract 2**: the written rules (`docs/CONTRACT.md`) for what the world may tell a brain. Under it the brain
  gets six body readings (reserve, water missing, damage, tiredness, cold, fullness), some inner senses, and a row of
  amounts for each thing it perceives (distance in cells, size, colour, smell, hardness once touched, and so on),
  with the nearest water always as the last row.
- **The judge**: the program's exam command, `judge`. It runs a brain in world A and writes a report.
- **Inborn list**: the list of numbers (up to 64) handed to a brain at birth; the only settings a builder may give
  it. The **physics-only list** is a list whose numbers are worked out from the body's figures alone.
- **Builder A, Builder B**: the two agents who were, at the time of writing, each building a new brain (branches
  `brain-a` and `brain-b`). Their brains are "the current brains".
- **The table mind** (also "the old mind"): the project's earlier, hand-written brain, kept as a yardstick. It keeps a
  learned table (its "picture") of what each kind of act did to each need and scores options from it.

---

# The record

## 1. What tracing the program has

Read in `pen/src/main.rs`, `world.rs`, `mind.rs`, `boundary.rs`, `judge.rs`, `c7.rs` (branch `pen-a2`), and in
the two builders' brains.

| Source | What it prints | Every option and its number? | Which brain |
|---|---|---|---|
| `trace` command (`main.rs` line 554; header written in `mind.rs` lines 1256 to 1289, result in lines 1701 to 1713) | One line per decision of one chosen animal on one day: the needs, a total discomfort `D`, the **three best options with their scores**, the score of rest with what rest is expected to do to each need, the score of move on, the act chosen, the result in words, the change in `D` and in each need | No: the three best, plus rest and move on. How many options were offered is not printed | Table mind only (the header is written inside the table mind's own `decide`) |
| Act log, `--acts FILE` (`boundary.rs` `log_text`, line 1588) | One row per act: act, target's amounts, needs before and after, minutes, energy and water taken in, damage | No options, no scores | Any brain |
| `C7_TRACE` (an environment variable read in `c7.rs` line 136; prints at lines 377 to 419) | For each decision: needs, then **every option** with its expected gain, its bonus for newness and its total worth, marked CHOSEN | Yes, with parts | C7 only, an earlier brain retired on 28 Nov |
| Builder A's build prints `BRAINA`, `BRAINA_HARM`, `BRAINA_FIRSTDRINK` (`brain_a.rs` lines 1238 to 1268, branch `brain-a`) | Once a day per animal: counts of meals, empty bites, drinks, kJ eaten, minutes moving, walks by kind, first drink's minute, reserve and water readings. One line for every act that hurt the body | No: day tallies, not decisions | Builder A's brain |
| Builder B's printing twin `agentb-see` (`agentb.rs` lines 874 to 925, branch `brain-b`) | One `SEE` line per decision: three of the body readings, distance to perceived water, act chosen, whether it was a drink, the last act's outcome, the critic's value of the present situation, the body measure. A `DRK` line when the water reading is above 0.5 and water is perceived: the drink's rank by preference among the options | No: only the drink's rank is printed, not the numbers | Builder B's brain |
| `judge --diary FILE` | Not examined for this document | | |

How the builders saw inside their own brains, in their own words:

- Builder A (`docs/research/27-agent-a-log.md`, branch `brain-a`, lines 31 to 36): "Adding a print to
  `pen/src/judge.rs` in the worktree was refused by the permission system (rightly: the judge is a measure). So I
  copied `pen/` to a private lab folder outside the repository (`D:/Work/Delpat/builds/tmp/fickle-brain-a-lab/`),
  added the print there only". That folder no longer exists (checked 30 Nov). The prints now sit in `brain_a.rs`
  itself and "must be removed before any hand-in" (same log, line 21).
- Builder B (`docs/research/27-agent-b-log.md`, branch `brain-b`, lines 168 to 172): "a second name, `agentb-see`,
  wraps the same brain and prints one line a decision of what the brain itself sees and predicts ... It reads nothing
  of the world's truth and changes no decision."

## 2. Traces already saved

| Where | What | Used here? |
|---|---|---|
| `pen/out/e7/trace-s61-c1-d35.txt` (pen-a2 worktree, 28 Nov 07:16, 181 lines) | Table mind, the big pen (12 animals), world 61, animal 1, day 35. Cited in `docs/LOG.md` E7: "a trace of world 61, day 35 shows kernel meals learned as about -0.16 while hunger reads 1.000" | No; fresh traces were run instead so that the command is known |
| `pen/out/r2/trace/T1a.err`, `T6a.err`, `pen/out/r2b/trace/T1a.err`, `T6a.err` (27 Nov) | C7 traces in two small test situations ("T1a", "T6a"), one animal each; every option with gain, bonus and worth | No; C7 is retired and the situations are not the pen |
| `pen/out/a/*.err`, `pen/out/a/sel/held/*.err` (brain-a worktree, 29 and 30 Nov) | Builder A's day tallies, e.g. `BRAINA day=5 food=40 nothing=24 drinks=3 kj=1695 move=1328 foodwalk=155 waterwalk=145 frontier=208 approach=130 first_drink_min=269 res=0.4533 wat=0.000 dec=2895` (`base-40.err`) | No; no decision-level content |
| `pen/out/` (brain-b worktree) | One empty file, `r3-smoke.err`. Builder B's printouts were read by scripts and are not kept there | — |
| `docs/CANDIDATES.md` sections 20 and 34, `docs/LOG.md` E7 | Traced deaths described in words (C7 dead of thirst in 1.5 days "416 looks, 154 go-tos, 6 take-ins, 0 rests"; the bred tree that "poisoned itself in four days, knowingly"). No trace lines are quoted | — |
| E41 worktree (`agent-a34f66f5a8145e7af/pen/out`) | Empty | — |

## 3. The runs made for this document

All outputs are in `D:/Work/Delpat/builds/tmp/dossier-04/` (left in place). One run at a time; total wall time about
27 seconds.

| Run | Program | Command (from the folder named) | Wall time | Output |
|---|---|---|---|---|
| B1 | Builder B's build, `D:/Work/Delpat/builds/tmp/fickle-brain-b-target/release/fickle-pen.exe`, built 30 Nov 01:36 | From the brain-b worktree: `fickle-pen.exe judge --mind agentb-see --seeds 1..1 --threads 1 --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on --animals 8 --days 40 --inborn docs/research/agentb/b3-physics-pay.txt --out <dir>/b-see-s1.txt 2> <dir>/b-see-s1.err` | 18.4 s | `b-see-s1.txt` (judge report), `b-see-s1.err` (108,014 lines of printout) |
| T0 | pen-a2 build, `target/release/fickle-pen.exe` in the pen-a2 worktree, built 28 Nov 04:52 | `fickle-pen.exe run --seed 1 --days 40 --world a --minds table --out <dir>/table-run-a-s1` | 3.6 s | `table-run-a-s1/summary.txt`, `diary.txt`, `budget.txt`, `settings.txt` |
| T1 to T4 | same | `fickle-pen.exe trace --seed 1 --world a --minds table --creature C --day D > <dir>/t-a-s1-cC-dD.txt` for (C, D) = (1, 10), (3, 38), (2, 3), (1, 4) | 5.1 s for all four | `t-a-s1-c1-d10.txt`, `t-a-s1-c3-d38.txt`, `t-a-s1-c2-d3.txt`, `t-a-s1-c1-d4.txt` (the last was not read) |

Which code each program holds (worked out here, not verified by rebuilding):
- Builder B's build was made at 01:36, between commit `5cc9538` (01:32, "remedy 3 ... built and run") and `09caab9`
  (01:53). The only change to `agentb.rs` between them adds two straight-line drive weights, places 38 and 39 of the
  inborn list; both are 0 in `b3-physics-pay.txt`, so the brain behaves as the file now in the branch reads. This is
  Builder B's **remedy 3** brain, which its log reports as failed ("0 of 96 alive at day 40"). Builder B's only
  selected brain (remedy 1, commit `9a690ed`) is not in this build.
- The pen-a2 build was made at 04:52 on 28 Nov. It knows the `life-report` command, which arrived in commit
  `1b34956` (04:58), so it holds that commit's code or the uncommitted state just before it. It is two days older
  than the branch head and does not know the later world settings (it refused `--decay`: "unknown flag --decay").
  Its world A, per `settings.txt`: 6 animals, a pen 48 by 48 cells of 1 m, one tick a minute, light 06:00 to 18:00,
  sense range 12 m by day and 3 m at night.
- Builder A's build (`fickle-brain-a-target/release/fickle-pen.exe`, 30 Nov 01:47) was not run: its only prints are
  the day tallies above.

How the printout of run B1 was read: a script (in the writer's scratchpad, not in the project) grouped the `SEE` and
`DRK` lines by their first field, a number drawn once per animal, and added up the minutes each outcome reports to
give each decision's minute since birth (every animal is born at minute 0, `docs/CONTRACT.md` 1a). The animals were
numbered by the order their first line appears. That numbering agrees with the judge's own death list (B1 report:
"water@d3,water@d3,water@d7,energy@d15,energy@d15,energy@d17,energy@d18,energy@d21"): the script's last decisions
fall on days 2.2 and 2.5 (animals 5 and 2), 6.4 (animal 3), and 14.4, 14.6, 16.5, 17.7, 20.8 for the rest. Run days
below count the first day as day 1, as the judge does. PowerShell, which captured the error stream, wrapped the very
first `SEE` line in an error notice; that one line was skipped.

## 4. Part A: Builder B's brain (current), world A seed 1

### 4.1 What one `SEE` line holds

From `agentb.rs` line 909, printed after the brain has chosen:

```
SEE <animal> <reserve> <water missing> <damage> <water distance> <act chosen> <drink 0/1> | <last act: minutes, kJ in, litres in, change in reserve, change in water missing, cut short 0/1> | <critic's value now> <body measure now> 0
```

- Reserve: 1.0 at birth, 0 at death by hunger. Water missing: dies at 1.5. Damage: dies at 1. Tiredness, cold and
  fullness are not printed.
- Water distance: distance in cells to the water row if the brain perceives water (`-1` if not). Nothing else it
  perceives is printed.
- The critic's value: the brain's learned estimate of how good the present situation is (a linear read-out of its
  internal state, `agentb.rs` line 302). The body measure: minus the sum of the drives of each reading (line 5 of
  the file's header); the brain's reward for an act is the change of this measure over the act (line 535).
- `DRK <animal> <water missing> <rank> <options on offer> <drink chosen 0/1>`: rank is how many options had a higher
  preference than drinking (0 = first), counted after the decision from the brain's preferences alone, before the
  act's inborn prior, the bonus for a little-tried option and the random jitter are added (lines 911 to 921; the
  chooser's full score is at line 678).

The judge's result for this run (B1 report): all 8 dead by day 21; 3 of thirst (days 3, 3, 7), 5 of hunger (days
15 to 21); share of animal-days lived 0.2915; "drinks 70268 tried, 51 paid, by 8 animals".

### 4.2 Trace A1, an ordinary decision: animal 4, run day 6, 09:15 (minute 7,755)

Verbatim (the bracket is the script's label; the rest is the program's line):

```
[min 7745 = day 5 09:05] SEE bfad26f97ad9a7dc 0.82024 0.8862 0.0000 -1 3 0 | 10 0.0 0.0000 -0.000262 0.00108 0 | -0.017563 -0.898411 0.00000000
[min 7755 = day 5 09:15] SEE bfad26f97ad9a7dc 0.81998 0.8873 0.0000 -1 7 0 | 10 0.0 0.0000 -0.000262 0.00113 0 | -0.017709 -0.899383 0.00000000
[min 7756 = day 5 09:16] SEE bfad26f97ad9a7dc 0.82068 0.8876 0.0000 -1 3 0 | 1 24.1 0.0000 0.000695 0.00028 0 | -0.017398 -0.899403 0.00000000
```

(The script's "day 5" counts from 0; it is run day 6.)

| | Value |
|---|---|
| Body readings at the decision | reserve 0.81998, water missing 0.8873, damage 0.0000 |
| Sensed | no water in view (`-1`); nothing else printed |
| Options offered | not printed |
| Numbers the brain put on them | not printed; the critic valued the situation at -0.017709; body measure -0.899383 |
| Chosen | act 7, take in (not a drink: drink flag 0) |
| What happened (next line) | 1 minute; 24.1 kJ taken in; 0 litres; reserve +0.000695; water missing +0.00028; not cut short. Critic's value after: -0.017398; body measure after: -0.899403 |

The same pattern repeats at 10:36 (25.1 kJ) and 13:27 (19.5 kJ); between them the animal rests (act 3) in
10-minute spells.

### 4.3 Trace A2, a lucky decision: animal 6, run day 2, 13:17 (minute 2,237)

How it was picked: the script listed every drink the brain chose while a `DRK` line was printed (water missing above
0.5 and water in view). There were 11 in the whole run; 8 had the drink ranked first by preference. This is the one
ranked lowest: 23 options had a higher preference. It was chosen anyway (the print does not say whether by the
newness bonus, the act's prior or the jitter) and it paid.

```
[min 2237 = day 1 13:17] SEE bfbac236c86dd804 0.90727 0.7975 0.1099 1 7 1 | 1 0.0 0.0000 -0.000053 0.00045 0 | -0.113716 -0.822107 0.00000000
[min 2237 = day 1 13:17] DRK bfbac236c86dd804 0.797 23 48 1
[min 2238 = day 1 13:18] SEE bfbac236c86dd804 0.90722 0.5021 0.1098 1 5 0 | 1 0.0 0.2000 -0.000053 -0.29542 0 | 0.205003 -0.651481 0.00000000
```

| | Value |
|---|---|
| Body readings | reserve 0.90727, water missing 0.7975, damage 0.1099 |
| Sensed | water 1 cell away |
| Options offered | 48 (from the `DRK` line); not listed |
| Numbers | drink ranked 24th of 48 by preference (23 above it); critic's value -0.113716; body measure -0.822107 |
| Chosen | act 7, take in, on the water row (drink flag 1) |
| What happened | 1 minute; 0.2000 litres drunk; water missing -0.29542 (0.7975 to 0.5021); reserve -0.000053. Critic's value after: +0.205003. Body measure after: -0.651481 (a rise of 0.1706, worked out here: -0.651481 - (-0.822107)) |

### 4.4 Trace A3, the last decisions before a death: animal 3, run day 7, died of thirst

Water came into view at 06:24 and was within 2 cells at five decisions between 06:24 and 06:37. At every `DRK` line
the drink ranked last or next to last. The animal walked off (act 9, go to), last saw water at 06:37, and spent its
last hours out of sight of water: walks, then from 07:30 ten-minute rests alternating with one-minute strikes, then
rests only from 08:04.

```
[min 9018 = day 6 06:18] SEE bf855a8ae5684410 0.63607 1.4281 0.0157 -1 4 0 | 1 0.0 0.0000 -0.000052 0.00037 0 | -0.166861 -1.519703 0.00000000
[min 9019 = day 6 06:19] SEE bf855a8ae5684410 0.63602 1.4285 0.0526 -1 9 0 | 1 0.0 0.0000 -0.000052 0.00037 0 | -0.183342 -1.522724 0.00000000
[min 9021 = day 6 06:21] SEE bf855a8ae5684410 0.63586 1.4297 0.0525 -1 9 0 | 2 0.0 0.0000 -0.000158 0.00122 0 | -0.193579 -1.524339 0.00000000
[min 9024 = day 6 06:24] SEE bf855a8ae5684410 0.63563 1.4315 0.0523 2 0 0 | 3 0.0 0.0000 -0.000238 0.00184 0 | -0.201728 -1.526771 0.00000000
[min 9025 = day 6 06:25] SEE bf855a8ae5684410 0.63555 1.4321 0.0522 1 0 0 | 1 0.0 0.0000 -0.000079 0.00061 0 | -0.205283 -1.527583 0.00000000
[min 9025 = day 6 06:25] DRK bf855a8ae5684410 1.432 34 35 0
[min 9026 = day 6 06:26] SEE bf855a8ae5684410 0.63547 1.4328 0.0521 1 6 0 | 1 0.0 0.0000 -0.000079 0.00062 0 | -0.207135 -1.528397 0.00000000
[min 9026 = day 6 06:26] DRK bf855a8ae5684410 1.433 34 35 0
[min 9027 = day 6 06:27] SEE bf855a8ae5684410 0.63541 1.4331 0.1321 1 9 0 | 1 0.0 0.0000 -0.000052 0.00037 0 | -0.252400 -1.543626 0.00000000
[min 9027 = day 6 06:27] DRK bf855a8ae5684410 1.433 22 23 0
[min 9032 = day 6 06:32] SEE bf855a8ae5684410 0.63501 1.4363 0.1317 -1 9 0 | 5 0.0 0.0000 -0.000408 0.00318 1 | -0.269837 -1.547786 0.00000000
[min 9037 = day 6 06:37] SEE bf855a8ae5684410 0.63460 1.4395 0.1314 0 9 0 | 5 0.0 0.0000 -0.000408 0.00320 0 | -0.262114 -1.551972 0.00000000
[min 9037 = day 6 06:37] DRK bf855a8ae5684410 1.440 35 36 0
[min 9042 = day 6 06:42] SEE bf855a8ae5684410 0.63419 1.4427 0.1310 -1 9 0 | 5 0.0 0.0000 -0.000409 0.00321 0 | -0.261516 -1.556185 0.00000000
...
[min 9224 = day 6 09:44] SEE bf855a8ae5684410 0.62716 1.4949 0.1318 -1 3 0 | 10 0.0 0.0000 -0.000259 0.00190 0 | -0.190537 -1.625167 0.00000000
[min 9234 = day 6 09:54] SEE bf855a8ae5684410 0.62690 1.4968 0.1311 -1 3 0 | 10 0.0 0.0000 -0.000259 0.00192 0 | -0.190035 -1.627630 0.00000000
[min 9244 = day 6 10:04] SEE bf855a8ae5684410 0.62664 1.4988 0.1304 -1 3 0 | 10 0.0 0.0000 -0.000259 0.00193 0 | -0.189437 -1.630119 0.00000000
```

The last line is the last decision: a rest begun at 10:04 with water missing 1.4988 against a death line of 1.5. No
outcome line follows; the animal died during that rest. The judge records "water@d7".

| Time | Water missing | Water in view | Drink's rank (of options) | Chosen | Outcome of that act (from the next line) |
|---|---|---|---|---|---|
| 06:24 | 1.4315 | 2 cells | (no `DRK`: a drink was not on offer) | 0 approach | 1 min, water +0.00061 |
| 06:25 | 1.4321 | 1 cell | 34 of 35 | 0 approach | 1 min, water +0.00062 |
| 06:26 | 1.4328 | 1 cell | 34 of 35 | 6 grip | 1 min; damage 0.0521 to 0.1321 |
| 06:27 | 1.4331 | 1 cell | 22 of 23 | 9 go to | 5 min, cut short |
| 06:37 | 1.4395 | 0 cells | 35 of 36 | 9 go to | 5 min |
| 10:04 | 1.4988 | none | — | 3 rest | died |

Over its life this animal chose take in 3,578 times, rest 423, approach 309, grip 145, go to 99, push 67, retreat
49, strike 42, release 36, move on 12 (script count of its `SEE` lines). In the whole printout it had 3,184 lines
with water in view or a `DRK` line.

**An oddity the record shows and this document does not explain.** In the same stretch three lines show the water
reading at 0.0000 between readings near 1.45, with the critic's value and the measure jumping with it:

```
[min 9054 = day 6 06:54] SEE bf855a8ae5684410 0.63321 1.4505 0.1302 -1 9 0 | 4 0.0 0.0000 -0.000328 0.00259 1 | -0.276324 -1.566405 0.00000000
[min 9058 = day 6 06:58] SEE bf855a8ae5684410 0.63321 0.0000 0.1302 -1 9 0 | 4 0.0 0.0000 -0.000328 0.00259 1 | 0.075304 -0.631361 0.00000000
[min 9062 = day 6 07:02] SEE bf855a8ae5684410 0.63288 1.4531 0.1299 -1 5 0 | 4 0.0 0.0000 -0.000329 0.00260 0 | -0.271185 -1.569845 0.00000000
```

No water was taken in at those acts (litres in 0.0000). Counted by the script over the whole run: such one-decision
drops to 0 happened 3 times for animal 2, 3 for animal 3, 12 for animal 4, 1 for animal 5, none for the others.

## 5. Part B: the table mind, world A (as built 28 Nov), seed 1

The run T0 summary: of 6 animals, 2 died, "creature 3 hunger at day 38 06:37; creature 6 hunger at day 40 23:07".

### 5.1 What one trace line holds

From `mind.rs` lines 1261 to 1287 and 1702 to 1712:

```
day D HH:MM cN needs[energy e water w damage d tired t alone a] D <discomfort> | options: 1) <best> score s; 2) ... ; 3) ... ; rest <score> expects[<change in each of six needs>]; move on <score>; | act: <chosen> | result: <words> | dD <change in discomfort> dneeds[<change in each need>]
```

- Needs: the table mind's own reading of the body, each 0 (satisfied) to 1 (held at 1 when worse). Energy 1.000
  means hunger at or past the top of the scale.
- `D`, discomfort: one number for how bad the body feels, a weighted sum of the needs, squared for most needs, linear
  plus squared for damage (`mind.rs` `disc`, line 187). Lower is better.
- An option's score (`mind.rs` lines 1092 to 1107 and 1145 to 1176): the fall in discomfort its learned table expects
  from that act, plus a bonus for trying that shrinks with the square of the times tried (`curiosity`, 0.005 in
  `settings.txt`), minus a charge for the work beyond resting. Move on is scored differently: a pull for each need
  nothing here is expected to ease, minus the work. Only the total is printed.
- `rest ... expects[...]`: what the table expects resting to do to energy, water, damage, tiredness, loneliness and
  cold.
- `dD` and `dneeds`: the change the act actually made in discomfort and in each need (five numbers: energy, water,
  damage, tiredness, loneliness).
- Not printed: the body's own amounts (kJ of fat, litres), what was sensed beyond the option names, how many options
  there were, and the parts of each score.

### 5.2 Trace B1, an ordinary decision: animal 1, run day 10, 09:43 (file `t-a-s1-c1-d10.txt`)

```
day 10 09:43 c1 needs[energy 0.010 water 0.732 damage 0.000 tired 0.000 alone 0.000] D 0.5355 | options: 1) grip with forelimb #2321 (nut kernel at 27,1) score 0.0003; 2) rest score 0.0003; 3) push with hindlimb #2321 (nut kernel at 27,1) score 0.0002; rest 0.0003 expects[+0.0010 -0.0002 +0.0000 -0.0278 +0.0004 +0.0000]; move on -0.0012; | act: grip with forelimb #2321 (nut kernel at 27,1) | result: held | dD +0.0003 dneeds[+0.0002 +0.0002 +0.0000 +0.0010 +0.0000]
day 10 09:44 c1 needs[energy 0.010 water 0.732 damage 0.000 tired 0.001 alone 0.000] D 0.5361 | options: 1) rest score 0.0078; 2) approach #2319 (nut kernel at 29,0) score -0.0001; 3) approach #2322 (nut kernel at 29,0) score -0.0001; rest 0.0078 expects[+0.0001 -0.0053 +0.0000 -0.0278 -0.0001 +0.0000]; move on -0.0051; | act: rest | result: done | dD -0.0002 dneeds[+0.0002 -0.0001 +0.0000 -0.0010 +0.0000]
```

| | Value |
|---|---|
| Body (needs) | energy 0.010, water 0.732, damage 0, tiredness 0, loneliness 0; discomfort 0.5355 |
| Options shown, with scores | grip the nut kernel with a forelimb 0.0003; rest 0.0003; push the kernel with a hindlimb 0.0002; move on -0.0012 |
| Rest's expectation | energy +0.0010, water -0.0002, tiredness -0.0278, loneliness +0.0004 |
| Chosen | grip with forelimb, nut kernel #2321 |
| What happened | "held"; discomfort +0.0003; energy +0.0002, water +0.0002, tiredness +0.0010 |
| Next decision | rest, scored 0.0078 now that it holds the kernel; rest itself changed discomfort by -0.0002 |

For context, the hour before (09:03 to 09:33) is four rests in a row with the same three options at scores 0.0002 to
0.0004. Over this day (`budget.txt`, creature 1 day 10): 2,281.5 kJ of nut kernel eaten, 1,571.6 kJ spent, 0.658 l
of water drunk.

### 5.3 Trace B2, a lucky decision: animal 2, run day 3, 06:20 to 06:27 (file `t-a-s1-c2-d3.txt`)

How it was picked: the run's diary (T0 `diary.txt`) records first uses of the body. One entry reads: "day 3 06:26,
creature 2, at 0,23: first, strike with its hindlimb on a small still thing, colour 3, smell 0, hard [nut], holding
a medium stone, it gave way, the target was gone, something new was there". That day was traced. Only this candidate
was examined (animal 1's day 4, also traced, was not read).

```
day 3 06:20 c2 needs[energy 0.317 water 0.058 damage 0.091 tired 0.029 alone 0.008] D 0.1584 | options: 1) grip with hindlimb #64 (medium stone at 11,9) score 0.0010; 2) grip with jaw #64 (medium stone at 11,9) score 0.0004; 3) push with tail #64 (medium stone at 11,9) score 0.0003; rest -0.0012 expects[-0.0000 -0.0035 +0.0000 -0.0276 +0.0575 +0.0000]; move on -0.0041; | act: grip with hindlimb #64 (medium stone at 11,9) | result: held | dD +0.0001 dneeds[+0.0002 +0.0001 +0.0000 +0.0010 +0.0000]
day 3 06:21 c2 needs[energy 0.318 water 0.058 damage 0.091 tired 0.030 alone 0.000] D 0.1586 | options: 1) retreat from #69 (flat stone at 13,6) score 0.0010; 2) retreat from #57 (medium stone at 10,6) score 0.0010; 3) retreat from #73 (flat stone at 10,10) score 0.0010; rest 0.0005 expects[+0.0002 -0.0013 +0.0000 -0.0224 -0.0049 +0.0000]; move on -0.0041; | act: retreat from #69 (flat stone at 13,6) | result: done | dD +0.0018 dneeds[+0.0019 +0.0026 +0.0000 +0.0052 +0.0000]
day 3 06:26 c2 needs[energy 0.321 water 0.062 damage 0.090 tired 0.035 alone 0.000] D 0.1608 | options: 1) strike with hindlimb #319 (nut at 0,24) score 0.0047; 2) strike with hindlimb #502 (berry at 0,24) score 0.0047; 3) strike with hindlimb #67 (flat stone at 0,22) score 0.0047; rest 0.0007 expects[+0.0002 -0.0013 +0.0000 -0.0224 -0.0049 +0.0000]; move on -0.0041; | act: strike with hindlimb #319 (nut at 0,24) | result: E 90.0 J, depth 26.12 mm vs 3.00 mm, gave way | dD +0.0002 dneeds[+0.0002 +0.0001 +0.0000 +0.0010 +0.0000]
day 3 06:27 c2 needs[energy 0.321 water 0.062 damage 0.090 tired 0.036 alone 0.001] D 0.1610 | options: 1) take in with jaw #320 (nut kernel at 0,24) score 0.0377; 2) strike with hindlimb #502 (berry at 0,24) score 0.0047; 3) strike with hindlimb #67 (flat stone at 0,22) score 0.0047; rest 0.0007 expects[+0.0002 -0.0013 +0.0000 -0.0224 -0.0049 +0.0000]; move on -0.0042; | act: take in with jaw #320 (nut kernel at 0,24) | result: took in 50 g: energy +760.5 kJ, harm 0.000 | dD -0.0751 dneeds[-0.1541 +0.0001 +0.0000 +0.0010 +0.0000]
```

| | 06:20 | 06:26 | 06:27 |
|---|---|---|---|
| Needs | energy 0.317, water 0.058, damage 0.091 | energy 0.321, water 0.062, damage 0.090 | energy 0.321, water 0.062, damage 0.090 |
| Options shown | grip stone with hindlimb 0.0010; grip with jaw 0.0004; push with tail 0.0003 | strike nut 0.0047; strike berry 0.0047; strike flat stone 0.0047 (all with the hindlimb) | eat the kernel 0.0377; strike berry 0.0047; strike stone 0.0047 |
| Chosen | grip the medium stone with a hindlimb | strike the nut with the hindlimb (still holding the stone, per the diary) | take in the kernel with the jaw |
| What happened | "held" | 90.0 J delivered, 26.12 mm deep against a 3.00 mm shell: "gave way"; discomfort +0.0002 | 50 g eaten, +760.5 kJ; energy need -0.1541; discomfort -0.0751 |

### 5.4 Trace B3, the last decisions before a death: animal 3, run day 38, died of hunger at 06:37 (file `t-a-s1-c3-d38.txt`)

The trace of that day has 47 decisions. The first at 00:06 already reads energy 1.000. Its only meal of the day was
at 02:06: "took in 0.78125 g: energy +0.5 kJ". The last eleven:

```
day 38 06:07 c3 needs[energy 1.000 water 0.289 damage 0.033 tired 0.000 alone 0.049] D 1.1026 | options: 1) move on score 0.0421; 2) rest score 0.0032; 3) take in with jaw #4336 (stick at 23,1) score 0.0021; rest 0.0032 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0050 +0.0000]; move on 0.0421; | act: move on | result: done | dD -0.0002 dneeds[-0.0012 +0.0037 +0.0000 +0.0104 +0.0000]
day 38 06:17 c3 needs[energy 1.000 water 0.296 damage 0.033 tired 0.010 alone 0.063] D 1.1067 | options: 1) move on score 0.0424; 2) rest score 0.0032; 3) approach #5014 (stick at 40,2) score 0.0012; rest 0.0032 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on 0.0424; | act: move on | result: done | dD -0.0017 dneeds[-0.0012 +0.0037 +0.0000 +0.0104 -0.0389]
day 38 06:27 c3 needs[energy 1.000 water 0.302 damage 0.032 tired 0.021 alone 0.038] D 1.1090 | options: 1) strike with jaw #3327 (nut at 47,37) score 0.1096; 2) strike with jaw #4878 (nut at 47,37) score 0.1096; 3) strike with jaw #4479 (nut at 47,37) score 0.1096; rest 0.0035 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0012; | act: strike with jaw #3327 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:28 c3 needs[energy 1.000 water 0.302 damage 0.032 tired 0.022 alone 0.021] D 1.1091 | options: 1) strike with jaw #4479 (nut at 47,37) score 0.1096; 2) strike with jaw #3501 (nut at 47,37) score 0.1096; 3) strike with jaw #4878 (nut at 47,37) score 0.1096; rest 0.0036 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0017; | act: strike with jaw #4479 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:29 c3 needs[energy 1.000 water 0.303 damage 0.033 tired 0.023 alone 0.004] D 1.1095 | options: 1) strike with jaw #3501 (nut at 47,37) score 0.0963; 2) strike with jaw #4878 (nut at 47,37) score 0.0963; 3) strike with jaw #4198 (nut at 47,37) score 0.0963; rest 0.0037 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0017; | act: strike with jaw #3501 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:30 c3 needs[energy 1.000 water 0.303 damage 0.033 tired 0.024 alone 0.000] D 1.1102 | options: 1) strike with jaw #3795 (nut at 47,37) score 0.0840; 2) strike with jaw #4198 (nut at 47,37) score 0.0840; 3) strike with jaw #4750 (nut at 47,37) score 0.0840; rest 0.0038 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0017; | act: strike with jaw #3795 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:31 c3 needs[energy 1.000 water 0.304 damage 0.034 tired 0.025 alone 0.000] D 1.1108 | options: 1) strike with jaw #4878 (nut at 47,37) score 0.0728; 2) strike with jaw #4750 (nut at 47,37) score 0.0728; 3) strike with jaw #4198 (nut at 47,37) score 0.0728; rest 0.0038 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0017; | act: strike with jaw #4878 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:32 c3 needs[energy 1.000 water 0.304 damage 0.035 tired 0.026 alone 0.000] D 1.1114 | options: 1) strike with jaw #4198 (nut at 47,37) score 0.0628; 2) strike with jaw #4750 (nut at 47,37) score 0.0628; 3) take in with jaw #4198 (nut at 47,37) score 0.0041; rest 0.0039 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0017; | act: strike with jaw #4198 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:33 c3 needs[energy 1.000 water 0.305 damage 0.035 tired 0.027 alone 0.000] D 1.1120 | options: 1) strike with jaw #4750 (nut at 47,37) score 0.0540; 2) take in with jaw #4750 (nut at 47,37) score 0.0041; 3) rest score 0.0039; rest 0.0039 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on -0.0016; | act: strike with jaw #4750 (nut at 47,37) | result: E 10.6 J, depth 0.41 mm vs 3.00 mm, limb damage 0.0006 | dD +0.0002 dneeds[-0.0001 +0.0002 +0.0006 +0.0010 +0.0000]
day 38 06:34 c3 needs[energy 1.000 water 0.305 damage 0.036 tired 0.028 alone 0.000] D 1.1126 | options: 1) move on score 0.0460; 2) rest score 0.0039; 3) release with forelimb #3501 (nut at 47,37) score 0.0014; rest 0.0039 expects[-0.0015 -0.0008 +0.0000 -0.0278 +0.0042 +0.0000]; move on 0.0460; | act: move on | result: died of hunger
```

| Time | Discomfort | Best score | Chosen | Result |
|---|---|---|---|---|
| 06:07, 06:17 | 1.1026, 1.1067 | move on 0.0421, 0.0424 | move on | 10 min each; energy need -0.0012 while the reading stays at 1.000 |
| 06:27 to 06:33 | 1.1090 to 1.1120 | strike a nut with the jaw, falling 0.1096, 0.1096, 0.0963, 0.0840, 0.0728, 0.0628, 0.0540 | strike a different nut each minute (seven nuts) | each: 10.6 J, 0.41 mm into a 3.00 mm shell; limb damage +0.0006; discomfort +0.0002 |
| 06:34 | 1.1126 | move on 0.0460 | move on | "died of hunger" (the summary gives 06:37) |

The animal's days before (`budget.txt`, creature 3): day 33, 0 kJ eaten, 1,028 kJ spent; day 34, 0 kJ, 1,036 kJ;
day 35, 1,121 kJ eaten, 1,655 spent; day 36, 1,002 eaten, 1,564 spent; day 37, 193 eaten, 1,391 spent; day 38 (to
06:37), 0.5 kJ eaten, 392 spent.

---

# Reading

**What the program can show of a decision.** No output in the project shows, for a current brain, every option and
the number the brain put on it. The table mind's `trace` comes closest for the pen (three best options, rest and move
on, with the result), and C7's private trace is the only one that lists every option with the parts of its number,
but C7 is retired and was traced only in small test grounds. For Builder B the printout shows the brain's situation
value and the drink's rank, not the option numbers. For Builder A only daily tallies exist. To show either current
brain's numbers option by option, a print would have to be added and the program built, which this document was not
allowed to do. The table-mind traces are therefore given beside Builder B's, and they are the only place in this
document where a reader sees options with numbers.

**Trace A1 (Builder B, ordinary).** The animal is three-fifths of the way to death by thirst (0.887 of 1.5) and has
not seen water in this stretch. It rests ten minutes, bites once (24 kJ, about a hundredth of a day's need), rests
again. The brain's number for how well things are going, its critic value, barely moves (-0.0177 to -0.0174): the
bite was neither a surprise nor a disappointment to it. What it ate, the program does not say. Acting on things
filled most of this brain's days in this run (the B1 report's measures summary: "a day 293 resting / 62 moving /
1085 handling", minutes, mean over animal-days).

**Trace A2 (Builder B, lucky).** The brain's preferences put drinking 24th of 48 options when the animal was half
way to dying of thirst and water was one cell away. The chooser adds a newness bonus and a random jitter on top of
the preferences, and here the drink came out first anyway. It paid in full: a fifth of a litre, the water reading
down by 0.295. The critic's value jumped from -0.11 to +0.21: by its own value the brain had not expected this. That is the sense of "lucky": the payoff came through the chooser's added
noise, not through what the brain had learned. Only 11 drinks in the whole run were chosen while a `DRK` line was
printed, and 3 of them were chosen against the brain's own ranking.

**Trace A3 (Builder B, death by thirst).** This is the fault Builder B's own log names ("those that meet it do not
take it in"), seen in one animal. At water missing 1.43, seven hundredths from death, it had water within one or two
cells at five decisions in thirteen minutes. Each time the brain's preferences put drinking last or next to last of
23 to 36 options. It approached, gripped something that hurt it (damage up by 0.08), then walked away. Its last three
and a half hours were spent out of sight of water, the last two resting. The critic's value at the end (-0.19) is less gloomy than at the moment it left
the water (-0.27): the brain did not register that its situation was mortal. The three lines where the water reading
reads 0.0000 are not explained here; they appear in four of eight animals, and whether they come from the world, the
contract or the print is unknown. They matter because the brain learns from these readings.

**Trace B1 (table mind, ordinary).** Most of the table mind's decisions are this small: three options within a
ten-thousandth of each other, chosen almost by a hair. It is moderately thirsty (water 0.73) but nothing it can do
here is expected to ease thirst, and moving on is scored below zero, so it pokes at a nut kernel and rests. After it
holds the kernel, rest jumps to 0.0078 because its table now expects rest to bring water down by 0.0053 (before the
grip: 0.0002); why the expectation changes once it holds something the trace does not show. The world's answer to
that rest was -0.0001.

**Trace B2 (table mind, lucky).** At 06:26 the brain scored three strikes, on a nut, a berry and a flat stone, at
exactly 0.0047 each. Three equal scores on three different things is what an untried act gets when the score is
mostly the bonus for trying; the writer infers this, since the trace does not print the parts. So the brain did not
choose the nut for its food; a tie-break chose it. The nut gave way only because the hindlimb was holding a medium
stone, gripped six minutes earlier at a score of 0.0010, also for no food reason. The world then offered the kernel,
and the brain scored eating it at 0.0377 and took in 760 kJ, roughly a third to a half of a day's spending (animal
1 spent 1,335 to 2,583 kJ a day on days 1 to 12, `budget.txt`). The brain's own
numbers foresaw none of this; the diary rightly records it as a first. Whether the table then learned "strike while
holding a stone" was not traced.

**Trace B3 (table mind, death by hunger).** The table mind feels hunger capped at 1.000, so a starving animal and a
merely hungry one read the same. In its last ten minutes it struck seven different nuts with its bare jaw. Each
strike drove 0.41 mm into a 3 mm shell and hurt the jaw a little. The score of striking fell each minute (0.110 to
0.054), but it stayed far above rest until the very end. Why the score fell is not printed. Its forelimb held a nut
(#3501, offered for release), not a stone; no strike with something held appears among the three best options, and
whether one was offered at all the trace cannot tell, so whether B2's lucky route was open to it is unknown. It
moved on and died three minutes later. The day budgets show the cause plainly: five days of eating less than it spent.

**Across the six.** The two deaths shown are of two kinds: an animal with the answer within reach that its numbers do
not favour (Builder B), and an animal that keeps repeating an act that cannot work (table mind). These are two
traces, not a count; how often each kind occurs is for document 7.
The lucky traces show that in both brains a good outcome can arrive through noise or a tie-break and not through
anything learned; whether the brain then keeps it is the question the traces cannot answer.

---

# Not known

- **Every option and the number on each, for either current brain.** Neither Builder A's nor Builder B's build prints
  them. Needed: a print in `brain_a.rs` or `agentb.rs` (or a print in the `decide` of the boundary that every brain
  passes through) of each candidate's score and its parts, then a build and one run such as B1. Not done: builds are
  outside this document's permission.
- **Builder A's brain at any single decision.** Only day tallies exist (`BRAINA` lines). Needed as above.
- **Builder B's selected brain (remedy 1, commit `9a690ed`).** The available build is remedy 3. Needed: a build of
  that commit with `agentb-see`.
- **What the animal sensed** beyond the water distance (Builder B) or the option names (table mind). Needed: a print of
  the full `Senses` rows at each decision.
- **How many options the table mind had** at each traced decision, and the scores below the third. Needed: the trace
  header to print all candidates (`mind.rs` line 1273 limits it to three).
- **The parts of the table mind's scores** (expected fall in discomfort, trying bonus, work charge). The writer's
  reading of B2's equal scores as mostly trying bonus is an inference. Needed: those three parts in the trace line.
- **Why Builder B's water reading drops to 0.0000 for single decisions** (19 times in run B1). Needed: a print of the
  world's water amount for that animal at those minutes, or a reading of `boundary.rs` `readings2` and `body.rs` for
  what can zero the water missing.
- **Whether the lucky acts were learned.** Needed: trace animal 2 (table mind) after day 3 for strikes made while
  holding a stone; for Builder B, whether animal 6's drink rank rose after its lucky drink (`DRK` lines after minute
  2,237).
- **The current pen-a2 world A.** The table-mind traces come from a build two days older than the branch, without the
  later settings (food that rots, food by rate, plain readings, contract 2). Whether the same seed gives the same
  deaths in the current world was not checked. Needed: a fresh build of the branch head, which was not allowed here.
- **What `judge --diary` writes.** Not examined.
