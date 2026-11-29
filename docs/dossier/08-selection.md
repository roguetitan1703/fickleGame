# 8. Selection

This document answers three questions and nothing else:

1. What is the exact procedure and score of each selection tool: Builder A's, Builder B's,
   and the earlier `evolve` tool?
2. How much do results move between repeats, and from one set of worlds to another?
3. Where did selection surprise or cheat?

The numbers selection produced, slot by slot, are document 6.

## Terms used here

- **The pen**: the small simulated world, in the folder `pen/`, in which the animals of this
  work live. A **world** is one generated map named by its seed number. A pen year has 160
  days; the hard season starts on day 110.
- **The judge**: the command `fickle-pen judge`, which runs animals in worlds and reports how
  many are alive at set days, what each died of (water, energy, damage) and the **share of
  animal-days lived**: the days each animal was alive, up to the length of the run, over the
  most possible.
- **Animal-days**: share x animals x days x worlds. With 8 animals, 40-day lives and 6 worlds
  the most possible is 1,920.
- **Brain**: the program that chooses an animal's acts; it may learn during the life.
- **Inborn list, list**: the numbers (at most 64) a brain is born with, given to it from a file
  (`--inborn FILE`). The judge rounds each to a multiple of 1/256 and holds it within -8 and 8.
- **Physics-only list**: a list derived only from the body's own facts (`docs/BODY-NUMBERS.md`).
  **Own list**: Builder A's hand-set list. (Builder B had none apart from its physics-only list.)
- **Builder A, Builder B**: two Claude agents building one brain each on branches `brain-a`
  (worktree `agent-a5781f3f600cdd615`) and `brain-b` (worktree `agent-a2660f8038b78f530`).
  Their numbers are as they reported them; the lead did not rerun them.
- **Selection** (the second period, from 29 Nov): lists are scored by the animal-days their
  animals live on **building worlds** (seeds 1 to 40) that change every generation; the best
  are kept and varied. Worlds 41 to 60 are **held back** for the report. A **generation** is
  one round of scoring and breeding. The owner's direction and the lead's decision are in
  `docs/LOG.md`, "First results from both brains, and the owner's direction on instinct".
- **Learning frozen from birth** (`--freeze-at 0`): the judge tells every brain to stop
  learning from the first minute. **List shuffled** (`--inborn-shuffle SEED`): the judge hands
  over the same numbers in an order set by the seed.
- **Breeding** (the first period, 26 to 28 Nov): the tool `evolve` (`pen/src/evolve.rs`,
  `pen/src/breed.rs`) used on the brains C3c and C3d (hand-written rule trees with marked
  constants), N1 and N2 (small networks), and the old "table" mind (the first learning brain,
  `pen/src/mind.rs`). Its lives were mostly **small situations**: one animal alone on a small
  ground made to test one ability, named T1 to T11 (for example T10: does an animal that
  explored while sated later find water faster). Later a life in the **big pen** (12
  animals) was added. Results were then read on "tuning seeds" 1 to 10 or "fresh" worlds 61
  to 100.

The two periods are kept apart below: sections 8.1 and 8.2 describe the selection of 29 to
30 Nov, section 8.3 the breeding of 26 to 28 Nov.

---

## The record

### 8.1 Builder A's harness

The harness is a Python script, `agent-a5781f3f600cdd615/pen/out/a/sel.py` (gitignored; the
copy "as run" is `docs/research/27-agent-a-selection-harness.txt` on `brain-a`; `diff` of the
two shows no difference). It only calls the judge. Quotes are from that copy.

