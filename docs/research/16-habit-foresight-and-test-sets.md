# 16: How habit and foresight share one animal, and test batteries for animal-like agents (27 Nov 2026)

Research reader's report. Web only. Findings, not recommendations. It does not repeat file 09 (successor features,
reward bases, homeostatic RL, the salt experiment, Pavlovian-instrumental transfer, incentive learning, latent
learning, Daw et al. 2005 in outline) or file 10 (critic-and-doer, the contest circuit, Tyrrell's 1992 faults,
Bryson's Edmund-against-ERP numbers, the two-resource measures, Dayan 2006 Pavlovian probes). Where I add detail to
those, I say so.

**Marks.** [read: URL] I opened the page or PDF and the claim is in it (for PDFs I extracted the text and read the
passage). [snippet: URL] only a search summary said it. [memory] recalled, not checked this session. [calc] my own
arithmetic. Symbols: A acts, N needs, k active features, d features, S states.

---

## LEAD'S DIGEST (findings that would change a decision)

1. The cheapest published "how sure" signals come from prediction errors, not value variances: model-free sureness is one running average of the absolute reward error, model-based sureness is three counts of state surprises, and this fitted 22 humans better than Daw's variance rule (BIC, p<0.01). [read: Lee 2014, caltech nihms-560387 and mmc1]
2. Daw 2005 picks, per act, the controller with the smaller posterior variance; its tree search gains noise per step of search, which alone makes the habit win for acts far from the reward. [read: DawEtAl2005.pdf]
3. Keramati 2011 runs foresight only when the expected gain of knowing an act's true value beats the reward rate times thinking time; so when two acts are worth about the same, foresight never switches off even after long training. In a world of many near-equal acts that keeps the expensive learner on. [read: Keramati 2011 PLoS printable]
4. Arbitration that blends both outputs every step (Daw, Lee) saves no computation; arbitration that gates (Keramati; Dromnelle's robot) does: same reward as pure planning at about a third of the planning time (1,750 s against 500 s). [read: arXiv 2004.14698v2]
5. A habit can be a value-free repetition trace (A numbers per situation, no reward learning) beside a goal-directed learner; it reproduces devaluation and omission insensitivity after overtraining, faster habits on interval than ratio schedules, both striatal lesion patterns, and perseveration in rats that a model-based plus model-free mix cannot. [read: Miller 2019 bioRxiv v4]
6. Habits as chunks (Dezfouli and Balleine): one cost number per act pair, learned from the reward error, set against reward rate times time saved; reproduces devaluation (3,000 against 9,000 choices) and omission, and the human two-step data show a sequence signature (interaction 1.02, p<0.008). [read: DezfouliBalleine2012.pdf; PLoS 1003364]
7. None of the two-controller arbitration schemes changes a cue's pull at first meeting after a body change; that needs a third, Pavlovian path that values an outcome's identity by the present body (file 09). [read: DawEtAl2005.pdf; file 09]
8. The overtrained-habit result is weak in humans: five attempts to induce habits by overtraining failed, and the habit to model-free link "has proven more elusive". [snippet: PMC6033090; read: Collins and Cockburn R2]
9. Tolman's shortcut result replicates poorly (2026 meta-analysis). [snippet: PMC12766676]
10. Foresight only pays when the task makes it pay: in Daw's two-step task, the weight given to planning has no relation to reward earned. [read: Kool 2016 PLoS 1005090]
11. Comparable batteries share: hidden test sets, three variants per task, a pass threshold, chance and simple hand-coded baselines, fixed budgets, and a per-category score. [read: Crosby 2020; Crafter; bsuite]
12. In the Animal-AI testbed the best 2019 agents scored near 0 on tool use and 0% of AIs passed five of ten levels that children passed; agents leaned on irrelevant colours. [read: Crosby 2020; Voudouris 2022]
13. Tyrrell's five-mechanism table exists only in his 37 MB thesis on the Edinburgh archive (not downloaded); Bryson needed about 6,600 trials to separate two mechanisms. [read: Bryson PDF]

---

## PART 1. How habit and foresight share control

### 1.1 Daw, Niv and Dayan 2005 (detail beyond file 09)

**Model** [read: https://sites.socsci.uci.edu/~lpearl/courses/readings/DawEtAl2005.pdf]:
- Tasks are absorbing Markov decision processes; rewards binary, given only in terminal states; the probability of
  reward 1 stands in for the outcome's utility. Q(s,a) is the probability of eventual reward under optimal play.
- Both controllers are Bayesian. The cache is Bayesian Q-learning (Dearden, Friedman and Russell 1998): it stores a
  distribution over Q(s,a) for each pair and updates it toward the stored distributions of the next state. The tree is
  Bayesian value iteration (Mannor et al. 2004): it keeps a posterior over the transition and reward functions and
  searches it to get distributions over Q.
- Both assume the world may change, so old data count less; uncertainty therefore levels off above zero for both.
- Tree search adds "computational noise" at every search step, standing for pruning and other approximations.
- **Arbitration:** for each act, take the mean of whichever controller has the smaller posterior variance; choose by
  softmax, P(a) ∝ exp(βQ(s,a)). The authors note a certainty-weighted average as a softer option.
- Full equations and parameter values are in the Supplementary Methods, which I could not open.

**Experiments reproduced** (all simulations means over 250 runs, or 1,000 for the two-outcome task; x-axis up to
100 rewarded trials; plotted variances between 0 and about 0.04) [read: same]:
1. One lever, one outcome: lever press (distal) passes to the cache with training, so becomes devaluation-insensitive;
   magazine entry (proximal) stays with the tree even asymptotically, because it needs one fewer search step.
2. Two acts for two outcomes: experience spread over more states keeps the cache uncertain, so even the distal act
   stays goal-directed after extended training (matching Colwill and Rescorla 1985; Holland 2004).
3. The tree is surer early "even though both systems had matched initial uncertainty", because one experience updates
   values everywhere in a model, while bootstrapping delays propagation.
- **Predictions stated:** fan-out tasks favour caching, fan-in or linear tasks favour search; sudden changes favour
  the tree; incentive learning works by lowering the tree's uncertainty, so lesions of the cache should abolish the
  need for re-tasting.

### 1.2 Keramati, Dezfouli and Piray 2011: value of information against thinking time

[read: https://journals.plos.org/ploscompbiol/article/file?id=10.1371/journal.pcbi.1002055&type=printable]
- **Habit side:** Kalman temporal differences (Geist et al.), tabular; stores mean Q̂_H and covariance P_H; values
  follow a random walk with process noise (set adaptively, P_v = ηP), so variances level off above zero ("forgetting").
  The authors say any method giving a mean and variance per act can replace it; the covariance updates use an
  unscented transform and matrix inversion, done after the choice so they add no delay.
- **Value of perfect information**, for normal beliefs N(Q̂, σ²), with a1 and a2 the best and second-best acts:
  - for a = a1: VPI = (Q̂(a2) − Q̂(a1))·P(Q(a1) < Q̂(a2)) + σ/√(2π)·exp(−(Q̂(a2) − Q̂(a1))²/2σ²)
  - for a ≠ a1: VPI = (Q̂(a) − Q̂(a1))·P(Q(a) > Q̂(a1)) + σ/√(2π)·exp(−(Q̂(a1) − Q̂(a))²/2σ²)
- **Cost:** R̄·τ, with R̄ an exponential average of reward (rate σ = 0.02, over non-exploratory acts only) and τ the
  expected thinking time: 0.08 of a time step per edge of the tree traversed, averaged over past deliberations.
- **Rule:** if VPI(s,a) > R̄τ, compute that act's value by search (value iteration to depth 3, then habit values as
  leaves); otherwise use Q̂_H. Then softmax (β = 1). Derived as near-optimal when the discount is near 1. An energy
  cost C can be added: compare VPI with C + R̄τ.
- **Goal side:** transition estimate updated by T ← (1−φ)T + φ on the observed next state; reward estimate by
  R̂ ← (1−ρ)R̂ + ρr, ρ = 0.1; discount 0.95; observation noise 0.05; process noise 0.0001.
- **Results:** devaluation after 40 trials (moderate) halves lever pressing at once (down to 50%, equal to magazine
  entry); after 240 trials (extended) it does not, because thinking time had already fallen to zero by about trial
  100; in extinction R̄ falls, VPI rises, and foresight returns after a lag (a prediction). With two levers for two
  equally strong outcomes, VPI stays above R̄τ after 240 trials, so behaviour stays goal-directed: the model predicts
  that **equal values, not number of outcomes, keep foresight in charge**, unlike Daw 2005. Reaction time is higher
  while searching than while applying a learned rule after reversal; early in training, thinking time grows with the
  number of choices and later does not (linear, where human data are logarithmic). Devaluation runs used 3,000 runs.
- **Stated weakness:** at the very start both systems are ignorant, so VPI is high but search has nothing to offer;
  thinking is wasted.

**Keramati et al. 2016, plan-until-habit.** Search to depth k, then use habit values as leaves; k = 0 is pure habit,
full depth pure planning. Two groups of 15 people, about 400 trials of a three-stage task; 2 s to respond against
700 ms; time pressure gave significantly smaller k [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC5111694]. Full
text refused (City and UCL repositories returned 403 or bot walls).

### 1.3 Lee, Shimojo and O'Doherty 2014: reliability from prediction errors

[read: https://authors.library.caltech.edu/records/4p5j7-60k17/files/nihms-560387.pdf; supplement read:
https://authors.library.caltech.edu/records/4p5j7-60k17/files/mmc1.pdf]
- **Learners:** model-free SARSA; model-based FORWARD learner (Gläscher et al. 2010) with backward planning.
- **Model-based reliability:** classify each state prediction error as zero (|SPE| below a threshold ω) or positive;
  keep Dirichlet counts. Posterior mean E(θ_j) = (1 + #PE_j)/(3 + |D|); variance
  Var(θ_j) = (1 + #PE_j)(2 + Σ_{i≠j}#PE_i)/((3 + |D|)²(4 + |D|)). Per category χ_j = E/Var; reliability
  χ_MB = χ_0 / Σχ_i. It rises with the number of observations at a fixed error ratio (example: 30 choices, 21 zero
  errors gives about 2.2; 9 zero errors gives about 1.5).
- **Model-free reliability (best model):** a Pearce-Hall average of the unsigned reward error, W ← W + η(|RPE| − W);
  χ_MF = (RPE_max − W)/RPE_max, with RPE_max = 40 (cents).
- **Competition:** a two-state switch. Rate toward model-based α(χ_MF) = A_α/(1 + exp(B_α χ_MF)); toward model-free
  β(χ_MB) = A_β/(1 + exp(B_β χ_MB)); dP_MB/dt = α(1 − P_MB) − βP_MB. A built-in bias favours habit when both are
  equally reliable (α(1) = 0.1, β(1) = 0.01, fixed from an independent data set). Final value
  Q = P_MB·Q_MB + (1 − P_MB)·Q_MF, softmax. A winner-take-all version was rejected: a fitted mixing exponent came out
  near 4, not above 10 (p < 1e−5).
- **Task:** 22 people; two sequential binary choices to coins worth 40, 20 or 10 cents; blocks of 3 to 5 trials with
  transitions (0.9, 0.1), 5 to 7 trials with (0.5, 0.5); specific-goal (only one coin colour pays, changes every trial)
  against flexible-goal blocks; 100 practice trials and five sessions of about 80.
- **Fit:** six parameters (zero-SPE threshold about 0.57 to 0.70; |RPE| rate 0.02 to 0.33; two switch amplitudes,
  about 1.0 and 1.4 to 9.7; inverse temperature 0.07 to 0.34; one learning rate about 0.11 to 0.15). This beat a
  version with Bayesian reliability on both sides (p < 0.05) and Daw's variance rule (p < 0.01) on BIC.

**Gläscher et al. 2010** [read: https://www.cns.nyu.edu/~daw/gddo10.pdf]: δ_SPE = 1 − T(s,a,s′);
T(s,a,s′) ← T + ηδ_SPE; all other next states T ← T(1 − η). A hybrid weight w_t = l·e^(−kt) moved from the forward
learner to SARSA over the rewarded session; 20 people tested, 18 kept. SPE in intraparietal sulcus and lateral
prefrontal cortex, RPE in ventral striatum.

### 1.4 Kool, Gershman and Cushman: when foresight pays

[read: https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1005090]
- In Daw's two-step task, simulated reward has no relation to the planning weight w across the parameter grid. Five
  reasons: reward probabilities confined to 0.25 to 0.75, slow drift (SD 0.025), rare transitions, a second-stage
  choice, binary rewards.
- Their task: deterministic transitions, no second-stage choice, scalar payoffs drifting with SD 2 between −4 and +5.
  Simulated effect about 230 times the original. People: 406 recruited, 125 trials each; in their task both AIC and
  BIC favoured the hybrid; in Daw's, BIC favoured pure model-free. Parameter recovery for w: r = 0.68 (n = 200).
- **2017 (stakes):** raising stakes raised w only in the task where planning was more accurate; no effect where both
  systems earned the same [snippet: https://cdmlab.wustl.edu/papers/KoolEtAl_2017_PsychScience_supplement.pdf;
  https://cbmm.mit.edu/publications/cost-benefit-arbitration-between-multiple-reinforcement-learning-systems]. The
  exact rule for learning each controller's worth I did not read; my recollection is a learned reward per controller
  minus a cost [memory].

### 1.5 Habits as chunks: Dezfouli and Balleine 2012, 2013

[read: https://sites.socsci.uci.edu/~lpearl/courses/readings/DezfouliBalleine2012.pdf]
- One goal-directed (model-based, average-reward, semi-Markov) system; habits are macro-acts {a a′} run open-loop.
- **Cost of a chunk:** C(s,a,a′) = E_{s′}[Q(s′,a′) − V(s′)], the expected loss from not choosing at s′. Estimated
  cheaply from the reward error: C ← (1 − η_C)C + η_C·δ (δ is a sample of the advantage).
- **Benefit:** R̄·σ, where σ is the time saved by not deliberating.
- **Rule:** form the chunk when −C < R̄σ; break it when −C > 1.6·R̄σ (the asymmetry stops flicker). Chunks can grow by
  joining further acts; not cyclic. Tree depth 3, then model-free leaves.
- **Parameters:** reward-function rate 0.05; average-reward rate 0.002; cost rate 0.001; initial cost −2;
  exploration 4.
- **Results:** devaluation after 3,000 choices: pressing falls at once; after 9,000 the chunk {enter magazine, press}
  has formed and pressing continues. Omission: the chunk breaks once delayed rewards lower R̄; under free
  (non-contingent) reward R̄ stays put and pressing persists. Reaction times fall in a predictable serial reaction task
  and not in a random one.

**2013, human two-step data** [read: https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003364]:
15 people, 270 trials, 70% common transitions. At the second stage, after a reward, people repeated the second act
that had followed the same first act even in a different state (interaction 1.02, SE 0.38, p < 0.008; rare
transitions 1.33). Completed sequences were faster (−1.66, SE 0.45). Hierarchical models beat flat ones
(exceedance 0.99). The authors leave open whether sequence values are learned model-free.

### 1.6 Habits without values: Miller, Shenhav and Ludvig 2019

[read: https://www.biorxiv.org/content/10.1101/067603v4.full.pdf]
- **Three modules.** Habit: a matrix H(s,a), a recency-weighted average of how often a was taken in s, updated toward
  the one-hot vector of the act taken, H ← H + α_H(a_t − H); outcomes are ignored. Goal-directed: model-based, learns
  expected amount of each reinforcer type R(a,m) (and transitions); Q(a) = Σ_m R(a,m)·U(m), utilities 1 for pellets,
  0.1 for leisure, −1 for effort. Arbiter: drive D(a) = w·β_g·Q(a) + (1 − w)·β_h·H(a), softmax on D.
- **Weight w** rises with action-outcome contingency g (how much expected outcome varies across acts under the current
  policy) and falls with habitization h (how unequal the habit strengths are), with scaling w_g, w_h and a bias w_0
  toward goals. The equations are images in the preprint; the forms I recall are variance-like sums over acts and a
  logistic w = σ(w_g·g − w_h·h + w_0) [memory].
- **Parameters (Table 1):** α_H 10⁻³ (choice task) or 10⁻⁵ (free operant); α_R 10⁻² or 10⁻¹; β_h 5 or 10³;
  β_g 5 or 20; w_h 5 or 15; w_g 5 or 6; w_0 1.
- **Reproduced:** reversal (habit lags after goal values flip); insensitivity to omission and devaluation grows with
  training (training swept 100 to 2,000 trials, 10 agents each); interval schedules habitize earlier than ratio
  schedules because press rate changes reward rate less (5,000 trials into training); goal-system lesion gives low,
  insensitive pressing and habit-system lesion high, sensitive pressing (5,000 against 15,000 trials); rats'
  repetition of recent choices regardless of reward, which a model-based plus model-free mixture failed to reproduce.
- **What it adds over Daw 2005:** schedule effects, perseveration, and habit formed from acts first chosen by goals,
  with no reward-value store in the habit.

### 1.7 Pavlovian control and how many systems

- The Pavlovian path (outcome identity valued by the present body; Zhang et al.'s multiplicative factor; reward bases)
  and its salt result are in file 09, section 3.2; the Pavlovian conflict probes in file 10.
- Dolan and Dayan 2013 review goal-directed and habitual control over "generations" of work, with humans in focus
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC3807793]. That the field commonly counts three controllers
  (Pavlovian, habitual, goal-directed) and sometimes an episodic fourth is my recollection [memory].
- **Collins and Cockburn 2020** [read: https://ccn.studentorg.berkeley.edu/pdfs/papers/MBMF_NatureReviews_R2.pdf]:
  model-free learners with richer states (remembered previous cues, context, successor representations) can look
  model-based; a model-based agent with a wrong model or stale goal can look model-free; win-stay/lose-shift and
  other non-learning strategies get "pressed" onto the single axis. Goal-directed behaviour tracks model-based
  measures, but the habit to model-free link "has proven more elusive", and robust habits are hard to elicit. They
  argue the axes of learning are more than two.
- Akam, Costa and Dayan 2015: small task changes let model-free strategies "masquerade" as model-based in two-step
  analyses; a correction is proposed [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4686094].

### 1.8 A cheap implementation measured on a robot

Dromnelle et al. 2020 [read: https://arxiv.org/pdf/2004.14698v2]: tabular model-free and model-based experts on a
Turtlebot, 38 states, 8 move directions. A meta-controller low-pass filters each expert's action probabilities per
state, takes their entropy H, and filters each expert's measured inference time T. Expert value
Q(E) = −(αH(s,E) + θT(s,E)), with θ = e^(−H(s,MF)) and α = 7; softmax over experts; only the chosen expert runs.
Result over 100 simulated runs: reward not significantly below pure model-based; cumulative inference time 500 s
against 1,750 s at 6,400 actions; the meta-controller costs about 10⁻⁵ s per step; control shifts to model-based after
the goal moves (at action 1,600) and back to model-free when stable; replicated in 10 real runs.

### 1.9 The animal results: evidence status

| Result | Numbers found | Strength |
|---|---|---|
| Devaluation, moderate vs extended training (Adams 1982) | Responding suppressed after limited, not extended training [snippet: https://scilit.com/publications/b5d425102d611dd9c12c08fa3da47471]; 100 vs 500 reinforced presses [memory] | Rats: classic. Humans: five failed inductions [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC6033090] |
| Two acts, two outcomes stay goal-directed | Colwill and Rescorla 1985; Holland 2004 [read: Daw 2005] | Replicated in rats |
| Proximal act stays sensitive | Significant only pooled over lesion groups [read: Daw 2005] | Weak |
| Contingency degradation and omission | Overtrained rats fail to withhold [read: file 09; Dezfouli 2012] | Rats |
| Ratio vs interval schedules | Interval habitizes sooner at matched rates (Dickinson, Nicholas and Adams 1983) [read: as described in Miller 2019] | Widely replicated, per Miller |
| Stress and habit | Chronic unpredictable stress: rats keep pressing after devaluation; medial prefrontal and associative striatum shrink, sensorimotor striatum grows (Dias-Ferreira 2009) [snippet: https://medicalxpress.com/news/2009-07-stress-rewires-brain-rats-creatures.html] | One lab, rats |
| Pavlovian-instrumental transfer | File 09, 3.3 | Strong |
| Salt at first meeting | Approach rose more than tenfold before tasting (file 09, 3.2) | One experiment |
| Incentive learning | File 09, 3.1 | Strong in rats |
| Latent learning | File 09, 3.4 | Disputed reading |
| Detour and shortcut | Sunburst: 20 of 56 rats took the arm toward the goal [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7773606/figure/F1]; replications "largely unsuccessful" [snippet: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC12766676/] | Weak |
| Two-step signature | Reward × transition interaction t(196) = 5.38 in 207 people [read: Kool 2016]; model-free can mimic [snippet: Akam] | Strong in humans, confounded |
| Perseveration (choice repetition beyond reward) | Rats, captured only by the value-free habit [read: Miller 2019] | Strong, ubiquitous |

---

## PART 2. Test batteries

### 2.1 Animal-AI testbed, Olympics and version 3

**Testbed** [read: https://proceedings.mlr.press/v123/crosby20a/crosby20a.pdf]: 300 tasks × 3 minor variants = 900,
in 12 categories (count): introductory 162, Y-mazes 69, detour and cylinder 45, radial mazes 54, spatial elimination
27, delayed gratification 30, support and gravity 27, object permanence 90, numerosity 90, tool use 126, weak
generalisation 90, internal models (lights go off) 90. Pixel input; move forward or back, turn. Each task has a time
limit and a reward threshold; pass if cumulative reward exceeds it (thresholds set so collecting all reachable food
passes). Tasks hidden from the 60 teams for four months; feedback only as number passed.
Sources: Y-maze preference; detour and cylinder (MacLean 2014); radial maze memory; spatial elimination and swing
door from the Primate Cognition Test Battery; delayed gratification (Beran 2002); gravity (Hauser 2001); object
permanence in chicks (Chiandetti and Vallortigara 2011); numerosity (PCTB); string-pulling, box and banana, trap tube.

Percent passed by category, baseline / best / mean of entrants above baseline [read: same]:

| | a | b | c | d | e | f | g | h | i | j | k | l |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Hand-coded baseline | 56.7 | 72.5 | 0.0 | 7.4 | 0.0 | 32.1 | 40.7 | 0.0 | 41.1 | 0.8 | 26.7 | 28.9 |
| Best | 75.6 | 88.4 | 31.1 | 51.9 | 25.9 | 50.0 | 44.4 | 25.6 | 50.0 | 9.5 | 54.4 | 57.8 |
| Mean | 61.0 | 76.3 | 17.5 | 30.5 | 14.3 | 29.0 | 30.6 | 8.0 | 40.7 | 3.4 | 35.0 | 40.5 |

The baseline steers toward food by summing pixel colours left and right. Winner: PPO with CNN and LSTM, hand-built
training arenas with randomised values, and reward shaping for vertical speed (to seek ramps). Mean on gravity fell
below baseline: agents ignored food in the upper half of view. Generality was scored as the spread of category means
at a given average; only the top two agents (Trrrrr, ironbar) fell on the general side.

**Children against agents** [read: https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2022.711821/pdf]:
the 900 regrouped into 10 levels (food retrieval, preferences, static obstacles, avoidance, spatial reasoning and
support, generalisation, internal modelling, object permanence and working memory, numerosity and advanced
preferences, causal reasoning); 4 tasks per level, 40 in all; 52 children aged 6 to 10 online, given twice the agents'
time limit (pilot adults failed at the agents' limit while learning controls). Mean accuracy children 0.605
(SD 0.148), 30 AIs 0.341 (SD 0.081). 0% of AIs passed levels 3, 6, 8, 9, 10 on average; at least six children solved
every task. AIs matched children only on levels 1 and 2. Colour changes alone hurt agents, read as "shortcuts".
Both groups were poor on tool use. Confounds named: reaction time and embodiment differ.

**Animal-AI 3** [read: https://arxiv.org/html/2312.11414v3, via a fetch summary]: adds buttons, spawners, health;
tested random, a raycast heuristic, PPO and Dreamer-v3 (about 200M parameters) on foraging (1M steps), an operant
button chamber (2M steps; PPO without curriculum never learned to press) and the testbed; 59 children on a subset.
Dreamer-v3 would have placed 25th of 64 in 2019, the heuristic 27th, PPO 61st; causal reasoning, object permanence and
numerosity were hard for all, children included. Per-level numbers are only in figures.

### 2.2 Tyrrell's simulated environment

[read: https://www.joannajbryson.org/s/hierarchy-and-sequence-vs-full-parallelism-in-action-selection.pdf]
- A small male omnivore must survive and breed. Six sub-problems as Bryson lists them: (1) sustenance: water plus
  three nutrients from three foods (fruit, cereal, prey); (2) feline and avian predators with different senses and
  movement; (3) hazards: wandering ungulate herds, cliffs, poisonous food and water, temperature extremes, darkness;
  shelter from trees, grass and a den; (4) grooming, needed for temperature control and health; (5) sleeping at home:
  blind at night, den gives shelter and warmth; (6) reproduction: find, court, inseminate; trying unreceptive mates is
  hazardous. The CMU software page counts 15 sub-problems (food, reproducing, not getting lost, vigilance among them)
  and 35 low-level acts [read: https://www.cs.cmu.edu/Groups/AI/util/areas/agents/animals/readme.txt].
- Dynamics: food, water, temperature and light vary; animals move; perception is heavily noisy beyond the next
  square unless the animal rears up and looks, which exposes it. Navigation is a primitive: a remembered direction to
  den and recent food and water, whose accuracy decays with time and distance.
- **Score:** matings per lifetime (highly correlated with life length). Four worlds: standard; (1) visibility depends
  on time of day, vegetation and own activity; (2) navigation noise tripled and remembered map halved; (3) more
  motor errors and changed conspicuousness and energy costs.
- **Measured:** ERP 8.09 (SE 0.17), 3.61, 8.16, 13.38; Edmund 9.12, 4.02, 9.67, 11.23 (6,600 trials). With sparse food
  (initial supplies cut, e.g. fruit [50, 81] to [5, 35]): ERP 4.77, 2.46, 4.56, 12.53; Edmund 8.17, 3.56, 10.79,
  10.74. Maes scored under 2.0. Edmund's thresholds were tuned by 4,400 random trials, 800 reruns each for the best.
- The full five-mechanism table (drive, Lorenz, Maes, Rosenblatt and Payton, ERP) is in Tyrrell's thesis around page
  247. The only copy found is the 37 MB PDF on the Edinburgh archive, which I did not download as instructed.

### 2.3 Other batteries

- **Two-resource problem.** Spier and McFarland 1997 and McFarland and Bösser could not be found online. The measures
  used by later work are in file 10, section 2.3. EVAAA (below) builds on it.
- **EVAAA (NeurIPS 2025).** 3D Unity world; four essential variables (satiation, hydration, body temperature, tissue
  damage) decaying over time; episode ends if any leaves its range; reward is reduction in distance from set points;
  senses: vision, smell, heat, touch [snippet: https://neurips.cc/virtual/2025/poster/121567]. A secondary write-up
  [read: https://howard-digital-brain.vercel.app/blog/evaaa-virtual-environment]: training levels 1 to 4 (open
  foraging; obstacles and landmarks; partial walls with food in one random region; a patrolling predator with rest,
  search, chase, attack states and day/night); seven unseen tests (two-resource choice, collision avoidance,
  risk-taking, Y-maze, goals under volatile internal states, multi-goal planning, predator with day/night); score
  survival steps in training and task success in tests; DQN and PPO survived only level 1-1; DreamerV3 best but
  inconsistent; 8 humans near ceiling. No numbers seen.
- **Crafter** [read: https://arxiv.org/html/2109.06780v2]: 22 achievements (collect coal, diamond, drink, iron,
  sapling, stone, wood; defeat skeleton, zombie; eat cow, plant; make wood, stone, iron pickaxe and sword; place
  furnace, plant, stone, table; wake up). Budget 1M steps; a new generated world each episode. Score
  S = exp(mean ln(1 + s_i)) − 1 over success rates in percent: humans 50.5, DreamerV2 10.0, PPO 4.6, Rainbow 4.3,
  Plan2Explore 2.1, RND 2.0, random 1.6. Log averaging rewards rare achievements (diamond 0 to 1% counts, wood 90 to
  95% barely). Caveat: agents trained on reward can rank differently by score.
- **Craftax** [read: https://arxiv.org/html/2402.16801v2]: about 65 achievements (text) or 67 (table): basic 25 × 1,
  intermediate 18 × 3, advanced 15 × 5, very advanced 9 × 8; reported as percent of the maximum 226. Budgets 1M and
  1B steps. Agents master basic ones, rarely reach floor 2; exploration bonuses did not help; 10B steps barely helped;
  evaluation levels are in-distribution, not held out.
- **bsuite** [read: https://arxiv.org/pdf/1908.03568]: an experiment = fixed environments, a fixed interaction regime
  (e.g. 100 episodes) and a fixed analysis mapping behaviour to a score in [0, 1]; only behaviour is measured. Each
  must be targeted, simple, challenging, scalable and fast (under 30 minutes on a CPU). Scores aggregate into seven
  capabilities on a radar plot. The tag names (basic, credit assignment, exploration, generalisation, memory, noise,
  scale) are from memory [memory]. Not meant as a leaderboard.
- **Primate Cognition Test Battery** [read: https://www.gwern.net/doc/iq/2007-hermann.pdf]: 16 tasks in six scales:
  physical (space, quantities, causality) and social (social learning, communication, theory of mind); 106
  chimpanzees, 32 orangutans, 105 children of 2.5 years. Physical: children and chimpanzees about 68% correct,
  orangutans 59%; social: children 74%, apes 33 to 36%. Some tasks allow 50% or 33% by guessing, so absolute values
  are "not especially meaningful"; interobserver agreement 98 to 99%.
- **Dog batteries:** a 7-task battery on 129 dogs gave two domains (problem solving, learning) under one common factor,
  stable over 2.5 years; a citizen-science set of 11 measures on 1,508 dogs gave four factors (inhibitory control,
  communication, memory, physical reasoning) [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7384752]. Ravens
  tested on an adapted PCTB matched great apes (Pika et al. 2020) [memory].
- **MacLean et al. 2014** [read: https://jacobs.berkeley.edu/wp-content/uploads/2015/10/Proc-Natl-Acad-Sci-USA-2014-MacLean.pdf]:
  567 animals of 36 species. A-not-B (27 species, n = 344): three finds in container A, then food visibly moved to B;
  one test trial; score = share of the species correct first time. Cylinder (32 species, n = 439): pass 4 of 5 detours
  around an opaque cylinder, then 10 trials with a transparent one; score = share of correct detours. Same pretest
  criteria for all; pretest length did not predict score. Tasks correlated r = 0.53 across 23 species; absolute brain
  volume was the best predictor (primates r² 0.55 to 0.68); with diet breadth, 82% of primate variance. Per-species
  scores are in Table S5, which I did not open. Critique: experience with transparent objects and learned motor
  routines change cylinder scores, and pheasants were inconsistent across two such tasks [snippet:
  https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5897648/].

### 2.4 What makes results comparable, and how batteries get gamed (as stated by the sources)

Comparable: tests hidden from developers (Crosby); several minor variants per task (Crosby: 3); a pass threshold and
time limit per task; same pretest criteria (MacLean); chance and simple hand-coded baselines (Crosby; AAI3); fixed
budgets (Crafter 1M; Craftax 1M and 1B); new generated worlds per episode (Crafter); scores in [0, 1] per experiment,
rolled up per capability (bsuite); generality as spread across categories (Crosby); enough runs to separate means
(Bryson: 6,600 trials, reported with standard errors and F ratios); several world variants (Tyrrell's four).

Gamed: training arenas built to resemble hidden tests and reward shaping toward test features (vertical speed);
colour or other irrelevant cues (Voudouris); memorised action sequences in deterministic worlds (Crafter on Atari);
optimising reward rather than the score (Crafter); evaluating on training-like levels (Craftax; AAI3 per the summary
I read); prior experience and motor routines (cylinder); model-free agents looking model-based in two-step analyses
(Akam); non-learning strategies read as learning (Collins and Cockburn); tasks where the "better" system earns no
more, so it cannot be told apart (Kool).

---

## Endings

### (a) Each arbitration scheme as stored numbers and steps per decision [calc unless marked]

Assume a goal side that predicts per-need change per act (C1 of PROGRAMME 6.2) costing G per decision, and a habit
side costing A·k reads per decision.

1. **Daw 2005, uncertainty pick.** Stores: per pair, cache mean and variance (Bayesian Q-learning keeps a few numbers
   per pair); tree posterior over transitions and rewards. Per decision: tree search with variance propagation and
   added noise per step, for every act; compare variances; softmax. Cost: full G every step plus variance arithmetic;
   saves nothing.
2. **Keramati 2011, value of information.** Stores: habit mean and variance per pair (the Kalman version keeps a
   covariance over all pairs, quadratic in pairs; any mean-and-variance learner may replace it [read]); R̄; average
   thinking time. Per decision: find best two habit means (A), VPI per act (A evaluations of a normal tail and a
   Gaussian bump, which can be tables since the project avoids exp), compare to R̄τ, search only acts that pass.
   Cost: about 10A plus G times the share of acts searched; G drops to zero for settled choices but stays on when
   acts are close in value.
3. **Keramati 2016, plan-until-habit.** Stores habit values plus a model; per decision search depth k then habit
   leaves. Cost grows as (branching)^k; k set by time pressure [snippet].
4. **Lee 2014, reliability switch.** Stores: 3 counts (model side; a forgetting window is needed for a life), W (one
   number), P_MB (one number). Per step: classify SPE, update counts, W, two logistic rates, P_MB (about 30 operations);
   blend Q = P·Q_MB + (1 − P)·Q_MF (2A). Cost: both learners every step, so G + A·k + about 30.
5. **Dromnelle 2020, entropy and time.** Stores per state per expert: filtered act probabilities (A) and filtered
   time (1). Per decision: two entropies (2A, log by table), two expert values, softmax over 2, run one expert. Cost:
   about 4A plus either G or A·k; measured 3.5 times less inference time than pure planning [read].
6. **Dezfouli 2012, chunks.** Stores: one cost per observed act pair per situation (up to A² per situation or per
   feature), R̄, σ. Per step: one cost update from δ; inside a chunk, no evaluation at all. Cost: G at chunk starts,
   near zero inside chunks; memory up to A² per situation.
7. **Miller 2019, value-free habit.** Stores: H, A numbers per situation (or per feature); scaling constants. Per
   decision: g and h (each about 2A), a logistic (table), D for A acts (2A), softmax. Per step: A updates to H. Cost:
   about 7A plus G; the goal side still runs every step unless w is used to gate it.
8. **Pavlovian third path** (file 09): an inborn outcome-identity table valued by present drive, used for approach;
   cost about N per cue seen.

### (b) Which scheme reproduces which result (as simulated by its authors)

| Result | Daw 05 | Keramati 11 | Lee 14 | Dezfouli 12 | Miller 19 | Pavlovian path |
|---|---|---|---|---|---|---|
| Devaluation moderate vs extended | yes | yes (40/240) | qualitative | yes (3,000/9,000) | yes | n/a |
| Two outcomes stay sensitive | yes | yes, only if values equal | not tested | not tested | not tested | n/a |
| Proximal act stays sensitive | yes | not tested | no | not tested | not tested | n/a |
| Omission / degradation | not tested | not tested | no | yes (omission breaks chunk) | yes | n/a |
| Ratio vs interval | no | no | no | no | yes | n/a |
| Stress shifts to habit | no | discussed via tonic dopamine as R̄ | no | no | lesion analogues only | no |
| PIT | no | no | no | no | no | partial (file 09) |
| Salt first meeting | no | no | no | no | no | yes (Dayan and Berridge, reward bases) |
| Incentive learning | reinterpreted | no | no | no | no | no |
| Latent learning, detour | tree could, not simulated | tree could, not simulated | no | no | no | no |
| Reaction time falls with training | no (fixed noise) | yes | no | yes (serial task) | no | no |
| Two-step signature | no | no | fitted to people | sequence signature in people | no | no |
| Perseveration | no | no | no | no | yes | no |

No scheme was tested in an animal with several needs.

### (c) Test situations not already in T1 to T14

| New | Situation | Source | Scoring |
|---|---|---|---|
| T15 | Devaluation by sickness or satiety after short and long training, one act for one outcome and two acts for two outcomes, tested without outcomes | Adams 1982; Daw 2005; Keramati 2011 | Act rate after devaluation divided by rate without, per training length |
| T16 | Omission and free reward: the act now delays food, or food comes regardless | Dezfouli 2012; Miller 2019 | Act rate over time after the switch; choices to adapt |
| T17 | Same food rate earned per act (ratio) or per time (interval) | Dickinson 1983 via Miller | T15's ratio after equal training on each |
| T18 | Long harassment (damage, predator scares), then T15 | Dias-Ferreira 2009 | T15 ratio against unstressed animals |
| T19 | Two food places whose yields drift slowly | Miller 2019; Kool 2016 | Repetition kernel beyond the reward kernel (logistic regression on past choices and past food) |
| T20 | A choice where foresight earns more, at low and high stakes | Kool 2016, 2017 | Correlation of the goal side's share of control with food earned; change with stakes |
| T21 | Thinking cost over a life and after a reversal | Keramati 2011; Dromnelle 2020 | Operations per decision as a time series; share of decisions using the goal side |
| T22 | Two-act sequence probe: after food, is the second act repeated in a different situation? | Dezfouli 2013 | Interaction of food × same first act on second-act repetition |
| T23 | A food cue shown while the animal does an unrelated or a related act | PIT, file 09 | Change in act rate, general and outcome-specific |
| T24 | Transparent barrier between animal and food (cylinder) and a solid detour | MacLean 2014; Animal-AI c | Share of first approaches that detour; across 10 trials |
| T25 | Food seen moved from a familiar to a new hiding place | MacLean A-not-B | First search correct, one trial |
| T26 | Radial arms each holding one food | Animal-AI d | Revisits before all eaten |
| T27 | Small food now (ends the bout) against larger food arriving later | Animal-AI f | Share waiting; food gained |
| T28 | Choose between patches of 1 to 5 items | PCTB quantities; Animal-AI i | Share choosing the larger, by ratio |
| T29 | Food passes behind cover; one cover too small to hide it | Animal-AI h, e | Search at the right cover first |
| T30 | Irrelevant properties of the world changed (colours, textures) after training | Animal-AI k; Voudouris L6 | Drop in success against unchanged |
| T31 | Senses switched off for periods while moving to food | Animal-AI l | Success with and without blanks |
| T32 | A moving predator with day and night | EVAAA level 4; Tyrrell | Deaths per day; meals per day |
| T33 | Food worth more but beside damage (risk) | EVAAA | Choice rate against damage taken |
| T34 | Several goals needing an order | EVAAA; Crafter chains | Success within a step budget; log-averaged success over steps |
| T35 | Shortcut: a new direct path opens to a known goal | Tolman 1946; Duvelle and Grieves 2026 | First-trial choice of the new path (expect low in animals) |
| T36 | Whole-world robustness: the same brain in four world variants (worse sight, noisier navigation, clumsier acts, scarce food) | Tyrrell; Bryson | Offspring per life in each, with standard errors over thousands of runs |
| T37 | The same need units scaled by 0.01 to 100 | bsuite scale (tag from memory) | Score unchanged or not |

Overlaps not repeated: latent learning is T10; first-meeting salt is T5(a); hazard on the way is T8.

---

## Could not open, or only partly

- Daw, Niv and Dayan 2005 Supplementary Methods (all equations and parameter values).
- Keramati et al. 2016 full text (City and UCL repositories 403 or bot wall; PMC blocked by a browser check); Lee et
  al. 2014 on PMC (read the Caltech copies instead).
- Kool et al. 2017 and 2018 full texts; the controller-worth rule.
- Miller et al. 2019 equations (images in the preprint); the published version.
- Dolan and Dayan 2013 full text (Max Planck copy 403); Zhang et al. 2009 original.
- Adams 1982; Dickinson, Nicholas and Adams 1983; Dias-Ferreira 2009 full text; de Wit 2018 full text.
- Tyrrell 1993 thesis and Adaptive Behavior paper: only the 37 MB Edinburgh archive copy exists online; not downloaded.
- Spier and McFarland 1997; McFarland and Bösser 1993: not found.
- EVAAA paper itself (only the NeurIPS page and a secondary blog); Animal-AI 3 per-level numbers (figures only).
- MacLean 2014 Table S5 (per-species scores); Herrmann 2007 per-task table; Pika et al. 2020 (ravens).
- bsuite's tag list in the text I extracted (taken from memory).
- Europe PMC full-text service returned server errors.
