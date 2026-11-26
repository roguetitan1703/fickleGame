# 09: Brains that learn what follows what and value it by present needs (27 Nov 2026)

Research reader's report. Subject: learning "what tends to follow what" (successor representations and features),
then valuing it by the animal's present bodily state (homeostatic reinforcement learning), as a candidate cheap brain
for an animal with 7 or more needs. Earlier files already hold: the bare idea of the successor representation, Dyna,
prioritised sweeping and Mattar and Daw's replay (file 02, section 2.1); Keramati and Gutkin's drive formula and the
list of what it reproduces (file 03, section 3.3); Humphrys, Russell and Zimdars, Rothkopf and Ballard, van Seijen and
Dulberg on one learner per need (file 06, section 3.3). This file adds the update rules, costs, measured numbers and
failures, and the animal evidence on outcome-specific learning.

Marks: [read: URL] the page or PDF was opened and says so; [snippet: URL] search summary only; [memory] recalled;
[my arithmetic] a figure I computed from stated shapes. Symbols: S states, A acts, d features (k of them active at
once under tile coding), N needs, γ discount, α step size.

---

## 1. The successor representation, successor features and generalised policy improvement

### 1.1 Dayan 1993: the original

**What it is.** For a fixed way of behaving, store for each state i the expected discounted number of future visits
to every state j: M = I + γP + γ²P² + ... = (I − γP)⁻¹, where P is the state-to-state transition matrix under that
behaviour. Value is then V = M r, with r the expected immediate reward per state. Dayan's point: with M as the
representation, the weights a linear learner must find are just the immediate rewards; "the SR therefore effectively
factors out the entire temporal component of the task" [read: https://www.gatsby.ucl.ac.uk/~dayan/papers/d93b.pdf].

**Learning rule.** M is learned by the same temporal-difference machinery as value, with the state's own one-hot
vector playing the part of reward: after a step from s to s′,
M(s,·) ← M(s,·) + α [ 1(s) + γ M(s′,·) − M(s,·) ]. (Gershman's statement of the vector error: one entry per successor
state [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6096039/].)

**Task and result.** A grid with a barrier and a goal. Exploring with a random policy before the goal appears gives a
representation that decays with distance but correctly treats cells on the far side of the barrier as far away, unlike
a fixed coarse code (CMAC) whose squares straddle the barrier. Using it with a one-hot code gave faster learning
(excess steps to goal, figure 3; no table of numbers in the text) [read: same Dayan URL].

**Failures Dayan reports.** After learning, the representation shrinks onto the path actually taken (figure 4, after
2,000 steps); if the goal then moved, "this new form of the SR would actually hinder the course of learning". A small
change to the world (extending the barrier) is handled instantly by a model-based method but "correcting the SR would
require relearning all the affected predictions explicitly" [read: same].

### 1.2 Successor features (Barreto et al. 2017) and generalised policy improvement