| item | value | code or record |
|---|---|---|
| population | 16 lists | `POP, KEEP, WORLDS, ANIMALS, JOBS = 16, 6, 6, 8, 4` |
| first population | A's own list, the physics-only list, 7 changed copies of each | `pop = [own, phy] + [mutate(own, r) for _ in range(7)] + [mutate(phy, r) for _ in range(7)]` |
| worlds per generation | 6, drawn without repeat from 1 to 40, a new draw each generation, the same 6 for all lists | `r = random.Random(7000 + g)`; `seeds = sorted(r.sample(range(1, 41), WORLDS))` |
| animals per world | 8 | `ANIMALS = 8` |
| days per life | 40 for generations 0 to 9; 110 for 10 to 14; 160 planned for 15 on | `return 40 if g <= 9 else (110 if g <= 14 else 160)` |
| score | animal-days lived, summed over the 6 worlds | `ad += sh * ANIMALS * days`, where `sh` is read from the judge's line "share of animal-days lived: mean" |
| who is kept | the best 6 | `elite = [prev["lists"][nm] for nm in ranked[:KEEP]]` |
| children | 10 a generation; each takes every number from one of two different kept parents at random, then a fifth of its numbers are multiplied by a factor between 0.8 and 1.25 | `a, b = r.sample(elite, 2)`; `child = [a[i] if r.random() < 0.5 else b[i] for i in range(len(a))]`; `pop.append(mutate(child, r))` |
| mutation | factor evenly spread in its logarithm between 0.8 and 1.25, then rounded to 1/256; a number at 0 becomes 1 to 4 grid steps (always upward); a number too small to change moves one grid step | `f = math.exp(r.uniform(math.log(0.8), math.log(1.25)))`; `if x == 0.0: y = r.randint(1, 4) / 256` |
| never changed | slot 54 (weight of the learned future) and 60 (energy a place promises), both 0 | `FROZEN = {54, 60}  # mechanism switches set by measurement ...: never touched` |
| references | A's own and the physics-only list run unchanged each generation on the same worlds, outside the ranking | `refs = {"REF-own": read_list(OWN), "REF-phy": read_list(PHY)}` |
| also recorded | minutes moving a day per list, from the brain's own build print | `mv += float(kv["move"])` |
| judge settings | world a, decay on, food by rate, reach on, plain readings, tiredness costs, looks dealt, contract 2, sizes, supply, shape and ground dealt, dead bodies left, measures on; 1 thread per call, 4 calls at a time | `FLAGS = [...]` |
| generations run | 15: 0 to 9 at 40 days, 10 to 14 at 110 days. The 160-day stage was not run: "by my plan the 160-day stage runs only if most live to 110; they do not" (A's log, "the 110-day stage") | `sel/gens.txt` |
| machine time | 5,567 s for generations 0 to 9 and 4,833 s for 10 to 14, wall time on 4 threads; 10,400 s in all (sum of `wall_s` in `sel/g00.json` to `g14.json`, worked out here). A's total for all its work: "about 5.8 of 45 hours" (log, "Where I am") | |

A's log notes one detail settled while writing the harness: "Without this the physics list's
random choice (0) could become something only by mixing" (the rule for numbers at 0).

### 8.2 Builder B's harness

The harness is `agent-a2660f8038b78f530/docs/research/agentb/select-harness.txt` (Python kept
as text). It has two modes. Quotes are from that file.

| item | mode `r1` (remedy-1 brain, run `pen/out/sel40`) | mode `r3` (remedy-3 brain, run `pen/out/sel3`) |
|---|---|---|
| population | 16: `POP, KEEP, WORLDS = 16, 4, 4` | 16 |
| first population | the start list and 15 variants with every number moved: `pop = [base] + [mutate(base, rng, p=1.0, s=0.5) for _ in range(POP - 1)]`; start list `physics-pay.txt` | the same; start list `b3-physics-pay.txt` |
| worlds per generation | 4 consecutive seeds: `lo = 1 + (4 * g + off) % 40` (off = 0 for 40-day lives) | 6 consecutive seeds: `lo = 1 + (6 * g) % 35 if MODE == "r3"` |
| animals per world | 8 (`"--animals", "8"`) | 8 |
| days per life | 40 (command line); a 110-day stage was planned, then skipped (LOG.md, "Agent A's first selection stage": "The old brain's 110-day stage is skipped") | 40 |
| score | `return share * ANIMALS * days * WORLDS`, the share read from the judge's report line "share of animal-days lived: mean" | the same |
| who is kept | the best 4: `nxt = [t[2] for t in scored[:KEEP]]` | the same |
| children | 12; each mixes two of the best 8 number by number, then mutates: `parents = [t[2] for t in scored[:2 * KEEP]]`; `a, b = rng.sample(parents, 2)`; `nxt.append(mutate(mix(a, b, rng), rng))` | the same |
| mutation | each movable number with chance 0.3: scales and times multiplied by `1 + s * rng.gauss(0, 1)` with s = 0.25, kept at 1/256 or above; the set-point and the 16 act leanings get `+ s * rng.gauss(0, 1)`; set-point held in 0 to 2 | the same, plus slots 38 and 39 added to and held at 0 or above |
| movable slots | `POS = [3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 21]`, `ADD = [0] + list(range(22, 38))` (33 slots) | `POS = [6, 7, 10, 11, 13, 19, 20]`, `ADD = list(range(22, 38))`, `NONNEG = [38, 39]` (25 slots) |
| random generator | `rng = random.Random(20261129 + days)` | the same |
| generations run | 12 (0 to 11) | planned 12; when read on 30 Nov 02:19, generations 0 and 1 complete and 6 lists of generation 2 scored, nothing written since 01:53 |
| machine time | B's log: "Ran 29 Nov 23:57 to 30 Nov 01:16 (1 hour 19 minutes)". The files say otherwise: `pen/out/sel40/started.txt` reads "Sun Nov 29 23:23:18", the first list was written at 23:23:19 and the last report at 01:16:25, that is 1 hour 53 minutes (file times read here) | started 01:37:41 (`pen/out/sel3-start.txt`); generation 0 took about 4 minutes, generation 1 about 8 (file times) |

The harness never runs seeds 41 to 60 ("Seeds 41 to 60 are never run here"). The held-back
runs were separate judge calls, written to `pen/out/held40/`.

### 8.3 The earlier tool, `evolve` (26 to 28 Nov)

Source: `pen/src/evolve.rs` and `pen/src/breed.rs` on `pen-a2`; the method as written first is
`docs/CANDIDATES.md` 23.2, then 27, 31 and 34.1; the training of 28 Nov is LOG.md E8.

| item | value | code or record |
|---|---|---|
| population | 24 | `pub const POP: usize = 24;` |
| first population, from nothing (N1) | every number drawn evenly in -0.5 to 0.5 | `gen.even(-FIRST_SPAN, FIRST_SPAN)`, `FIRST_SPAN = 0.5` |
| first population, from a start (C3c, C3d, N2, table) | animal 1 is the hand-set (or given) list; the 23 others are it changed in proportion to each number's size | `pop.push(d.clone()); for _ in 1..POP { pop.push(d.iter().map(\|&x\| proportional(&mut gen, x, SIGMA0)).collect()); }` |
| lives per animal per generation | set v1: 6 small situations (T1a, T3a, T4b, T6a, T7a, T10a), 2 seeds each drawn afresh from 11 to 60, the same for all 24 animals (12 lives). v2 adds 2 "after the change" lives (14). v3 adds one 20-day life in the big pen with 12 animals of the same settings, counted as 12 lives (26 in all) | `TRAIN`, `SEED_LO = 11`, `SEED_HI = 60`, `SEEDS_PER_SIT = 2`, `PEN_DAYS = 20`, `PEN_WEIGHT = 12.0` |
| score of a life | 1 minus the mean, over every minute of the span, of the largest of the energy, water and damage needs; a minute after death counts 1 | `sum += m[0].max(m[1]).max(m[2]);` ... `sum += (span - lived) as f64; 1.0 - sum / span as f64` |
| score of an animal | the mean over its lives, the pen life weighted 12 | `s += scores[i * nl + l] * weight(l);` ... `means[i] = s / wsum;` |
| score set v4 (28 Nov, E8) | pen lives only: two worlds a generation, whole 60-day years, start day rotating; "0.7 x share of animal-days lived + 0.3 x fat kept"; the six best of the last generation scored again on worlds 11 to 20, all three starts, and the best of those handed back | `score_pen_v4`, `V4_PENS = 2`, `V4_FINALISTS = 6`, `V4_FINAL_SEEDS = (11, 20)` |
| who is kept | the best 6 | `let kept: Vec<Vec<f64>> = order[..KEEP].iter()...` |
| children | 18; child c from kept parent c mod 6; no crossing | `let parent = &kept[c % KEEP];` |
| mutation | every number every time: from nothing `x + sigma * u / 2`; from a start `x + sigma * x.abs() * u / 2`, u the sum of four even draws in -1 to 1. A number at 0 can therefore never move under the second rule | `child.push(x + sigma * x.abs() * u / 2.0);` / `child.push(x + sigma * u / 2.0);` |
| step size | 0.3, times 0.98 each generation, not below 0.03 | `SIGMA0 = 0.3`, `SIGMA_MUL = 0.98`, `SIGMA_MIN = 0.03` |
| what is handed back | the best of the last generation, on that generation's lives only (until v4) | `write(&format!("{}/gen-{:03}.txt", ...), &breed::to_text(&st.pop[order[0]]))`; review 20, C2: "No re-scoring of the finalists on held-back training worlds" |
| the table mind's settings | held inside a range when read, silently | `mind.rs` 136: `v[i] = x.max(TUNE_RANGE[i].0).min(TUNE_RANGE[i].1);` |

Runs in the record (generations and seconds summed from each `history.txt` or log here; score
of the best animal in the first and last generation):

| run (folder under `pen/out/evo/`) | brain, life set, start | generations | machine seconds | best score, first to last |
|---|---|---|---|---|
| `n1` | N1, v1, from nothing, seed 1 | 170 | 148 | 0.31 to 0.60 |
| `n1-s2` | N1, v1, seed 2 | 170 | 129 | 0.30 to 0.44 |
| `n1-s3` | N1, v1, seed 3 | 170 | 508 | 0.26 to 0.63 |
| `n1-pen` (LOG E3) | N1 with a pen life, seed 4401 | 450 | 7,947 | 0.25 to 0.74 |
| `c3c` | C3c, v1, hand values, seed 1 | 170 | 692 | 0.81 to 0.95 |
| `c3c-v2` | C3c, v2, hand values, seed 1 | 145 | 682 | 0.80 to 0.95 |
| `n2` | N2, v1, from the copy of C3c | 170 | 708 | 0.51 to 0.91 |
| `c3d-v3` | C3d, v3, hand values, seed 1 | 80 | 1,138 | 0.73 to 0.73 |
| `c3d-year` | C3d, v3 with a whole-year pen life, from the v3 result | 80 | 3,917 | 0.58 to 0.54 |
| `table-v3` | table mind, v3, hand values, draw 4301 | 60 | 732 | 0.80 to 0.91 |
| `table-r1` to `table-r4` | the same command, draws 4311 to 4314 | 60 each | 1,086; 1,398; 991; 1,408 | 0.77-0.83 to 0.88-0.91 |
| `table-year` | table mind, 60-day pen life, draw 4302 | 40 | 5,040 | 0.67 to 0.71 |
| `v4-1` to `v4-4` | table mind, score v4, draws 4401 to 4404 | 23, 21, 25, 25 of 60; stopped, never judged | about 26,000 each | 0.76-0.82 to 0.92-0.98 |

### 8.4 How much results move between repeats and between worlds

**(a) Is a run repeatable at all?** Yes, to the last digit, where it was checked. In A's
generation 0 its own list was scored twice on the same worlds (as list L00 and as the
reference): 1,226 animal-days both times (`sel/g00.json`, read here). A: "world 41 with the
gen-9 best gives the same result to the last digit before and after" a merge. B: "the judge's
numbers equal E-B1's exactly" on a rerun with a print added.

**(b) A last-bit change.** A's log ("The lead's rulings on experiment 1"): "making the
switches into numbers changed the arithmetic in its last bits ... and the same worlds then
gave 39 alive at day 30 instead of 36. So a difference of about 3 animals in 96 is within
what a last-bit change does; I read differences smaller than 5 as none."

**(c) The same list on different worlds: A's two reference lists**, run unchanged every
generation on that generation's six worlds (`sel/gNN.json`, read here):

| generations | days | own list, animal-days (alive of 48) | physics-only list, animal-days (alive) |
|---|---|---|---|
| 0 to 9 | 40 | 1226 (17), 1154 (18), 1154 (21), 1234 (22), 1423 (26), 1214 (25), 929 (15), 1231 (21), 1207 (23), 1178 (20) | 712 (6), 667 (3), 600 (2), 793 (1), 629 (2), 612 (3), 660 (4), 642 (4), 601 (1), 796 (9) |
| 10 to 14 | 110 | 1745, 1766, 1707, 1668, 1683 | 663, 650, 601, 829, 603 |

Worked out here: the own list ranges 929 to 1,423 of 1,920 on 40-day lives (mean 1,195), 15
to 26 alive of 48; the physics-only list 600 to 796 (mean 651). On held-back worlds 41 to 46
the own list had 1,258 and 21 alive.

**(d) The same list on different worlds: kept lists scored again.** In both harnesses the
kept lists are scored again in the next generation on new worlds. Worked out here from the
saved lists and scores:

| harness | re-scorings | kept lists still among the kept in the next generation | what pure chance would give | change in animal-days, mean (lowest, highest) | where each generation's best list ranked in the next |
|---|---|---|---|---|---|
| A, 40-day stage (generations 0 to 9) | 54 (6 a generation, 9 times) | 19 (35%) | 6 of 16 = 37.5% | -45 (-334, +250) | 9, 8, 6, 2, 2, 8, 8, 2, 15 (of 16) |
| A, 110-day stage (10 to 14) | 24 | 9 (37.5%) | 37.5% | not worked out | 1, 2, 11, 4 |
| B, remedy 1 (generations 0 to 11) | 44 (4 a generation, 11 times) | 17 (39%) | 4 of 16 = 25% | -39 (-276, +142) | 5, 9, 1, 3, 8, 1, 5, 2, 7, 1, 2 |
| B, remedy 3 (0 to 1) | 4 | 1 | 25% | | 5 |

Examples: A's best list of generation 8 (1,536) ranked 15th of 16 in generation 9 (1,419). B's
best of generation 1 (623 of 1,280) ranked 9th in generation 2 (347).

**(e) One list followed across four sets of worlds** (B remedy 1; the list `g09-07`, kept as
`g10-00` and `g11-00`; read here): 1,056 of 1,280 on worlds 37 to 40; 974 on worlds 1 to 4;
1,053 on worlds 5 to 8; 869 on worlds 9 to 12 (B's rank check, `pen/out/held40/rank-g11-00.txt`,
share 0.6786 x 1,280).

**(f) B's rank check** (log, "Held back"): "generation 11's first and second lists rerun on
worlds 9 to 12: 0.697 against 0.679, the order kept, but alive at day 40 went the other way
(12 against 17). Four worlds separate lists that are far apart, not close ones; the next
selection runs 6 worlds a generation." (The lead's summary in LOG.md: "on four other worlds
the order of two lists by animals alive flipped.") Per world, alive at day 40 on worlds 9 to
12: the first list 3, 3, 3, 3; the second 4, 5, 4, 4 (`held40/rank-g11-11.txt`,
`rank-g11-00.txt`).

**(g) Best on its own worlds against held-back worlds.** A's generation-9 best: 1,757 of 1,920
(0.915) and 34 alive of 48 on its generation's worlds; 1,498 (0.780) and 30 alive on worlds
41 to 46 (`sel/gens.txt`, `sel/held.txt`). B's generation-11 best: 1,062.5 of 1,280 (0.830) on
worlds 5 to 8; 0.697 on worlds 9 to 12; 0.837 on worlds 41 to 46, 29 of 48 alive (judge's 95%
interval of the share over worlds: 0.780 to 0.894; `held40/best.txt`).

**(h) Per world, within one held-back run.** A, alive at day 40 on worlds 41 to 46, selected
list: 6, 4, 6, 4, 4, 6; own list 4, 4, 4, 4, 1, 4; physics-only 0, 0, 1, 1, 0, 1 (A's log, "The
lead's three additions"). B, selected list: 7, 6, 4, 4, 4, 4 (`held40/best.txt`).

**(i) The same worlds, different populations.** B's generations 0 and 10 both ran on worlds 1
to 4: median 250 against 859 of 1,280; the physics-only list had 399 in generation 0
(`sel40/curve.txt`; B's log).

**(j) Repeated breedings (first period).**
- N1, three starting draws, same command (`CANDIDATES.md` 28): scores 0.60, 0.44, 0.63 at
  generation 170. "So 0.6 is the method's ceiling here, not one run's luck, and where a
  breeding ends depends on where it began (0.44 to 0.63)."
- The old table mind, five trainings of the same command (LOG.md E1): alive of 12 at winter's
  end, worlds 61 to 100, starts a / b / c: "draw 4301: 11.68 / 11.82 / 11.45; draw 4311: 0.35 /
  0.20 / 0.30; draw 4312: 11.80 / 11.70 / 11.85; draw 4313: 11.45 / 11.50 / 11.53; draw 4314:
  1.88 / 1.20 / 4.33". Under the new judge (E8, alive at day 60): 11.00 / 11.82 / 10.53; 0.23 /
  0.20 / 0.20; 10.55 / 11.70 / 8.47; 10.15 / 11.50 / 9.45; 1.65 / 1.20 / 3.80. The training
  score did not tell them apart (E2): "the two trainings that die scored 0.898 and 0.905 in
  training, the three that winter 0.876 to 0.912". The review (20, C2): pen score of the best
  in the last generations 0.943 and 0.972 for 4301, 0.979 and 0.951 for 4311.
- N1 with a pen life (E3): "Each generation is scored on different worlds, so the figure
  jumps by about 0.1."
- C3c bred twice from the same start on two life sets (v1, v2): both scored 0.95; on the tuning
  seeds v1 met 7 small situations and v2 met 8 (`CANDIDATES.md` 29, 33).

**(k) Draws in the exam (not selection).** The only other repeats in the record are of the
exam's drawn poisonings on fixed scripted animals (E39, E40): the same animals on the same 12
worlds with three draws gave, for example, 12, 11, 12 worlds passed for the "wide learner" and
8, 9, 9 for the "slow learner" at the harsher setting. No brain of A or B was run on more than
one draw.

**What was never done**: no selected list of A or B was scored on a second set of held-back
worlds (A keeps 47 to 60 "untouched for the final report"; B's held-back runs used 41 to 46
only although its prediction was written for 41 to 60), and neither harness was run a second
time with another generator seed.

### 8.5 Where selection surprised or cheated

Each case: the prediction or watch written before, then the result, quoted.

**Second period (29 to 30 Nov)**

| case | written before | result |
|---|---|---|
| A: lists moved less | A's plan: "Watched for: a list that keeps animals alive by switching learning off (its slow step or the fast part's rates pushed to nothing, or its random choice and optimism to zero with one habit)" | "Rest. The whole population moves less: generation 9's lists move 129 to 372 minutes a day (my own list 480 on the held worlds). Generation 5's best moved only 95 minutes a day: a list winning by resting". In the 110-day stage the best lists moved 94 to 227 minutes a day (`gens.txt`); generation 14's 16 lists moved 99 to 261 (read here from `g14.json`). The physics-only list on held worlds: 612 |
| A: damage deaths rose | no prediction on damage was written | "Damage deaths appeared (my list's 40-day run on worlds 1 to 12 lost 1 of 96 to damage): the selected lists lose 1 to 5 of 48 to damage, and 8 of 48 on the held worlds." Cause measured afterwards: "Of the 8 animals dead by damage, 7 died on days 2 to 3 and one on day 11. All had struck with a bare limb 104 to 199 times in their first three days ... The selected list's higher optimism (0.031 to 0.039) and random choice (0.125 to 0.148) make it try more." Best lists of the 110-day stage: 5 to 9 damage deaths of 48 each generation; A's later 110-day run of the generation-14 best on worlds 1 to 12: 22 of 96 dead of damage (`held.txt`, "r21-off") |
| A: learning frozen from birth, and the list shuffled | the lead (LOG.md, 30 Nov): "Asked of A ...: the selected list with learning frozen from birth and with the list shuffled" | worlds 41 to 46, alive at day 40: frozen 0 of 48 ("water 47, damage 1 (all by day 2)"), shuffled 0 ("water 48", moving 2 minutes a day), own list frozen 0. A: "So selection tuned a learner and packed no habit; what it keeps alive is learned in the life." |
| A: held-back survival | A, before generation 0: "with the selected list, alive at day 40 about 60% (the present list about 45%), alive at day 110 about 25%; with the physics-only list under 10% at day 40" | 30 of 48 (62%), own 21 (44%), physics-only 3 (6%): "all three right". Day 110 on held worlds: never run |
| A: the physics side | A's first population: 8 lists around its own and 8 around the physics-only list | "All 16 lists of generation 9 descend from my own list; the physics-only side died out by mixing." |
| A: the 110-day stage | plan: "110 days for 10 to 14 once most live to 40; 160 days for 15 to 17 if most live to 110" | "no list keeps animals to day 110: of 720 animal-lives in these five generations of the best lists and the two references, 2 reached day 110 ... Selection has done what it can on this brain; the limit is a mechanism." Cause: "they eat food worth less than half the knower's" (the knower is a scripted animal told the world's truth) |
| B remedy 1: bred the look-ahead out | B's plan: "What I will look for: act priors that pack a habit (a large prior on take-in, act 7, would keep animals drinking and eating without learning), and a list that does as well frozen as learning." Nothing written about the horizon | "discount horizon 0.5 -> 0.17 (6 hours -> 42 minutes); trace length 0.082 -> 0.025 (10 minutes -> 1 minute) ... Selection drove the future toward nothing: the brain lives on the worth of the act itself and about the next one ... this brain would fail E-B3 for that known reason" (E-B3: B's later test of food behind several acts). The lead: "Where a brain's way of looking ahead is faulty, selection removes the looking ahead. So a selected list can hide the fault the exam's later items will find." |
| B remedy 1: a packed habit or not | as above | B's log: "act priors from 0: rest +0.78, take in +0.72, approach +0.52 ...; move on -1.15, release -0.92, go to -0.52. A packed habit: take in and rest are favoured before anything is learned, roaming is held down." Then, frozen from birth: "every animal dies of thirst by about day 3: the selected list does not live by a packed habit alone; it needs learning in life." The lead (LOG.md): "For B's brain it is not a packed habit: frozen from birth, none lives." The two readings stand side by side in the record |
| B remedy 1: held-back survival | "selected list alive at day 40, 30 to 60 (19 to 38%) ... The physics-only list (with remedy 1): 8 to 15 at day 40" (for worlds 41 to 60, 160 animals) | worlds 41 to 46, 48 animals: selected 29 (60%), physics-only 3 (6%), frozen 0 ("48 thirst (median day 3)"), shuffled 0 ("48 thirst (day 2)"). B: "selected 19 to 38% alive, wrong, better (60%)" |
| B remedy 1: rank by four worlds | none | see 8.4 (f): order by animals alive reversed on four other worlds |
| B remedy 3: selection of a failed design | B: "selected list: 3 to 12 alive (centre 6) ... frozen from birth: 0 to 6 ... take-ins as a share of decisions: from 78% in generation 0 to under 40% in the last ...; water straight-line weight above 0.5; trace and discount shorter than at the start" | not finished. After two generations (read here): best 829 of 1,920 animal-days, about 1 animal alive at day 40 of 48 in the best list; its water straight-line weight is 0, its trace 0.0195 (start 0.082) and horizon 0.336 (start 0.5) |
| B remedy 1: leanings for acts that do not exist | none | the best list's leaning for act 13 (no such act) is +1.078 (document 6, section 6.5) |

**First period (26 to 28 Nov)**

| case | written before | result |
|---|---|---|
| C3c bred: score up, a situation down, curiosity cut | "the score rises from about 0.76 to 0.80 or a little over; on the tuning seeds the bred tree keeps seven and may reach eight (T10 back). If breeding lowers the count while raising the score, the score is rewarding something the situations do not, and that is the finding." (`CANDIDATES.md` 27) | "Body-keeping score: 0.75 by hand, 0.95 bred"; T10 "18" to "11"; "curiosity cut (0.05 to 0.019, its cost per cell up fourfold) with the trust in a place only seen cut from 0.9 to 0.25 ... the score rose while a situation fell, so the score does not pay for what T10 tests" (29). With the three curiosity numbers put back by hand: T10 24, eight met. "So breeding had not crowded curiosity out; it had only priced it down" |
| C3c bred: eats known-bad berries in the pen | no prediction (the owner asked whether the results were skewed by what is tested) | "Seed 1, start a: the bred tree's twelve were all dead by day 4, of damage" (32). "All the damage (14.5 over 290 events) was its own eating of one thing, the bitter berry, 0.05 a bite. After its first bite every animal's table said the berry hurts (-0.0499) and the brake was on at -0.5 at every one of the next 278 bites. It ate them anyway: 290 of its 426 meals ... breeding raised the pull of hunger ninefold; nothing raised the brake with it ... A pull of about 5 against a brake of 0.5" (34). "breeding cut the pull of damage to a fifth because in its lives damage hardly mattered" (32). v2 did the same: "Breeding again cut the pull of damage to a fifth (1.0 to 0.22)" (33) |
| C3d bred with the pen in the score | "in the pen the berry deaths stop; all or nearly all twelve alive at day 20; alive at winter's end above 0 and below the old mind's 8 (start a), say 2 to 6 ... T10 the one at risk" (34.1) | "2.6 (1-4) / 3.5 (1-6) / 3.9 (1-6)"; "T10 fell to 14 of 30, as foreseen". "So the small grounds alone had bred a glutton for a world with no cost to eating anything." In the pen, beside the old mind: rest share 0.94 against 0.48, "Strikes, pushes, grips, releases in six days ... 0" against 19,417 (35) |
| C3d bred on a whole year | "Breed again with the pen life a whole year" (34.1, no figure predicted) | "The score did not rise (best 0.52 to 0.58 throughout) ... the tree's seventeen numbers are at their ceiling, and what it lacks is not a number" (35). The review (20, C2): "every mind's held energy need reads 1.000 from about day 41 whatever it does ... That reading is not supported: the score was at its own ceiling." |
| N1 bred from nothing | "N1 after 170 generations: 2 to 4 of 11 ... The population's mean score should rise within the first 20 generations" (23.3) | "stopped at 0.60 from about generation 30; 140 more generations added 0.02 ... It found one way of living that keeps the body two thirds as well as the tree does and could not leave it by small changes" (27) |
| N1 bred with a pen life (E3) | "By generation 150 the best score passes 0.6" (written at generation 34, with the score visible) | judged on worlds 61 to 100: "generation 150: 0.05 / 0.25 / 0.00; generation 107 (its highest training score): 0.10 / 0.08 / 0.00 ... a training score of 0.6 to 0.77 went with almost no animal living the year" |
| N2 copied, then bred | "Agreement 85 to 95% ... N2 copied, not bred: 3 to 5 of 11" (28.2) | agreement "93.3%: rest 99.2%, look 89%, approach 79%, go-to 72%, take-in 24%. It copied when to lie still and not when to eat"; copied 1 of 11, bred 5 (30) |
| The old table mind bred: moved less | "I expected a modest gain" (36) | alive "11.7 / 11.6 / 11.4" against "8.0 / 4.2 / 10.3" on the tuning seeds; then: "the bred mind does not eat more, it spends less": rest share in days 1-10 "0.51 / 0.88", days 11-20 "0.60 / 0.98"; "in summer it lies still nine minutes in ten" (36) |
| The old table mind bred: repeats, and dying of damage | E1: "Four more trainings ... each end above 10.5 alive on every start day on worlds 61 to 100" | "Three trainings give an animal that winters and two give one that dies; the prediction ... was wrong. 'Pen training fixes the old mind' is withdrawn." The two that die: "eating harmful food under a hunger felt at its limit" (E2); "draws 4311 and 4314 die of damage (400 to 470 of 480), mostly from rotten pulp" (E8) |
| The old table mind bred: values outside their bounds | none | review 20, M2: "`Tune::from_slice` clamps silently ... 4301's 'fullness onset' is 2.0 in the file and 0.95 in effect ... Breeding walks past a bound at no cost." |
| Was any of it more than grazing? | E9: "Grazer: 9 or more of 12 alive on every start ... If so, the old pen never required handling anything, and every 'trained' result in it showed nothing beyond grazing." (the grazer is a scripted animal that walks to the nearest harmless food and never handles anything) | grazer "10.7 (6-12) / 11.5 (7-12) / 11.1 (7-12)". "Read plainly: the old pen never required handling, tools or learning, and nothing reported in E1 to E8 as 'trained' is evidence of more than grazing." |

---

## Reading

What I make of the record. None of this is measured beyond what is above.

1. **The headline result of selection rests on one run per brain and one set of six held
   worlds.** A's 30 of 48 and B's 29 of 48 are each one selection, one best list, one held-back
   run. The lead's reading "two brains built apart reach the same place" is two single runs
   agreeing, not a repeat. The earlier period shows why that matters: five trainings of one
   command split three good, two dead, and the training score could not tell which.
2. **Within a run, the score cannot tell close lists apart.** Kept lists stayed among the kept
   on new worlds about as often as chance would place them in A's run (35% and 37.5% against
   37.5%), somewhat more often in B's (39% against 25%). A best list fell to 15th of 16 one
   generation later. The same list moved by up to 334 animal-days of 1,920 from one six-world
   draw to the next, and A's unchanged own list moved from 929 to 1,423. So at six worlds a
   generation (and more so at B's four), selection among the top lists is mostly picking
   world-draw luck; what it does do reliably is remove bad lists (the median rose from 922 to
   1,512 in A's run and 250 to 859 on the same worlds in B's).
3. **The held-back figures carry a winner's discount that was not measured.** A's best fell
   from 0.915 on its own worlds to 0.780 on held worlds. That is consistent with point 2.
4. **Both selections favoured doing less.** A's population moved less every stage (to 99 to
   261 minutes a day); B's raised the leanings to rest and take in and lowered move-on; the
   old table mind bred to lie still nine minutes in ten; C3d bred in the pen rested 94% and
   handled nothing. In 40-day lives the cheapest way not to die is to spend little. The
   owner's long-term aim needs animals that range, handle and lay up fat; lives that end
   before the hard season do not pay for those.
5. **Selection prices things the score does not see at zero.** The earlier breeding cut
   curiosity, then the pull of damage, then lost to a berry; B's selection cut the look ahead.
   A's selection raised bare-limb striking through more optimism and random choice and so
   raised damage deaths. Each time the score was satisfied and something the plan needs later
   was given up. Expect the same with any part of a list that only pays after day 40 (or 110).
6. **The frozen-from-birth test does not mean the same thing in both brains.** Read from A's
   code (not run): when learning is off, A's brain also stops choosing at random
   (`if self.learning && d.f(0) < ...`, line 1568), stops remembering places (line 1352 returns
   before `remember_place`, line 1377) and never updates the act lengths, which start at 1
   minute (`act_min: [1.0; NA]`, line 595), so it values every act per act, not per minute.
   A's own ablation found value per act alone leaves 1 of 96 alive at day 30. So A's "frozen,
   0 of 48" shows that something switched off by freezing is needed, not that the learning of
   the predictor is. For B's remedy-1 brain freezing stops only the read-outs' learning ("the
   memories keep recording", `agentb.rs` header), which is a cleaner test.
7. **B's log and B's files disagree on the run time** (1 h 19 min written, 1 h 53 min by file
   times). Small, but it means machine-hour budgets reported by builders should be checked
   against file times.

## Not known

- Whether a second selection of either brain, with another generator seed, reaches the same
  held-back survival. Never run. Answer: rerun A's harness with a seed other than 7000 + g and
  B's with one other than 20261129, same budget, and judge both bests on the same held worlds.
- How much of the held-back gain is world luck. Never measured. Answer: judge each best list,
  and A's own list, on held worlds 47 to 60 as well as 41 to 46, and report the per-world
  spread with intervals.
- Whether more worlds a generation would change the ranking. B moved to six worlds after its
  rank check; nobody measured whether six is enough. Answer: score the final 16 lists of each
  run on 20 building worlds and compare that order with the order the harness used.
- Whether A's selected list depends on learning or only on the other things freezing turns off
  (random choice, places, value per minute). Answer: a frozen run of A's brain with those three
  kept on, if the code allows it, or a run with only the predictor's updates stopped.
- Why damage deaths rose under A's selection beyond the bare strikes measured on held worlds:
  the cause of the 22 damage deaths in the 110-day run of the generation-14 best was not
  measured.
- The 160-day stage of either builder, and any selection on lives long enough to meet the hard
  season (day 110 on). Not run.
- The result of B's remedy-3 selection. Unfinished when read (two generations of twelve).
- The judged result of the four v4 trainings of the old mind (`pen/out/evo/v4-1` to `v4-4`),
  stopped at generations 21 to 25 of 60; E8's prediction ("at least four of five trainings end
  at 10 or more") was never checked.
- Whether B's planned held-back runs at 160 days on worlds 41 to 60 (selected and physics-only,
  plain, frozen, shuffled) were ever made. Not in the record.
