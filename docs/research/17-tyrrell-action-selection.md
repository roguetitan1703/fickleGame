# Research 17: Tyrrell (1993), how to choose an action among many needs, and what came after

Sources read in full: Toby Tyrrell, *Computational Mechanisms for Action Selection*, PhD thesis,
University of Edinburgh, 1993 (282 printed pages, from the Edinburgh Research Archive PDF, which has a
text layer; the garbled formulas and figures were checked against the page images). Joanna Bryson,
"Hierarchy and sequence vs. full parallelism in action selection", 2000 (8 pages). Wan Ching Ho, Orlando
Avila-Garcia and Chrystopher Nehaniv, "Assessing the performance of different behavior selection
architectures in a large and complex virtual environment", IEEE, 2005 (7 pages, scanned; read from page
images).

Marks: [read] = I read it in the source, with page number (thesis pages are the printed page numbers);
[snippet] = seen only in a search result or abstract; [memory] = from my own background knowledge, not
checked here.

## LEAD'S DIGEST

1. The world [read, pp. 35-51]: one animal, 25 x 25 grid, 500 steps a day, life capped at 5,000 steps.
   Six body variables (fat, carbohydrate, protein, water, temperature, cleanliness); each costs health as
   a square of its distance outside a safe band. Score = matings before death. 13 problems, 35 actions;
   perception, memory and motor control are all noisy.
2. Final table [read, p. 221], 6,600 lives each (about 1,650 in each of four world variants). Mean
   matings: extended free-flow hierarchy 8.31, drives 6.23, rigid hierarchy (winner-take-all at every
   level) 6.11, Lorenz's reservoirs 2.71, Maes' network 0.25. The plain free-flow hierarchy scored 0.
3. All weights were hand-set and tuned by trial and error, with "approximately equal time" for each
   mechanism; no hours are given [read, pp. 161, 163]. A genetic-algorithm search failed: high noise
   between runs, several hundred parameters, and weights that matter only relative to each other
   [read, pp. 99-100].
4. He calls the score gaps "fairly weak evidence" and the traced breakdowns "fairly hard proofs"
   [read, pp. 162-163, 221].
5. Why each loser lost [read, ch. 9]:
   - drives on internal input only: no opportunism, food-water dithering, unfinished sequences;
   - Lorenz: reservoirs drift from the real deficits and can outrank predator escape;
   - Maes: no division rule works everywhere, and feedback lets an approach action beat a ready meal
     within 5 cycles;
   - rigid hierarchy: no compromise actions.
6. The winner [read, pp. 197-207, 233-242, 256-274] is a feed-forward tree that chooses only at the
   action level. Node rule: (max of positives + a x sum)/(1+a) + (min of negatives + b x sum)/(1+b), with
   a = 1/N+^2 and b = 1/N-^2. Cue stimuli multiply.
7. Approach and explore nodes carry fixed time (T) and uncertainty (U) penalties. Final food values:
   perceived food T -0.08, U -0.02; remembered food T -0.20, U -0.35; explore T -0.25, U -0.35
   [read, p. 207]. When penalties were set too high, a starving animal ignored food it could see
   [read, pp. 205-206].
8. His own list of the winner's weaknesses [read, pp. 246-248]: nothing explicit drives persistence or
   finishing sequences; the rule is "something of a fudge"; the penalties are "somewhat arbitrary".
9. 14 requirements [read, pp. 213-216]. Central: combine need with what the surroundings offer; prefer a
   consummatory act (eat, drink, mate) over an appetitive one (approach, explore), within and across
   systems; no system shuts the others out.
10. Bryson 2000 [read] re-ran the world with Tyrrell's own code and reproduced his scores. Her
    prioritised reactive plan with selective attention took about 6 days of programming. Scores, hers
    against his: 9.12 vs 8.09, 4.02 vs 3.61, 9.67 vs 8.16, 11.23 vs 13.38. She calls the standard-world
    gap not significant. She used 26 thresholds against his 264 weights; random search over 6 thresholds
    (4,400 runs) gave +25%.
11. He excluded learning [read, pp. 2-3, 111, 155-156]: a blank-slate learner dies at its first predator
    or hazard, and there are about 10^100 states.

## 1. The simulated world

### 1.1 Purpose and design stance

- The world is meant as a test bed with no built-in bias towards any mechanism. He wrote it before
  reading most of the literature on action selection [read, p. 25].
- He judges a mechanism by how well it maximises future expected genetic fitness, not by whether it copies
  animal behaviour [read, pp. 26-27, 110].
- Social life is left out apart from mating. The animal is male, and fitness = number of matings
  (individual fitness, not inclusive fitness) [read, pp. 27-28].
- Seasons, growing up and hormone-timescale decisions are left out [read, pp. 96, 111].
- The cost of computing a decision is not penalised [read, p. 112].

### 1.2 Space and time [read, pp. 35, 39-40]

