# 13: A deep-learning brain for the animals, against the non-deep candidates (27 Nov 2026)

Research report for hard part A of `docs/PROBLEM.md` (a cheap brain that keeps an animal alive with many needs),
and for the test-bench wish. Web only. Findings, not recommendations. It does not repeat file 06 (Dulberg's grid
result, Humphrys, Q-decomposition, emergent communication) except where new detail was found.

**The design being weighed.** (A) *Shared weights*: one network per kind of animal, trained slowly across many lives
by gradient or evolution, frozen within a life; the animal learns within its life only through its recurrent state
or a small private fast memory. Inputs: a set of nearby things, each a vector of measured properties with no type
label, plus the need levels. Outputs: a few primitive acts, one value per need, and a head that predicts what will be
sensed next. (B) *Private online*: a small network per animal that learns during its life by streaming
temporal-difference updates.

**Marks.** [read: URL] means I opened the page or PDF and the claim is in it (for PDFs I extracted the text and read
the passage). [snippet: URL] means only a search summary said it. [memory] means recalled, not checked this session.
[calc] marks my own arithmetic. Where a small fetch model summarised a page for me I mark it [read] only when the page
itself was returned.

**What I could not open, or opened only in part.** AdA's arXiv PDF (30 MB, over the fetch limit; I read the ICML
proceedings version instead). The Nature versions of Dohare et al. and Bhoopchand et al. (login redirect; I read both
on PubMed Central). DreamerV3: only part of the arXiv v2 HTML; the GRU size, default model size, replay ratio and
Crafter score were not on the pages I read. The Dulberg et al. supplementary tables (network sizes). Yoshida et al.
2024 in *Neural Networks* (only citations seen). OpenAI Five, Neural MMO (2019), Deep Sets, MERLIN, MuZero and
Zambaldi et al.: abstracts only or nothing. Miconi's maze results (two-column text came out garbled). JaxLife's
compute figures and network widths (not stated on the page). Vintix II and Kinetix: abstracts only. The Bhoopchand
training scale (in an appendix not on the page).

---

## 1. Learning to learn in the recurrent state

### 1.1 RL-squared (Duan et al. 2016)

