# 11. Two candidate cheap brains: inherited networks that rewire themselves, and rule sets bred within one life

Research for hard part A in `docs/PROBLEM.md` section 11 (a cheap brain that keeps an animal alive
with many needs), with a look at C (heredity). Web only, 27 Nov 2026. It does not repeat
`01-prior-art-internals.md` (Creatures, Polyworld genes and cost, EcoSim, Geb, Ackley and Littman's
ERL) or `08-deep-time-scale-heredity.md` (NEAT speciation basics, generation counts in robot
evolution); where those files already cover something, this one points to them.

**Marks.** [read: URL] means I opened the page or the PDF text and it says this. [snippet: URL]
means I saw it only in a search summary. [memory] means recalled, not checked this session.
[calc] is my own arithmetic from the figures given.

**Could not open:** Soltoggio et al. 2008 itself (EPFL refused with "too many requests";
Loughborough and CORE refused); the journal version of Floreano and Urzelai 2000 (CORE refused; I
read their conference paper of the same year instead); Wilson 1994 (ZCS) and 1995 (XCS) full texts;
Butz and Wilson's "algorithmic description of XCS"; Butz and Stolzmann's ACS2 description; Lanzi's
Woods14 paper and Barry 2002 (only citations); Urbanowicz and Moore 2009 (Wiley refused); the
2021-2022 IWLCS field overview (server refused); Yoder and Yaeger 2014 (only a citation); The
Bibites wiki (HTTP 402) and any Bibites source code (not public as far as I found); Risi and
Stanley's adaptive HyperNEAT papers; Schmidgall et al. 2023 (not reached); Framsticks
documentation.

---

## Part 1. Small inherited networks that change their own links during life

### 1.1 Evolved plastic networks