- A 25 x 25 grid of squares with a hard edge (no wrap-around). The den is near the centre.
- 500 time steps per day. Night is the first 2/12 and the last 2/12 of the day (1/3 in all). Then sunrise
  1/12, morning 2/12, midday 2/12, afternoon 2/12, sunset 1/12.
- Maximum life is 10 days = 5,000 steps. After 5 days, the cap on health falls linearly to 0.
- Health runs from 0 to 1, starting at 1. Each step, health = the smaller of (a) and (b):
  - (a) 1 - old-age decrement - permanent injury - recoverable decrements;
  - (b) the previous health + recovery. Recovery is up to 0.005 per step, and actions other than sleep
    recover less.
- Action failure: 1% at health above 0.1. Below 0.1, the failure rate rises to 100 x (0.1 - health)/0.1 %,
  and the animal cannot move fast, mate or pounce [read, pp. 40, 63].

### 1.3 Needs and how they cost health [read, pp. 41-45]

| Variable | Range | Drain per step | Health cost |
|---|---|---|---|
| Cleanliness | 0-1 | about 0.001 | half of (1 - cleanliness); at most 0.5 |
| Fat, carbohydrate, protein (3 separate) | 0-1 | about 0.0008, 0.0010, 0.0005, more for strenuous acts [read, p. 77] | below 0.25: ((0.25 - v)/0.25)^2; above 0.75: vomiting, reset to 0.75 plus a recoverable penalty |
| Water | 0-1 | about 0.0012 [read, p. 78] | same shape as food |
| Temperature | 0-1 | set by weather, part of day, shelter and how strenuous the action is | below 0.25 or above 0.75: squared offset / 0.25 |

- One CLEAN action closes 15% of the gap to 1.0 [read, p. 41].
- Foods differ in their mix of the three nutrients [read, pp. 42-43, 77]:
  - Cereal: up to 0.2 units per step; its value follows recent rain.
  - Fruit: up to 0.4 units per step; follows a ripening-and-decay cycle; most is placed near water.
  - Prey: moves across the map and is eaten in one step, worth 0-0.25.
- Toxic sources [read, pp. 43-44]: 10% of fruit (later damage 0-0.40), 5% of cereal (0-0.15) and 5% of water
  (0-0.2). The damage arrives "up to several hundreds of timesteps later". The map then marks recently
  visited sources as suspect [read, p. 62].
- Starting numbers [read, pp. 71, 77-86]:
  - Food and water: about 60 cereal, 65 fruit (50-80), 20 prey with about 30 more per day, 30 water sources.
  - Dangers: 2 ground predators and 2 avian predators at the start, with 4 and 5 entering per day; about 13
    dangerous places; 13 irrelevant animals at the start, with 7.5 more per day.
  - Mates: about 30 pass through per day.

### 1.4 Dangers [read, pp. 45-49]

- **Ground predator.**
  - Moves 1-3 squares per step and is drawn towards water.
  - Can spot the animal from up to 2.5 squares away. Spotting depends on vegetation, how conspicuous the
    action is, and distance.
  - Chases if hungry (90%) and gives up after 6-13 steps.
  - A catch costs 0-0.3 health (65%) or 0.3-1.0 (35%), plus a 25% chance of 0-0.5 permanent injury.
- **Avian predator.** Moves 1-4 squares per step, spots from 3.0 squares, gives up after 4-8 steps, does
  more damage, and is more common at night.
- **Order of events each step:**
  1. The animal perceives.
  2. The animal chooses and acts.
  3. Predators perceive and move.
  4. A predator on the animal's square triggers an escape check (vegetation, action).
  5. If the escape fails, damage is dealt.
- Freezing in cover is on average 16 times less visible than mating in the open. The den is completely safe.
- **Dangerous place** (cliff, stream): entering it gives a 40% chance of 0-0.6 damage and 10% of 0.6-1.0,
  plus permanent injury of 0-0.5 (30%), 0.5-1.0 (5%) or 1.0 (15%).
- **Irrelevant animal** (a moving hazard): 0-0.4 damage and 0-0.4 injury if the animal fails to escape.
- **Edge:** trying to cross costs 0.01 health.
- **Mate:** 50% chance of being receptive. COURT then MATE gives +1 fitness. Mating with a mate that is not
  receptive or not courted brings an attack: 0-0.25 damage and a 5% chance of 0-0.2 injury.
- **Night:** the animal sees nothing outside its own square, while predators see normally [read, p. 49].

### 1.5 What the animal senses [read, pp. 50-53]

- **External perception** [read, pp. 51-53]:
  - Squares up to 3 away. The chance of seeing a square correctly falls with distance, with vegetation in
    the animal's square, between, and in the target square, and with time of day (nil at night, halved at
    sunrise and sunset). LOOK and LOOK_AROUND raise it.
  - A failed check gives a corrupted square: missing features or invented ones.
  - Feature values (such as water amount) are corrupted in proportion.