**Built.** A GRU of 256 units whose input each step is the observation, the previous act, the previous reward and an
end-of-episode flag; its hidden state is kept across episodes of the same task (a "trial") and wiped between trials.
Outer learner: TRPO. ReLU, weight normalisation, orthogonal recurrent initialisation [read:
https://arxiv.org/pdf/1611.02779].

**Training cost.** Bandits: up to 1,000 iterations with batches of 250,000 steps; random 10-state, 5-act MDPs: up to
10,000 iterations of 250,000; maze navigation: up to 5,000 iterations of 50,000 [read: same]. That is about
2.5x10^8, 2.5x10^9 and 2.5x10^8 steps [calc].

**Results.** On bandits with 10 or 100 pulls the frozen network matched Gittins, Thompson and UCB (for example
n=100, k=10: Gittins 82.8, RL-squared 83.5). At 500 pulls and 50 arms it fell behind (Gittins 463.7, RL-squared
438.9). A network of the same shape trained by supervised copying of Gittins's choices matched Gittins, so the
authors blamed the outer learner, not the network [read: same]. On random MDPs it beat the Bayesian baselines for few
episodes (n=10: 156.2 against PSRL 138.1) and lost for many (n=100: 1,913.7 against PSRL 1,939.5) [read: same]. In
5x5 mazes the second episode was shorter than the first (52.4 to 39.1 steps); in unseen 9x9 mazes 180.1 to 151.8,
with second-episode improvement in 91.7% of small and 71.4% of large mazes [read: same].

**Failures reported.** Results varied greatly across random initialisations; the agent sometimes forgot where the
target was and explored again; better architectures were thought necessary for long horizons [read: same].

### 1.2 Wang et al. 2016 and 2018

**Built.** An LSTM of 48 units fed previous act, reward and time step, trained by advantage actor-critic; one
experiment used a convolutional stack with 256 and 64 units and 32 threads [read:
https://arxiv.org/pdf/1611.05763]. After training the learning rate is set to zero and the agent is tested on new
tasks [read: same].

**What appeared with frozen weights** [read: same and https://www.biorxiv.org/content/10.1101/295964v2.full]:
- Bandit play comparable to Gittins on the trained distribution; removing the reward input dropped it to chance.
- Trained on easy or medium distributions, it did well on a wider one and on the hard one; trained only on the hard
  distribution it generalised poorly to the others.
- On restless bandits it raised its own effective learning rate in volatile blocks; in the 2018 paper 37% of units
  tracked volatility, and the learned within-episode rates far exceeded the slow training rate of 5x10^-5.
- On the two-step task it behaved in a model-based way although trained model-free (purely model-based, unlike
  humans' mixed pattern).
- Harlow's task from pixels: one-shot binding of a new image to "rewarded" from the second trial on, with held-out
  images. Only 43% of seeds of the best settings reached ceiling with stacked LSTMs, 26% with one LSTM; in 2018, 14 of
  50 networks reached maximal performance after about 10^5 episodes per thread.

**Training cost (2018).** About 3x10^6 steps (15,000 episodes) for the probability-matching task, 2x10^6 for the
reversal task, 4x10^6 for the dopamine-manipulation task, 40,000 and 10,000 episodes for two others [read: biorxiv
above]. These are tiny tasks with 2 arms.

### 1.3 Meta-learning as Bayes

Ortega et al. argue that memory-based meta-learning makes the recurrent state a machine that tracks sufficient
statistics of the task, and turns sequential inference into regression; the claim covers tasks within the trained
class only [read: https://arxiv.org/abs/1905.03030]. Mikulik et al. found meta-trained agents behave like
Bayes-optimal agents on prediction and bandit tasks and have matching internal structure, each able to simulate the
other [read: https://arxiv.org/abs/2010.11223]. Consequence: the within-life learner is only as good as the prior
built into training; outside the trained class nothing is promised.

### 1.4 The Adaptive Agent (AdA, 2023)

**Built.** A Transformer-XL memory over 300 cached steps covering 1,800 effective steps (storing every 8th
activation as a sub-sampled memory), trained with Muesli (a model-based actor-critic), an automatic curriculum
(prioritised level replay or no-op filtering), and for the first 4 billion steps a distillation loss from a smaller
teacher [read: https://proceedings.mlr.press/v202/bauer23a/bauer23a.pdf].

**Scale.** Single-agent AdA: 169M Transformer parameters (353M total), 100 billion steps, a task pool of 25 billion
XLand 2.0 tasks. Teacher: 23M (76M total), 25 billion steps. Multi-agent AdA: 265M (533M total), 70 billion steps.
Trained on 64 TPU devices for about 5 weeks (1 week teacher, 4 weeks AdA), and still not converged [read: same].

**What it adapts to.** Held-out 3D tasks with hidden rules. It scored above 0.8 on 40% of test tasks zero-shot and
on 72% after 13 trials; given more trials it improved on over 80% of tasks; on 30 hand-made probe tasks its curve
over trials resembled that of human players [read: same]. A GRU with an attention module recovered most of the
Transformer's performance at matched size; a plain GRU did worse [read: same]. Larger models overfit a smaller task
pool [read: same]. The authors cite an earlier meta-RL agent on the Alchemy benchmark, with a small Transformer,
that did only marginally better than a random heuristic [read: same].

### 1.5 Algorithm Distillation and in-context RL

**Built.** Record the whole learning histories of an ordinary RL algorithm on many tasks; train a causal Transformer
(4 layers, width 256 in the reported setting) to predict the next act from a context spanning several episodes; at
test it improves in context with frozen weights [read: https://arxiv.org/pdf/2210.14215].

**Results.** Dark Room (9x9, 20-step episodes), a 17x17 sparse variant, Dark Key-to-Door (6,561 tasks, 50-step
episodes), Watermaze. In-context learning appeared only when the context spanned about one episode, and was
near-optimal with 2 to 4 episodes. Trained on 1, 9 or 18 tasks: no in-context learning on test tasks; 37 to 151 tasks:
some; best with 1,212 and 2,424 tasks (18% and 37% of all tasks). On a bandit whose reward moved to the other half of
the arms at test, AD generalised better than RL-squared [read: same]. The source data for one experiment were A3C runs
on 2,048 tasks of 2,000 episodes [read: same], about 2x10^8 steps [calc].

**Limits.** The authors' own main limitation: long episodes need long multi-episode contexts that their sequence
models could not hold [read: same]. A 2025 survey: early in-context RL showed only limited out-of-distribution
generalisation; why later work generalises better is unexplained; methods trained on expert data drop sharply when
prompted with poor interactions; shown only in simulation [read: https://arxiv.org/html/2502.07978v1]. A theory paper
found the trained Transformers do not generalise to shifted reward distributions or longer horizons [snippet:
https://arxiv.org/pdf/2310.08566]. Vintix II (2026) scales decision-pretrained Transformers to hundreds of tasks with
gains on held-out tasks [snippet: https://arxiv.org/abs/2604.05112]. Recurrent networks fail some meta-RL tasks and
not others [snippet: https://papers.neurips.cc/paper_files/paper/2023/file/c3fa3a7d50b34732c6d08f6f66380d75-Paper-Conference.pdf].

**The horizon gap, plainly.** Every demonstration of learning in the recurrent state covers at most a few thousand
steps of experience (RL-squared: up to 500 pulls or 5 episodes of up to 250 steps; AdA: 1,800 steps of memory, 13
trials; AD: 2 to 4 episodes). One pen year at one step a minute is about 525,600 steps [calc]. Nobody I found has
shown in-context learning that keeps working across a life of that length.

---

## 2. Fast private memory

- **Fast weights (Ba et al. 2016).** A matrix A per agent: decay it by lambda and add eta times the outer product of
  the hidden state each step; the next hidden state is settled over S inner steps using W h + C x plus A h [read:
  https://arxiv.org/pdf/1610.06258]. Capacity grows with H^2 rather than H [read: same]. Cost per step: H^2 for the
  update plus H^2 per inner step; memory H^2 numbers per animal, 4,096 at H=64 [calc]. Tested on associative recall,
  image glimpses and a small "Catch" agent [read: same].
- **Differentiable plasticity (Miconi et al. 2018).** Each connection has a fixed weight w and a plasticity
  coefficient alpha, both trained between lives; a Hebbian trace, updated as a decaying product of pre- and
  post-synaptic activity and reset at birth, adds alpha times the trace to the weight [read:
  https://arxiv.org/pdf/1804.02464]. A 51-neuron plastic network memorised images that a 2,050-unit LSTM handled
  imperfectly; Omniglot one-shot accuracy 98.3%; plastic networks beat non-plastic ones on a 9x9 maze with an
  invisible reward [read: same]. Cost: one extra number per plastic connection and one multiply-add per connection
  per step [calc].
- **Neural episodic control (Pritzel et al. 2017).** Per act, a dictionary of up to 5x10^5 (embedding key, value)
  pairs; the value of an act is a kernel-weighted average over the 50 nearest keys, found with kd-trees; N-step
  returns, replay of 10^5 states, one update per 16 frames [read: https://arxiv.org/pdf/1703.01988]. Median
  human-normalised Atari score 16.7% at 1M frames against 0.4% for A3C and negative for DQN; 54.6% at 10M; but 83.3%
  at 40M against 89.0% for prioritised replay, and its mean fell well behind the others by 40M [read: same]. Fast
  early, worse late. Memory per act per animal at their size: 5x10^5 keys times key width; with 64-wide keys that is
  128 MB [calc, key width from memory]; at 1,000 keys of 32 numbers, 128 KB [calc].
- **MERLIN (Wayne et al. 2018).** Memory written by a predictive model of the senses, for long partially observed 3D
  tasks; the authors argue the right content and format matter more than capacity [read:
  https://arxiv.org/abs/1803.10760]. Sizes not read.

---

## 3. Streaming deep RL with a batch of one

### 3.1 Elsayed, Vasan and Mahmood: stream-x

**The problem.** Classic streaming deep Q-learning and actor-critic, and PPO, SAC and DQN run with a batch of one,
were near random in aggregate over 58 Atari games and 50 control tasks, even with search over settings: the "stream
barrier" [read: https://arxiv.org/abs/2410.14606].

**The ingredients (version 1 code, Oct 2024)** [read:
https://raw.githubusercontent.com/mohmdelsayed/streaming-drl/main/stream_ac_continuous.py and .../optim.py and
.../sparse_init.py]:
1. Eligibility traces: z = gamma lambda z + gradient, with gamma 0.99, lambda 0.8.
2. The ObGD step: delta_bar = max(|delta|, 1); M = delta_bar x (sum of |z| over all weights) x lr x kappa; if M > 1
   the step is lr / M, else lr; then w = w - step x delta x z (signs as in the code); traces cleared at episode end.
   Defaults lr 1.0, kappa 2 for the critic and 3 for the actor. This bounds how far one update can overshoot.
3. Sparse initialisation: 90% of each unit's incoming weights set to zero, the rest uniform in plus or minus
   1/sqrt(fan-in), biases zero.
4. Layer normalisation (without learned gain) before each LeakyReLU.
5. Observation normalisation by running mean and variance; reward scaled by the running spread of a discounted
   reward sum.
6. Two hidden layers of 128 for actor and critic in control tasks; entropy weight 0.01.

**Version 3 (Sep 2026)** replaces ObGD by a per-weight step divided by a slowly decaying running maximum of the
update size (beta 0.99995), so no weight moves more than the nominal step; sparsity is 95%; Atari uses a 3-layer
convolutional net with 256 and 128 dense units; epsilon falls from 1 to 0.01 over the first 5% of steps [read:
https://arxiv.org/html/2410.14606] (the exponents of the step sizes were lost in my extraction).

**Results** [read: both arXiv pages]. With one setting per algorithm, aggregate scores often comparable to tuned
batch methods; coverage of most tasks at 2M control steps and 12.5M Atari frames; full Atari runs of 50M steps
(200M frames). With floor friction switching between 2.0 and 0.02 every 2M steps for 20M steps, stream actor-critic
improved on each revisit (average return up about 850 and 1,000 from first to fifth visit) and beat PPO and SAC. On
an ESP32-S3 microcontroller (240 MHz, 512 KB SRAM) streaming Q-learning learned Pong from two 32x32 frames: win rate
from about 45% in the first 50,000 steps to about 97% in the last 50,000 of 500,000.

**Limits stated.** Only plain MLPs and convolutional nets; no recurrence for partial observation; model-free, so
less sample-efficient than model-based methods; ablations do not prove each ingredient necessary [read: same].

### 3.2 Loss of plasticity (Dohare et al. 2024)

[read: https://pmc.ncbi.nlm.nih.gov/articles/PMC11338828/]
- Continual ImageNet (a long series of two-class tasks): up to 88% early; by the 2,000th task ordinary backprop had
  lost much of its ability to learn at every step size, often ending near or below a linear baseline.
- Class-incremental CIFAR-100 with an 18-layer residual net: about 5% below retraining from scratch, degradation from
  about 40 classes.
- RL: PPO on the Ant with friction changing every 2M steps got worse and worse; with friction constant for 50M steps
  PPO rose for about 3M steps then collapsed, failing every episode by 20M. Networks: two hidden layers of 256.
- Signs: dead units (up to 25% after 800 permuted-MNIST tasks; about 60% with Adam), growing weight sizes, falling
  effective rank.
- **Continual backprop**: each unit's utility is a running average (decay 0.99) of |activation| times the sum of
  |outgoing weights|; each step a fraction rho of mature units (older than m updates) with lowest utility is
  re-initialised, outgoing weights set to zero. Settings: rho 10^-5 and m 1,000 for CIFAR; rho 10^-4, m 10^4 and weight
  decay 10^-4 for PPO. It kept plasticity; L2 helped in many cases; Adam with its usual settings, dropout and online
  normalisation made the loss worse.

### 3.3 What small online networks learn in 10^4 to 10^6 steps

From the sources above: a 2-need homeostat on an 8x8 grid with replay reached its set points within 30,000 steps
(Dulberg, below); streaming Pong reached 97% wins at about 500,000 steps; stream-x control tasks were covered at about
2M steps; PPO began collapsing after about 3M constant-world steps. Nothing I found reports a streaming learner with
several needs, a set of entities as input, or partial observation.

---

## 4. Set-of-entities inputs

- **Hide-and-seek (Baker et al. 2019).** Each object is concatenated with the agent's own state and embedded by a
  dense layer **whose weights are shared within an object type** (all boxes one embedding); a residual self-attention
  block over entities (no position embedding); masked average pooling of unseen entities; LSTM of 256; embedding
  128, MLP 256; all agents share one policy (separate policies per agent also worked) [read:
  https://arxiv.org/pdf/1909.07528]. 1.6M parameters, 132.3M episodes (31.7 billion frames) and 34 hours on a large
  CPU/GPU cluster to reach the fourth stage (ramp defence); 380M episodes for the last stage; batches of 16,000 and
  8,000 chunks never converged; mini-batch 64,000 chunks of 10 steps [read: same]. Pooling alone (no attention) was
  less sample-efficient at the same parameter count but faster per wall-clock step [read: same].
- **OpenAI Five.** 10 months of continual training, batches of about 2 million frames every 2 seconds [read:
  https://arxiv.org/abs/1912.06680]; a single large LSTM (about 4,096 units, about 159M parameters) with max-pooled
  unit embeddings [memory].
- **Relational deep RL (Zambaldi et al. 2018).** Iterated self-attention over entities to guide a model-free policy;
  generalised to Box-World scenes more complex than in training; state of the art on six StarCraft II mini-games
  [read: https://arxiv.org/abs/1806.01830]. The entities were the cells of a convolutional feature map with
  coordinates attached, not typed objects [memory].
- **Deep Sets (Zaheer et al. 2017).** Any function of a set that ignores order can be written as an outer network of
  the sum of an inner network applied to each element [memory].
- **Neural MMO.** 2023 competition: 128 agents per environment; baseline 3.9M parameters (about 1M of it a
  task-embedding layer), small CNN for terrain and linear layers for entities, 10M steps on 8 A100-hour equivalents
  and 12 CPU cores, 5.98% (PvE) and 6.39% (PvP) task completion. Winner 17.09% and 25.21%, about 4x, in about 8 hours
  on one RTX 4090; it used no LSTM, and Transformer and ResNet variants brought no significant gain; another top entry
  used two LSTM cells; a reward bug that rewarded death still scored competitively; hard sparse-reward tasks stayed
  unsolved [read: https://arxiv.org/html/2508.12524v1]. Steps per second were not reported [read: same].
- **JaxLife** uses separate encoders for agents, robots and terrain, self-attention then cross-attention from the
  agent's own embedding, and an LSTM [read: https://arxiv.org/html/2409.00853].

**Observation for our "no type labels" law.** Every large entity encoder I read gives the network type information,
either by per-type embedding weights (hide-and-seek, JaxLife, Neural MMO) or not at all because entities are image
cells (Zambaldi). I found no deep agent whose entity encoder was a single shared function over untyped property
vectors in a rich world.

---

## 5. Several needs in deep agents

- **Dulberg et al. 2023, more detail than in file 06** [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10334746/]:
  drive D(H) = (sum |h*_i - h_i|^n)^(1/m) with n=4, m=2 (quadratic surface); reward is the fall in drive; modules
  rewarded by their own stat; set points 5, stats start at 0 and decay; resources do not deplete; 3x3 egocentric view
  of every resource map plus the stats; each network learns a sparse attention mask over its inputs (L1 penalty);
  double DQN with replay, 30,000 steps, one unbroken life. By step 5,000 modular agents valued resource locations;
  monolithic ones by about 20,000. When modules learned only from acts they would have chosen themselves, the
  advantage vanished. Arbitration is a fixed sum; learned arbitration named as future work. No numbers for deviation
  are given in the text; layer sizes are in the supplement I could not read. I found no follow-up by the same authors
  [snippet: search].
- **Homeostatic robot (Yoshida et al. 2024)** [read:
  https://www.biorxiv.org/content/10.1101/2024.06.03.597087.full]: a quadruped with two inner variables (motor
  temperature, set at 40 C; battery energy, set at 0.8); reward is the fall in distance from the set points; MLP actor
  and critic with layers of 256 and 64, no recurrence, three stacked joint readings; PPO in simulation for 3x10^8
  steps with 20 seeds, one agent moved to the real robot. Behaviour: waits, then seeks food when the battery is low;
  moves more when cooled and stops when heated; when both are low it cools first. Without a hand-added "cooling
  posture" output the agent never found cooling and overheated. One agent on hardware, no statistics.
- **Earlier and related.** Yoshida's 2021 workshop paper extended homeostatic RL to low-level continuous motor
  control and found rewards based on the change in drive worked best [read:
  https://mlanthology.org/neuripsw/2021/yoshida2021neuripsw-embodiment]. A 2025 review restates the framework and
  claims risk aversion and anticipatory regulation follow from it [read: https://arxiv.org/abs/2507.04998]. A 3D
  environment with satiation, hydration, body temperature and tissue damage exists (EVAAA) [snippet:
  https://www.proceedings.com/content/085/085713-2094open.pdf].
- **Multi-objective RL with changing preferences.** One network conditioned on a preference vector over objectives
  can act optimally for any preference after training and infer an unknown preference from few samples [read:
  https://arxiv.org/abs/1908.08342]. Feeding current need levels as the preference vector would make preferences
  state-dependent; I found no paper that does this for homeostasis.

---

## 6. World-model heads

- **DreamerV3.** A recurrent state-space world model (deterministic recurrent state plus stochastic categorical
  latents, 1% uniform mixed into each categorical, free bits below 1 nat, loss weights 1, 1, 0.1), symlog targets,
  reward and value predicted as two-hot over 255 bins; six sizes from 12M to 400M parameters, larger ones better and
  needing fewer environment steps; each agent on one A100; Minecraft diamonds from scratch within 100M steps, in about
  9 days on 1 GPU (against 720 GPUs for 9 days for a prior method); the reconstruction loss carries most of the
  performance [read: https://arxiv.org/html/2301.04104v2]. Crafter return about 11.7 at 1M steps in one comparison
  [snippet: https://arxiv.org/html/2502.01591v3]; latent width 32 categoricals of 32 classes [memory].
- **MuZero-style planning.** A learned model unrolled in a tree search; on the order of 50 simulations per move in
  Atari and 800 in board games, each a network call [memory]. Per decision that is 50 to 800 times the cost of a
  policy step [calc].
- **Prediction as the key to social learning (Ndousse et al. 2021).** Independent agents with PPO, convolutions and
  an LSTM, in 13x13 "Goal Cycle" worlds with experts present: plain model-free agents did not learn from experts;
  adding an auxiliary head that predicts the next observation produced social learning that transferred to new
  worlds with new experts, and some social learners outperformed the experts; agents trained always with experts came
  to depend on them, so training alternated with and without [read: https://arxiv.org/pdf/2010.00581].
- **Cultural transmission (Bhoopchand et al. 2023).** One LSTM of 512 units (800-step unrolls), MPO; ingredients:
  memory, an expert, expert dropout, an auxiliary loss predicting other players' relative positions, automatic
  domain randomisation. Without memory: no recall. Without the auxiliary loss: score and transmission zero. The agent
  recalled the demonstrated route for several trials after the expert left, generalised to some unseen world settings,
  and faithfully copied a wrong demonstration. A probe found a unit tracking expert presence. One human demonstrator
  only; code not released [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10684502/].

---

## 7. Deep learning inside artificial-life worlds with heredity

| Work | Brain and heredity | Scale and compute | What emerged | What did not, or failures |
|---|---|---|---|---|
| DERL (Gupta et al. 2021) | PPO learns in life; bodies evolve; learned weights not inherited | 576 initial, tournaments of 4, 4,000 bodies, 5M steps each, 1,152 CPUs, under 16 h [read: arXiv 2102.02202 PDF] | Baldwin effect: time to a fitness level halved in 10 generations; 8th generation learnt to 1st's final level in a fifth of the time, without selection for speed [read: same] | 2x10^10 steps a run [calc] |
| Strgar et al. 2024 | One-hidden-layer controller (32 tanh) trained by 35 gradient steps through a differentiable simulator; bodies evolve; weights not inherited | 10,000 bodies, 1,000 generations, 10^7 designs, 4 H100 [read: https://arxiv.org/html/2405.14712v2] | Bodies that learn better ("more differentiable"); bodies shrank 176 to 63 springs | Converged on unstable "leaning towers"; static world |
| JaxLife (Lu et al. 2024) | Private evolved recurrent nets, mutated copies, no gradient | 128 agents and 32 programmable robots; runs of 2^16 steps on one A100 [read: https://arxiv.org/html/2409.00853] | Striped terraformed areas, robots used along them, rising use of the message channel | Identical bodies, results vary widely with start; little quantitative evidence; at 256 agents boom and bust |
| Large ecology (2025) | Private memoryless MLPs of about 22,500 parameters in bfloat16, Gaussian mutation | Up to over 60,000 agents on 1024x1024 cells; 2M steps; 55 steps/s at the largest size, about 14 h per seed on one H100 [read: https://arxiv.org/html/2510.18221v3] | Long-range resource mining with a compass sense (4 of 4 seeds in large worlds), vision foraging, rare but deadly predation | Blind agents clustered in corners; small worlds went extinct; same seed did not reproduce on GPU |
| Social learning, cultural transmission | Shared-type deep RL | see section 6 | Copying, recall after the expert leaves | Dependence on experts; copies wrong demonstrations |
| Craftax (Matthews et al. 2024) | PPO with a 4-layer MLP of width 512, or with a GRU | 405,618 steps/s for Craftax-Classic and 266,961 for Craftax with 4,096 parallel worlds on one RTX 4090; 1 billion steps in about an hour [read: https://arxiv.org/pdf/2402.16801] | Basic and some intermediate achievements; Classic solved to 90% of maximum in 51 minutes | On full Craftax no agent progressed in the hard categories; curiosity bonuses did not help and one hurt; about 15% of maximum reward at 1B steps (figure read by eye) |

Neural MMO's competition (section 4) adds: 128 agents, hours on one consumer GPU, gains mostly on easy tasks. Kinetix
generates tens of millions of 2D physics tasks and trains for billions of steps [read:
https://arxiv.org/abs/2410.23208]. An earlier JAX neuroevolution world ran thousands of agents on about 100,000 cells
with collective foraging and predator-prey-like cycles [snippet: https://ar5iv.labs.arxiv.org/html/2302.09334]. I
found no 2024 to 2026 alife world whose inhabitants share one trained policy and also show lasting novelty.

---

## 8. Practicalities

### 8.1 Multiply-adds per decision [calc]

A GRU with input size I and hidden size H costs about 3H(I+H) multiply-adds per step (three gates). With I = H:

| H | 32 | 64 | 128 | 256 |
|---|---|---|---|---|
| GRU multiply-adds | 6,144 | 24,576 | 98,304 | 393,216 |

A whole small brain of design A (16 nearby things of 20 properties; shared embedding to 32; one attention read with
the self and needs as query; GRU 64 on an input of about 80; heads for 6 acts, 8 need values and a 40-number
prediction through one hidden layer of 64): embedding 10,240, keys and values 32,768, query and weighting about 2,000,
GRU 27,648, heads about 7,500, total about 80,000 [calc]. With pooling in place of attention about 47,000 [calc].

**CPU throughput.** One AVX2 core with two fused multiply-add units at 4 GHz peaks at 6.4x10^10 single-precision
multiply-adds a second [calc]; small batched matrices typically reach a fraction of that, and I assume 10^10 below
[memory, not measured here]. WebAssembly's 128-bit SIMD has half the lanes of AVX2 [memory].

### 8.2 Exact repeatability

- Rust: +, -, *, / are IEEE 754 round-to-nearest-even and deterministic; sqrt and an explicit mul_add are exact and
  will not change; exp, tanh, powf and the like have precision the documentation calls non-deterministic, varying by
  platform, Rust version and even between calls; NaN sign and payload bits are not guaranteed [read:
  https://doc.rust-lang.org/std/primitive.f32.html].
- WebAssembly: NaN bits and the sign of a fresh NaN are non-deterministic; relaxed SIMD instructions give
  non-deterministic results; shared memory between threads is non-deterministic [read:
  https://github.com/WebAssembly/design/blob/master/Nondeterminism.md]. Scalar float arithmetic otherwise follows IEEE
  754 [memory].
- So float inference can match between native and the browser only if: no transcendental library calls (sigmoid and
  tanh by a fixed polynomial, table or piecewise line), no relaxed SIMD, a fixed order of every sum (no parallel
  reductions that change order), and no NaN reaching the world [inference from the two sources above]. Integer or
  fixed-point inference removes all of these at once.
- **Accuracy of integer inference.** Integer-only 8-bit ResNet on ImageNet: 76.4% float against 74.9% integer (50
  layers), 78.0 against 76.6 and 78.8 against 76.7 for deeper ones [read: https://arxiv.org/pdf/1712.05877]. RL
  policies quantised to 6 to 8 bits showed no loss on Atari and PyBullet tasks, and training aware of quantisation
  sometimes beat full precision; a quantised navigation policy ran 18 times faster in 4 times less memory on an
  embedded device [read: https://arxiv.org/abs/1910.01055v3].
- **Training need not be repeatable for the world to be.** GPU training is not bit-repeatable (the 2025 ecology paper
  could not reproduce a seed [read: arXiv 2510.18221v3]); a frozen, quantised weight file used by integer inference
  in the core is [inference]. Design B trains inside the world, so its updates must themselves be integer or exactly
  ordered floats.

### 8.3 Training on one PC [calc unless marked]

The pen today: 50 animals, one day in about 0.5 s [read: docs/PROBLEM.md]. At one step a minute that is 1,440 x 50 /
0.5 = 144,000 animal-steps a second on the present code, about 1.2x10^10 a day single-threaded. For design A,
training costs roughly three times a forward pass per sample, times the number of passes over each sample (PPO
reused each chunk up to 4 times in hide-and-seek [read: arXiv 1909.07528]). With an 80,000 multiply-add brain: 10^9
training steps is about 1x10^15 multiply-adds with 4 reuses, about 100 minutes on 16 cores at 10^10 each; 10^10
steps about 17 hours; 10^11 (AdA's scale) about a week of pure arithmetic before any overhead. Published single-GPU
figures: Craftax 10^9 steps in about an hour on an RTX 4090 with the world itself on the GPU; Neural MMO's winner 8
hours on a 4090.

---

## 9. Why such agents disappoint as inhabitants

- **Tangled skills, poor transfer.** Hide-and-seek agents transferred only slightly better than a count-based
  explorer or a fresh network on 5 tests, and worse on one; the authors blamed entangled skill representations; a
  memory test was best in phase 1 and lost later; the phase before any tool use transferred about as well as later
  phases [read: arXiv 1909.07528].
- **Brittleness when the world changes.** PPO collapses under changing friction and even under constant conditions
  after a few million steps (Dohare); meta-learners trained on a hard distribution generalise poorly (Wang 2016);
  in-context learners generalise mainly to tasks like their training tasks (survey); AdA's larger models overfit a
  smaller task pool; Neural MMO agents failed hard sparse tasks.
- **Copying blindly.** Bhoopchand's agent copied a wrong expert path and kept it after the expert left; Ndousse's
  agents came to depend on experts unless trained alone part of the time.
- **Opaque reasons, and the tools that exist.** Linear probes on single units (Bhoopchand's expert-presence unit,
  Wang's 37% volatility units); behavioural comparison with Bayes-optimal agents (Mikulik); fitting classic learning
  models to the network's choices (Wang 2016 fitted learning rates per block); gradient saliency over inputs (JaxLife's
  communication measure). Fixed-point analysis of small recurrent networks (Sussillo and Barak 2013) and attribution
  maps for RL vision (Hilton et al. 2020) also exist [memory]. None of these turns a single act into a reason a viewer
  can read, which is what our "every event can answer why" law asks.
- **Reward and setting effort.** Hide-and-seek needed huge batches or never converged; Wang's Harlow agents reached
  ceiling in a minority of seeds; RL-squared's results depended on initialisation; Neural MMO entrants tuned rewards by
  a genetic algorithm and found seed search useful; Yoshida's robot needed a hand-added cooling output.
- **Seeds and fragility.** Many results report best seeds or a fraction of seeds reaching ceiling (26 to 43% in Wang
  2016, 28% in 2018).

---

## Endings

### (a) The smallest complete version of each design

**A. Shared weights, frozen in life** [sizes are calc from section 8.1; parts from the cited works]
1. Entity encoder: one shared MLP, about 20 properties per thing (including relative bearing and distance) to 32
   numbers, the same function for every thing; up to 16 things; mean-and-max pooling (Deep Sets) or one attention read
   with the self and needs as query.
2. Core: GRU of 64 fed pooled entities, need levels (8), last act and the last change in each need (8), about 80
   inputs.
3. Heads: 6 primitive acts; 8 values, one per need (modular in the sense of Dulberg); a prediction head for the next
   pooled senses and need levels (Ndousse, Bhoopchand, Dreamer support this as the ingredient that makes copying and
   good features appear).
4. Optional fast memory: a fast-weight matrix 64x64 or Hebbian traces on the recurrent weights, reset at birth.
5. Size: about 40,000 weights shared per kind (GRU about 27,600, heads about 7,500, encoder and attention about
   4,000); 64 numbers of state per animal (plus 4,096 if fast weights).
6. Training: PPO or a meta-RL outer loop over lives of varied worlds, about 10^9 to 10^10 steps (RL-squared needed
   2.5x10^8 to 2.5x10^9 for toy tasks; hide-and-seek 3x10^10; AdA 10^11); or evolution of the weights (DERL-scale runs
   are about 2x10^10 steps). Then quantise to 8-bit integers for the core.

**B. Private online learner**
1. Fixed inputs: need levels, last act, and a fixed-size summary of nearby things (from an inherited, frozen encoder,
   or hand-set pooled features; the online learner cannot easily grow its own set encoder).
2. Actor 46 to 64 to 64 to 6 and critic 46 to 64 to 64 to 8 values: about 15,000 weights [calc].
3. Stream-x recipe: traces with lambda 0.8, bounded steps (ObGD kappa 2 to 3, or the 2026 running-maximum version),
   90 to 95% sparse initial weights, layer norm, running normalisation of inputs and of each need's reward; continual
   backprop at a rate near 10^-4 to keep plasticity over a life.
4. Heredity: initial weights from the genome or the parent; DERL and Strgar show selection then favours bodies and
   starting points that learn faster.
5. Learning budget: one life. Streaming Pong needed about 5x10^5 steps; one pen year is about 5x10^5 steps.

### (b) Evidence on within-life learning

- **A:** Real and repeatable, but narrow. Frozen recurrent networks learned bandits near Bayes-optimally, adjusted their
  own learning rate, behaved model-based, and bound a new image to reward in one trial; AdA adapted to new 3D tasks
  within 1 to 13 trials. All over horizons of hundreds to a few thousand steps, within the training distribution, and
  for prizes of 10^8 to 10^11 training steps. No result shows it lasting over 10^5 steps of a life, and no result in a
  world with several needs.
- **B:** Learning in life is the point and stream-x makes it work with a batch of one on single-objective tasks over
  10^5 to 10^7 steps, including on a microcontroller and under changing friction. Not shown: several needs, partial
  observation with memory, sets of entities, or learning from a cold start fast enough to stay alive (the animal would
  have to survive its first 10^5 steps on instincts).

### (c) Cost to train and to run [calc; assumptions: one decision a minute, 1,440 a pen day, 10^10 multiply-adds a second per core]

| | 1,000 animals | 10,000 animals |
|---|---|---|
| A, run (80,000 per decision) | 1.15x10^11 per pen day, about 12 core-seconds | about 115 core-seconds per pen day |
| A, memory | weights about 160 KB shared (40 KB as 8-bit integers); state 256 bytes each (16 KB more with fast weights) | 2.6 MB of state (160 MB with fast weights) |
| A, train | 10^9 steps: about 2 hours on 16 cores; 10^10: about a day; repeat when the world's rules change | same training; population size does not change it |
| B, run (forward, backward, traces, update, about 5 x 15,000 = 75,000 per step) | about 11 core-seconds per pen day | about 108 core-seconds per pen day |
| B, memory (weights and traces, 30,000 numbers) | 120 MB | 1.2 GB |
| B, train | none beforehand; evolving good starting weights at DERL scale is about 2x10^10 steps | same |

For comparison, the whole pen today spends about 0.5 s per day on 50 animals.

### (d) Open problems and what nobody has shown

1. In-context learning that keeps working across a whole life of 10^5 to 10^6 steps; every demonstration is
   thousands of steps at most.
2. Any deep agent keeping several needs in balance in a world of untyped entities; Dulberg used 3x3 views of resource
   maps, Yoshida two inner variables and a fixed posture.
3. A single shared entity encoder over untyped property vectors in a rich world; the published encoders use types.
4. Streaming online learning with several needs, memory or entity sets.
5. Learned arbitration among per-need values; Dulberg leaves it as future work and file 06 found none.
6. Generalisation when the world's rules change beyond the training distribution: the in-context survey calls the
   reasons for the better recent results unexplained; meta-learning as Bayes promises nothing outside the prior.
7. Legible reasons for single acts from small recurrent policies.
8. An alife world with shared or learned deep policies that keeps producing new things; the worlds read either
   stalled, showed few quantified behaviours, or were not repeatable.
9. Whether integer inference of a recurrent policy stays faithful over a long life; the quantisation figures read are
   for feed-forward image nets and short RL episodes.