**Mechanism** [read: https://arxiv.org/html/1606.05312v2]:
- Assume reward is linear in some features: r(s,a,s′) = φ(s,a,s′)ᵀw, with φ in ℝ^d.
- Successor features of a policy π: ψ^π(s,a) = E[Σᵢ γ^(i−t) φ_{i+1} | s, a]. Then Q^π(s,a) = ψ^π(s,a)ᵀw.
- ψ obeys a Bellman equation with φ as a vector reward, so any TD method learns it; their SFQL uses a Q-learning-like
  vector update. w is plain regression: w ← w + α_w (r − φᵀw) φ.
- Generalised policy improvement (GPI): keep several policies' ψ; act by π(s) = argmax_a max_i ψ^{πᵢ}(s,a)ᵀw.
  Theorem 1: the result is no worse than the best stored policy minus 2ε/(1−γ), where ε is each value's error.
  Theorem 2: on a new task, the loss is bounded by a term proportional to the distance from the new w to the nearest
  stored task's w, so nearby preference vectors transfer well.

**Task.** Continuous four-room world, 12 objects of 3 kinds plus a goal; each kind's reward drawn from [−1, 1]; the
task changes every 20,000 steps, 250 tasks; state coded by 100 Gaussian bumps on a 10×10 grid plus inventory; φ is 4
indicators (3 kinds and goal). **Result:** SFQL averaged more than double the return of probabilistic policy reuse,
which itself roughly doubled plain Q-learning; 30 runs. A version that learned its own features (from Q-learning data
in the first 20 tasks) did better than the one given the true features, which the authors put down to denser
pseudo-rewards [read: same].

**Failures and limits stated.** Stored ψ sets grow with the number of tasks (pruning proposed); an overestimated value
can win GPI's max; agents were told when the task changed; transfer quality depends on the chosen φ, which is open;
dynamics must be shared, only reward changes [read: same].

### 1.3 Deep version and "rewards as features" (Barreto et al. 2018)

Each base task's learned reward function is used as a feature, so each successor feature becomes an ordinary
Q-function for that base task. In DeepMind Lab (first-person 84×84 images, 13×13 room, 4 object types × 5 instances,
4 one-hot base tasks, about 9 test tasks including negative and mixed weights) the transfer agent reached good
policies on unseen tasks "almost instantaneously"; trained baselines caught up or passed it on some tasks. Cost: a
DQN-style network with a 256-unit LSTM, 50 actors per task, "hundreds of millions of transitions". Failures: negating
all base rewards would make standing still optimal, so GPI transfers poorly; which set of base behaviours to keep is
open; learning features and ψ together was unstable and needed an extra loss [read:
https://ar5iv.labs.arxiv.org/html/1901.10964].

**The finding that matters for this project:** when the features are the reward components themselves, a
successor-feature learner *is* a set of per-component value learners combined by weights. Section 6 returns to this.

### 1.4 The option keyboard (Barreto et al. 2019): a homeostatic task

"Foraging world": a grid with food items containing 2 nutrients in different proportions; nutrients fall by a fixed
amount each step, so "the desirability of different types of food changes even if no food is consumed"; the agent sees
the grid and its own nutrient levels and must keep each within bounds. Cumulants = increase in each nutrient on eating.
A learned player chooses, each time, a preference vector from {−1, 0, 1}² (8 combinations) and GPI combines the stored
nutrient-seeking skills under that vector. The authors note that covering want / do not want / do not care for each of
m nutrients takes 3^m separate options if they cannot be combined. Result (figure 2, 10 runs, 1 million steps): the
keyboard player beat flat Q-learning and Q-learning over 2 single-nutrient options in both configurations; the order of
the two baselines reversed between configurations [read:
https://papers.NeurIPS.cc/paper_files/paper/2019/file/251c5ffd6b62cc21c446c963c76cf214-Paper.pdf]. Here the preference
vector was *learned by a second learner*, not computed from a drive.

The 2020 PNAS paper ("Fast reinforcement learning with generalized policy updates") could not be opened (403). Its
DeepMind summary describes w as set by circumstances (food weight 0 after breakfast, 1 when hungry) and a 10×10 grid
with coffee and food objects in which GPE-GPI with two stored policies did well on new preference mixes without
training, over 100 runs; "the article does not give a formal rule for computing w" [read:
https://deepmind.google/blog/fast-reinforcement-learning-through-the-composition-of-behaviours/].

### 1.5 As a model of animals

**Gershman 2018 (review).** The SR is "effectively a compiled form of the state transition statistics. It is this
compilation that confers both efficiency and inflexibility." Reward changes reach all values at once; transition
changes do not. He argues the SR is the right representation for a linear value approximator. Open problems he lists:
the vector-valued dopamine error is "completely speculative"; how SR, model-based and model-free combine is unknown;
SR over hidden states (beliefs) is open [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6096039/].

**Russek et al. 2017 (simulations).** 10×10 grids, γ = 0.95, ε = 0.1, step sizes 0.3, 500 runs per task [read:
https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1005768]:

| Algorithm | Stores | Latent learning (reward revaluation) | Detour (transition change) | New-policy revaluation |
|---|---|---|---|---|
| SR-TD | M (S×S) and w | passes | fails | fails |
| SR-MB | transition model; M recomputed by matrix inversion at choice | passes | passes | fails |
| SR-Dyna | state-act SR H, w; replays stored steps | passes | passes with enough replay | passes with enough replay |
| Dyna-Q | Q and stored steps | needs replay | needs replay | needs replay |

Replay budget: 10 one-step samples after each real step; after a change, k = 10 ("insufficient") or k = 10,000
("sufficient") samples. Without replay "Dyna-Q degrades to a model-free agent", while SR-Dyna still passes reward
revaluation. Latent learning used 25,000 exploration steps, the detour 10,000 [read: same].

**Momennejad et al. 2017 (humans).** Experiment 1 (n = 58, passive three-step sequences): revaluation scores, reward
revaluation 0.52 ± 0.02, transition revaluation 0.45 ± 0.02, control 0.03 ± 0.03; reward > transition, t57 = 2.89,
p = 0.016. Accurate transition revaluation took longer to answer (rho = 0.31, p = 0.01). Experiment 2 (112 recruited,
three-stage castle task): share who switched choice: reward 0.66, transition 0.47, policy revaluation 0.50, control
0.08. Policy revaluation (only rewards change, but the best path changes) was as hard as transition revaluation, which
rules out "model-based with a slow transition learning rate". Only a hybrid SR plus model-based model fitted both
[read: https://www.gwern.net/doc/reinforcement-learning/model-free/2017-momennejad.pdf].

**Stachenfeld et al. (place cells).** Place fields as columns of the SR: they skew against the direction of travel,
bend around barriers and gather near reward; grid fields as low-dimensional eigenvectors of the SR. Comparison with
data is qualitative. Misses stated: the SR predicts larger fields near reward, which the cited data do not show; after
a reward change the SR still reflects the old policy [read: https://www.biorxiv.org/content/10.1101/097170v2.full].

**Tomov, Schulz and Gershman (humans, multi-task).** Two-step tree of 13 states; final rooms hold 3 resources; trained
on 4 price vectors, tested once on [1,1,1]. Models predicted different test choices: model-based state 7, model-free
11, universal value approximators 9, SF&GPI 12. Preregistered experiment: 81 of 303 (27%) chose 12, 46 (15%) chose 7,
chance 11%. Earlier experiments: 20%, 31%, 28% for state 12. Failures: 40 to 50% of each sample excluded for training
reward ≤ 0; most participants matched no model; tabular, deterministic, one test trial [read:
https://www.biorxiv.org/content/10.1101/815332v1.full].

### 1.6 What it can and cannot revalue at once

- **Can:** any change in what an outcome is worth, if that outcome is one of the features (reward revaluation,
  devaluation, latent learning). Cost of revaluing: change w, then one dot product per act.
- **Cannot:** a change in what follows what (a new wall, a path cut, an empty food place), nor a change in reward that
  changes the best path further on (policy revaluation), until the cached predictions are relearned by experience or by
  replay. Both the SR and its feature version are tied to the policy under which they were learned [read: Russek and
  Momennejad URLs above; Lehnert below].

---

## 2. Homeostatic reinforcement learning

### 2.1 Keramati and Gutkin 2014, mechanism and numbers

- **Drive:** D(H) = (Σᵢ |hᵢ* − hᵢ|ⁿ)^(m/n), with n > m > 1 required for the behavioural results; m = n = 1 gives plain
  distance (used as a robustness check). Main one-dimensional runs used n = 4 [read:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4270100/]. (The m value of those runs was not legible in the page text.)
- **Reward:** r(Hₜ, Kₜ) = D(Hₜ) − D(Hₜ + Kₜ), the drop in drive caused by outcome K. With taste-based estimate K̂, the
  same formula with K̂ [read: same].
- **Learning:** model-free; a reward prediction error updates the chosen act's value (a reviewer's summary in the same
  file: Q-learning with softmax choice). A model-based variant learning state-act-outcome links is sketched in a
  supplement [read: same].
- **Parameters:** α = 0.4, softmax exploration 0.05, γ = 0.9, n = 4; start at state 30, set point 0; 10⁶ trials for one
  agent and 10⁵ agents over 1,500 trials; largest excursion seen 61 [read: same].
- **Shown:** reward rises with dose and with deprivation; risk aversion follows from the reward being concave in
  outcome size ("frequent small deviations from the setpoint are preferable to rare drastic deviations"), shown as a
  learned preference for the less variable of two equal-mean places; anticipatory responding: a cue-triggered
  tolerance response to a coming temperature drop is learned and overshoots in extinction (500 agents) [read: same].
- **Revaluation needs experience:** the outcome's *reward* changes with state at once, because it is computed from the
  present state; the *learned act values* do not: after a dose change "the agent requires at least some new experiences
  with the outcome" [read: same]. The model does not simulate salt appetite.
- **Several needs:** formulated for N dimensions; simulations are one-dimensional; generalisation to many dimensions is
  asserted, not shown. Stated limits: only rewards with a regulatory system (not social or novelty); unbiased taste
  estimates required; fully observed state, fixed set point, a restrictive drive form [read: same].

### 2.2 The drive's shape

- With n > m > 1 the drive is convex in the deviation, so the most deprived need yields the largest reward per unit
  restored: needs are ranked by deficit without weights [memory; consistent with the risk-aversion derivation read
  above].
- Morville and colleagues ("The homeostatic logic of reward") object that the drive function is "experimenter-set"
  with "no normative grounding", and that a Euclidean distance across needs depends on units: changing Celsius to
  Fahrenheit "imposes an arbitrary prioritisation". They propose deriving it from surprise under a survival
  distribution (active inference), untested in that paper [read: https://www.biorxiv.org/content/10.1101/242974v1.full].
- Mertens et al. (August 2026) show a separate problem for any linear-in-features method: a nonlinear utility can act
  per step, per episode, or across episodes; successor features can absorb only the per-step kind (by appending the
  transformed quantity as a feature) and "cannot" implement the others; no current method handles several timescales
  at once. Example: toxic dose per day versus per month, 50 rollouts per method [read:
  https://arxiv.org/html/2608.25723v2].

### 2.3 Extensions

- **Duriez et al. 2023 (salt).** One internal variable (sodium), drive with m = 3, n = 4 (fitted), reward as drive
  reduction on a taste-based estimate K̂ that is itself learned from consumption, Q-style values, softmax. Fitted to
  two-bottle tests (NaCl vs KCl, n = 14; NaCl vs LiCl, n = 15): KCl choice near 0, NaCl and LiCl about 0.4 each;
  simulated dopamine to repeated infusions fell (p = 6.9×10⁻⁷) with no significant difference from data. In the model
  K̂ changes only when the salt is consumed, so it does not revalue a never-tasted salt. Stated limits: one dimension,
  "multiple competing needs are not modeled", code on request [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC9968091/].
- **Yoshida, Sprekeler and Gutkin 2025 (review).** Restates risk aversion, anticipatory regulation (a simulated
  shivering response learned to a bell before a thermal challenge) and notes a "partially model-based" case: the agent
  knows its own internal dynamics ("we can all predict when we will be hungry") but not the world's. Cites Dulberg's
  modular agents and a real quadruped robot regulating battery and body temperature with homeostasis as sole reward
  [read: https://arxiv.org/pdf/2507.04998; the robot paper itself, snippet only:
  https://www.biorxiv.org/content/10.1101/2024.06.03.597087.full.pdf].
- **Hulme, Morville and Gutkin 2019 (review).** Claims simple constraints on the drive give predictive control,
  satiety, risk aversion and conflicts between needs [snippet:
  https://research.regionh.dk/da/publications/neurocomputational-theories-of-homeostatic-control/].
- **Juechems and Summerfield 2019.** Opinion: value must be computed by the agent from current and desired internal
  states across several dimensions (the "reward paradox"); covers budget rules (birds taking risks at dusk) as distance
  to an aspiration level; notes incentive salience "does not describe exactly how internal state is represented or
  specify how the animal chooses which appetite it wishes to satisfy". No model or numbers [read:
  https://ora.ox.ac.uk/objects/uuid:02f3af5e-bc2d-49f5-bf1d-f2e3d7e2f545/files/m912294907691555c3e38afc843306587].
- Deep and continuous versions (Yoshida et al. 2024; CTCS-HRRL) are in file 03; no cost figures found there either.

---

## 3. Outcome-specific learning in real animals

### 3.1 Devaluation, habits and incentive learning

- **Devaluation.** Pair a food with illness (Adams and Dickinson 1981) or let the animal eat it to satiety
  (Balleine and Dickinson 1998), then test in extinction: moderately trained rats press less for the devalued
  outcome, and specific satiety on one food spares acts that earn another. After overtraining, responding becomes
  insensitive to devaluation (habit), in rats and humans. Overtrained rats also fail to withhold an act when
  withholding is what pays (contingency degradation) [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3055420/].
- **Incentive learning.** For instrumental acts to change after a shift in bodily state, the animal must first
  experience the outcome in the new state; this is reported after specific satiety, taste aversion, water deprivation
  shifts, drug states, heat reward and sexual reward. Naloxone in basolateral amygdala blocked the value gain for sugar
  eaten while hungry without changing liking reactions [read: same].
- **Daw, Niv and Dayan 2005.** Two controllers: tree search (prefrontal, dorsomedial striatum) that enumerates the
  identity of expected outcomes and so is devaluation-sensitive, and cached values (dorsolateral striatum) that are not.
  Arbitration by which is less uncertain: search accumulates "computational noise" with depth; caching is poor early
  but improves with data, hence habits after overtraining, and acts nearer the reward stay goal-directed longer. They
  reinterpret incentive learning: retasting does not teach the new value; it lowers the tree system's uncertainty so it
  wins control [read: https://sites.socsci.uci.edu/~lpearl/courses/readings/DawEtAl2005.pdf].

### 3.2 Pavlovian revaluation without retasting (salt)

Robinson and Berridge's "Dead Sea salt" experiment, as described by Dayan and Berridge: a lever cue predicted a squirt
of salt water about three times seawater strength, which rats found disgusting and turned away from. Later, drugs that
mimic salt-deprivation hormones were given for the first time. On the first test in extinction the salt cue became
nearly as attractive as a sucrose cue; approach rose "by a factor of more than 10"; rats nibbled the metal lever. This
happened before any salt was tasted in the new state; the sucrose and control cues did not change. For Pavlovian cues
"revaluation does not require retasting, and is powerfully modulated by dopamine", unlike instrumental incentive
learning [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4074442/].

Dayan and Berridge's computational claim: a cached value (and Zhang et al.'s fix of multiplying the immediate reward by
a state factor κ, Ṽ = r·κ + γV(s′)) cannot do this from the process side; it needs (1) the identity of the expected
outcome, distinct from its past value, (2) a mapping from identity and current bodily state to value, (3) transitions
and a state-dependent reward function, which "exactly constitute a model of the domain". Decorticate rats still showed
such revaluation, suggesting the model can be subcortical [read: same].

**Reward bases (Millidge, Song, Lak, Walton, Bogacz 2024).** Store one value function per reward type ("value
bases"), each learned by TD with its own prediction error; total value = Σᵢ mᵢ Vᵢ with mᵢ the current drive for
type i. With constant drives this equals ordinary TD; a drive change revalues instantly. Reproduces instant approach
to the salt cue (qualitative), lower dopamine to a devalued lever on the first trial, and a re-analysis of 19 dopamine
neurons in one monkey in which responses to juice and banana were nearly uncorrelated (p < 0.001 by shuffle; 7 of 19
with a value × type interaction). Memory: X × N values against X × X for the SR (108 vs 1,296 in their 36-state grid).
They contrast it with homeostatic RL, which learns one overall value and so needs reward experience to revalue.
Limits: reward must be a linear sum of bases given in advance; one monkey [read:
https://journals.plos.org/ploscompbiol/article?id=10.1371%2Fjournal.pcbi.1012580].

### 3.3 Pavlovian-instrumental transfer

General transfer: a reward cue raises vigour of any act; removed by central amygdala lesions and dopamine blockade.
Specific transfer: a cue biases choice toward the act that earned the same outcome; removed by basolateral amygdala or
accumbens shell lesions, and unaffected by devaluation (Rescorla 1994) [read:
https://pmc.ncbi.nlm.nih.gov/articles/PMC3055420/]. So outcome identity is carried by cues and acts separately from
outcome value.

### 3.4 Latent learning

Tolman and Honzik (1930): rats unrewarded in a maze for about ten days, then rewarded, cut their errors at once and
matched always-rewarded rats within a day or two [snippet:
https://digfir-published.macmillanusa.com/gray7e/asset/img_ch4/c04_fig15.html]; a critique says the textbook account
overstates that reinforcement was unnecessary and that Hull's account also fits [snippet:
https://pmc.ncbi.nlm.nih.gov/articles/PMC2223150]. SR-TD reproduces latent learning (section 1.5).

### 3.5 What these say a faithful animal brain must and must not do (as the sources state it)

Must: (1) learn structure without reward; (2) carry outcome identity, not only value, in what it predicts; (3) let a
cue's attraction change on the first meeting after a bodily change, even to a state never experienced (Pavlovian);
(4) let instrumental acts change after devaluation when moderately trained; (5) show transfer from cues to acts by
outcome identity. Must not: (6) revalue overtrained habits at once; (7) revalue instrumental acts after a state shift
before the outcome is re-experienced (incentive learning), though Daw et al. read this as arbitration, not inability.

---

## 4. Dyna, prioritised sweeping and replay

- **Dyna (Sutton 1990).** After each real step, do p extra one-step updates on transitions drawn from a learned model.
  Classic figure: in the Dyna maze, no planning needed about 25 episodes to find a good path, 5 planning steps about 5,
  50 planning steps about 3 [memory, Sutton and Barto Example 8.1; original not opened].
- **Prioritised sweeping (Moore and Atkeson 1993).** Back up first the states whose predecessors' values would change
  most, using a priority queue and predecessor lists. In their comparison Dyna and prioritised sweeping each got ten
  backups per observation; prioritised sweeping "takes approximately ten times as long as TD to process each
  observation but because the data is used more effectively, convergence is superior" in real time; full Gauss-Seidel
  after each observation processed only a few thousand observations in the time TD processed almost half a million
  [read: https://people.eecs.berkeley.edu/~pabbeel/cs287-fa13/optreadings/MooreAtkeson-1993-prioritized-sweeping.pdf;
  the numbers in their tables were lost in text extraction].
- **Linear Dyna (Sutton, Szepesvári, Geramifard, Bowling 2008).** Model = a d×d matrix F and a d-vector b such that
  Fφ predicts the next feature vector and bᵀφ the reward; learned by F ← F + α(φ′ − Fφ)φᵀ, b ← b + α(r − bᵀφ)φ. Planning
  converges to the least-squares TD solution whatever the sampling distribution, if F's numerical radius ≤ 1.
  Prioritised sweeping carries over by backing up to preceding *features* (rows of F with non-zero entries). Tests:
  Boyan chain (98 states, 25 features) and Mountain Car with tile coding (10 tilings hashed to 10,000 features), 30
  runs; Dyna learned faster than TD on the chain; on Mountain Car only the best variant beat TD, and as a controller it
  helped early and not in the second half. They note least-squares methods weigh all past data equally and were hard to
  make work online [read: https://arxiv.org/pdf/1206.3285].
- **Mattar and Daw 2018.** Value of replaying an experience = Gain × Need. Gain = how much the backup improves the
  policy at that state (zero unless it changes a choice); Need = expected discounted future visits to that state, taken
  from the SR (I − γT)⁻¹ with T learned by a delta rule (α_T = 0.9). Gain favours states behind the agent after a
  surprise (reverse replay); need favours states ahead (forward replay). Cost: 20 planning steps at the start and end of
  each episode, and gain recomputed for all stored experiences after each step; they say it is not "a mechanistic or
  process-level account of how the agent might efficiently find them". Only a linear track and an open field;
  deterministic and stationary [read: https://www.biorxiv.org/content/10.1101/225664v4.full.pdf].
- **A default map instead of a policy-bound one (Piray and Daw 2020/21).** Store the long-run occupancy under a fixed
  default policy (the "default representation") and solve for near-optimal values for any goal values by linear
  operations, with a soft bias toward the default policy; a barrier is added by a low-rank (Woodbury) update of the map
  rather than relearning; it solves policy revaluation, which defeats the SR [read:
  https://www.biorxiv.org/content/10.1101/856849v3.full.pdf]. It is still an S×S map.

---

## 5. Linear function approximation with tile coding

**What is practical** [my arithmetic unless marked]. With tile coding, φ is binary with exactly k ones out of d.

| Scheme | Memory | Cost per decision | Cost per learning step |
|---|---|---|---|
| One value per need (modular), linear | A·d·N | A·k·N | k·N (chosen act) |
| Successor features whose cumulants are the need changes (= reward bases with acts) | A·d·N | A·k·N plus N for w | k·N |
| Full feature-to-feature successor features (ψ = Mₐᵀφ) | A·d² | A·k·d | k·d |
| Linear Dyna model per act | A·d² (dense) | as the value learner | d² per planning step if dense |
| GPI over J stored policies | J times the row above | J times | J times if learned off-policy |

Example, d = 1,000, k = 10, A = 10, N = 8: the need-cumulant version needs 80,000 numbers, 800 multiply-adds per
decision and 80 per update; the full feature version needs 10,000,000 numbers per animal and 100,000 multiply-adds per
decision. The d² row is why Millidge et al. favour bases (linear vs quadratic memory) [read: Millidge URL].

**Stability.**
- Successor-feature learning is ordinary TD with a vector reward, so it inherits TD's guarantees and failures
  [read: Barreto 2017 URL, "any RL method can be used"]. On-policy linear TD converges; off-policy linear TD can
  diverge [memory: Tsitsiklis and Van Roy; Sutton 2008 restates "linear TD(0) may diverge if ... used off-policy",
  read: https://arxiv.org/pdf/1206.3285].
- The "deadly triad" (approximation + bootstrapping + off-policy). Van Hasselt et al.: the textbook linear example
  diverges for γ > 1/2; in Atari, "soft divergence" (|Q| > 100) in 61% of Q-learning runs; one-step returns 94%, ten-step
  21%; stronger prioritised replay raised it from 52% to 77% (double Q-learning 2% to 23%); target networks slowed but
  did not cure divergence in the linear case [read: https://ar5iv.labs.arxiv.org/html/1812.02648]. GPI over policies
  learned with Q-learning (SFQL) is off-policy; Sarsa-style learning of the agent's own joint policy is on-policy.
- Lehnert, Tellex and Littman (tabular 10×10 grid, γ = 0.9): fitted SF learned the first task more slowly than fitted Q
  (it must learn a reward model too); when the goal rotated corners every 100 episodes, mean episode length was 34.5 ±
  2.2 for SF vs 99.5 ± 10.4 for fitted Q (p = 1.9×10⁻¹⁷); without annealed exploration SF stuck to the first goal's
  policy and timed out; losses oscillated in the multi-task case; conclusion: the "learned representation is not
  transferrable between optimal policies" [read: https://ar5iv.labs.arxiv.org/html/1708.00102].
- Nonlinear reward: Reinke and Alameda-Pineda learn the discounted probability of each feature value (ξ) instead of
  its expected sum, so any reward function of the features can be evaluated; at high nonlinearity plain SF reached less
  than 50% of their method's return; GPI cost grows linearly with stored tasks; learned features did much worse than
  given ones [read: https://ar5iv.labs.arxiv.org/html/2110.15701].
- **Feature collisions.** Tile coding generalises between states sharing tiles; Dayan's barrier example shows a coarse
  code joining cells that are near in space but far in time [read: Dayan URL]. Hashing (as in the 10,000-feature Mountain
  Car code) adds more sharing [read: Sutton 2008 URL]. I found no study of collision effects specific to successor
  features.
- **Long chains.** One-step TD carries news back one step per visit; multi-step returns and replay are the known cures
  (van Hasselt, Russek, Mattar and Daw above). I found no measurements for successor features over hundreds to
  thousands of sparse binary features in a multi-need survival task.

---

## 6. Several needs with successor features or outcome prediction

- **The equivalence.** If the cumulants of successor features are the per-need outcomes (change in each bodily
  variable), then ψₙ(s,a) is the expected discounted future intake for need n, Q(s,a) = Σₙ wₙ ψₙ(s,a), and this is the
  modular per-need value learner of file 06 with weights. Barreto 2018 ("rewards as features" make each ψ an ordinary
  Q-function) [read] and Millidge 2024 (value bases weighted by drives) [read] each state one side of this. Russell and
  Zimdars (file 06) show the sum is exact when each part is learned on the act actually taken (Sarsa), and overestimates
  when each part learns its own greedy policy (Q-learning). Humphrys's "highest Q wins" and Dulberg's per-need
  Q-learners are, in this reading, GPI-like (each module's own best policy) rather than one joint policy.
- **Where w comes from.** In SF papers w is regressed from reward, chosen by a learned player (option keyboard), or
  given. In homeostatic RL the natural choice is the drive's slope at the present state, wₙ = −∂D/∂hₙ, which is a
  linearisation of r = D(H) − D(H + K) [my derivation; no paper found that does this with successor features].
  Section 2.2's timescale result limits how far a linearisation can go.
- **Dulberg et al. 2023 (modular, deep, homeostatic).** Numbers in file 06. Advantage grows with the number of needs
  (up to 8) and with change; credited to free exploration from modules that learn from acts they did not choose
  [read in file 06; PNAS version snippet: https://www.pnas.org/doi/10.1073/pnas.2221180120]. I found no 2024 to 2026
  follow-up by the same group.
- **Multi-objective critics of "reward is enough".** Vamplew et al. 2022: biological processes "have no single
  objective"; hunger and pain act on different timescales and "could not be aggregated in a single reward signal"; value
  is state-dependent (vmPFC values food more when hungry); multi-objective agents can adapt "almost immediately" to a new
  utility, and learning for other future preferences "cannot readily be achieved by an agent observing only a scalar
  reward". They do not mention successor features [read: https://ar5iv.labs.arxiv.org/html/2112.15422].
- **Searched for and not found:** a successor-feature agent whose weights come from homeostatic drives in a multi-need
  survival task; a head-to-head of successor features against modular per-need learners with several needs; SF over
  tile-coded features in any homeostatic task.

---

## Endings

### (a) The smallest complete version found in these sources

Assembled from the pieces above; each line names its source. Sizes for d features (k active), A acts, N needs.

Stored tables:
1. **Senses to features:** a fixed tile coding of sensed amounts into d binary features, k active (Sutton 2008's
   Mountain Car code: 10 tilings, 10,000 hashed features).
2. **Need cumulants:** for each step, cₜ ∈ ℝ^N = change in each need's bodily variable (energy, water, warmth, damage,
   and so on), one slot for every need on the list, including those currently at zero weight (option keyboard's
   nutrient cumulants; Millidge's bases).
3. **Successor table Ψ[a][i][n]**, size A·d·N: expected discounted future cₙ after act a from a state with feature i
   active (Barreto 2017 with features = reward components, Barreto 2018).
4. **Drive:** set points h*, current state H, exponents n > m > 1; w = −∂D/∂h computed fresh each decision
   (Keramati and Gutkin; linearisation is my step).
5. **Outcome identity (optional, for first-meeting Pavlovian revaluation):** a small inborn table from a taste or
   outcome identity to its expected effect K̂ on each need, used to value a cue by D(H) − D(H + K̂) in the present state
   (Dayan and Berridge's requirements; Duriez's K̂ learned on consumption).
6. **Replay buffer (optional):** recent transitions (active features, act, c, next active features), replayed at rest
   with priority by surprise × expected revisits (Russek's SR-Dyna; Mattar and Daw).

Update steps each brain tick:
1. Read features φ (k indices) and need state H; compute w.
2. For each act a: Q(a) = Σₙ wₙ Σ_{i active} Ψ[a][i][n] (A·k·N multiply-adds); choose by the contest (softmax or
   held winner).
3. After the act: observe c and φ′; pick a′ under the same rule (on-policy).
4. For each n: δₙ = cₙ + γ Σ_{i∈φ′} Ψ[a′][i][n] − Σ_{i∈φ} Ψ[a][i][n].
5. For each active i: Ψ[a][i][n] += (α/k) δₙ.
6. At rest: replay p stored steps through steps 4 and 5.

What this version would revalue at once (by the sources): any change in which need matters, including needs not yet
felt, provided the need is a cumulant. What it would not: a change in what follows what, or a reward change that alters
the best later path, until experience or replay updates Ψ (Russek, Momennejad, Lehnert).

### (b) Evidence that it beats per-need value learners, and where it loses

- **Against one scalar learner** the evidence is good: SFQL more than doubled policy reuse, which doubled Q-learning
  (Barreto 2017); 34.5 vs 99.5 steps under rotating goals (Lehnert); the option keyboard beat flat Q in a two-nutrient
  homeostatic world; humans' transfer choices matched SF&GPI more than model-based planning (27% vs 15%, Tomov).
- **Against per-need value learners** there is no direct test. With need changes as cumulants the two are the same
  tables; the differences are (i) whether the parts learn one joint policy (Sarsa, exact sum; Russell and Zimdars) or
  each its own best policy (GPI, or Humphrys and Dulberg's modules, which bought free exploration), and (ii) whether the
  weights move with the body at once. Reward bases show the second gives instant revaluation that a single homeostatic
  value cannot (Millidge, qualitative).
- **Where it loses:** slower first learning (Lehnert); policy-bound predictions, so transition and policy revaluation
  are slow (humans 0.45 to 0.50 vs 0.52 to 0.66 for reward revaluation; SR-TD fails detours); linear reward assumption
  (plain SF under 50% of a nonlinear method at high nonlinearity, Reinke); nonlinear utility over longer timescales
  cannot be expressed (Mertens 2026); full feature-to-feature versions cost A·d² memory; off-policy versions risk
  divergence (61 to 94% soft divergence in deep Q-learning settings, van Hasselt).

### (c) Open problems found

1. No multi-need survival test of successor features with drive-derived weights; no head-to-head with modular
   learners.
2. How w should come from the body: drive slope, learned player (option keyboard), or regression; and how to handle
   utilities that are nonlinear over a day or a season (Mertens 2026).
3. The drive's shape and the scaling between needs have no agreed grounding (Morville; units problem).
4. Transition changes: SR-Dyna needs about 10,000 replay samples in a 100-state grid for full revaluation (Russek);
   the cost at d in the thousands and many animals is unmeasured.
5. Which behaviours to keep for GPI is open (Barreto 2018); GPI cost grows with each kept policy (Reinke).
6. Stability and collision effects of SF over hashed sparse codes are unmeasured.
7. Incentive learning versus instant Pavlovian revaluation: whether one learner with an outcome-identity table can show
   both patterns, or whether two controllers with arbitration are required (Daw et al. versus Dayan and Berridge), is
   not settled.
8. Homeostatic RL covers needs with a regulatory system only, not company, standing or curiosity (Keramati and
   Gutkin's own limit).

### Could not open

Barreto et al. 2020 PNAS (403; used the DeepMind summary); Balleine and Dickinson 1998 and Dickinson and Dawson
originals (used Balleine and O'Doherty's review); Robinson and Berridge 2013 and Zhang et al. 2009 originals (used Dayan
and Berridge); Sutton 1990 Dyna original (maze figures from memory); Momennejad et al. and Piray and Daw on PMC
(captcha; used the author PDF and the bioRxiv preprint); Hulme et al. 2019 full text; Yoshida et al. 2024 robot paper
full text; Duriez et al. on MDPI (403; used PMC); Moore and Atkeson's tables (digits lost in extraction); the numeric
details of Keramati and Gutkin's equations and their supplementary tables (garbled or in .docx files); Tolman and
Honzik 1930.