- **Internal variables:** true value + Gaussian noise with SD 0.002 [read, p. 52].
- **Six "indeterminate" stimuli:** time since last scan, time since predator last perceived, nearness of
  night, distance from den, distance from cover, and the variance of the animal's estimate of its own
  position [read, p. 51].
- **Navigation and memory** [read, pp. 53-62]:
  - Every move adds Gaussian error with variance 0.05 to the animal's estimate of where it is.
  - The den resets the error to 0. Recognised features reduce it.
  - The map holds 100 memories. Each memory's strength decays by a factor of 0.987 per step.
  - The attractiveness of a remembered feature combines distance, remembered value, memory strength,
    position variance and estimated toxicity, and drops if the animal fails to reach the feature.
  - He stresses that none of the mechanisms learn; only the map changes [read, p. 33].
- **Totals** [read, pp. 50-51]:
  - 14 feature types, 6 internal variables, 6 indeterminate stimuli.
  - 35 actions: 8 MOVE, 8 MOVE_FAST, 8 LOOK, plus CLEAN, EAT_CF, EAT_FF, POUNCE, DRINK, REST, FREEZE,
    LOOK_AROUND, SLEEP, COURT, MATE.

### 1.6 The 13 problems ("sub-problems") [read, pp. 30-31, 41-50]

The 13: cleaning, obtaining food, obtaining water, temperature control, predator avoidance, vigilance,
edge avoidance, hazard avoidance, irrelevant-animal avoidance, sleeping in the den at night, staying close
to cover, not getting lost, and reproduction.

- He counts 13 in chapter 3 [read, p. 50] and 14 in his conclusion [read, p. 106]. The software archive
  page says 15 [snippet]. His final mechanism has 15 top-level systems, because temperature is split into
  keep-cool and keep-warm and the two predator kinds have separate systems [read, pp. 256-266].
- Predator avoidance, vigilance and staying near cover are kept separate on purpose: each has a different
  immediate cause [read, pp. 31, 102].

### 1.7 How hard the world is [read, pp. 73-91]

- He used a drives mechanism rigged so that one problem always wins once its strength passes a threshold T.
  600 lives were run per problem, 1,500 for reproduction.
- From these runs, the share of time each problem needs to keep its cost small:
  - cleaning about 2%;
  - food 10-13%;
  - water 15% or more (some maps have too little water near the den, so early deaths always occur);
  - temperature about 5%;
  - predators, vigilance and cover together about 30%;
  - edges 0-5%;
  - hazards 5-6%;
  - irrelevant animals about 5%;
  - night in the den 33% plus travel time;
  - not getting lost 4% or more.
- The sum is 109%. Mating is best at about 14% of time, which leaves about 86% for needs that ask for 109%
  [read, p. 89].
- Spending more than 4% of time on staying found hurt: it stops the animal exploring [read, p. 86].
- Validity check [read, pp. 89-91]: Gaussian noise (SD 0.05 to 0.50, 300 lives each) was added to the drive
  strengths, and the scores fell as the noise grew. The exact values are in a figure whose numbers did not
  extract.

### 1.8 His list of what a mechanism must cope with

**The taxonomy of problems** [read, pp. 115-116], seven ways a problem can differ:

1. homeostatic or not;
2. depends on external stimuli or not;
3. depends on internal stimuli or not;
4. periodic or not;
5. continual or occasional;
6. how urgent;
7. prescriptive (do this) or proscriptive (don't do that).

**Six factors that should feed into how desirable an option is** [read, pp. 163-168]:

1. expected short-term change in health;
2. expected long-term change in health;
3. short-term risk of death. Low health should favour quick small gains. If water will run out sooner than
   food, drink first even if eating gains more health per step (fig. 9.2);
4. direct effect on fitness (mating);
5. taking opportunities (rare chances such as passing prey beat things that can be done any time, such as
   grooming);
6. the further time an option needs before it pays (appetitive acts are worth less than consummatory ones).

**The 14 requirements** [read, pp. 213-216]:

1. deal with all types of problem;
2. persistence: keep doing a consummatory act past the point where its deficit is strictly the largest,
   because switching costs time;
3. in homeostatic systems, activation in proportion to the current offset from the set point;
4. consummatory over appetitive in the same system;
5. consummatory over appetitive in other systems;
6. balanced competition: no bias against nodes with many goals, many inputs, or no inputs;
7. finish an action sequence once started;
8. interrupt when something urgent happens;
9. opportunism: use what is on offer, not only the deficit;
10. no winner-take-all at the system level;
11. combine non-binary preferences from higher nodes;
12. able to choose compromise actions;
13. real-valued sensors;
14. a free choice of how stimuli combine (neither pure sum nor pure product is right).

## 2. The mechanisms compared

**Shared rules** [read, pp. 160-163]:

- He implemented each mechanism from its published description and filled gaps "sensibly".
- He watched it on screen and traced gross faults with the logs and a debugger.
- He fixed faults with small changes to the mechanism, its inputs or its parameters. He made no change
  that would alter the mechanism beyond recognition (for example, adding a hierarchy to Maes).
- He spent about the same time fine-tuning each, then ran about 1,650 lives in each of four world variants.

### 2.1 Drives [read, pp. 121-124, 168-173]

How it works:

- One strength per system. The system with the highest strength wins, and that system alone picks the
  action by hand-written rules.
- Example action rule for water: drink if water is in the square; else approach perceived water if that
  stimulus is stronger than the remembered one; else approach remembered water; else explore.

First version (internal stimuli only):

- water = 0.95 x deficit (+0.1 if health < 0.25, capped at 0.95);
- ground predator = 0.99 if seen clearly within 3 squares, 0.40 x stimulus if further or less certain,
  else 0;
- hazard = 0.98 if adjacent and clear, else the stimulus value;
- reproduce = a constant 0.80;
- sleep = 0.95 x nearness of night;
- scan = 0.90 x time since scanned (reaches 1.0 after 6 steps without looking), plus up to 0.5 after a
  recent predator, capped at 0.96.

Final version (external stimuli added to food, water, warm-up, cool-down and reproduce):

- water = 0.95 x (deficit + deficit x water stimulus). The stimulus is the larger of perceived and
  remembered water.
- reproduce = 0.30 + 0.62 x mate stimulus.

Notes:

- He explains why neither deficit + stimulus (above zero when sated) nor deficit x stimulus (zero when
  starving with no food in sight) works on its own [read, pp. 172, 212-213].
- Parameters: hand-set constants per system; the count is not given. He tuned the strengths so that each
  system wins "with approximately the desired frequency". Because of this, McFarland's worry that grooming
  would never win did not come true [read, p. 173].

### 2.2 Lorenz's reservoir model [read, pp. 128-131, 173-180]

How it works:

- The same action rules as drives; only the strength is different.
- Strength = reservoir pressure + scale-pan force. Internal stimuli fill the reservoir step by step;
  external stimuli are weights on the pan.
- Examples:
  - food: reservoir += 2.2 x largest nutrient deficit per step; pan = 10 x food in square + 5 x food seen
    elsewhere + 3 x remembered food.
  - irrelevant animals: no reservoir; pan = 260 x same square + 240 x elsewhere.
  - reproduce: reservoir += 0.65 with a courted mate; pan = 100 (courted) / 90 (receptive) / 50 x stimulus.
  - variance: reservoir += 4.0 x variance.

Changes needed:

- ceilings (200 for food and reproduce);
- partial emptying (food -30 per meal) instead of a full reset;
- resets by events (sated, or variance below 0.005);
- in the third version, all reservoirs frozen overnight.

### 2.3 Maes' spreading activation network [read, pp. 133-141, 180-197]

How it works:

- Nodes have precondition, add and delete lists.
- Links: predecessor and successor (excitatory), conflictor (inhibitory). External inputs come from binary
  sensors, from goals, and from "protected goals".
- Each step:
  1. Feed in the inputs.
  2. Spread activation.
  3. If a node is executable (all preconditions true and activation above the threshold), run the
     highest; otherwise cut the threshold by 10% and repeat.
- The winner's activation is reset to 0. The others are normalised to a mean of pi.

Parameters and setup:

- 5 global parameters: mean activation pi, threshold theta, sensor/successor weight phi, goal/predecessor
  weight gamma, protected-goal/conflictor weight delta [read, p. 139].
- Tyrrell's network had about 33 nodes (tables 9.1-9.3, pp. 182-184).
- "Many different combinations of global parameters" were tried in each version; none removed the faults
  [read, p. 181].
- He went through four versions of the division rules.

### 2.4 Rosenblatt and Payton's free-flow hierarchy, and his extension

- See section 5. Parameter count, from Bryson's count of his code: 61 sensing nodes, 278 other nodes
  (216 of them intermediate), 264 weights, of which 189 are 1.0 or -1.0 and the other 75 take 37 distinct
  values [read, Bryson section 3.2].
- The thesis itself says only "several hundred" parameters "for some mechanisms" [read, p. 99].

### 2.5 Rigid hierarchy ("hierarchical decision structure") [read, pp. 128, 225, 231-233]

- A generic stand-in for Tinbergen and Baerends, whose models were too vague to build.
- Top-level strengths are computed exactly as in drives.
- Below that, the same nodes, links, weights and penalties as the extended free-flow hierarchy, but each
  node takes the maximum of its positive inputs. No combining, and no negative preferences.

### 2.6 Not tested

Tinbergen, Baerends and Halperin were too vague to build. Brooks' subsumption is "an implementational
technique", not a selection method. Planning and learning systems were also left out [read, pp. 128, 133,
147, 150, 153-156].

## 3. Measure, runs, spread and results

