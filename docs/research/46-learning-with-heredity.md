# 46. Creatures that inherit and learn: what was passed on, what was learned, what taught it, what went wrong

Research reader's report, web only, 2 Dec 2026. Question: in systems that were actually run where creatures
both inherit (evolve over generations) and learn during life, and ideally where the body evolves too, exactly
what was inherited, what was learned, what signal taught the learner, what emerged, and what went wrong over
long runs. Findings only; no recommendations and no design.

This note does not repeat what files 01 (section 7), 11 (sections 1.1 to 1.5) and 15 (digest and section 1)
already hold. Where those files give a number, I point to them. What is new here: the full mechanics of
Ackley and Littman (including how weak the evidence for "goal regression" is), the tested details of the
Cyber Rodent work, Kanagawa and Doya's extinction table, Strgar's account of what body evolution did to
learning, Mayley's two conditions for assimilation, Nolfi and Floreano's evidence that inherited weights are
"a predisposition to learn" and not a good start, and the biology of when learning evolves and what it costs.

**Marks.** [read: URL] means I opened the page or PDF and it says this (for PDFs I extracted the text and read
the passage). [snippet: URL] means I saw it only in a search summary. [memory] means recalled, not checked
this session. [calc] is my own arithmetic from stated figures.

**Could not open or only partly opened:**
- Stephens 1991 (full text); Kerr and Feldman 2003 (no abstract surfaced); Todd and Miller 1991 (only
  citations); Nolfi, Elman and Parisi 1994 original (read Nolfi and Floreano's chapter that describes it);
  Sasaki and Tokoro 1999 (abstract summaries only); Mery and Kawecki 2003 and 2005 (abstract summaries only);
  Dunlap and Stephens 2009 (abstract only).
- Elfwing, Uchibe and Doya 2008, Adaptive Behavior (only a summary; I read their PhD thesis's own summary
  chapter of Papers III to V, not the full papers); Uchibe and Doya 2008, Neural Networks (summary only);
  the Cambridge chapter "Evolution of rewards and learning mechanisms in Cyber Rodents" (paywall).
- Pontes et al. 2020, American Naturalist (file too large for the fetch tool); a 2024 neural-network model of
  learning in changing environments on PMC (bot wall); the Southampton ALife 8 paper on Baldwin and stability
  (HTTP 403); Watson and Wiles on "the rise and fall of plasticity" (summary only).
- Evolution Gym: I read the paper text but not its appendix tables in full.
- No later paper re-running or fixing Ackley and Littman's shielding result turned up in two searches.

---

## Part 1. Ackley and Littman (1991, printed in Artificial Life II, 1992)

Source: the chapter's PDF [read: https://Www.Gwern.net/doc/reinforcement-learning/meta-learning/1992-ackley.pdf].
Everything in this part is from it unless marked.

### 1.1 What was built

**Inherited.** A genetic code, a string of bits, "unchanged by learning". Two parts. (1) Initial weights of an
"action network" that maps senses to a move. (2) All the weights of an "evaluation network" that maps senses to
one number, "the goodness of the current situation". The evaluation weights never change in life. The authors
say the "primary novel contribution" is "the inheritable evaluation function that converts long-time-scale
feedback (lifetime-to-lifetime natural selection) into short-time-scale feedback (moment-to-moment
reinforcement signals)".

**Learned.** Only the action network, by a reinforcement rule called CRBP (complementary reinforcement
back-propagation). Both networks are single layer "to limit the computational costs".

**Teaching signal.** At each step the reinforcement is the change in the evaluation: R(t) = E(t) - E(t-1),
where E is the inherited evaluation of the current senses. Positive: make the move just taken more probable
for that input. Negative: push the output toward its complement, "the desired output on negative reinforcement
is the complement of the generated output", which the authors call "fundamentally heuristic". A short loop
repeats the update until a fresh random draw agrees (positive) or differs (negative): "a simple form of mental
rehearsal". No death or birth signal reaches the learner.

**Birth.** Copy the parent's code; if another agent is within a set distance, cross over with the nearest one
(two random cut points); if none, asexual. Then flip random bits with low probability. Learning gains are
discarded.

**Size.** In the long run the genome was 336 bits: 84 weights at 4 bits each, "redundantly encoded". The
authors note the code space for strategy "L" (random inherited evaluation plus learning, which has the
evaluation net in the code) is "thirty orders of magnitude larger" than for evolution without an evaluation
net.

**World (AL).** 100 by 100 cells with plants, trees, walls, and non-learning carnivores. Agents reproduce when
they have enough energy and die on low energy or health; carnivores are created at intervals in random empty
cells; plants and trees are reseeded if they fall "perilously low"; agents get "no such safety nets". Birth and
death rates are outputs, not settings. "Most initial agent populations die out quite quickly."

### 1.2 The comparison

100 random starting populations per strategy, run to 1 million steps: ERL (both), L (learning, no evolution:
random inherited evaluation nets, never bred), E (evolution only), F (fixed random action nets), and B
(Brownian wanderers).
- No more than 18% of all populations reached 10,000 steps; only 1.8% reached 1 million.
- For about the first half million steps the two strategies with learning (ERL, L) beat the two without (E, F).
  E and F "did poorly compared to the 'brainless' B agents".
- After about half a million steps ERL pulled ahead of L and produced seven populations that reached 1
  million steps.
- The authors' reasons: evolution alone either loses the whole population before it can evolve, or a single
  survivor becomes everyone's ancestor, leaving "little diversity". And "it is easier to generate a good
  evaluation function than a good action function": the action net has two output units, the evaluation one;
  one inherited weight saying energy is good "can have the effect of specifying the eight action weights
  involved in response to plants". Their phrase: "it can be much easier to specify goals than implementations
  ... assuming ... a search and learning process adequate to fill in the details".

### 1.3 The long run

One of the seven populations was reset to its seed and run without a limit. It reached almost 9 million steps
(about a week of computing). On average about 40 agents alive, each living about 4,000 steps, almost 100,000
births in all, "slightly over 4 megabytes" of genetic data. The last agent, of generation 3,216, died. There
were periods of very large populations and "dangerous agent population crashes".

How they read it. They borrowed the molecular biologists' idea of functional constraint: a gene site that is
rarely changed over generations is under selection; a site that changes as fast as non-coding bits is not. In
that run:
- Non-coding bits drifted much faster than plant-related genes, so plant genes were constrained.
- Split at 600,000 steps: before it, the plant-related evaluation genes changed little ("learning is very
  important to survival"); after it, the genes for the initial action toward plants were the conserved ones
  ("inherited behaviors are more significant").
- Using fitness models the authors wrote for four gene groups (plant evaluation, plant action, carnivore
  evaluation, carnivore action), plant action fitness rose steadily until by about 3 million steps "what once
  had to be acquired, was now inherited". This is their Baldwin-effect reading.
- Carnivore evaluation fitness started low, rose, levelled, then "suddenly plummets and even goes negative".
  "For more than a million time steps, agents actually liked the sight of carnivores." Meanwhile carnivore
  action fitness was high and rising: "The well-adapted action network apparently shielded the maladapted
  learning network from the fitness function." They call this shielding.

### 1.4 What the evidence for goal regression actually is

The authors are careful and the project's earlier notes (01, section 7; 11, section 1.5) are right to cite
them, but three points are easy to lose:
- The fitness models are "only hypothetical": "Lacking a closed form solution, only AL itself can model
  fitness exactly." The Baldwin reading and the shielding reading both rest on those models plus gene-change
  rates, in one population.
- The Baldwin effect and shielding were not seen on the same genes. "Our data does not make a strong case for
  the Baldwin Effect at work in the carnivore-related genes." Goal regression is defined as what the
  combination "would be [a] likely consequence" of: "it is easy to foresee the possibility". So goal regression
  is a prediction from a mechanism, not a measured event in AL.
- The link from shielding to extinction is stated as "distinctly possible" and as appearing "to account for the
  long-term instability". They add other causes: predator-prey swings; when carnivores become rare the flat
  region of fitness grows, then when carnivores rebound the agents risk "disastrous 'population implosions'".
  They also say that without some innate avoidance of carnivores at the start "the entire population dies out
  quickly" in other successful runs: an inborn skill had to be there before learning could help at all.

The mechanism they state: when an inherited skill works, "learning the skill confers little advantage";
mutations in the learning genes for it "can accumulate without affecting fitness"; if the skill arose through
the Baldwin effect, the shielding falls most on the very learning genes that produced it. "Goals can arise
whose achievement would actually aggravate the problem, but they can be shielded from a fitness penalty
because the inherited ability tends to avoid situations in which the possibility of achieving the goals can be
discovered." They add that for a problem that does not shrink when you handle it (an ice age) "opportunities
for unlearning are hard to avoid", so the penalty arrives faster. They also argue that plasticity is not
removed, only redirected: the evaluation network and the learning rule remain; a drifted goal gets replaced
by some other one. And they note the shielded genes "might happen upon goals even better" (an agriculture
thought experiment).

### 1.5 What it does not show

One long run, one population, one world, single-layer nets, 84 weights, no body evolution, no needs beyond
energy and health. No replication of the shielding result found. No test of any remedy. The comparison with
the E strategy is confounded by the safety nets for plants and carnivores, and by random starting nets that
mostly die at once.

### 1.6 A related claim in a later thesis

Elfwing's thesis, discussing Baldwin and Lamarck, says Ackley and Littman "(1991) showed that Lamarckian
evolution is more effective in a stationary environment, while Sasaki and Tokoro (1997) showed that Darwinian
evolution outperforms Lamarckian evolution in a non-stationary environment or when different individuals
encounter different learning experiences" [read: Elfwing thesis, p. 38,
https://neuro.bstu.by/ai/To-dom/My_research/Papers-2.0/RNN-Gridworld/Hebbian/urn_nbn_se_kth_diva-4515-2__fulltext.pdf].
This is a citation; the Ackley paper I read does not contain a Lamarckian comparison, so the reference is
probably to their other 1991 paper (Littman and Ackley, "Adaptation in constant utility nonstationary
environments", listed in Singh's references) which I did not open.

---

## Part 2. Evolved values and rewards with a lifetime learner

### 2.1 Singh, Lewis, Barto and Sorg (2010): a search, not a population

[read: https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf]. File 15 gives the main numbers. New
points:
- The "evolution" is an outer search over a space of reward functions; each candidate is scored by running a
  full learning life in each of 200 sampled environments. There is no population that breeds and no heredity
  of a policy. What is "inherited" is only the reward function; what is learned is a Q-function (Boxes) or a
  model plus planning (foraging).
- Boxes world: 6 by 6 grid, two of four corners hold boxes, so six possible environments. Life 10,000 steps
  (constant condition) or 20,000 with food only appearing in the second half (step condition). The fitness
  reward cannot see anything to do in the first half; the best searched reward pays a small amount for the
  half-open state of a box, so the agent learns the layout "playing" before food exists. The best reward in
  the step condition: satiated 0.5 with both boxes open, 0.3 with one open, hungry with one box half-open
  -0.01, otherwise hungry -0.05. They note other rewards kept boxes open more often but at the cost of not
  eating, "a fine balance".
- Foraging world (non-Markov, food location unseen): the fitness reward "gets stuck" because the planner's model
  assumes it sees the world; the searched reward adds an inverse-recency term that makes the agent re-visit
  least recently done acts, which gives "systematic and persistent exploration".
- The authors state a function of reward: "intrinsic rewards ... compensate for agent limitations, such as the
  short agent lifetimes in Experiment 1 or the non-Markovian nature of the environments in Experiment 2."
- Division of labour they state: learning exploits regularities within one life; the reward search exploits
  regularities across environments and across agents, especially the "internal environment" that stays
  similar between individuals.
- Not shown: inheritance with mutation and recombination, a body, several lives in a continuing world, any
  long run in which the reward could drift. The authors do not test what happens when the environment
  distribution changes after the reward is found.

### 2.2 Niekum, Barto and Spector (2010): genetic programming on the reward

[snippet: https://gpbib.cs.ucl.ac.uk/gp-html/Niekum_2010_ieeeTAMD.html]. Genetic programming searched for a
shaping term added to the usual Q-learning reward in a hungry-thirsty 6 by 6 world with food and water in two
of four corners (12 variants). The annotation says the gain was statistically significant but "slight in
static case", larger in changing environments and for short-lived agents. Not seen: sizes, the programs that
evolved. [memory] The paper names three conditions where reward search helps most: varied environment
distributions, non-stationary environments, short lifetimes (the AAAI summary also says this
[snippet: https://ojs.aaai.org/index.php/AAAI/article/view/7772]).

### 2.3 Elfwing, Uchibe and Doya (Cyber Rodent): meta-parameters and shaping rewards

Source for what follows: Elfwing's PhD thesis, its own summary of Papers II to V
[read: https://neuro.bstu.by/ai/To-dom/My_research/Papers-2.0/RNN-Gridworld/Hebbian/urn_nbn_se_kth_diva-4515-2__fulltext.pdf],
which says the full papers hold the experiments. I did not read the tables.

**Built.** A few real Cyber Rodent robots, each holding a subpopulation of virtual agents that take turns
("time-sharing"). Selection is implicit: an agent reproduces only by mating with an agent in another robot, and
the chance that it reproduces depends on its energy level at the mating. No fitness number is passed around.

**Paper III (learning ability for survival).**
- Inherited: the weights of a top-layer network that picks among learning modules (battery capture, mating),
  plus meta-parameters that modulate the learner (learning rate, exploration temperature, trace decay lambda,
  discount) and parameters of potential-based shaping rewards.
- Learned in life: the policy inside each module, by Sarsa(lambda) with tile coding.
- Signal: the module's own reward plus the inherited shaping reward.
- Emerged: the exploration parameter "quickly evolves to become 0", so action selection is greedy "for both
  learning modules". Across all 20 simulation runs, the number of matings in the last generation (taken as a
  measure of how good the shaping rewards were) correlated "highly significantly" with trace decay: agents that
  mated more had smaller lambda, read as better shaping rewards reducing the need to push reward back to
  earlier states. Evolution with implicit selection had "similar evolutionary performance" to standard
  centralized selection, with higher initial performance.
- Hardware: the best simulation solution moved to two real robots; learning of mating and foraging performed
  similarly to simulation. Mating learning had earlier failed with Q-learning and radial-basis function
  approximation; it worked after changing to Sarsa and finer tile coding, which the author calls "hindsight"
  that "the design of meta-properties in reinforcement learning is difficult from an engineering perspective".
- Stated open problems: how to keep the robots' batteries up for long runs, and the time for evolution plus
  learning. Paper II ran 40 generations in simulation, then about 10 more on hardware.

**Paper IV (shaping rewards plus meta-parameters).** On the mountain-car task the best solution improved
initial performance by "a factor larger than 10" and speed of convergence to robust policies by "a factor
larger than 60". On the robot foraging task, rewards evolved in simulation transferred to hardware with no
significant difference in learning performance. Again the exploration parameter went greedy early and the
evolved trace decay was small.

**What this does not show.** The thesis summary gives no population sizes or run lengths for Paper III in
the part I read; the inherited things are tuning knobs and shaping terms for hand-chosen basic behaviours,
not the needs or the body. The tasks were two (mating, foraging).

### 2.4 Uchibe and Doya (2008) and Schembri, Mirolli and Baldassarre (2007)

Uchibe and Doya let the Cyber Rodents find intrinsic reward functions by embodied evolution combined with
constrained policy-gradient learning: extrinsic reward as a constraint, intrinsic reward as the objective
[snippet: https://unpaywall.org/10.1016%2Fj.neunet.2008.09.013]. No numbers seen. Schembri and colleagues used
evolutionary robotics to discover "salient events" for a hierarchical intrinsically motivated learner, and a
sister paper reports that systems with both evolution and learning beat either alone
[snippet: https://istc.cnr.it/it/content/evolving-internal-reinforcers-intrinsically-motivated-reinforcement-learning-robot].
No numbers seen.

### 2.5 Kanagawa and Doya (2024): reward weights evolve, the policy never does

[read: https://arxiv.org/html/2406.15016v1]. File 15 gives the food-reward result. The rest of the paper:
- **Inherited:** only the weights of the reward: r = w_food * food eaten + c_act * w_act * |action|, plus a
  weight for poor food or poison in some conditions. Child copies parent weights plus Cauchy noise (scale
  0.02), clipped to [-10, 10].
- **Learned:** a fresh random 64-unit network policy each birth (initial weights Gaussian, std 0.1), by PPO
  (rollout 1024, 10 epochs, discount 0.999). Sensors: distance, touch, collision, angle, velocity, energy.
  Actions: continuous forces on left and right.
- **World:** 2D rigid-body physics on GPU, 480 by 360 baseline, food regrowing with a linear model, energy 1.0
  per food (0.2 poor food; poison -0.4 or -0.6, the text disagrees with itself), basal cost 0.001 per step,
  movement cost proportional to |action|.
- **Life and death:** death hazard from an energy term and a Gompertz age term; birth probability falling with
  energy; child gets 40% of the parent's energy. Start 50 agents of energy 20; population kept near 130 to
  150, cap 200. About 1.02 x 10^7 steps, 300 to 400 generations, 10 to 12 hours on one A100, five seeds.
- **Extinction as a gate.** Ten seeds each at five metabolic settings, to about 10^6 steps: extinction 90% at
  (basal 0.002, move 2e-5), 30% at (0.0015, 2e-5), 100% at (0.001, 4e-5), 50% at (0.001, 3e-5), 0% at (0.001,
  2e-5), the setting used. So a small change in cost took the same code from none to all populations dying.
- **Emerged:** food weight positive in all five runs (most above 4). Action weight split into two modes (two
  seeds mostly positive, three slightly negative); the authors guess a positive weight helps newborn
  exploration, but "speculative". Poor-food weight varied from negative to positive and did not converge.
  Poison weights were positive in most seeds despite energy loss. Food density changed the outcome: in a small
  (360 by 360) world average lifetime was 120,668 steps and food weights only slightly positive ("weak selection
  pressure"); with food concentrated at the centre (lifetime 74,318) "almost nothing evolved"; relocating the
  food centre every 1,000 foods eaten made action weights mostly negative across seeds.
- **Stated limits:** asexual, one species, no predators, no separate child and adult phases, only five seeds
  for most conditions, interpretations "not directly tested", results depend on tuned metabolism.

### 2.6 Jaderberg et al. (2019): evolved internal reward with a deep learner

[read: https://arxiv.org/html/1807.01281, first 100,000 characters]. Quake III Capture the Flag; 30 agents
trained in parallel (1,920 game processes); population-based training evolves each agent's internal reward
(a learned lookup table over 13 game-point events) and its hyperparameters (learning rate, slow-recurrent
timescale, KL weight, entropy cost). Rule: if estimated win rate against a sampled peer is under 70%, copy
that peer's policy, reward and settings, then perturb (plus or minus 20% with 5% probability). Win or loss alone
gave no learning. Self-play with default point reward "plateaued well below" the full agent; replacing
self-play by the population on that fixed reward lifted a fetch score from 9 to 14 flags; the full agent (with
internal reward learned and a two-timescale recurrent core) beat strong humans, and without the temporal
hierarchy scored 23 against 37 flags. Reward weights drifted: early, the enemy flag pickup was weighted heavily;
later tagging and penalties for enemy captures roughly doubled. Limits stated: "maintaining diversity" is hard
and PBT is "greedy". There is no clean "internal reward without evolution" ablation in what I read. Here the
policy is copied between agents (Lamarckian), not reborn from scratch, and the world is a game with a win
signal, not survival with needs.

### 2.7 Other items found, thinly

- Abrantes, Abrantes and Oliehoek (2020) argue that in nature evolution slowly aligns the internal reward with
  fitness but that the world, and so the alignment, keeps shifting: "there is no clear fixed point" for the
  reward to converge to. Their EvER method does not evolve the reward; it defines it as expected gene count and
  lets RL (E-VDN) learn against it. In a small grid with five genomes they saw four "eras" (attack
  everyone, reproduce, kin recognition, old agents sacrificed and eaten) and CMA-ES families "consistently
  driven quickly to extinction" by the learned families [read: https://arxiv.org/pdf/2004.00048].
- Muszynski, Hofmann and Wang (2021) searched evolutionarily over reward signals in Pong and report agents
  learning "winning, losing and cooperating" goals without a given reward; abstract only
  [read, abstract: https://arxiv.org/abs/2105.08187].
- A 2025 JMLR paper (RULE) is said to let agents update their own reward during continuous learning
  [snippet: http://jmlr.org/papers/volume26/24-0847/24-0847.pdf]; "Lifelong Evolution of Swarms" reports that
  the population keeps old-task knowledge but the best individual forgets earlier tasks catastrophically
  unless a regulariser is added [read, abstract: https://arxiv.org/abs/2503.17763].
- Snel and Hayes (2008) on valence systems in an unstable environment, and Damoulas and colleagues (2005) on
  valency, exist; the latter is summarised as showing "the necessity of valency and of both learning and
  evolution as complementary processes" [snippet: https://www.tim-taylor.com/paper-details/damoulas2005valency.html].
  I could not read the results of either.

---

## Part 3. Body evolution with a lifetime learner

### 3.1 DERL (Gupta et al. 2021): body inherited, controller always reborn

[read: https://arxiv.org/pdf/2102.02202]. File 11 section 1.5 has the headline numbers. Added points:
- Tournament evolution: population P = 576; each step picks 4 at random, the best becomes parent, a mutated
  child is trained, and "the oldest member of the population is removed", not the least fit. 288 workers of 4
  CPUs (1,152 CPUs). The authors say about 10 generations on average, 4,000 bodies, 5 million learning steps
  per body, under 16 hours.
- "The child starts lifetime learning with a randomly initialized controller, so that only morphological
  information is inherited." They call tabula rasa RL "extremely sample inefficient".
- Fitness is the average reward over about the last 100,000 of 5 million learning steps. There is no pressure
  for fast learning, yet "within only 10 generations, average learning time is cut in half" among the top 100;
  the 8th-generation agent in the flat-terrain run beat the first by a factor of 2 at the end and reached the
  first one's final score in a fifth of the time.
- The authors' mechanism: evolved bodies are more passively stable and cheaper to move (cost of work), which
  eases learning. They also say that bodies evolved in harder terrain learn new tasks faster ("morphological
  intelligence").
- Not shown: any value or need evolving, learned knowledge passing on, a world that changes after the bodies
  settle, or anything beyond a handful of fixed tasks (locomotion, box pushing).

### 3.2 Strgar, Matthews, Hummer and Kriegman (2024): differentiable bodies

[read: https://arxiv.org/html/2405.14712v2].
- **Inherited:** body only (a mask over a 13 by 22 triangular lattice and an active or passive flag per spring;
  up to 453 springs, 168 masses). "Synaptic weights are not inherited; every offspring relearns from random
  initialization."
- **Learned:** a one-hidden-layer (32 units) network that sets spring rest lengths, from 10 phase-shifted
  oscillators and four proprioceptive signals per mass, trained by gradient descent through a differentiable
  simulator for 35 iterations of 4 seconds each. The signal is the negative forward displacement of the centre
  of mass.
- **Scale:** population 10,000, one mutated child each, 1,000 generations, about 10 million designs per run;
  ten runs.
- **Emerged:** the gap between a robot's score before and after learning widened over generations ("increasingly
  differentiable" bodies), while the mean score before learning did not rise appreciably, so evolution was
  choosing bodies that were easier to learn, not bodies that moved better at birth. Mean spring count fell
  from 176.2 to 63.3 and the active fraction rose from 0.49 to 0.72 (generation 1 to 1,000). Crossover
  (two trials) gave slower gains.
- **Went wrong or limited:** "leaning towers" (tall, unstable bodies that fall forward) became a frequent local
  optimum and pushed sizes down; some robots resisted learning; gradients over long simulations hit memory
  and instability limits; the encoding is direct and scales poorly; the environment is static and simple. The
  authors state that because weights are not inherited "there is no Baldwinian effect" in this setup, even
  though the body adapts to the learner. The physical prototype was actuated open-loop by hand and moved 0.8
  body lengths over five cycles against 0.6 in simulation.

### 3.3 Lamarck's Revenge (2023): inheriting what was learned

[read: https://ar5iv.labs.arxiv.org/html/2309.13099]. Modular robots; both body (a CPPN) and controller (a 440
by 14 array of oscillator weights) are inherited, and in the Lamarckian arm the weights tuned in the newborn's
life (reversible differential evolution, 280 trial runs per robot) are written back into the genotype. Task:
visit targets in a 10 by 10 m arena, 40-second runs. Population 50, 25 offspring, 30 generations, 20 repeats
per system, about 434,000 fitness evaluations. Lamarckian final fitness about 25% higher; it reached the
Darwinian final level near generation 14. Lamarckian newborns scored higher before learning. Morphological
diversity fell faster in the Lamarckian system; the authors say this "could also mean reduced exploration"
and did not test it. Limits they state: small populations, simulation only, one static environment, and
"inheriting learned traits might over-fit when conditions change"; the mapping works only for modular robots
whose controller can be derived from the body.

### 3.4 Kriegman, Cheney and Bongard (2018): development as the learner

[read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6141532/]. Soft voxel robots (4 by 4 by 3), 30 runs per
treatment, 10,000 generations, population 30. "Evo" fixes body and controller (24 body plus 48 control
numbers); "Evo-Devo" gives every number a start and an end value that it moves between linearly over a
10-second life (48 plus 96 numbers), with the direction and rate fixed by the genome. Evo robots typically
moved about 1 body length per second; Evo-Devo over 5. A fast rolling design was found in 25 of 30 Evo-Devo
runs (83%) against 6 of 30 Evo runs (20%). Taking development away from the evolved Evo-Devo robots kept them
about five times faster than Evo robots, so development helped the search and did not itself cause the speed.
Main finding, "differential canalization": body development shrank to a narrow window while controller
development stayed variable, and Evo-Devo bodies tolerated random control mutations while Evo robots usually
stopped working after the first. The authors conclude "not all useful plastic traits get genetically
assimilated", only those that make the animal robust to changes elsewhere. Limits: open-loop development with
no sensing, no cost of plasticity modelled, one short flat-terrain task; five of thirty Evo-Devo runs stuck in
local optima.

### 3.5 Evolution Gym (2021; authors [memory]: Bhatia and colleagues)

[read: https://arxiv.org/pdf/2201.09863 and the abstract]. A benchmark of more than 30 tasks for evolving soft
robot body and controller together on a grid of voxel types; the baseline co-design algorithms pair a
population search with a reinforcement learner (PPO) per design; population 25 in the settings table. Designs
from scratch "often resembled existing natural creatures" and beat hand-designed robots in easier tasks, but
"all tested algorithms fail to find robots that succeed in our hardest environments". Per-design learning takes
"several hours to twenty hours" of compute per run. Not shown: any inherited learned weight, any change of world,
any need.

---

## Part 4. What inherited weights turn out to be, and when learning needs a signal

### 4.1 Nolfi, Elman and Parisi: a different task taught inside life

Described in [read: Nolfi and Floreano, "Learning and Evolution", chapter PDF,
https://neuro.bstu.by/ai/Win-old/Conf-4/Icnnai-2008/Submission/Survey/nolfi.learning.pdf] (I read their
account of the original paper, not the original).
- Animats on a grid: a small network sees the angle and distance of the nearest food and the planned action,
  outputs the next planned action and a guess of the next sensory state. Fitness: food eaten. Learning: only
  the guess is trained by back-propagation, with the teacher being the next real sensor reading, free from the
  world. Population 100, top 20 breed with 5 copies each, mutation of 5 weights per child, learning gains
  discarded, 10 repeats.
- The animats that learned to predict also became better at finding food, and learning populations "displayed
  faster and higher fitness values across generations", significant from about generation 25. Learning here is
  directed (not random), so the Hinton and Nowlan story does not explain it; the authors' explanation is a
  "dynamic correlation" between what learning improves and what selection rewards.
- A second case: a Khepera robot in an arena whose walls are dark or bright (bright walls reflect six times
  more light), so the right way to explore differs and the robot does not know which. The robot network has a
  "teaching network" whose weights are inherited and fixed and whose outputs are the teaching input for the
  motor network (auto-teaching, from Nolfi and Parisi 1993 to 1997). The sensory stimuli differ between wall
  colours (mean sensor activation 0.11 dark against 0.24 bright), so the same inherited teaching network gives
  different teaching in each room.
- The result they stress: before any learning, the evolved learners performed worse than evolved non-learners;
  after learning they did better. Started from random weights, the learners "remain constantly low". Their
  summary: the genes carry "not a predisposition to behave efficiently but a predisposition to learn to behave
  efficiently".
- Costs they list: poorer behaviour while learning, and the "cost of learning can be reduced by increasing the
  correlation between" learning and selection (Mayley). Under changing conditions they report the same
  synapses keep changing in all of life; learned characters were adapted to the room in which learning took
  place.

File 11 already holds Floreano and Urzelai's evolved plasticity rules; they are not repeated.

### 4.2 Méndez Salinas, Weissing and Kozielska (2023): evolved learning rules against the textbook rule

[read: https://www.biorxiv.org/content/10.1101/2023.07.21.549996v1.full.pdf]. Genetically encoded small
networks estimate the chance of reward over a life of K environments; discrete generations, most runs 500,000
generations. Evolved networks, even very simple, beat the Rescorla-Wagner rule, usually passing a stage that
looks like Rescorla-Wagner before approaching the theoretically best (Bayesian) rule. Simple architectures
evolved faster and did better in the short run; network size did not predict long-run quality; in a harder
task many evolved networks did not beat Rescorla-Wagner. The reward here is given by the task; the paper is
about the learning machinery.

---

## Part 5. Baldwin effect, its cost, and brittleness

### 5.1 Mayley (1996): two conditions

[read: https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp409.pdf] (submitted draft titled "No
Pain, No Gain"). Two conditions for genetic assimilation: (1) an evolutionary cost to learning, and (2)
"neighbourhood correlation": individuals close in phenotype space must be close in genotype space.
- Costs named: energy and development cost of a more complex adaptive mechanism; a "time-wasting cost" because
  an individual spends time performing worse; an "incorrect behaviour cost" (one example is learning "the hard
  way" by falling off a cliff).
- If learning is assessed only after the life ("posthumously") there are no implicit costs, and "genetic
  assimilation does not take place". Experiments: population of 1,000 genotypes, 20 genes; later runs with a
  converged population of 100, 100 generations, a fixed penalty of 0.5 if learning was needed. With
  correlated spaces, learning plus evolution reached the optimum in fewer generations than evolution alone
  even with a cost; with the cost the population converged on the single genotype that scores best, and with
  no cost it kept individuals that reach the score by learning. With uncorrelated spaces "evolution with and
  without learning failed to find the optimum" although learning raised individual scores.
- Mayley's claim: "no grounds to assume that the inclusion of learning in an evolutionary framework will
  automatically guide evolution to the optimum". He also writes that environmental change uncovers genotype
  differences, so individuals nearer the new behaviour pay less learning cost and the population shifts
  toward it, seen as "unconverging and then reconverging" in his plots.

### 5.2 Cost of learning in animals

- Mery and Kawecki 2003: five high-learning and five low-learning fly lines; improved learning came with lower
  larval competitive ability, "a constitutive fitness cost ... paid irrespective of whether or not the learning
  ability is actually used" [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC1691529]. A later citation says
  the lines evolved within about 20 generations [snippet: same search].
- Lagasse, Moreno, Preat and Mery 2012: 8 lines selected for anaesthesia-resistant memory, 8 for long-term
  memory, each with 8 controls, 100 flies per line per generation; selection improved the chosen memory and
  reduced the other. Males selected for long-term memory died sooner (F(1,14) = 5.45, p = 0.034), those for
  anaesthesia-resistant memory lived longer; no change in fecundity, paraquat resistance or egg-to-adult
  survival; authors favour pleiotropy over hitchhiking [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3427592].
- Downing's overview says the second phase of the Baldwin effect (genetic assimilation of acquired
  characteristics) "is difficult to reconcile in systems controlled by neural networks" [read, partly: Downing, NAIS 2009,
  https://folk.idi.ntnu.no/keithd/publications/downloads/nais-baldwin2009b.pdf]. A summary of Watson and Wiles
  says networks evolving their own learning rates showed "the rise and fall of population plasticity" (full
  assimilation) [snippet: search summary, source not opened].

### 5.3 Does assimilation make populations brittle after a change?

I found no study that assimilates a skill in an evolving population of neural agents and then changes the
world to measure the damage. What exists is indirect:
- Sasaki and Tokoro (1999, 2000): networks that learn to tell food from poison; the rate at which learned
  weights are inherited was varied. Lower inheritance gave steadier behaviour in changing environments; the
  purely Darwinian population (zero inheritance) "attains the highest level of adaptation toward dynamic
  environments" [snippet: https://www.sonycsl.co.jp/publications/id21648/].
- Lamarck's Revenge says over-fitting after change is possible, untested (Part 3.3).
- Ackley and Littman show a different kind of brittleness: drifted evaluation genes that become dangerous
  when a predator population rebounds (Part 1.4).
- File 11 section 1.5 holds Fernando et al., where evolution turned learning rates down when the target was
  fixed (Lamarckian runs about 0.00001); that is the nearest measured case of learning being bred away.

---

## Part 6. When does evolution favour learning at all

### 6.1 Stephens 1991

[snippet: https://scilit.com/publications/7d28cead326d5918284edc783fad0111]. A model with two persistence
terms: how long the world stays the same within a generation and between generations. As the search summary
states it: with some change, more within-generation persistence favours learning and between-generation
persistence "has no effect"; when the environment is almost completely fixed, more change within or between
generations favours learning; the region of complete fixity where learning does not evolve is "fairly small";
learning is most useful when all alternatives to learning pay about the same. The summary's key asymmetry: the
change that favours learning can occur within or between generations, but the regularity "must occur within an
animal's lifetime". No numbers seen; I could not read the paper.

### 6.2 Kerr and Feldman 2003

I could not open it. [memory] Their model of learned versus inherited response in environments that vary in
space and time; I do not recall any figures well enough to state them. A later paper lists it with Stephens as
work on between-generation variability [snippet: https://doc.rero.ch/record/333047/files/BEHECO_27_3_842.pdf].

### 6.3 Dunlap and Stephens

- 2014, PNAS "Experimental evolution of prepared learning" [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4136563].
  Fruit flies, from a mixed wild and lab stock; 40 lines of 240 females, 10 lines per treatment; four
  treatments of the reliability of two cues (colour, odour) as predictors of a bad substrate (quinine):
  (1.0, 1.0), (1.0, 0.5), (0.5, 1.0), (0.5, 0.5); 40 generations; each generation 3 hours of experience
  paired with a cue then 5 hours of consequence; only eggs from the unpaired substrate reared. Learning of
  each cue tracked its reliability over time (odour: time by reliability interaction F(1,36) = 4.421, P =
  0.042; colour: F = 4.378, P = 0.043). Final assay: odour learning rose with odour reliability (F about 7.9,
  P = 0.008); colour learning higher when colour was reliable (F = 4.189, P = 0.048); the colour by odour
  interaction was not significant (P = 0.072). Stated limits: one aversive chemical, two cue pairs,
  reliabilities imposed artificially, preexisting odour sensitivity may confound. The paper gives no
  numeric cost of learning. A comment letter argued sensitivity to a stimulus domain alone is not prepared
  learning [snippet: https://sciencedaily.com/releases/2014/08/140804123402.htm and the search summary].
- 2009 (Proc R Soc B): described as testing "the effects of the reliability of experience and the fixity of
  the best action upon the evolution of learning and non-learning across 30 generations" in the
  author's dissertation [snippet: https://conservancy.umn.edu/items/e7c406e4-7b0d-48d2-8923-ef84887168a3].
  Results not read.

### 6.4 Learning against time in simulations

- Singh and others' optimal reward results (Part 2.1) and Niekum's (Part 2.2) both report the reward search
  paying more when lives are short, environments vary across births, or non-stationarity is present.
- Kanagawa and Doya (Part 2.5): a small world with plenty of food weakened selection, so reward weights barely
  evolved; a world where food relocates produced negative action weights.
- Nolfi and Floreano (Part 4.1): learning is described as what "allows an individual to adapt to environmental
  modifications that are unpredictable at the generational level", with the dark and bright wall robots as the
  demonstration.

---

## Part 7. One table: inherited, learned, teacher, emerged, trouble

| System | Inherited | Learned in life | What taught it | Emerged | Trouble |
|---|---|---|---|---|---|
| Ackley and Littman 1991 [read] | Action-net start weights and a fixed evaluation net, 336 bits | Action net, CRBP | Change in the inherited evaluation each step | Learning kept populations alive first half million steps; plants from learned to inborn by about 3M steps | 1.8% of starts survived 1M steps; one run died near 9M; carnivores liked for over 1M steps (shielding), cause of death only "possible" |
| Nolfi, Elman, Parisi 1994; Nolfi and Parisi 1997 [read, secondhand] | Start weights, teaching-net weights | Motor or prediction net by back-propagation | Real next sensor reading, or the inherited teaching net's output | Learners worse at birth, better after learning; weights are a "predisposition to learn" | Worse behaviour during learning; random-start learners stay poor |
| Elfwing et al. [read, thesis summary] | Module selector, meta-parameters, shaping rewards | Policy in each module, Sarsa(lambda) | Module reward plus inherited shaping reward | Exploration parameter evolved to 0 early; small trace decay with good shaping | Design of meta-properties "difficult"; battery and time limits on hardware |
| Singh et al. 2010 [read] | A reward function (searched, no breeding) | Q-function or model | Searched reward | "Play" with boxes; recency-seeking exploration | Not a population; no drift test |
| Kanagawa and Doya 2024 [read] | Reward weights only | Whole policy, fresh each birth, PPO | Inherited weighted reward | Food reward settled; minor rewards wandered; poison valued positively in most seeds | 0% to 100% extinction by small cost changes; easy worlds stopped evolution |
| Jaderberg 2019 [read] | Policy, reward table, hyperparameters (copied between agents) | Policy, deep RL | Internal reward over 13 game events | Reward weights shifted over training; human-beating play | Diversity "difficult", greedy meta-optimisation |
| DERL 2021 [read] | Body | Controller from scratch, PPO | Environment reward | Learning time halved in about 10 generations; stability and energy efficiency | Fixed tasks; no inherited learning |
| Strgar et al. 2024 [read] | Body | Controller, gradient descent, 35 iterations | Displacement loss | Bodies that are easier to learn | Leaning towers; no Baldwin effect by design |
| Lamarck's Revenge 2023 [read] | Body and controller weights (learned weights written back) | Oscillator weights, 280 trials | Fitness test | About 25% higher fitness and half the time | Faster diversity loss; static world |
| Kriegman et al. 2018 [read] | Body and controller start and end values | Linear development over life | None (ballistic) | Bodies canalized; controllers variable | 5 of 30 Evo-Devo runs stuck |
| Mayley 1996 [read] | 20-gene strings | Local search over unfixed genes | Fitness | Assimilation only with a learning cost and neighbourhood correlation | Uncorrelated spaces: no optimum |

---

## Part 8. Three short lists

### (a) What recurs in the systems that kept both learning and heredity alive

1. The thing passed on is a starting point or a criterion, never the finished policy. ERL passes start weights
   and a value net; Kanagawa and Doya pass reward weights and let every newborn learn its policy from random
   weights; DERL and Strgar pass bodies and relearn the controller each time; Nolfi's learners inherit "a
   predisposition to learn"; Elfwing passes meta-parameters and shaping terms; Jaderberg passes a reward
   table and settings (and copies policies).
2. The teacher is cheap, local and runs every step: the change in an inherited evaluation (Ackley), a
   weighted energy or food count (Kanagawa), a shaping term as a difference of potentials (Elfwing), the
   next sensor reading (Nolfi), a game-point table (Jaderberg). Selection speaks only through birth and death.
3. Selection scored the animal after learning, not at birth. In DERL and Strgar that alone produced bodies that
   are easier to learn, with no pressure for speed. Nolfi's learners scored worse before learning and better
   after.
4. Learning mattered most where the world varies between births but is steady inside one life: boxes fixed in
   a life but varying across environments (Singh), wall colour (Nolfi), cue reliability (Dunlap and Stephens).
5. In the persistent worlds something outside the learner kept it alive early: Ackley's agents needed some
   innate avoidance of carnivores or "the entire population dies out quickly"; Kanagawa and Doya needed
   metabolic settings that gave 0% extinction.
6. Inherited learned weights (Lamarckian) sped up search in static worlds (Lamarck's Revenge, about 25%
   higher fitness in half the time; Elfwing's thesis for hierarchical tasks).

### (b) Recurring failures

1. Populations die out: 98.2% of ERL starts within 1 million steps; one successful run at 9 million; 30% to
   100% extinction in Kanagawa and Doya for small cost shifts. Easy worlds can instead stop evolution
   (centre-food case, lifetime 74,318, "almost nothing evolved").
2. Inherited values that stop being tested drift: ERL's carnivore-liking agents for over 1 million steps,
   attributed by the authors to shielding by an inborn skill. Minor reward weights in Kanagawa and Doya never
   converged and poison came out positive.
3. Exploration gets bred away: Elfwing's exploration parameter went to 0 early in both papers.
4. Learning has a measured cost in animals: lower competitive ability (Mery and Kawecki) and shorter male life
   (Lagasse et al.), and a trade-off between memory phases.
5. Body search gets stuck: leaning towers (Strgar), 5 of 30 stuck runs (Kriegman), all algorithms failing the
   hardest tasks (Evolution Gym).
6. Diversity falls faster when learned weights are inherited (Lamarck's Revenge), and population-training
   struggles to keep diversity (Jaderberg).
7. Assimilation needs conditions and can simply fail: no learning cost means nothing assimilates; an
   uncorrelated mapping means no optimum (Mayley).
8. Engineering of the learner is itself hard: Elfwing's mating task failed with one learner and worked with
   another, which the author used as the argument for evolving the meta-properties.

### (c) What nobody has shown (in what I found)

1. A replication, or any remedy test, of ERL's shielding and goal regression. Goal regression itself was
   foreseen, not measured, in the one run studied.
2. A long run (many thousands of generations, many seeds) of creatures with inherited value, lifetime
   learning and an evolving body together. Every system above drops at least one of the three.
3. An inherited value system covering several bodily needs plus a body that evolves, measured over time for
   whether it stays "honest" (matches fitness) or drifts. Kanagawa and Doya have one food and one action term.
4. A measurement of the damage when a world changes after a skill has been assimilated in evolving neural
   agents. Only indirect evidence (Sasaki and Tokoro's inheritance-rate result, the Lamarckian over-fit worry).
5. Numbers for Stephens's rule in a simulated world: how much change, and what reliability, make a simulated
   learner worth its cost. The fly experiments give significance tests but no cost figure; I could not open
   Stephens 1991 or Kerr and Feldman.
6. Whether a learning cost sufficient to drive assimilation also keeps learning alive in a changing world
   (Mayley's cost drives assimilation; the change-rate side was not tested together with it in neural agents).
7. Evolved intrinsic reward that, in a survival world with an inherited reward and lifetime learner, produced
   play or curiosity unprompted: Singh's boxes "play" comes from a reward search over a table that includes
   box states, not from a breeding population.