**Floreano and Urzelai (2000).** The genome encodes how each link changes, not how strong it is.
Each link has 5 bits: 1 sign bit, 2 bits choosing one of four rules, 2 bits choosing a learning
rate from {0, 0.337, 0.667, 1.0}. The four rules: "pure Hebb" (grows only when both ends are
active); "presynaptic" (changes only when the input end is active, up if the output end is active,
down if not); "postsynaptic" (the mirror image); "covariance" (up if the two activations differ by
less than 0.5, down otherwise). At birth every link is set at random in [0, 1] and changed every
step by its rule. In the light-switch task (a robot scores only while sitting on a grey zone with
the light on; the light is switched on by visiting another area, which earns nothing), the fixed-
weight approach "takes almost twice as many generations" and gives a fixed navigation pattern
largely blind to the senses. "Although the synapses keep changing", the controller is
"dynamically stable". Encoding rules per neuron instead of per link evolved faster and was more
robust. A Khepera population moved to the larger Koala robot after 100 generations needed 20 more
generations to readapt [read: https://infoscience.epfl.ch/record/63909/files/arob.pdf].

**Soltoggio et al. (2008), neuromodulation.** Modulatory neurons could be inserted or deleted by
mutation; the rule was Δw = m·(A·x_i·x_j + B·x_j + C·x_i + D) with m the summed modulatory input.
In T-mazes whose rewarded arm changed during a life, the best networks used modulatory neurons and
evolved faster than a control without them; when deletion was allowed but insertion was not,
modulatory neurons were kept [read: review at https://arxiv.org/pdf/1703.10371]. I could not open
the paper for its trial counts; my recollection is a life of about 100 trips through the maze with
the reward moved at an unannounced point [memory].

**Discovery of learning is a jump, and reward search misleads.** In a foraging task with variable
rewards, evolution stagnated for about 1,000 generations of 100 individuals until one network
began using the reward to change its weights; fitness then jumped and climbed. In T-mazes,
the stepping stones toward learning scored lower than brittle non-learning solutions; replacing
fitness with novelty search did significantly better. Making a reward deplete when revisited (so
exploration paid even without learning) led to earlier evolution of reward learning
[read: https://arxiv.org/pdf/1703.10371].

**Plasticity versus memory in the activity.** The same review reports that fixed-weight recurrent
networks matched plastic ones on a food-foraging association task (Stanley et al. 2003) and that
leaky-integrator networks matched plastic ones in T-mazes (Blynel and Floreano), concluding those
early studies were "a proof-of-concept rather than a superior learning tool". It names the risk
that evolved "learning" is only a switch between a few evolved behaviours (Mouret and Tonelli
2014), and lists open problems: general learning rather than switches, catastrophic forgetting,
fast learning from few examples, evolving memory, very large search spaces and cost
[read: https://arxiv.org/pdf/1703.10371].

**Adaptive HyperNEAT (Risi and Stanley 2010, 2012).** A pattern-producing network, queried with
the positions of the two ends of each link, outputs that link's learning-rule coefficients, so
rules vary smoothly over the brain's geometry; tested in T-mazes; the 2012 version also places
the neurons and reaches "thousands of connections" [read: https://arxiv.org/pdf/1703.10371]. No
numbers seen.

**Najarro and Risi (2020), Hebbian rules in random networks.** Each link has its own five evolved
numbers in Δw = η·(A·o_i·o_j + B·o_i + C·o_j + D); weights start random (uniform ±0.1) every
episode; no reward reaches the network during life. Quadruped: layers 28-128-64-8, 12,288 links,
61,440 coefficients. Car racing: two fixed convolution layers then 128-64-3 plastic, 456,640
coefficients. Evolution strategy, population 200 (car) or 500 (quadruped); generations and compute
not reported. Results over 100 trials: car 872 ± 11 against 711 ± 16 for an evolved fixed network.
Quadruped distance: undamaged 1,051 against 1,604 for fixed weights (fixed is better on what it was
trained on); with an unseen damaged leg 452 against 68 (fixed failed). Weights reach a working set
in about 30 to 80 steps, recover in about 50 steps after outputs were forced for 100 steps, and
re-converge within a few steps after a third of the weights were zeroed. Weights never freeze; they
settle into a repeating cycle in weight space. Reported failures: slower training than fixed
weights; high variance on unseen bodies with no explanation of why some solutions generalise;
co-evolving initial weights did not help and one of three car runs stalled
[read: https://ar5iv.labs.arxiv.org/html/2007.02686].

**Pedersen and Risi (2021), fewer rules.** Same quadruped network. Rules were clustered and merged
every so often, from 12,288 rules (61,440 numbers) down to 384 rules (1,920 numbers), over 1,600
generations at population 500. Scores on the training body: 384 rules 2,516 ± 44, one rule per
link 2,528 ± 52, fixed weights 3,513 ± 221. On 30 unseen leg variants: 2,267 ± 186, 2,173 ± 126,
2,095 ± 442; robustness tended to rise as the rule count fell. A variant without the constant term
D failed. Five runs per model [read: https://ar5iv.labs.arxiv.org/html/2104.07959]. [calc]: 1,600 x
500 = 800,000 lives per run.

**Differentiable plasticity (Miconi et al. 2018).** Each link has a fixed part w and a plastic part
α·Hebb, with Hebb(t+1) = η·x_i·x_j + (1 − η)·Hebb(t); w and α are learned across lives by gradient
descent, η is one shared number, Hebb is reset each life. A 51-neuron plastic network solved a
50-bit pattern task in about 2,000 training episodes where an LSTM with 2,050 units needed about
500,000 and solved it imperfectly. Per-link plasticity beat one shared plasticity value in the image
and maze tasks [read: https://ar5iv.labs.arxiv.org/html/1804.02464].

**Backpropamine (Miconi et al. 2019).** The network outputs its own modulator M(t), which replaces
η: Hebb += M·x_i·x_j (clipped to ±1); or, "retroactive" form, an eligibility trace E +=
η·(x_i·x_j − E) and Hebb += M·E. On a cue-reward task (200 recurrent neurons, 200-step episodes,
about 15 trials per episode) only the modulated network learned; plain plastic and non-plastic
networks failed. The retroactive form was not significantly better than the simple one in language
modelling (p = 0.066). The authors call for several modulators instead of one
[read: https://ar5iv.labs.arxiv.org/html/2002.10585].

**Later work, 2023-2026.**
- Giannakakis, Khajehabdollahi and Levina (2023): a 9-parameter reward-modulated rule
  ΔW = η[R·(θ1·Xy + θ2·y + θ3·X + θ4) + (θ5·Xy + θ6·y + θ7·X + θ8)] evolved for a foraging agent
  (5,000-step lives, motor network 30 and 15 neurons, food of positive or negative value).
  About 100 generations before agents reliably chose good food. Larger differences between
  environments evolved higher learning rates; noisier rewards evolved lower ones, down to near zero;
  very frequent change also drove learning rates toward zero. In moving agents the evolved rules
  had "little discernible structure" unless a bottleneck separated senses from movement
  [read: https://ar5iv.labs.arxiv.org/html/2303.06734].
- Medvid, Valenia and Glybovets (2026): across 50,000 grown recurrent controllers on two control
  tasks, anti-Hebbian plasticity beat Hebbian (effect size 0.53 to 0.64); co-evolution chose
  anti-Hebbian in 70% of runs on one task and near-zero learning rates on the other
  [read: https://arxiv.org/abs/2604.03386].
- Ferigo et al. (2022): evolved Hebbian rules in soft voxel robots matched or beat non-Hebbian
  controllers and coped better with damage [snippet: https://arts.units.it/bitstream/11368/3036560/1/2022-TCDS-VSRsWithHebbianLearning.pdf].

### 1.2 Reward-modulated Hebbian learning with eligibility traces (three-factor rules)

**The rule.** Each link keeps a trace e_ij, set by coincident input activity and an output-side
term and decaying with time constant τ_e; the weight changes only when a global third factor M
arrives: Δw_ij = η·M·e_ij; negative M reverses the change
[read: https://www.frontiersin.org/articles/10.3389/fncir.2018.00053/full]. The usual M is reward
minus expected reward, M = R − b; if b differs from the mean reward the rule "does not function
properly"; with several tasks the average must be kept per task, since one running average
smooths their differences away [read: https://www.frontiersin.org/articles/10.3389/fncir.2015.00085/full].

**What it approximates.** Rules of this family (R-max) are derived as policy gradient on a
noisy neuron (citing Williams 1992) and are covariance rules [read: same Frontiers 2015 URL].
Legenstein et al. (2010) state their exploratory Hebbian rule "approximates gradient ascent on the
reward signal": change = η × (reward − its recent mean) × input × (output − its recent mean),
means as running averages z̄ ← 0.8·z̄ + 0.2·z. The appendix gives a derivation, not a proof, under
assumptions: zero-mean noise uncorrelated in time and across neurons, small noise, slowly changing
weights and inputs [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2917246]. Williams's REINFORCE
is the general statement that (reward − baseline) × (gradient of the log-probability of the act
taken) is an unbiased estimate of the reward gradient [memory].

**How fast, with numbers.**
- Frémaux and Gerstner: covariance rules "typically need thousands of trials"; temporal-difference
  forms can move weights correctly after one trial, but need a good state representation, which
  theory does not supply [read: https://www.frontiersin.org/articles/10.3389/fncir.2015.00085/full].
- Frémaux, Sprekeler and Gerstner (2013), spiking actor-critic: cart-pole swing-up took the median
  agent about 3,500 trials; the critic-free policy-gradient rule learned the maze "on a timescale of
  hundreds to thousands of trials", much slower than the temporal-difference version. They expect
  the place-cell approach "to fail sooner or later, as dimensionality increases"
  [read: https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1003024].
- Legenstein et al. (2010): 100 inputs, 340 neurons [calc: 34,000 links]; re-tuning after a
  perturbation of the decoder in 320 target presentations, deviation falling from 23.1 to 4.8 mm at
  50% perturbation, matching monkeys. No eligibility traces; results depend on the noise level
  (too little noise, little learning; too much, poor performance)
  [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2917246].
- Werfel, Xie and Seung (2003), exact learning curves for a linear network with N inputs and M
  outputs: at the best learning rate, error shrinks per example by about (1 − 1/N) for gradient
  descent, (1 − 1/MN) for node perturbation (noise on outputs, the REINFORCE form), (1 − 1/MN²)
  for weight perturbation. So node perturbation is M times slower than gradient descent and weight
  perturbation N times slower again; the cost is set by the number of noisy dimensions. With equal
  small learning rates all three follow the same curve. Node perturbation "can have performance
  comparable" to gradient descent "so long as the number of output units is small". In their
  figure (N = 20, M = 25) gradient descent converged in about 10² examples, node perturbation in
  about 10⁴, weight perturbation in about 10⁵ [read: https://proceedings.nips.cc/paper_files/paper/2003/file/f8b932c70d0b2e6bf071729a4fa68dfc-Paper.pdf].

**How long traces last in real brains.** Dopamine in striatum about 1 s (gone at 4 s);
noradrenaline in cortex 5 to 10 s; serotonin about 3 s; dopamine in hippocampus within about a
minute; plateau potentials about 2 s. Theory wants 200 ms to 2 s for learning acts
[read: https://www.frontiersin.org/articles/10.3389/fncir.2018.00053/full]. In discrete-time
temporal-difference learning traces beyond one step are a speed-up, not a necessity [read: same].

### 1.3 What artificial-life worlds actually run

| System | Brain per animal | Animals | Speed | Learning in life |
|---|---|---|---|---|
| Polyworld | Up to about 200 neurons, Hebbian links with inherited per-pathway rates (file 01) | Over 300 | 13 s a step on 1994 hardware (file 01) | Present; I found no published test switching it off. Yoder and Yaeger 2014 found neuromodulation "may" enhance or diminish foraging [read: https://arxiv.org/pdf/1703.10371] |
| The Bibites | Fixed inputs and outputs; hidden nodes and links added by mutation; node types include summing, multiply, linear, absolute, latch, integrator, inhibitor (file 01) | Not published | Not published | None found in devlogs [read: https://thebibites.itch.io/the-bibites/devlog/464605/the-bibites-050-modernity-and-progress] |
| Creatures 1-3 | About 1,000 neurons and 5,000 links in C1 (file 01) | Up to about 10 | Brain every 4 ticks (file 01) | Yes, reward and punishment chemistry (file 01) |
| Evolution (Keiwan) | Feed-forward, default one hidden layer of 10; weights mutated, structure set by the player | One creature type per run | | None [snippet: https://itch.io/t/433790/information-on-creature-brains] |
| JaxLife (2024) | Attention encoders plus an LSTM; size not reported | 128 agents plus 32 bots | 2¹⁶ steps on one A100 | None; weights copied with noise. Memory only in the LSTM state [read: https://arxiv.org/html/2409.00853v1] |
| "Ecological game" in Dirt (2025) | Memoryless MLP, 10k-25k parameters, bfloat16 | Over 60,000 on about 10⁶ cells | About 190 steps a second at 32,768 agents on an H100 | None [read: https://arxiv.org/html/2510.18221v2] |
| Sensorimotor Lenia (2024) | No neurons: the cellular-automaton rule is the "body and brain", found by gradient descent and diversity search | Single creatures | | Not in life [snippet: https://arxiv.org/abs/2402.10236] |
| Framsticks | Neuron types with inherited parameters | | | None by default [memory] |

[calc] for the Dirt run: 190 × 32,768 ≈ 6 million agent-steps a second on one H100 with a 10k-
parameter network, about 10¹¹ multiply-adds a second. JaxLife: agents "quickly learned to EAT
nearly constantly"; communication use rose slowly, and stayed near zero with 256 agents; behaviours
were "rudimentary" and runs short; the useful bots were hand-designed [read: JaxLife URL above].
Dirt: GPU nondeterminism meant the same seed did not repeat; several runs went extinct [read: Dirt
URL above]. Polyworld's complexity plateau and Ackley and Littman's goal decay are in file 01.

### 1.4 NEAT and HyperNEAT as the heredity

**NEAT (Stanley and Miikkulainen 2002).** Start with inputs wired straight to outputs; mutation
adds a link or splits a link with a new node; every new gene gets a global "innovation number" so
parents' genes can be lined up for crossover. Species by distance δ = c1·E/N + c2·D/N + c3·W̄
(excess genes, disjoint genes, mean weight difference); c1 = c2 = 1.0, c3 = 0.4, threshold 3.0
(population 1,000 task: c3 = 3.0, threshold 4.0). Population 150. A species whose best did not
improve in 15 generations stopped breeding; if the whole population stalled for 20 generations
only the top two species bred. Weight mutation in 80% of genomes; add-node 0.03, add-link 0.05
(0.3 in the large population); interspecies mating 0.001. XOR: 100 runs, average 32 generations
(4,755 networks, s.d. 2,553), worst 13,459, no failures, 2.35 hidden nodes on average. Double pole
with velocities: 3,600 evaluations against 307,200 for evolutionary programming. Without
velocities: 33,184 against 169,466 (ESP) and 840,000 (cellular encoding). Ablations on the easier
task: fixed topology 30,239 evaluations with 80% failures; no speciation 25,600 with 25% failures;
random initial structure 23,033 with 5%; no crossover 5,557; full 3,600 with none
[read: https://nn.cs.utexas.edu/downloads/papers/stanley.ec02.pdf].

**rtNEAT** replaces generations with lifetimes: when an agent's timer runs out, a poor one is
removed and replaced by a child of two good ones; it ran the game NERO
[read: https://en.wikipedia.org/wiki/Neuroevolution_of_augmenting_topologies]. NEAT's species are
selection bookkeeping, not mating limits in a world (file 08).

**Known trouble.** Learning stepping stones are deceptive under objective fitness (1.1). Plasticity
search spaces are large; Najarro and Pedersen needed hundreds of thousands of lives (1.1). Fewer,
shared rules generalise better (Pedersen; Floreano's per-neuron encoding). Body changes break
controllers and freeze body evolution (file 08, Cheney 2018).

### 1.5 The Baldwin effect measured

- **Hinton and Nowlan (1987).** 20 switches, each gene 1, 0 or "?" (left to learning, which tries
  random settings until the one good network is hit). Pure evolution never solved it; with learning
  far fewer than about 2²⁰ organisms were needed. Little selection pressure fixed the last few
  switches, since a few learning trials set them. The authors call the example "extreme and
  unrealistic" [read: https://www.cs.toronto.edu/~hinton/absps/evolution.htm]. A secondary account
  gives 50 generations and mean fitness about 11.6 against 1 without learning [snippet: search
  summary; the page it came from was not identified]. A re-run argues the original shows learning
  ability being selected rather than the Baldwin effect proper [snippet:
  https://ar5iv.labs.arxiv.org/html/1702.08411].
- **Ackley and Littman (1991):** plant skill moved from learned to inborn by about 3 million steps;
  inborn evasion shielded the goal genes, which decayed (file 01).
- **Fernando et al. (2018).** Evolve initial weights and settings; learn in life by gradient; keep
  only the initial values (Baldwinian) or the learned ones (Lamarckian). Population 500 in the
  control tasks. Lamarckian won when the target speed varied, Baldwinian won when direction
  alternated (Lamarckian got stuck going backward only). Baldwinian runs evolved high learning
  rates (0.005-0.01), Lamarckian runs about 0.00001: when facts are fixed, evolution turns learning
  down. Hinton-Nowlan style masks did not help. Few runs (five in one comparison)
  [read: https://ar5iv.labs.arxiv.org/html/1806.07917].
- **Gupta et al. (2021), DERL.** Population 576, about 4,000 bodies per run, each trained for 5
  million steps by reinforcement learning; 1,152 CPUs, under 16 hours. "within only 10 generations,
  average learning time is cut in half", with no selection for learning speed; an 8th-generation
  agent reached about twice the first's final reward and matched its final score in about a fifth
  of the time. Bodies evolved in varied terrain learned new tasks better, especially with only a
  fifth of the training [read: https://ar5iv.labs.arxiv.org/html/2102.02202]. [calc]: about 2 × 10¹⁰
  lifetime steps per run.
- **The review's caveats:** when facts stay fixed, the population ends up born knowing; the genome
  may grow large and less evolvable, and the result may fail when the world changes
  [read: https://arxiv.org/pdf/1703.10371]. Giannakakis (1.2) shows the other side: noise and very
  frequent change drive evolved learning rates to zero.

---

## Part 2. Learning classifier systems

### 2.1 Holland's systems

CS-1 (Holland and Reitman 1978): binary input, rules over {0, 1, #} where # matches either; rules
post actions and internal messages; reward shared back over all rules active since the last
reward; a genetic algorithm every ten rewards, run separately inside each of the two action groups
because otherwise "the GA tends to converge upon a single" rule. It solved a seven-place maze and
learned a larger one faster after it. Holland's 1980 standard system added the "bucket brigade":
rules bid for the right to act and pay their bid to the rules that set them up, so credit flows
back down chains; this dropped CS-1's pressure for accurate prediction, "perhaps the most
significant" change. The full system was complex, hard to make perform, "and interest waned"
[read: https://arxiv.org/pdf/1401.3607].

### 2.2 ZCS and XCS

**Animat and ZCS.** Wilson's ANIMAT (1985) removed the message list, grouped matching rules by act
into an action set, sensed its eight neighbouring cells in a grid and learned paths to food, but had
"nothing which preferentially reinforces the most expeditious" rules, so a steps-to-reward estimate
was added. ZCS (1994) used discounting and a tax on matching rules that did not act; rules are
created when nothing matches; results "good, but not optimal"; later shown capable of optimal
results but "particularly sensitive" to its settings [read: https://arxiv.org/pdf/1401.3607].
ZCS suffered from over-general rules under strength-based fitness
[read: https://en.wikipedia.org/wiki/Learning_classifier_system].

**XCS (Wilson 1995), the full cycle.** Each classifier holds: condition over {0,1,#}, action,
prediction p, prediction error ε, fitness F, experience, time stamp of last GA, estimated action
set size as, numerosity num (copies it stands for). Each step:
1. Match: [M] = all classifiers whose condition matches the input. If [M] holds fewer than a set
   number of distinct acts, "cover": make a rule matching the input with some positions turned to
   # (probability P#) and a missing act.
2. Prediction array: for each act a, P(a) = fitness-weighted mean of p over the members of [M]
   advocating a [read: https://arxiv.org/pdf/1401.3607].
3. Choose: at random with probability p_exp (often 0.5) or the best P(a); the rules with that act
   form [A].
4. Update the previous step's action set [A]₋₁ with payoff P = r₋₁ + γ·max P(a) (Q-learning).
   For each member: exp += 1; rate r = max(β, 1/exp); p += r(P − p); ε += r(|P − p| − ε);
   as += r(|[A]| − as). Accuracy κ = 1 if ε < ε₀, else α(ε/ε₀)^(−ν); relative accuracy
   κ' = κ·num / Σ(κ·num); F += β(κ' − F).
5. GA in the action set if the mean time since its members last took part exceeds θGA: two
   parents by fitness, crossover with probability χ, mutation μ per position that keeps the child
   matching the current input; children start with the parents' mean p and ε and a tenth of their
   mean fitness.
6. Subsumption: a child is absorbed if a parent is experienced (> θsub), accurate (ε < ε₀) and
   more general; optionally the most general accurate rule in [A] absorbs the rest.
7. Delete when total numerosity exceeds N: roulette on vote = as·num, raised for experienced rules
   whose fitness is below δ times the mean.
[read for 4 to 7 and the defaults below: https://raw.githubusercontent.com/hosford42/xcs/master/xcs/algorithms/xcs.py]
Defaults in that library: N 200, β 0.15, α 0.1, ε₀ 0.01, ν 5, γ 0.71, θGA 35, χ 0.75, μ 0.03,
θdel 20, δ 0.1, θsub 20, P# 0.33, p_exp 0.5. Commonly quoted published values are close: β 0.2,
θGA 25, χ 0.8, μ 0.04, ε₀ 1% of the maximum reward, with N chosen per problem (hundreds to a
few thousand) [memory].

**Why it generalises.** Two equally accurate rules, one more general: the general one sits in more
action sets, so gets more GA chances, and displaces the specific one (Wilson's "generalization
hypothesis"). XCS aims at a complete map of every state, act and payoff, not only the profitable
ones [read: https://arxiv.org/pdf/1401.3607]. Butz later showed XCS can learn a class of logical
problems in polynomial time with high probability, provided the starting rules are general enough
to cover the inputs yet specific enough to give a fitness gradient [read: same].

### 2.3 Cost per decision as a function of population size [calc]

- Matching is a scan of all N rules. With the condition stored as a "care" mask and a value word,
  a rule matches when (input XOR value) AND care = 0: about 3 operations per 64 input bits. N =
  1,000 rules over 64 bits: about 3,000 operations, plus the prediction array (one multiply-add per
  matching rule).
- Updating touches only [A]₋₁ (typically tens of rules). The GA and deletion run only
  occasionally, but deletion's roulette is again a pass over N unless kept incrementally.
- Memory: 16 bytes of condition plus about 7 numbers (28 bytes at 32 bits, 14 at 16 bits) gives
  30 to 45 bytes a rule; 1,000 rules about 30 to 45 KB an animal.
- The real-valued form XCSF (2.5) stores two bounds per input and a linear weight per input, so a
  rule over 16 inputs is about 50 numbers; matching costs about 2 × 16 comparisons per rule.

### 2.4 Multi-step tasks, and where XCS fails

- "Solutions to delayed reward environments were found for simple environments (e.g. Woods2)",
  but XCS "was shown to struggle" in long-chain Woods14. Butz, Goldberg and Lanzi's gradient form
  of the prediction update let XCS find optimal predictions in Woods14 "and other environments
  when using random start states and a low minimum error" (to avoid over-general rules). Adding
  eligibility traces to XCS made things worse in some cases: the discrete conditions and the GA
  "cause traces to propagate back incorrect prediction values". Prediction updates being one step
  only makes reward spread slowly in large environments
  [read: https://gpbib.cs.ucl.ac.uk/gecco2005/docs/p1851.pdf].
- The cause in long chains: discounted payoffs far from the goal differ little from their
  neighbours, so a fixed error threshold ε₀ lets one rule cover several distances and become
  over-general; Barry and Down proposed scaling the threshold to the size of the payoff [snippet:
  https://www.cs.york.ac.uk/rts/docs/GECCO_2003/bibs/2724/27241832.htm]. Woods14 is a corridor of
  about 18 steps [memory].
- Aliasing: where two places look the same but need different acts, aliased states "can prevent
  the formation of classifiers covering preceding states" (Barry 1999, consecutive state problem)
  [snippet: https://gpbib.pmacs.upenn.edu/gecco1999/GA-336.pdf]. Lanzi and Wilson (2000) solved
  non-Markov mazes by adding an internal memory register that rules read and write
  [read: https://arxiv.org/pdf/1401.3607].
- Woods2 is described as easy for XCS, while Maze5 and Woods14 "may need special exploration
  policies or operators" [snippet: https://publications.polymtl.ca/1194/1/2013_ArminNajarpourForoushani.pdf];
  with only 800 rules on Maze5 standard XCS performance "significantly decreases" (Studley and
  Bull) [snippet: https://www.academia.edu/13332318/Using_the_XCS_Classifier_System_for_Multi_objective_Reinforcement_Learning_Problems].
  Wilson's Woods2 runs used about 800 rules and reached near the optimum of about 1.7 steps to food
  within a few thousand problems [memory].

### 2.5 Real-valued inputs and rules of what follows what

**XCSF (Wilson 2002).** Conditions are intervals per input; each rule's prediction is a linear
function of the input, fitted by a delta rule, so the population approximates a payoff surface
piecewise [memory; the 2002 date read at https://en.wikipedia.org/wiki/Learning_classifier_system].
Applied to multistep problems by Lanzi, Loiacono, Wilson and Goldberg (2005), evolving piecewise
linear payoff estimates [snippet: search summary, page not identified]. Interval rules need "a very large
number" of boxes to approximate a curved surface such as a circle
[read: https://ar5iv.arxiv.org/html/1506.04002].

**ACS and ACS2 (Stolzmann 1998; Butz).** A rule is condition, action, effect: the effect predicts
which sensed values change and to what (# means "stays the same"). Rule quality is the accuracy of
its predictions; reward is learned separately. Rules are specialised when the predicted effect
fails and generalised when they hold (the "anticipatory learning process"). ACS reproduced Seward's
1949 latent-learning rat T-maze [read: https://arxiv.org/pdf/1401.3607]. A 2026 test with
default settings (β 0.05, γ 0.95, quality threshold for "reliable" 0.9, θGA 100, μ 0.3, χ 0.8):
in Maze6 (9 x 9 grid, 8 moves, one goal), over 2,000 exploring trials plus 500 exploiting trials,
30 repeats, plain ACS2 never reached 95% of the maze's transitions known (best 85.4%), held about
415 rules (322 reliable), and took 16.0 steps to the goal exploring, 5.6 exploiting; adding replay
of stored experiences reached 95% in 239 to 1,109 trials, at 30 to 100 times the run time
[read: https://arxiv.org/html/2601.09400v1]. [calc]: 2,000 trials at about 16 steps is about 32,000
decisions.

### 2.6 Several needs, and artificial life

- Booker's GOFER (1982, 1988): a classifier system modelling an organism that builds "nontrivial
  cognitive structures" and responds to attractive and aversive stimuli [snippet:
  https://uwe-repository.worktribe.com/OutputFile/1030473].
- Donnart and Meyer (1996): a hierarchical classifier system for a "motivationally autonomous
  animat" learning reactive and planning rules [snippet:
  https://katalog.dhi-paris.fr/vufind/Record/NLM177505079/Details]. Not opened; I do not know how
  needs were combined.
- Studley and Bull used XCS for several objectives at once, citing Buridan's ass between two
  dishes [snippet: https://www.academia.edu/13332318/Using_the_XCS_Classifier_System_for_Multi_objective_Reinforcement_Learning_Problems].
- Bull studied ZCS agents in groups and argued classifier systems suit changing multi-agent
  settings better than other reinforcement learners; he also added look-ahead and learning without
  reward to ZCS [snippet: https://uwe-repository.worktribe.com/output/1100940].
- I found no LCS used inside an evolving population where rule sets or their settings are
  inherited (Baldwinian or Lamarckian). Riolo (1991) and Roberts (1993) added look-ahead and
  latent learning through linked rules [read: https://arxiv.org/pdf/1401.3607].

### 2.7 Standing of the field

LCS are "still not widely known even in machine learning communities", put down to complexity, a
rule-based style unlike most methods, and scarce software; listed weaknesses include a small body
of theory, overfitting, many run settings (mainly population size and number of iterations) and
high computing cost [read: https://en.wikipedia.org/wiki/Learning_classifier_system]. Since 2003
the strongest use has been data mining and classification (UCS, ExSTraCS) [read:
https://arxiv.org/pdf/1401.3607]. The IWLCS workshop at GECCO published yearly overviews in
2020-2022 [snippet: https://opus.bibliothek.uni-augsburg.de/opus4/frontdoor/deliver/index/docId/97478/file/97478.pdf].
I found no source that measures a decline against deep learning; that it lost ground is my
recollection [memory].

---

## (a) The smallest complete version of each

### A. Inherited network with a three-factor rule

Stored per animal:
1. Activity vectors: senses s (S numbers), hidden h (H), act outputs y (A).
2. Weights W1 (H x S) and W2 (A x H), small integers.
3. One trace per weight, e_ij.
4. A running mean of each output y_i, and a running mean reward b_k per teaching signal (per need
   if learning is per need; Frémaux and Gerstner require the baseline per task).
5. Genes, per block of links rather than per link: learning rate η, trace decay λ, the rule's
   A, B, C, D, exploration noise σ. Initial weights inherited, or random with only rules inherited.

Each decision:
1. h = f(W1·s), y = W2·h + noise ξ (node perturbation).
2. Pick the act with the largest y.
3. Traces: e_ij ← λ·e_ij + (y_i − ȳ_i)·h_j (Legenstein's form; the noise is in y_i − ȳ_i).
4. When the body's needs change: R = weighted change in needs; M = R − b; b ← b + κ(R − b).
5. W += η·M·e (clipped); optional unsupervised term η'·(A·pre·post + B·pre + C·post + D).

Cost [calc] at S = 32, H = 32, A = 12: 1,408 links; forward 1,408 multiply-adds; trace update
about 2,800 operations; weight update 1,408 multiply-adds when M ≠ 0; about 6,000 operations a
decision. Memory: weights plus traces at 2 bytes, about 5.6 KB, plus a few dozen genes.

### B. XCS (and the ACS2 variant)

Stored per animal:
1. Up to N rules, each: condition (care mask and value bits over the sense bits, or intervals),
   action, p, ε, F, exp, time stamp, as, num. For ACS2 add an effect part and a quality.
2. The previous action set and the reward that followed it.
3. Settings, which could be genes: N, β, γ, ε₀, ν, θGA, μ, χ, P#, p_exp.

Each decision:
1. Turn senses into bits (or keep reals for interval rules); build [M] by scanning N rules.
2. Cover if too few acts are represented.
3. Prediction array; choose an act (explore or exploit); form [A].
4. Update [A]₋₁ with r₋₁ + γ·max P(a): p, ε, as, then F from relative accuracy.
5. Occasionally: GA in [A], subsumption, deletion over N.
For ACS2 also: compare each rule's predicted effect with what happened; specialise or credit.

Cost [calc] at N = 1,000, 64 sense bits: about 3,000 operations to match, small update cost,
30-45 KB.

## (b) Evidence on learning within a few thousand to a few hundred thousand decisions

| Method | What was learned in life | Decisions or trials used |
|---|---|---|
| Evolved Hebbian rules, no reward (Najarro and Risi) | A working gait from random weights; recovery after damage | 30-80 steps to converge; about 50 to recover; but only after about 10⁵ or more evolved lives |
| Floreano and Urzelai | Light-switch sequence from random weights | Within one robot life (length not given in the paper I read) |
| Backpropamine | Which of 4 cues pays | About 15 trials in 200 steps, after training across many lives |
| Covariance three-factor rules | General reward learning | "Thousands of trials" (Frémaux and Gerstner); hundreds to thousands in a maze (Frémaux 2013) |
| Spiking actor-critic (temporal difference) | Cart-pole swing-up | About 3,500 trials, median |
| Exploratory Hebbian rule | Re-tuning 340 neurons after a perturbation | 320 target presentations |
| Node perturbation, theory | Linear map, N = 20, M = 25 | About 10⁴ examples, against 10² for gradient descent |
| XCS | Woods2 | Thousands of problems [memory]; long chains and aliasing fail without fixes |
| ACS2 | A model of Maze6 | Did not reach 95% in about 32,000 decisions; replay reached it in 239-1,109 trials |
| Fixed-weight networks with memory in activity (JaxLife, Dirt) | Nothing; behaviour set by genes | Not applicable |

Reading of the numbers only: the fast results (tens of steps, tens of trials) all come after long
evolution or training across lives tuned the rule to a narrow family of tasks; the general rules
need hundreds to thousands of trials per thing learned, and their speed falls with the number of
outputs being explored.

## (c) Evidence on behaviour under heredity

- Plastic networks: plasticity was kept by evolution when it paid (Soltoggio; Floreano) and was
  turned down when facts were fixed, noisy or changing too fast (Fernando; Giannakakis). Discovery
  of learning came as a jump after long stagnation (about 1,000 generations of 100), and its
  stepping stones scored lower than non-learners. Rules per neuron or merged rules evolved faster
  and generalised better than rules per link. Learned skill moved into genes (Ackley and Littman;
  DERL halved learning time in 10 generations), and inborn skill can shield goal genes from
  selection until they decay (file 01).
- Structure growth: NEAT needed speciation, crossover alignment and growth from small structure;
  without speciation 25% of runs failed, with fixed topology 80% (on its benchmark). XOR took 32
  generations of 150; harder control 33,184 evaluations.
- Rule sets: classifier systems run their own genetic algorithm inside one life; I found no work
  on inheriting their rules or settings across generations of animals, and nothing on their
  behaviour under breeding.

## (d) Open problems

1. No study found ran either architecture in an animal with several bodily needs and measured
   which needs were learned and which drowned; Frémaux and Gerstner's per-task baseline is the
   only stated requirement.
2. Plastic networks: why some evolved rules generalise to unseen bodies and others do not
   (Najarro: "not yet understood"); whether evolved learning is general or only a switch between
   evolved behaviours; catastrophic forgetting when plasticity never stops; anti-Hebbian versus
   Hebbian choice depends on the developmental structure (Medvid).
3. Three-factor rules: speed falls with the number of explored outputs (Werfel); trace length must
   match the delay between act and consequence; dependence on the noise level (Legenstein); the
   temporal-difference versions are fast but need a state representation nobody shows how to learn.
4. Classifier systems: long chains, aliased states, sensitivity to population size and settings;
   real-valued senses need many interval rules; eligibility traces made XCS worse; ACS2 models of
   even a 9 x 9 maze were incomplete after 2,000 trials without replay.
5. Lifetime learning in large alife worlds: the largest recent worlds (60,000 agents) have none;
   Polyworld has it but no published measurement that it matters.
6. Repeatability: GPU worlds did not repeat from the same seed (Dirt).