**Measure** [read, pp. 27-28, 161]: the number of matings before death, averaged over lives with
different random maps.

**Runs** [read, pp. 92-94, 161]:

- From 10,000 lives of the drives mechanism: mean 6.44, variance 41.19. About 1,500 lives give 95%
  confidence of being within +/-5%. He checked this by resampling: 97.9% of 5,000 subsets were within 5%.
- Significance test: |x1 - x2| / sqrt(s1^2/n1 + s2^2/n2). The cutoffs are 1.96 (95%), 2.576 (99%) and
  3.291 (99.9%).

**The four worlds** [read, p. 162]:

- Standard.
- v1: perception changed (time-of-day effect, vegetation blocking, action effects).
- v2: navigation changed (the step-error variance x3 and a smaller map; Bryson says the map was halved).
- v3: motor control changed (more action failures, different conspicuousness, heat and food/water costs per
  action). Bryson found that v3 mainly cut the energy cost of mating and running [read, Bryson section 3.2].

**Results** (final versions, table 10.2) [read, pp. 173, 177, 193-194, 206-207, 221, 233]

| Mechanism | Standard | v1 | v2 | v3 | Mean of 4 | SD per life (pooled) | SE of mean |
|---|---|---|---|---|---|---|---|
| Extended free-flow hierarchy | 8.09 | 3.61 | 8.16 | 13.38 | **8.31** | 6.63 | 0.16 |
| Drives (final) | 6.44 | 3.29 | 6.41 | 8.78 | **6.23** | 6.26 | 0.15 |
| Rigid hierarchy | 6.69 | 3.48 | 6.48 | 7.79 | **6.11** | 5.96 | 0.15 |
| Lorenz (3rd version) | 2.39 | 1.40 | 2.48 | 4.58 | **2.71** | 2.76 | 0.07 |
| Maes (4th version) | 0.16 | 0.22 | 0.18 | 0.43 | **0.25** | 0.50 | 0.01 |
| Plain free-flow (sum, no penalties) | 0 | 0 | 0 | 0 | 0 | - | - |

Spread and run counts:

- SD per life in each world:
  - extended free-flow 7.06 / 3.63 / 6.66 / 9.16;
  - drives 6.42 / 3.89 / 6.55 / 8.17;
  - rigid hierarchy 6.24 / 3.77 / 6.39 / 7.43;
  - Lorenz 2.34 / 1.51 / 2.38 / 4.82;
  - Maes 0.41 / 0.49 / 0.44 / 0.66.
- Lives per cell: 1,587 to 1,721; 6,600 per mechanism.

Test values given in the thesis:

- drives vs Lorenz 38.5 [read, p. 178];
- extended free-flow vs drives 15.8 [read, p. 208];
- extended free-flow vs rigid hierarchy 13.4 [read, p. 233];
- Lorenz vs Maes 61.1 [read, p. 194].

Points to note:

- The rigid hierarchy beat drives in the standard world (6.69 vs 6.44) and v2. Its overall deficit comes
  mostly from v3 (7.79 vs 8.78 for drives and 13.38 for the free-flow hierarchy).
- The free-flow hierarchy's lead is largest in v3.

His caution [read, pp. 100-101, 162-163, 221]: the rankings depend on arbitrary parts of the test process
and on weights that were tuned by hand and are not optimal. Differences are "a rather indefinite
indicator". The traced gross faults are the firm results. He compares the world to a canary in a coal mine.

**Table 10.1: requirements met** [read, p. 220]. Columns are Drives / Lorenz / rigid / Maes / plain R&P /
extended R&P; Y = yes, N = no, ? = unclear. I checked a few cells against the text, where they agree.

| Requirement | D | L | Rigid | Maes | Plain | Extended |
|---|---|---|---|---|---|---|
| All types of problem | N | N | N | N | Y | Y |
| Persistence | ? | Y | ? | N | ? | ? |
| Activation follows current offset | Y | N | Y | Y | Y | Y |
| Consummatory first, same system | Y | Y | Y | Y | N | Y |
| Consummatory first, other systems | Y | ? | Y | N | N | Y |
| Balanced competition | ? | ? | Y | N | Y | Y |
| Contiguous sequences | ? | Y | ? | Y | ? | ? |
| Interrupts | Y | Y | Y | Y | Y | Y |
| Opportunism | Y | N | Y | ? | Y | Y |
| No system-level winner-take-all | N | N | N | Y | Y | Y |
| Combination of preferences | N | N | N | N | Y | Y |
| Compromise candidates | N | N | N | N | Y | Y |
| Real-valued sensors | Y | Y | Y | N | Y | Y |
| Flexible stimulus combination | ? | N | Y | N | Y | Y |

## 4. Why each loser lost, in his account

### Drives [read, pp. 171-173, 217]

- First version: the animal walked straight over good food or water unless that system was already
  winning (no opportunism).
