# 03. Whole-animal architectures: how people built one mind out of one scheme, and what happened

Research notes, web only, 27 Nov 2026. This file covers integration: building a whole animal mind from one coherent scheme. A separate survey covers the models of single brain parts, so that ground is not repeated here.

How to read the source marks:
- **[read: URL]**: I opened the page or PDF and it says this.
- **[search: URL]**: I saw it only in a search-result summary and did not open the page. Treat it as weaker.
- **[memory]**: I believe it but could not confirm it this session.

Some things I could not open:
- Tyrrell's thesis PDF (37 MB, over the fetch limit). His findings come from the Edinburgh abstract, the CMU archive page, Bryson's replication paper, and Seth's restatement of his criteria.
- The full texts of Seth (1998) in English, Avila-Garcia and Cañamero (2004), Juechems and Summerfield (2019), Yoshida et al. (2024), Albus (2010), Spaun (2012), HyperNEAT (2009) and Clune et al. (2011).

---

## 1. Action selection with many competing needs, compared head to head

### 1.1 Tyrrell (1993): the benchmark

**The idea.** Tyrrell built a hard simulated world and ran several published action-selection mechanisms inside it to see which ones actually keep an animal alive and breeding.

**The world.** The thesis models action selection for a small animal: 15 sub-problems (getting food, reproducing, avoiding predators, not getting lost, and others), many internal and external stimuli, and 35 low-level actions. The software was called ANIMALS [read: https://www.cs.cmu.edu/afs/cs.cmu.edu/Web/Groups/AI/areas/agents/animals/0.html]. Bryson's replication describes it as a small omnivore, a male, that has to survive and mate. It has to handle:
- water and three kinds of nutrition from three kinds of food;
- cat and bird predators that see and move differently;
- hazards: herds, cliffs, poison, temperature and darkness;
- grooming, which keeps its temperature and health up;
- sleeping in a den (it is blind at night);
- courting mates, where courting an unreceptive mate is dangerous.

Fitness is the number of matings in a lifetime. Perception is very noisy unless the animal rears up and looks around, which exposes it. Navigation and memory are given to it as primitives: "remembered direction of den or food". Tyrrell checked that his results did not depend on chance details by running four variant worlds [read: https://www.joannajbryson.org/s/hierarchy-and-sequence-vs-full-parallelism-in-action-selection.pdf].

**The mechanisms compared.** Five were compared [read: Bryson PDF above]:
- Hull's drive theory;
- Lorenz's psycho-hydraulic model;
- Maes's spreading-activation networks;
- Rosenblatt and Payton's connectionist free-flow hierarchy;
- Tyrrell's own Extended Rosenblatt and Payton network (ERP).

I believe the thesis also tested a Tinbergen-style hierarchy that decides at every level [memory]. The Edinburgh abstract names only the drive model, the hydraulic model and Maes's network [read: https://era.ed.ac.uk/handle/1842/20257].

**What won and why.** Tyrrell recommended the ERP as best and "nearly optimal" [read: Bryson PDF]. In a free-flow hierarchy, every node passes graded activation down from needs and stimuli, and no decision is made until the leaf (action) nodes. This lets compromise actions win: actions that serve several needs at once. His extensions to Rosenblatt and Payton were:
- penalties for delay and for uncertainty, so a near, clearly seen food beats a large, distant, half-remembered one;
- explicit penalties that make finishing actions (consummatory) preferred over searching ones (appetitive);
- a combination rule that takes the maximum of the inputs supporting a node and the minimum of the inputs opposing it, instead of summing them. Bryson reports this "significantly more successful than simple summation" [read: Bryson PDF].

Maes's network "performs particularly poorly" in the simulated environment, partly because it fails to favour consummatory acts [read: Bryson PDF]. Tyrrell's separate 1994 paper in *Adaptive Behavior* concludes that central parts of Maes's design make it unable to deal well with animal-like selection problems [search: https://arch.neicon.ru/xmlui/handle/123456789/2675878]. Tyrrell also argued that vacuum activity (an act fired only because pressure built up, as in Lorenz's model) is a flaw, not a feature: control should switch for a reason [read: https://humphryscomputing.com/Publications/h.phd.97.pdf, citing Tyrrell].

**Cost.** The ERP solution for this world had 61 sensing nodes and 278 other nodes, 216 of them intermediate. It had 264 weights: 189 were plus or minus 1.0, and the other 75 took 37 separate hand-set values [read: Bryson PDF]. It is cheap to run but a lot to design by hand.

**Tyrrell's criteria.** I could not open section 10.5 of the thesis ("Requirements for an Action Selection Mechanism"). Seth (1998) restates the list "originally analysed by Tyrrell (1993) and extended by Werner (1994)" as follows. A good mechanism must:
1. prioritise behaviour by current needs (go to food when hungry, but don't walk into traps on the way);
2. join contiguous actions into smooth sequences;
3. be opportunistic (detour to nearby food even when thirst is stronger);
4. balance persistence against flexibility (drink fully, then eat fully, rather than dither);
5. interrupt current behaviour when needed;
6. handle all sub-problems;
7. prefer consummatory over appetitive acts;
8. use all available information, internal and external;
9. work with real-valued sensors and give directly usable output;
10. be evolvable and learnable;
11. allow parallel actions, such as walking and talking.

[read: https://users.sussex.ac.uk/~anils/Papers/RussianTranslation.pdf; Russian translation of Seth 1998, translated by me]. Seth calls the longer versions of this list "somewhat arbitrary" [same source].

### 1.2 Bryson: hierarchy and focus beat full parallelism

**The idea.** Bryson argued that the "everything monitors everything, always" stance (Maes, Brooks, Tyrrell) buys reactivity at a cost in design complexity, and that animals in fact attend selectively.

**The system.** Her system, Edmund, uses POSH action selection (Parallel-rooted, Ordered, Slip-stack Hierarchical):
- A small set of top-level drives is checked every cycle in priority order. Some drives habituate for a few cycles so lower drives get a turn.
- Each drive points into a hierarchy of "competences": prioritised lists of triggered elements, each with a goal check that ends it.
- Below those sit fixed "action patterns".
- No stack grows: a chosen element replaces its parent in the drive's attention. When it ends, control returns to the root, so every earlier decision is re-checked.

Behaviour modules hold their own perception and memory. "Behavior Oriented Design" is the method for writing them [read: Bryson PDF].

**What was demonstrated.** Bryson ran it in Tyrrell's world with Tyrrell's own ERP code:
- Edmund beat the ERP in three of four worlds. Mean matings in the standard world were 9.12 against 8.09.
- It lost in variant world 3 (11.23 against 13.38).
- With scarce food it won by more (8.17 against 4.77 in the standard world).
- The trials were so noisy that 6,000 to 6,600 runs were needed for significance.
- Its design was about ten times simpler: 20 action primitives, 22 sensing primitives, 7 competences, 23 sequences and 26 thresholds.
[read: Bryson PDF]

**Failures on record (her own).** Hand-tuning exposed trade-offs that no rule could fix:
- The noisy senses made the animal "see" predators that were not there. Too much priority on predators broke up mating; too little shortened life.
- She settled six thresholds by random search over 4,400 runs plus 800-run retests, which improved mean performance by 25%.
- Early versions froze in front of cats, hid too much, then wandered too far and got lost at night. Each needed a hand patch.
- The one "compromise" element she had used was finally removed to win in world 3.
[read: Bryson PDF]

She admits that her approach gives up the "complete opportunism" of Maes's and Tyrrell's schemes [same]. Wikipedia notes that structured reactive plans of this kind are mostly hand-coded [read: https://en.wikipedia.org/wiki/Action_selection].

### 1.3 Blumberg, "Old Tricks, New Dogs" (1996) and the MIT Synthetic Characters work

**The idea.** Blumberg built an ethology-style behaviour system (Silas the dog) out of:
- behaviours in groups that inhibit each other;
- Releasing Mechanisms: sensory filters that detect objects and events that matter;
- Internal Variables (motivations);
- a "Level of Interest" per behaviour, which models boredom and behaviour-specific fatigue and gives time-sharing.

He names five problems: relevance, persistence, adaptation, intentionality, and expressing motivational state [read: https://characters.media.mit.edu/Theses/blumberg_phd.pdf].

**On persistence.** "Too little persistence and the creature will dither… Too much persistence and the creature will not take advantage of unexpected opportunities." Earlier models had trouble here "in large measure because they provide no explicit mechanisms for controlling persistence" [read: Blumberg thesis]. He also requires concurrency and compromise at the motor level, for example walking while wagging the tail, or blending "move-to" with "avoid". He says earlier work either ignored this (Maes) or needed very careful design (Brooks, Tyrrell) [same].

**How learning was added.** Learning sits inside the selection system. It is not a separate module:
- A significant change in an Internal Variable (for example, hunger dropping) is the reinforcer.
- Each Internal Variable "is responsible for its own learning". It looks for behaviours and stimulus changes close in time to the change, judges whether the link is relevant and reliable, and gives it a time-discounted value.
- Learned contexts become new Releasing Mechanisms. They chain backwards as secondary reinforcers, so "SIT" plus sitting leads to food.
- The scheme is a form of temporal-difference learning built into the ethological structure. It aims to cover both classical and instrumental conditioning and to avoid superstitious links.
[read: Blumberg thesis]

**Criticism.** Bryson puts Blumberg with Tyrrell as keeping constant parallel processing, which neglects the main advantage of hierarchy [read: Bryson PDF]. Humphrys disputes Blumberg's time-based (fatigue) switching. He argues that state-based switching gives a reason for each switch that can be analysed [read: Humphrys thesis].

### 1.4 Seth (1998): evolved selection without a selector

**The idea and setup.** Seth evolved a Braitenberg-style vehicle:
- two wheels and three sensor types per side, so 6 sensors;
- 18 continuously active sensor-to-wheel links, each with a genetically set transfer function;
- two internal batteries that drain, refilled by "food" and "water" objects, plus lethal "traps".

Each link is modulated by the level of one battery, and the gene chooses which one. There is no explicit action, no explicit selection, and no explicit attention [read: Seth translation].

**What was shown.** The evolved animats:
- kept both batteries up and avoided traps;
- showed opportunism (detouring to a food on the way to water);
- showed persistence (eating all three food items before switching);
- interrupted behaviour to avoid traps.

How well they avoided traps depended on battery level: hungry animats hit traps more. Seth likens this to "attention variation" [read: Seth translation]. He tested his model against the Tyrrell/Werner list above.

**Limits.** This is a two-need world with three object types. The result shows that selection-like behaviour can emerge from summed links. It does not show that this scales to Tyrrell's 15 sub-problems [inference from the setup, not a claim found in a source].

### 1.5 Humphrys: W-learning

**The idea.** Each need is a separate Q-learning agent that is selfish and has its own reward. Each also learns a W value per state: how much it suffers if it is not obeyed. The agent with the highest W wins, which is a "Minimize the Worst Unhappiness" rule. Humphrys keeps the "Q-problem" (how to pursue one goal) strictly apart from the "W-problem" (which goal gets the body) [read: Humphrys thesis].

**What was shown.** In his artificial world:
- Plain Q-learning and Hierarchical Q-learning on the global reward were beaten by the decentralised methods.
- Even the simple "highest Q wins" rule (W=Q) beat Hierarchical Q-learning.
- The two best methods used tiny per-agent state subspaces. He estimates the full state space of Tyrrell's world as astronomically large.
- Global-reward learners "lose minority agents": rare but crucial needs get drowned out by frequent rewards.
[read: Humphrys thesis]

He places the methods on a scale. Collective voting tends to dither. "One agent in charge" is single-minded and not opportunistic. W-learning sits between: one agent is mostly in charge, but others correct it when it "offends them too much" [read: Humphrys thesis].

**Cost and criticism.** One table per need is cheap per need, but each need has to learn its own Q and W values. Tyrrell-style compromise actions are lost because the winner takes the whole action [read: Humphrys thesis, where he says W=Q "won't compromise"].

### 1.6 Prescott, Redgrave and Gurney: the basal ganglia as the vertebrate selector

**The idea.** Many brain systems compete for the same body. A central switch is better than wiring every pair of competitors together, and the basal ganglia look like that switch. Each competing system sends a "salience" signal into its own channel. The basal ganglia normally inhibit every channel and release inhibition only on the winner [read: https://eprints.whiterose.ac.uk/107037/1/Prescott%20Neural%20Networks%202006%20Preprint1.pdf; search: https://eprints.whiterose.ac.uk/107033 for the 1999 *Neuroscience* paper]. The circuit is conserved across vertebrates back to the lamprey (Stephenson-Jones et al. 2011, cited in [read: https://en.wikipedia.org/wiki/Action_selection]).

**Robot demonstration (2006).** A small robot ran a rat-inspired foraging task with five actions: wall-seek, wall-follow, cylinder-seek, cylinder-pickup and cylinder-deposit. Two motivations were modelled, "fear" of open space and "hunger" (collecting cylinders). The basal ganglia model was made of simple leaky-integrator populations. Salience for each action was a hand-tuned weighted sum of perception, motivation and a "busy" signal that keeps a fixed action pattern going [read: Prescott 2006].

Results:
- **Clean switching.** A sweep of 10,000 two-channel competitions gave 78.6% clean selection, 16.7% partial, 4.3% none, 0.3% distorted, and 0% multiple selection [read: Prescott 2006].
- **Hysteresis (persistence) built in.** The current winner keeps winning a bit past the point where a rival overtakes it, and how much depends on the overall salience level. The model is therefore not a pure winner-take-all [read: Prescott 2006].
- Loops through thalamus and cortex gave cleaner switching between closely matched options and the ability to ignore brief salience interrupts [read: Prescott 2006].
- **Failure that looks like animals.** With several high-salience alternatives, the robot showed "behavioral disintegration" similar to animals in conflict situations [read: Prescott 2006].

**Criticism.** The salience inputs were hand-designed. The model selects among actions but does not say where the values come from [read: Prescott 2006, which states the saliences are hand-tuned].

### 1.7 Recurring findings on persistence, dithering and opportunism

- Every author treats persistence against opportunism as the central tension: Blumberg, Humphrys and Tyrrell (as restated by Seth).
- The mechanisms used to handle it are:
  - hysteresis, from positive feedback (Prescott);
  - per-behaviour fatigue or interest (Blumberg);
  - habituation timers on top drives (Bryson);
  - an "unhappiness" margin that the challenger must exceed (Humphrys);
  - commitment-bonus "busy" signals for fixed action patterns (Prescott);
  - delay and uncertainty penalties (Tyrrell).
- Over-opportunism can kill. Avila-Garcia and Cañamero saw robots fall into "pathological" cycles of opportunistic consumption that led to death when two robots competed for resources [read: https://uhra.herts.ac.uk/id/eprint/12751/1/902177.pdf].

---

## 2. Motivation and emotion as body chemistry

### 2.1 Cañamero; Avila-Garcia and Cañamero: hormone-modulated selection

**The idea.** Cañamero (1997) modelled motivations as homeostatic variables with arousal and satiation, and emotions as released "hormones" that change the intensity of the chosen behaviour or enable it [search: https://www.sciweavers.org/node/173766].

The later robot architectures have three parts [read: https://uhra.herts.ac.uk/id/eprint/12751/1/902177.pdf]:
- a "synthetic physiology" of essential variables with a viability zone;
- a motivation layer, where each motivation does homeostatic control of one variable;
- a behaviour layer of consummatory and appetitive behaviours.

Motivation intensity is m = d + d·α·c, where d is the deficit, c is the incentive cue, and α weights how much cues matter.

**Hormones as a second-order controller.** A "gland" releases a hormone that decays over time. Release and decay rates (0.25 and 0.98) were set by trial and error. The hormone changes perception and leaves the architecture alone:
- In a competitive two-robot scenario, it lowers α when there is a risk of death, which cuts over-opportunism. When the robot faces the competitor it suppresses the obstacle sense, so the robot pushes the rival off resources instead of avoiding it.
- In a prey-predator scenario, it raises the perceived integrity deficit after a predator is seen.

In both cases the hormonal robot "performs better", and observers read aggression, fleeing or "apprehension" into its behaviour. The authors argue that modulation adapts the same architecture to new contexts without overwriting past solutions, unlike learning or evolution [read: same PDF; abstract also at read: https://uhra.herts.ac.uk/handle/2299/9886].

**Limits.** These are small scenarios with 2 to 3 essential variables, and the parameters were set by hand [read: same PDF].

### 2.2 Dörner's Psi theory and Bach's MicroPsi

**The idea.** Behaviour comes from urges, each the deviation of a demand from its target:
- physiological: food, water, physical integrity;
- social: affiliation;
- cognitive: certainty, competence.

These run on one spreading-activation substrate. Four global modulators tune cognition:
- **arousal**: readiness to act;
- **resolution level**: the width and depth of spreading activation in perception, memory and planning;
- **selection threshold**: how stable the current motive is against rivals;
- **securing threshold**: how often the agent stops to check its surroundings.

Emotion is not a module. It is a configuration of these modulators plus pleasure and distress [read: https://en.wikipedia.org/wiki/Psi-theory]. Bach's lecture slides list the same parameters [search: https://courses.media.mit.edu/2016spring/mass63/wp-content/uploads/sites/40/2015/09/MicroPsi-FutureAI-Spring-2016.pdf; too large to open].

**What was shown.** Simulations were fitted to human subjects to reproduce personality types, and evolutionary simulation fitted parameters to environments. MicroPsi was a Java framework (2003 to 2009) and was later used for robot control; OpenPsi in OpenCog is a simple version [read: Psi-theory page].

**Criticism.** It has many free variables, so it is hard to test. Most predictions are qualitative, and quantitative choices such as decay rates are "ad hoc engineering solutions" [read: Psi-theory page].

### 2.3 Panksepp's seven primary systems as a parts list

**The seven systems:**
- SEEKING (mesolimbic dopamine, medial forebrain bundle);
- RAGE (PAG to medial hypothalamus to amygdala);
- FEAR;
- LUST;
- CARE (opioid attachment hypothesis);
- PANIC/GRIEF (opioids, separation distress);
- PLAY (parafascicular thalamus).

They are subcortical, inborn and largely shared across mammals. Each has a valence: SEEKING, LUST, CARE and PLAY approach; RAGE, FEAR and PANIC avoid. They are nested in three levels: primary systems that are inborn; secondary learning that attaches new stimuli to each system, with "each primary system… thought to have its own reward or punishment learning system"; and tertiary, cortical regulation [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6344464].

**Disputes.** How many systems exist is uncertain. Constructionists hold that emotions are built and learned. The evidence base is brain stimulation, lesions and drugs in animals [read: same]. A meta-analysis found no brain region specific to any one basic emotion in humans (Lindquist et al. 2012, as reported in [read: https://en.wikipedia.org/wiki/Affective_neuroscience]).

### 2.4 Doya (1999/2002): neuromodulators as learning settings

**The idea.** Doya maps the four diffuse neuromodulators onto the settings of one reinforcement learner:
- dopamine = the TD error (how much better or worse than expected);
- serotonin = the discount factor (time horizon);
- noradrenaline = the inverse temperature (how randomly to choose, i.e. exploration);
- acetylcholine = the learning rate (store new or keep old).

The motivation is that animals tune their own learning settings, while machine learners need a human to tune them [read: https://bicr.atr.jp/erato/doya/papers/Toyota99abs.pdf; read: https://en.wikipedia.org/wiki/Metalearning_(neuroscience)].

**What was shown.** It is a theory and a set of predictions. The Wikipedia page notes there is no mechanistic model of where meta-learning sits, and many of its claims there are uncited [read: Wikipedia page]. I found no critique paper this session.

### 2.5 Creatures (comparison only)

Each norn had:
- a brain of about 1,000 neurons in 9 genetically specified lobes with about 5,000 synapses;
- an attention lobe that picks one object by lateral inhibition, so thought is limited to "verb object";
- a 640-cell "Concept" lobe of AND-ing pattern detectors that commit to input patterns;
- a 16-cell Decision lobe, one cell per action.

Drives are chemicals. Stimuli release drive-raisers and drive-reducers, and reactions turn these into Punishment (DriveRaiser → Drive + Punishment) and Reward (DriveReducer + Drive → Reward). These chemicals reinforce recently active synapses, so creatures "learn to eat when hungry but not when full" [read: https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf].

The authors call the model "not an ambitious one", "primitively Behaviorist", and say it severely limits the cognitive functions that can arise. The cell-migration rules were special-purpose because "a more general scheme… was not possible in the time available". One competitive-migration feature "caused problems" and was disconnected [read: same].

---

## 3. Homeostasis as the single organising principle

### 3.1 Ashby

Ashby's homeostat (1948) was four coupled units that automatically reconfigured themselves to cancel disturbances. It is the first device of this kind, and it illustrated his law of requisite variety [read: https://en.wikipedia.org/wiki/Homeostat].

The core idea of ultrastability works like this: essential variables must stay in bounds, and if they leave, parameters are changed at random until they return. The cost is that random search scales badly with the number of parameters [memory; the Wikipedia page does not cover this]. Animat work still uses Ashby's "essential variables" and "viability zone" as its basic vocabulary [read: https://uhra.herts.ac.uk/id/eprint/12751/1/902177.pdf].

### 3.2 Sterling: allostasis

Sterling argues that the goal of regulation is not to keep the internal state constant but "to continually adjust the milieu to promote survival and reproduction". Efficient regulation means anticipating needs and preparing for them before they arise, and the brain does this partly through behaviour, such as moving somewhere warmer before cooling [search: https://pubmed.ncbi.nlm.nih.gov/21684297/].

### 3.3 Homeostatic reinforcement learning (Keramati and Gutkin 2014) and follow-ups

**The idea.** Define drive as the distance of the internal state from its setpoint:

D(H) = (Σ|h*ᵢ − hᵢ|ⁿ)^(m/n)

Reward is then the drop in drive that an outcome causes: r = D(H) − D(H + K). With this one definition, seeking reward and staying physiologically stable become provably the same goal. Discounting then pushes the animal to take the shortest path back to the setpoint [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4270100].

**What was shown.** It reproduces:
- reward growing with dose;
- deprivation raising value;
- an unmet irrelevant need lowering the value of other outcomes;
- risk aversion;
- avoiding extreme internal states without experiencing them;
- anticipatory (conditioned) tolerance;
- McFarland's oral against intragastric water result;
- overeating of hyper-palatable food (via an added term).

Most simulations use one internal variable. The authors claim, but do not simulate, that it generalises to several [read: same].

**Stated limits.** Social and novelty rewards are not covered. The model assumes the internal state is fully observable and the setpoint is fixed. Rationality depends on unbiased estimates of nutrient content from taste and smell, and where innate preferences come from evolutionarily is "an open challenge" [read: same].

**Follow-ups.**
- Hulme, Morville and Gutkin (2019) review homeostatic RL as a normative account of predictive control, satiety, risk aversion and conflict between needs [search: https://research.regionh.dk/da/publications/neurocomputational-theories-of-homeostatic-control/].
- Yoshida, Daikoku, Nagai and Kuniyoshi (*Neural Networks* 2024, "Emergence of integrated behaviors through direct optimization for homeostasis") put deep-RL agents in 3D bodies with interoception: satiation, hydration, body temperature and tissue damage. Staying inside the viable range is the only reward [search: https://www.arxiv.org/pdf/2406.08471].
- A related report says a plain "food-capture" reward did *not* give homeostatic behaviour, and that an interoceptive soft switching between modules was added to speed learning with many needs [search: https://arxiv.org/pdf/2401.08999]. The CTCS-HRRL paper extends homeostatic RL to continuous time and space with neural-network function approximation [read: https://arxiv.org/abs/2401.08999].
- Yoshida, Sprekeler and Gutkin (2025) claim that homeostatic RL gives risk aversion, anticipatory regulation and adaptive movement, and with deep RL also autonomous exploration and hierarchical behaviour [read: https://arxiv.org/abs/2507.04998].
- Juechems and Summerfield (2019, "Where does value come from?") argue that standard RL's external reward function is a poor model for animals. They propose that animals track current and desired internal states across several value dimensions and act to reduce the distance, and they note the "reward paradox": if the agent computes value from its own state, reward is intrinsic, not given by the world [search: https://ora.ox.ac.uk/objects/uuid:02f3af5e-bc2d-49f5-bf1d-f2e3d7e2f545].

**Cost.** Tabular homeostatic RL is cheap, but most of the published demonstrations with many needs use deep RL, which is expensive to train [inference; no cost figures found].

### 3.4 Active inference accounts of homeostasis and foraging

**The idea (Pezzulo, Rigoli and Friston 2015).** Drives are prior expectations about bodily (interoceptive) states. Behaviour minimises interoceptive and exteroceptive prediction error together. The control layers are one hierarchy within the same generative model: reflexes, Pavlovian, habitual and goal-directed. Which layer controls behaviour depends on which has the highest precision. Habits arise when high sensory precision lets lower loops act without the goals above [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4779150/].

**What was shown.** The simulation I could see was a T-maze with a cue. It reproduced dopamine-like responses moving from reward to cue. Whether this transfers to robots "remains to be seen" [read: same].

**Cost and critiques.**
- Planning by expected free energy scales roughly as |S|·|U|^T for classical active inference, and worse for "sophisticated" inference. That is exponential in the planning horizon [search: https://arxiv.org/pdf/2307.00504].
- The authors of that paper say active inference "faces difficulties… in complex environments due to its computational cost" and propose dynamic programming backwards in time, tested only in grid worlds [read: https://arxiv.org/abs/2307.00504].
- On foundations, Millidge, Tschantz and Buckley argue that the expected free energy is not simply "the free energy in the future" and that its origin is unclear [search: https://arxiv.org/abs/2004.08128]. Champion and Bowman say it lacks a clear root definition [search: https://ar5iv.labs.arxiv.org/html/2402.14460].

---

## 4. Single-substrate brain models that produce many functions

### 4.1 Eliasmith's Spaun and the Neural Engineering Framework

- **What unifies it.** Vectors encoded in spiking populations, with connections solved for, not learned, to compute chosen functions. A basal-ganglia model routes information between cortical modules [memory for the method].
- **What it showed.** 2.5 million spiking neurons doing eight different tasks. Input was 28×28 character images and output was a simulated arm writing, and the model could switch between tasks [read: https://uwaterloo.ca/centre-for-theoretical-neuroscience/news/waterloo-researchers-build-giant-brain].
- **Cost.** Reported as hours of compute per simulated second: about 2 to 2.5 hours on the original setup [search: https://www.nature.com/doifinder/10.1038/nature.2012.11914; search: https://www.frontiersin.org/journals/neuroinformatics/articles/10.3389/fninf.2017.00033/full].
- **Criticism.** It cannot learn completely new tasks, and the functions are designed by people and then compiled into neurons [search: same results].

### 4.2 Leabra / Emergent (O'Reilly)

- **What unifies it.** One neuron and learning rule everywhere. Learning is a weighted mix of Hebbian learning and error-driven learning (GeneRec / contrastive Hebbian, done in two phases). Inhibition within each layer (k-winners-take-all, later FFFB) keeps codes sparse. Brain-area models such as PVLV (Pavlovian dopamine) and PBWM (prefrontal–basal ganglia gating of working memory) are built from the same parts [read: https://en.wikipedia.org/wiki/Leabra].
- **What it showed.** Many cognitive-neuroscience tasks in its textbook models [memory]. I found no whole-animal survival demonstration.
- **Cost and criticism.** The emergent software is complex, with a steep learning curve [read: same]. The debates on record are about where the ideas came from, not benchmarks [search: https://mailman.srv.cs.cmu.edu/pipermail/connectionists/2014-November/027470.html]. Settling in two phases costs many cycles per event [memory].

### 4.3 Hawkins' HTM and sparse distributed representations

- **What unifies it.** The same sparse binary code and sequence memory in every region. Numenta's theory paper derives the properties of sparse distributed representations for scaling, robustness and generalisation [read: https://arxiv.org/abs/1503.07469].
- **What is cheap.** Binary sparse codes compared by counting overlapping bits [memory].
- **What was shown.** Mainly anomaly detection in data streams. Numenta's own benchmark (NAB) scores HTM at about 70 on the standard profile [search: https://github.com/htm-community/NAB].
- **Criticism.** An independent reimplementation did not beat the original by much and suggested limits in HTM's temporal memory [search: https://floybix.github.io/2016/07/01/attempting-nab]. A study found LSTM and GRU networks beating HTM by over 30% at lower runtime on time-series prediction [search, same result set]. The benchmark itself was criticised for labelling flaws [search: https://discourse.numenta.org/t/current-time-series-anomaly-detection-benchmarks-are-flawed-and-are-creating-the-illusion-of-progress/8093]. I found no animal-behaviour demonstration.

### 4.4 Kanerva's sparse distributed memory

- **The idea.** A huge binary address space is served by a small set of randomly placed "hard locations". Writing updates counters at every location within a radius. Reading sums the counters there and thresholds the result, so a similar cue recalls the stored item. Sequences are stored as pointer chains, so the memory can predict what comes next [read: https://en.wikipedia.org/wiki/Sparse_distributed_memory].
- **Uses.** Robot navigation, reinforcement learning, and cognitive architectures such as LIDA [read: same]. Bricken and Pehlevan show that transformer attention approximates the SDM read [search: https://arxiv.org/abs/2111.05498].
- **Limits.** Recall degrades as the memory fills, interference, a fixed radius, and the curse of dimensionality in RL [read: SDM page].

### 4.5 Albus's hierarchical brain model

- **The idea.** The brain as a control hierarchy. Every node of NIST's RCS architecture has the same four parts: sensory processing, world model, value judgement and behaviour generation [search: https://www.bohrium.com/paper-details/a-model-of-computation-and-representation-in-the-brain/811812738350186497-2453; search: https://www.nist.gov/node/702041].
- **What it showed.** RCS ran real robot and vehicle controllers [memory]. The brain mapping is a theoretical proposal, and I found no animal simulation.

### 4.6 Reservoir computing

- **The idea.** A fixed, random recurrent network is the "reservoir", and only a linear readout is trained, by regression. This avoids the cost of training a recurrent net [read: https://en.wikipedia.org/wiki/Reservoir_computing].
- **Cost.** Running the reservoir costs about neurons × connections per step, and training is cheap [memory].
- **What was shown.** Early sensorimotor sequence learning, plus physical reservoirs [read: same]. A random reservoir gives memory and temporal features, but no goals or values on its own [inference].

### 4.7 Learning classifier systems (Holland; Wilson's ZCS and XCS)

- **The idea.** A population of IF-THEN rules. Credit assignment works like reinforcement learning (bucket brigade, later Q-like), and a genetic algorithm breeds new rules.
  - Holland's CS-1 (1976) was later judged over-complex and inconsistent.
  - ZCS (1994) simplified it but produced too many over-general rules.
  - XCS (1995) bases fitness on how *accurate* a rule's predictions are, not on how much it predicts. It runs the genetic algorithm within niches and tends to build complete maps of the problem [read: https://en.wikipedia.org/wiki/Learning_classifier_system].
- **The animat link.** The animat link is old: Wilson's 1987 paper "Classifier systems and the animat problem" [read: same]. The "Woods" grid worlds are the standard multi-step animat tests [memory for the series].
- **Failures.** XCS struggles with long reward delays:
  - Lanzi showed difficulty finding the optimum in Woods14 [search: https://unpaywall.org/10.1007%2FS005000100115].
  - Barry found that generalisation sets lower bounds on how long a learnable chain can be [same].
  - Eligibility traces helped under specific conditions [search: https://gpbib.cs.ucl.ac.uk/gecco2005/docs/p1851.pdf].
  - Other weaknesses: many run parameters (population size is critical), large rule sets that are hard to read, few convergence proofs, overfitting, and computational expense [read: LCS page].

### 4.8 Braitenberg's vehicles as a design stance

Simple wiring of sensors to motors (same-side or crossed, excitatory or inhibitory) produces "fear", "aggression", "love" and "exploration". Later vehicles add nonlinear units, delays, prediction and learning [read: https://en.wikipedia.org/wiki/Braitenberg_vehicle].

The stance is that building is easier than analysing. Bullock warns that such models bring their own demands for analysis; Arbib calls the tinkering "ad hoc evolution"; and Dennett called the early vehicles "comically simple" [read: same]. Seth's evolved animat (1.4) is a direct descendant.

---

## 5. Evolved or genetically specified wiring

### 5.1 Zador (2019)

**The argument.** Most animal behaviour comes from inborn circuitry, not clever learning:
- a colt can walk within hours, spiders are born ready to hunt, and mice flee looming shapes;
- deer mice dig their species' burrow even when raised by another species.

**The bottleneck.** The genome is about 3×10⁹ nucleotides, roughly 1 GB. Listing the connections of a human brain would need about 3.7×10¹⁵ bits, at least six orders of magnitude too many, so the genome must encode compact wiring rules. C. elegans is the exception: about 302 neurons and about 7,000 synapses, wired almost identically across individuals.

**Further points.** Inborn scaffolds come with learned content: place-cell machinery is inborn but the place fields are learned. The limited capacity of the genome may act as a regulariser. Suggestions for neural networks: treat the architecture as the target of optimisation, and favour generic rules that pass through a bottleneck [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6704116].

### 5.2 The genomic bottleneck in practice (Shuvaev, Lachi, Koulakov and Zador, PNAS 2024)

A small "genomic network" generates the weights of a larger network, which is lossy compression of the weight matrix. Results at birth, before any learning:

| Task | Compression | Accuracy or performance at birth | After full training |
|---|---|---|---|
| MNIST | 322× | ~94% | ~98% |
| MNIST | 1,038× | ~79% | ~98% |
| CIFAR-10 | 92× | 76% | 89% |
| Atari BeamRider | 492× | near-perfect at episode 0 | |
| Atari BeamRider | up to ~3,500× | still "excellent" | |
| HalfCheetah | 4.9× | close to asymptote | |

Limits:
- transfer gains were mixed, and Fashion-MNIST learned more slowly;
- training the genome uses the trained weights (Lamarckian), which the authors call biologically unrealistic;
- decoding is deterministic;
- there is one genome per layer.
[read: https://pmc.ncbi.nlm.nih.gov/articles/PMC11420173/]

### 5.3 Indirect encodings (HyperNEAT and successors)

HyperNEAT evolves a small function, a CPPN, that is queried with the coordinates of two neurons and returns the weight between them. Geometric regularities therefore come for free. A visual task scaled to over eight million connections [search: https://gpbib.pmacs.upenn.edu/gecco2007/docs/p997.pdf; search: https://typeset.io/pdf/a-hypercube-based-encoding-for-evolving-large-scale-neural-49a1zkj2sp.pdf].

Clune et al. (2011) found that HyperNEAT beats direct encodings more as problems become more regular, but that its bias toward regularity hurts when some irregularity is needed. A hybrid (HybrID), with an indirect encoding first and direct fine-tuning after, did better on such problems [search: https://icer.msu.edu/publications/On-the-Performance-of-Indirect-Encoding-Across-the-Continuum-of-Regularity]. HyperNEAT also struggles to produce modular networks [search: https://groups.csail.mit.edu/EVO-DesignOpt/gecco2011Proceedings/proceedings/p1483.pdf].

### 5.4 Innate circuits in simple animals

**Drosophila larva (Winding et al., *Science* 2023).** Whole brain: 3,016 neurons, about 548,000 synapses, 93 connectivity types. Despite this small size the larva learns, computes value and selects actions [search: https://par.nsf.gov/servlets/purl/10422064]. Findings:
- the brain is highly recurrent: about 41% of neurons feed back to an upstream partner;
- most neurons are multisensory, with few labelled lines;
- short paths of 1 to 3 hops run alongside longer ones;
- the learning centre's dopamine, input and output neurons are the *most* recurrent cells;
- all dopamine neurons get copies of motor commands from descending neurons.

About 80% of descending (output) neurons sit within two hops of *both* inborn-valence and learned-valence pathways. Only about 3% depend solely on learned pathways and about 14% solely on inborn ones, so learned and inborn values are integrated, not kept separate [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC7614541].

**C. elegans (Flavell et al., *Cell* 2013).** Long-lasting roaming and dwelling states are set by two opposing slow signals. Serotonin promotes dwelling through the MOD-1 channel, and the neuropeptide PDF promotes roaming. These slow modulatory dynamics organise faster motor circuits [search: https://flavell.mit.edu/wp-content/uploads/2016/02/Serotonin-and-the-neuropeptide-PDF-initiate-and-extend-opposing-behavioral-states-in-C.-elegans.pdf].

**Larval zebrafish.** Hunting is instinctive from about 4 to 5 days after fertilisation. It is a chain of stereotyped swim bouts that starts with the eyes converging, triggered by a retinal pathway tuned to prey (AF7). Choices depend on recent bouts on short timescales and on hunger on long ones [search: https://pmc.ncbi.nlm.nih.gov/articles/PMC9928868]. The Mauthner-cell escape fires within about 5 to 10 ms, and voluntary, predictive escapes appear to use the same reflex hardware [search: https://en.wikipedia.org/wiki/Mauthner_cell].

---

## (a) Properties a whole-animal action selection scheme must have (merged from the literature)

1. **Need-weighted priority.** Act on the most pressing need, but not blindly: don't walk into traps on the way (Tyrrell/Werner via Seth; Blumberg's "relevance").
2. **Persistence without dithering.** Finish a bout before switching (Tyrrell/Werner; Blumberg; Humphrys). Hysteresis in the selector (Prescott).
3. **Opportunism.** Take an unplanned chance on the way (Tyrrell/Werner; Humphrys). But don't fall into fatal over-opportunism (Avila-Garcia and Cañamero).
4. **Interruptibility.** Urgent threats break in (Tyrrell/Werner; Bryson's parallel roots). But brief noise does not (Prescott: ignoring transient interrupts).
5. **Smooth sequencing.** Contiguous acts form sequences; appetitive search leads into consummatory acts, and consummatory acts are preferred (Tyrrell; Bryson's action patterns; Blumberg's chaining).
6. **Compromise and concurrency.** Choose acts that serve several needs, and run compatible acts in parallel (Tyrrell's compromise candidates; Blumberg's motor blending). Bryson's results show this can be traded away.
7. **Weighing distance and uncertainty.** A near, sure resource can beat a large, uncertain one (Tyrrell's penalties).
8. **Use all information, real-valued and noisy** (Tyrrell/Werner). Bryson counters that selective attention can do better.
9. **Every sub-problem covered, including rare but vital ones.** Global-reward learners lose these "minority" needs (Humphrys).
10. **Clean, fast switching with no distorted blends of two acts.** Graceful behaviour under evenly matched high conflict (Prescott).
11. **Evolvable and learnable** (Tyrrell/Werner). Learning that sits inside the selection system, with reinforcement coming from changes in internal variables (Blumberg; Creatures; homeostatic RL).
12. **Control switches for a reason in the current state.** No vacuum activity (Tyrrell, endorsed by Humphrys).
13. **Anticipation.** Act before a need becomes urgent (Sterling; Keramati and Gutkin).
14. **Context modulation.** The same machinery retuned by state such as danger, competitors or hunger (Avila-Garcia and Cañamero; Psi modulators; Doya; Flavell's slow states).
15. **Expressiveness.** Internal state should be readable from behaviour (Blumberg).

## (b) Unifying principles that recur across the more successful schemes

- **Reward is the change in an internal deficit.** This is how Blumberg's dog learns, how Creatures learn (drive-reducer → Reward), and how Keramati and Gutkin define reward. In homeostatic RL it makes seeking reward and survival the same thing.
- **Graded activation flows to the end, then one competition decides.** Seen in free-flow hierarchies (Tyrrell), basal-ganglia disinhibition (Prescott), Creatures' Decision lobe and Seth's summed links. Selection is a single contest between channels, not a chain of earlier decisions.
- **A central selector between distributed proposers** scales better than pairwise wiring between them (Redgrave, Prescott and Gurney).
- **A few global modulators retune one substrate.** Hormones changing perception (Cañamero), Psi's arousal, resolution and selection threshold, Doya's four modulators, Flavell's serotonin and PDF states, and the precision weighting of active inference. The same idea appears under each name: a handful of slow, diffuse numbers change the behaviour of the same circuitry.
- **Persistence comes from positive feedback or hysteresis** in the selector, not from a separate persistence module (Prescott; Humphrys' margin; Blumberg's interest).
- **Inborn structure with learned content.** Inborn releasers and valence systems with learned attachments (Blumberg's releasing mechanisms, Panksepp's primary and secondary levels, Zador's scaffolds, the larval convergence of inborn and learned pathways).
- **Small, local state per need** beats one huge joint state (Humphrys' subspaces).
- **Compact generative wiring rules** instead of listed connections (Zador; genomic bottleneck at 100 to 1,000× compression; HyperNEAT).

## (c) Integration failures that recur

- **Hand-tuning grows with the number of needs.** The ERP had 264 weights with 37 distinct hand-set values. Bryson needed a 4,400-run random search for six thresholds. Prescott's saliences and Avila-Garcia's hormone rates were set by hand, and Psi has many free variables.
- **Dithering against stubbornness is never solved once.** Each scheme adds its own fix (fatigue, habituation timers, margins, busy signals), and each fix brings new parameters and new failure modes: freezing in front of cats, getting lost, fatal over-opportunism.
- **Rare needs get drowned out** in single-reward learners (Humphrys).
- **Vacuum or time-based switching** gives switches without reasons (Tyrrell; Humphrys).
- **Learning bolted on beside selection** instead of inside it. Blumberg complains about earlier work that did this. Creatures' special-purpose migration rules and a disconnected feature show the strain.
- **Breakdown under evenly matched, high-salience conflict.** Partial or distorted selection and "behavioural disintegration" (Prescott); hallucinated predators disrupting coherence (Bryson).
- **Planning or inference costs that explode with the horizon** (active inference) or with compute needs far beyond real time (Spaun).
- **Substrates proven on narrow tasks but not on survival with many needs.** HTM (stream anomaly detection), Spaun (digit tasks), Leabra (cognitive tasks), Seth (two needs), Keramati and Gutkin (mostly one variable), XCS (struggles with long reward chains).
- **Indirect encodings biased toward regularity** that cannot express needed irregularity (Clune et al.). Genome training that relies on unrealistic Lamarckian feedback (Shuvaev et al.).
- **Benchmarks with high variance.** Thousands of runs are needed to tell two mechanisms apart in Tyrrell's world (Bryson), so many single-run demonstrations in this field prove little.