- With equal food and water deficits between the two sources, it shuttled back and forth (dithering).
- Approach-court-mate sequences broke off because the strength did not rise as the goal got nearer.
- Adding the external stimulus fixed all three.
- What remains is built into the design: one system wins, so the others' preferences are thrown away, and
  it cannot pick a move that serves two needs at once. His example is fig. 10.1: hazard to the north, food
  to the west. The winner-take-all choice is "move south"; combined preferences give "move west".

### Lorenz [read, pp. 175-180, 217]

First version:

- With no mate to be found for a long time, the reproduce reservoir grew until it dominated "even urgent
  needs such as to avoid predators".
- One bite emptied the food reservoir, so the animal switched away after a single eating step (active
  dithering).
- When the weather fixed body temperature without any action, the reservoir stayed full and the animal
  kept acting on a problem it no longer had.

Second version:

- Reservoirs filled all night.
- The rates of filling and emptying could not be tuned to track the real deficits. This held across
  random maps, and over a lifetime as the animal learned where the water was.

What it cannot fix: the reservoir level depends on past deficits, not the present one. Fig. 9.3 shows two
animals with the same current offset but different reservoir levels. He argues this is suboptimal in
principle: time already invested, or time spent in deficit, is not relevant (the Dawkins-Carlisle argument).

Its one strength: the most "single-minded", purposive and coherent behaviour of any mechanism tested.

### Maes [read, pp. 181-197, 218]

1. **Version 1 (her division rules).** Activation is divided by the number of nodes sharing a sensor or
   goal. "Approach perceived cover" and "clean" were never chosen; "drink" and "avoid dangerous place" were
   chosen often. He calls her reason for dividing "spurious" [read, p. 186].
2. **Version 2 (sender-side division removed).** Dividing by a node's number of inputs penalised nodes
   with several goals: "look around" and "drink" received the average of their goal inputs, not the sum.
3. **Version 3 (that division removed for goals and predecessors).** "Approach perceived food", which has
   three predecessor inputs (the three eat nodes), "always dominated".
4. **Version 4 (average of divided and undivided).** Still poor. The core problem: motivation reaches
   appetitive nodes only through the consummatory node. A node cannot tell whether its inputs come from one
   goal (divide) or from several (don't divide). An unexecutable consummatory node and its executable
   appetitive node feed each other in a loop. So "approach water" beat "eat cereal food" at equal need: the
   appetitive node overtakes within at most 5 cycles, whatever the parameters (fig. 9.10).

Further faults he lists [read, pp. 195-196]:

- binary sensors lose information;
- a node achieves a goal fully or not at all;
- no persistence (the winner is reset to 0);
- nodes with no preconditions ("explore", "look around") are penalised;
- stimuli are always summed.

Verdict: it may suit planning-type problems, but not animal-like selection with many goals and many
executable options [read, pp. 197, 218].

### Plain free-flow hierarchy [read, pp. 203-206, 239]

- MOVE actions receive the most preferences, so with summing they always won. The animal never ate,
  drank or mated, and every score was 0.
- With severe penalties, MOVE still received unpenalised inputs from non-appetitive systems. A very hungry
  animal would not approach clearly visible food.

### Rigid hierarchy [read, pp. 226-233]

- No compromise moves.
- A wrong choice at the top makes everything below it fail ("lack of robustness").
- Every top node must receive the stimuli of all the actions below it (a "sensory bottleneck").

## 5. The free-flow hierarchy in full

**Structure** [read, pp. 142-144, 225, 256]:

- A feed-forward tree with three kinds of node:
  - system nodes, one per problem (15);
  - sub-system nodes (for example eat food, approach perceived food, approach remembered food, explore
    for food, "don't use up food");
  - action nodes.
- Stimulus inputs (internal, indeterminate, external) can enter at any level. Some external stimuli are
  "multi-directional", with 8 compass components. There are no links within a level.
- Only the action level chooses, by winner-take-all.
- Preferences can be positive or negative. A node can prefer some actions and oppose others (for example,
  "don't approach hazard" sends negative preference to the moves towards it).

**Combination rules** [read, pp. 197-199, 206, 239, 256, 267-274]:

- A cue stimulus multiplies the input from above, so an action gets nothing unless it is both needed and
  possible. Example: EAT_FRUIT_FOOD = (excitation from "eat food") x (fruit food in square).
- Each directional move component = (input from above) x (that direction's component of the stimulus).
- Diagrams mark nodes with a strict sum or a strict product. Where neither is marked, the rule is:
  A_j = ( max_i P+_ij + a sum_i P+_ij ) / (1 + a) + ( min_i P-_ij + b sum_i P-_ij ) / (1 + b),
  with a = 1/(N+)^2 and b = 1/(N-)^2, where N+ and N- are the counts of positive and negative inputs
  [read, p. 239]. With many inputs this is close to "strongest positive plus strongest negative".
- Constants used:
  - MOVE: 23 positive and 9 negative inputs, so 1/529 and 1/81.
  - MOVE_FAST: 5 positive and 10 negative, so 1/25 and 1/100.
  - Freeze: 1/4.
  - Court and Mate: 1/4 and 1/9.
  - Explore: three positive inputs (food, water, mate) with 1/9, plus the negative from keep-variance-low,
    added straight on [read, pp. 270-273].
- Special cases:
  - sleep in den = night nearness + night nearness x distance from den;
  - approach shelter = M x E + T;
  - leave square (for cleaning) = M x E + T + U [read, pp. 268-270].

**Why not plain sums** [read, pp. 233-238]:

1. Preferences from one system recombine. Approach-perceived-food, approach-remembered-food and
   explore-for-food may all point west, but once the first is reached the others are worthless.
2. Appetitive preferences from different systems should add up to less than their sum, because a chain of
   approaches is likely to be interrupted.

The catch: a node cannot tell whether its inputs come from one system or several, the same problem that
sank Maes [read, p. 235].

**Time and uncertainty** [read, pp. 156, 204-207, 240-242]:

- Taken from Sutton's temporal discount. Two kinds of inhibitory "penalty" input are added at appetitive
  nodes:
  - T, which grows with the expected time to reward;
  - U, which grows with the chance the reward never comes (interruption by predators or mates, a failed
    memory).
- They grow with distance from the consummatory node.
- Values: food system as in digest item 7. Earlier, more severe values (fig. 9.17): perceived food
  -0.25 / -0.20, remembered food -0.35 / -0.45, explore -0.40 / -0.45. Avoid ground predator: approach
  shelter T -0.40, cut to -0.05. Sleep in den: approach perceived den -0.05 / -0.01, approach remembered den
  -0.05 / -0.10 [read, p. 267].
- He chose penalties over "each node suppresses those further from consummation" because suppression only
  works inside a system, not across systems (figs. 11.7-11.9) [read, pp. 240-241].
- Penalties bias options without shutting any off. The animal may walk to a big water source beside big
  food rather than drink from the small one it is standing at [read, p. 242].

**How priorities are set:**

- Through the maximum size of the system-level stimuli:
  - food deficit max 1.20, low health max 0.25;
  - night nearness max 4.25, variance max 3.00;
  - ground predator a constant 3.9 (it does nothing unless a predator is perceived);
  - time since scanned max 0.90, predator since scanned max 0.20 [read, pp. 205, 207, 258, 267, 268, 270].
- Night in the den is given very large inputs because missing it is usually fatal [read, p. 265].
- A raw "Max P1" below 0.30 is zeroed. This stops the animal freezing in thick cover at false sightings
  [read, pp. 201, 263].

**His stated weaknesses** [read, pp. 219, 223, 246-248]:

1. Nothing explicit drives persistence. Only the indirect effect that stimuli fall with distance helps.
2. Nothing explicit continues a sequence once started.
3. The combination rule "is something of a fudge"; rules per node might be better.
4. The penalty sizes are "somewhat arbitrary".
5. The list of requirements is "almost certainly incomplete".

He also says Halperin's partial competition is untested, but he expects it to lose information
[read, pp. 248-249].

## 6. What later work found

### Bryson 2000 (re-run in Tyrrell's world) [read]

- Published in *From Animals to Animats 6* (SAB 2000), pp. 147-156 [read, Ho et al. bibliography].
- Setup:
  - She used Tyrrell's own code for the extended free-flow hierarchy and reproduced his numbers.
  - Her mechanism is a prioritised reactive plan ("POSH" in her Edmund architecture). A drive collection
    has parallel roots and fixed priorities. Some drives "habituate": once triggered, they stand aside for
    5 cycles. Below the roots sit prioritised "competences" with triggers and short fixed sequences, and
    only one branch is followed at a time.
- Development, in stages:
  1. A mate-only plan scored "slightly more than 2.0", already above Tyrrell's Maes.
  2. Behaviours were added one at a time, about 800 runs per change. The plan then scored about 65% of
     the free-flow hierarchy.
  3. Fixes from watching the animal:
     - no freezing near ground predators;
     - less desire for shelter;
     - a "triangulate home when getting lost" step;
     - steering around hazards while chasing mates.
  4. Six thresholds were set by random search over 4,400 runs; the best sets were re-tested over 800 runs
     each; mean +25%.
  5. Food grazing was split up and flight made "the same as normal cautious exploration, only faster".
- Code took three weeks, about six days of programming. About 6,000-6,600 lives per result.
- Results (mean matings, SE):
  - standard 9.12 (0.19) vs 8.09 (0.17);
  - v1 4.02 vs 3.61;
  - v2 9.67 vs 8.16;
  - v3 11.23 vs 13.38 (the free-flow hierarchy wins).
- The text says the standard-world gap was "not significantly so (critical ratio = 1.36)", while the
  other variants were "very significantly" better except v3. The printed F column (3.95, 3.1, 5.73, -6.58)
  is misaligned in the PDF, so I cannot match each F to its row.
- With scarce food (ranges cut, for example fruit [50,81] to [5,35]): 8.17 vs 4.77, 3.56 vs 2.46,
  10.79 vs 4.56, 10.74 vs 12.53.
- Size of the designs:
  - Edmund: 20 action primitives, 22 sense primitives, 7 competences, 23 action sequences, 26 thresholds
    (20 at standard values 0.2/0.4/0.6/0.8).
  - Free-flow hierarchy: 264 weights.
- Her reading: a reactive system that attends selectively can beat a fully parallel one. It is easier to
  design, despite losing information and compromise moves.

### Ho, Avila-Garcia and Nehaniv 2005 [read; scanned pages]

- This is a different world, not Tyrrell's: a 3D virtual landscape with seasons and four variables
  (energy, moisture, glucose, temperature).
- Three methods compared:
  - fixed thresholds;
  - winner-take-all with motivation = deficit + deficit x cue (Tyrrell's final drive shape);
  - voting, which adds each behaviour's motivations weighted by how fast the behaviour satisfies each, in
    the spirit of compromise candidates.
- 10 runs per setting, 4 settings that vary the apple's nutritional rate.
- Results:
  - Voting had the shortest life in settings 1-3. Read from the bar chart: about 55k, 61k and 45k steps,
    against about 73-77k for the other two.
  - It came close only at a 4:7 ratio (about 70k).
  - It had better "overall comfort" than winner-take-all and worse variance.
- Their reading: voting is sensitive to the balance of resource rates. They also found extra
  over-persistence at water in both the winner-take-all and voting agents.

### Others not checked

- Humphrys 1996 (W-learning, selection by minimising the largest unhappiness) is cited by Bryson as
  influenced by Tyrrell [read, Bryson section 2.2]. As far as I recall it did not use Tyrrell's world [memory].
- Crabbe (2007) defines compromise actions as best "when all goals are taken into account" [snippet].
- I found no other independent re-run of Tyrrell's world [snippet search].

## 7. Learning the weights

- **Exclusion.** Learning is left out to simplify the problem. Temporal-difference and Q-learning are
  "not covered in any depth" [read, pp. 2-3, 111].
- **Why blank-slate learners fail** [read, pp. 111, 155-156]:
  1. Without built-in tendencies they "would fare very badly": the first try at approaching a predator or
     hazard kills.
  2. About 10^100 states, too many to explore in one life.
  3. There was no time to study learning as well.
- **His view on hard-wiring.** Where the right answer can be wired in, learning it by trial and error is
  "obviously inefficient", even for low-stakes behaviour like cleaning [read, p. 111].
- **The genetic-algorithm attempt.** Searching the weights of each mechanism for fitness failed "despite
  the application of a lot of time and of extensive computing power" [read, pp. 99-100], for three reasons:
  1. the noise between runs is large next to the differences between mechanisms, so convergence has to
     be slow;
  2. many parameters, "several hundred for some mechanisms";
  3. the optimal values depend on each other. Only relative drive strengths matter: double ten of them and
     the rest must double too.
- So all weights were set by hand, which is the third reason he gives for treating rankings with caution
  [read, pp. 100, 163].
- **What he did borrow.** Sutton's temporal discounting is the idea behind the T penalty [read, p. 156].
  The map's memory changes over a life, but the mechanisms themselves never change [read, pp. 33, 111].
- **Later evidence.** Bryson's random search over six thresholds, 4,400 runs, gave +25% [read, Bryson
  section 3.1]. For comparison, Tyrrell's search over several hundred weights failed.

## What I could not open

- The original ANIMALS software (C, SunView) from the CMU AI Repository / ftp.ed.ac.uk/pub/lrtt: I did not
  download it. The ftp origin is likely dead, and code was not needed for the reading.
- Tyrrell 1993, "The use of hierarchies for action selection", *Adaptive Behavior* 1(4): not fetched. The
  thesis says it is a version of chapter 11 [read, p. i].
- Tyrrell and Mayhew 1991 (SAB 1) and Tyrrell 1992 (Cognitive Science Society): not fetched. They overlap
  with Part I and section 7.2.
- Bryson's 2000 MPhil thesis (Edinburgh) and 2001 PhD thesis (MIT): not opened. They may hold more detail
  on the re-run.
- De Sevin and Thalmann (EPFL) papers on free-flow hierarchies for virtual humans: the server returned
  HTTP 429. Avila-Garcia and Canamero 2002 and Decugis and Ferber 1998: not found in full text.
- Thesis figures whose numbers did not extract: fig. 4.14 (noise test values), figs. 4.2-4.13 (per-problem
  curves), and most weights in appendix figures A.1-A.15. I read A.2, A.11, A.12 and A.14 only.
- The thesis's statement that each mechanism got "approximately equal time" for tuning gives no hours or
  run counts.
