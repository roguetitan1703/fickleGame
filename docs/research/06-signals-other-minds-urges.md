# 06: Signals that get meaning from use, knowing another, and ranking urges (27 Nov 2026)

Research report for hard parts A and F of `docs/PROBLEM.md`. Web only. Findings, not recommendations.

**How to read the marks.** [read: URL] means I opened that page or PDF and the claim is in it (for PDFs I
extracted the text and read the passage). [snippet: URL] means only a search summary said it. [memory] means
recalled, not checked this session. Where a small fetch model summarised a page for me, I mark it [read] only when
the page itself was returned.

**What I could not open.** Tyrrell's 1993 thesis (37 MB PDF, over the fetch limit) and his 1994 *Adaptive
Behavior* paper (publisher abstract withheld; Semantic Scholar has only a one-line summary). An older copy of the
thesis exists as PostScript in a 866 KB archive, `as.tgz`, in the CMU AI repository directory
https://www.cs.cmu.edu/afs/cs.cmu.edu/project/ai-repository/ai/areas/agents/animals/ [read]; I did not download
and unpack it, because downloading an archive needs the owner's permission. Bryson's MIT thesis (which may restate
Tyrrell's table) was rate-limited twice. Also not opened in full: Dulberg et al. in PNAS (PMC asked for a captcha;
I read the bioRxiv preprint instead), Werner and Dyer, Konidaris and Barto 2006, Sprague and Ballard 2003,
Levy and Glimcher 2012, McFarland and Houston's book, Mangel and Clark's paper, Kilner and Johnstone 1997.

---

## Question 1. Signals that get their meaning from use

### 1.1 Lewis signalling games and Skyrms: reinforcement alone

**The set-up.** A sender sees a state, emits a signal; a receiver sees only the signal and acts; both are paid if
the act fits the state. No signal has a meaning at the start.

**Simplest learner.** Roth-Erev (urn) reinforcement: one urn per state for the sender, one urn per signal for the
receiver; on success each adds a ball of the colour just drawn; on failure nothing changes. It needs only one's
own payoff; the agents need not even know they are in a game [read:
https://escholarship.org/content/qt6dg611g6/qt6dg611g6.pdf]. Per agent this is a table of counts, states times
signals (sender) and signals times acts (receiver).

**What it does.** With 2 equally likely states, 2 signals and 2 acts it reaches a perfect signalling system with
probability one [read: same]. That case is "very special". With more states, or unequal state probabilities,
learners can lock into **partial pooling**: synonyms (two signals for one state) together with bottlenecks (one
signal for two states), and every signal in use, so no newcomer can exploit a spare signal [read: same]. Barrett's
simulations (10^6 learning steps, 1,000 trials, one ball of each colour at start) ended in partial pooling in
9.6% of runs with 3 states, 21.9% with 4, and 59.4% with 8 [read:
https://escholarship.org/content/qt8dr3g9w1/qt8dr3g9w1.pdf]. With one very likely state, learners sometimes
settle into **total pooling**: the receiver always does the common act and the sender's signal carries nothing
[read: same].

**Fixes found cheap.** (a) "Probe and adjust" (remember only what you did last in each situation, occasionally
try something else, keep it if it paid at least as well) learns a signalling system with probability one whenever
signals are at least as many as states [read: same]. (b) Learners that probe only after a failure, or urn learners
starting with near-empty urns, "always find a signalling system ... and then stick to it" in the games studied;
the cost is weak exploration in other problems [read: same]. (c) Skyrms also described learners that can invent a
new signal (an urn with a "mutator" ball), which removes the shortage of signals [memory].

**Populations.** In large populations under replicator dynamics, partial pooling is stable (neutrally) and
interior "tower of Babel" mixtures are unstable [read: Huttegger PDF above]. In small finite populations with rare
mutation, a population spent 57% of its time signalling perfectly even in a game whose only equilibria were
pooling; the share falls as the population grows [read: same].

### 1.2 Naming games and the Talking Heads (Steels)

**Minimal naming game.** Each agent keeps an inventory of words for an object. Speaker says one (inventing one if
empty). If the hearer knows it: success, and both delete every other word. If not: failure, hearer adds it. No
scores, no counting [read: https://arxiv.org/pdf/physics/0509075]. A population of N always reaches one shared word;
the time to convergence and the peak total memory both grow as N^1.5; at the peak an agent holds on the order of
N^0.5 words, and about N/2 different words exist in the population; the final switch to agreement is sudden and gets
sharper with size [read: same]. Assumption that matters: speaker and hearer can tell whether the game succeeded,
"by subsequent action performed in a common environment" (e.g. the hearer hands over the right object) [read: same].

**Talking Heads (robots, 1999).** About 400,000 grounded games, a population that grew to just under 2,000 agents,
8,000 words and 500 concepts created; a shared lexicon in a few days; a core of about 100 words, with a key set of
8 (colours, positions) [read: https://langev.com/pdf../../pdf/steels02crucialFactors.pdf]. Per agent: scored
word-meaning links; on success raise the used link and lower its rivals; on failure lower it. This "lateral
inhibition" damps synonyms [read: same].

**What Steels's group found crucial, with their own failures [read: same]:**
- A non-verbal way to reach the shared goal (pointing): in simulation with very noisy pointing, no language formed;
  with less noise one formed; raising the noise again afterwards did not destroy it. When the robots' pointing went
  out of calibration, the random feedback "destroyed the communication system in place".
- Plain statistical (co-occurrence) learning was "not sufficient"; agents must test whether a link leads to success.
- Population turnover: with 20 agents, replacing one every 100 games was tolerated; one every 10 games and the
  lexicon collapsed. The second robot run nearly failed because too many agents arrived at once.
- Simple scenes first; with only complex scenes the agents could not settle.
- Not needed: a theory of mind, shared prior concepts, central control, identical lexicons.

### 1.3 Iterated learning (Kirby and colleagues): structure from transmission

Smith, Tamariz and Kirby review models and lab chains and report a three-way contrast: pressure from learning alone
(each generation learns from a sample of the last) gives degenerate systems, one ambiguous label for almost
everything; pressure from communication alone gives expressive but holistic systems (one arbitrary sign per
meaning); both together give compositional structure [read:
https://escholarship.org/content/qt8j64g39c/qt8j64g39c.pdf]. Their Bayesian model reproduces this [read: same].
Kirby et al. 2015 make the same claim: structure arises from a trade-off between compressibility (learning) and
expressivity (communication) [snippet: https://dspace.stir.ac.uk/handle/1893/22564]. Relevance to cost: structure
appears only where the number of things to say exceeds what a list of single signals can cover; Mordatch and
Abbeel cite the same point from Nowak, Plotkin and Jansen [read: https://arxiv.org/pdf/1703.04908].

### 1.4 Evolved communication in artificial creatures

- **MacLennan (1990).** 100 finite-state machines; each has a private "local environment" (one of 8 situations,
  random, unseeable by others) and all share one "global environment" symbol (8 values) that any machine can
  overwrite. Credit is earned when a machine's action matches the situation of the last machine that emitted. With
  communication suppressed (a random symbol written over the global one), fitness wandered at the guessing level of
  6.25; with communication it rose to 11.5 in 5,000 cycles; adding one-shot learning (fix the rule that just failed)
  reached 55, "nearly nine times the level achieved without communication" [read:
  https://library.eecs.utk.edu/files/ut-cs-90-104.pdf]. Meaning is measured by a denotation matrix (counts of
  symbol by situation); with communication it became strongly structured [read: same].
- **Werner and Dyer (1990 report, published 1992).** Females see but cannot move; males move but are blind;
  females emit 3-bit signals to a male within a 5x5 area; pairs that meet breed. Over generations, signals that
  steer males to females evolved [snippet:
  https://mailman.srv.cs.cmu.edu/pipermail/connectionists/1990-November/012855.html]. I recall that different
  groups evolved different "dialects" [memory].
- **Cangelosi and Parisi (1998).** 100 feedforward networks (14 inputs, 5 hidden, 5 outputs; 3 output units give
  one of 8 signals) in a 20x20 world with 10 edible and 10 poisonous mushrooms; one individual names a mushroom for
  another who cannot yet see its features. Silent populations ended near 150 energy units, populations with an
  imposed or an evolved language above 250. Production was never selected for directly; good signals arose as a
  by-product of the shared hidden layer that categorises mushrooms, and even ignored signals in the silent
  population became more orderly as categorisation improved [read:
  https://langev.com/pdf../../pdf/cangelosi98theEmergence.pdf].
- **Grouchy et al. (2016).** Simulated robots know only their own position; one channel carries a single number to
  the nearest neighbour; controllers are evolved difference equations (at most 200 nodes); no fitness function:
  two robots that come within reach produce a child and a random robot dies. 100 islands of 50. Indexical signalling
  (signal tracks the sender's state) arose in 99 of 100 runs; symbolic signalling (meaning depends on the relation
  between the two partners' signals, so two dimensions pass through one channel) in 9. No conflict of interest:
  all shared the aim of meeting. With input zeroed, no benefit. Communicating runs reached roughly three times the
  reproduction rate of non-communicating ones [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC5056373/fullTextXML].

### 1.5 Honest signals, cheap talk and deception

- **Common interest is the easy case.** Every working artificial case above has fully shared interest (or kin).
- **Opposed interest.** With completely opposed interests no signalling equilibrium exists, yet dynamics may cycle
  ("Red Queen" chases) with periods of real information transfer that collapse and return [read:
  https://escholarship.org/content/qt6dg611g6/qt6dg611g6.pdf].
- **Partial conflict with costs.** In job-market and Sir Philip Sidney games, a pooling state always exists; a
  fully honest (separating) state needs high enough cost; at lower cost a "hybrid" state exists in which senders
  are partly reliable and receivers partly listen. Simulations found the hybrid's basin "quite significant" and the
  honest state's basin "surprisingly small". Field studies generally find observed signal costs too low for the
  classic costly-signal account [read: same].
- **Cost off equilibrium, not on it.** Lachmann, Számadó and Bergstrom showed honest signals can be cost-free at
  equilibrium if lying would be costly (punishment, checking, repeated meetings); they built cost-free honest
  versions of the Grafen and Godfray games [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC60846].
- **The handicap principle disputed.** Penn and Számadó argue that Grafen's models do not support Zahavi's handicap
  principle and that it should be retired [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7004190].
- **Reinforcement learners under conflict.** "To our knowledge, nothing is known" about reinforcement learning in
  games with conflicts of interest or costly signals (as of 2014) [read: Huttegger PDF above].
- **Deception's limit, in short:** a signal that is often false is ignored, and once ignored it is no longer worth
  faking; so lies persist only at a rate receivers tolerate (the hybrid state) [inference from the sources above].

### 1.6 Emergent communication in multi-agent deep reinforcement learning

- **Foerster et al. 2016.** Two methods: independent Q-learning over messages (RIAL), and a differentiable channel
  through which gradients pass from listener to speaker during centralised training (DIAL) [read:
  https://arxiv.org/abs/1605.06676]. The differentiable channel is the main crutch: it is not available to animals.
- **Lazaridou et al. 2017.** Two networks learn a referential game; the authors had to change the game and add
  grounding in natural language to make the induced "word meanings" more interpretable [read:
  https://arxiv.org/abs/1612.07182].
- **Kottur et al. 2017.** Agents' invented languages reached near-perfect reward but were "neither interpretable
  nor compositional" until communication was restricted [read: https://arxiv.org/abs/1706.08502]; the restrictions
  were a small vocabulary and a listener without memory between rounds [memory].
- **Mordatch and Abbeel 2018.** Whole system differentiable (Gumbel-softmax for discrete symbols, backpropagation
  through time); compositional "words" for landmarks, verbs and agents; pointing and guiding when speech is removed.
  A small maximum vocabulary trapped learning with conflated concepts; they used a vocabulary of 20 with a
  rich-get-richer penalty (a Dirichlet-process likelihood rewarding reuse of common symbols) and an auxiliary task
  of predicting others' goals to escape poor local optima [read: https://arxiv.org/pdf/1703.04908].
- **Lowe et al. 2019, pitfalls.** Two kinds of evidence: positive signalling (messages depend on what the sender
  sees or does) and positive listening (messages change what the receiver does). Most metrics in use measured only
  the first. They trained agents whose messages scored well on speaker consistency, context independence and low
  entropy, yet the messages had no effect on the partner: scrambling them did not matter. Explanation: shared
  layers make messages correlate with the sender's own next act. They propose a causal test: change the message,
  measure the change in the listener's act [read: https://arxiv.org/pdf/1903.05168].
- **Jaques et al. 2019.** Rewarding an agent for causal influence on others' actions (computed counterfactually,
  either centrally or with a learned model of the others) improved coordination and gave "more meaningful" protocols
  in social dilemmas [read: https://arxiv.org/abs/1810.08647].

Per agent cost in this family: a deep network trained over millions of steps, usually with centralised training.

### 1.7 Real animal signals as the target

- **Vervet alarm calls.** Infants give eagle alarms to many birds and to falling leaves; juveniles to raptors;
  adults almost only to the martial eagle. Infants do not copy this from adults; they stop calling at harmless
  things by learning [read: https://www.animalbehaviorandcognition.org/uploads/journals/27/AB_C_Vol7(2)_Fischer.pdf].
  Call structure is highly conserved between species; West African green monkeys, on first meeting a drone, gave a
  call very like the East African eagle alarm, and after one to three exposures responded to the drone's sound alone
  by scanning the sky: "a fundamental dichotomy" between fixed control of call form and flexible learning of what
  calls mean [read: same; snippet: https://communities.springernature.com/posts/green-monkey-responses-to-drones].
  Quantitative reanalysis found calls less predator-specific than once thought, some given in several contexts
  [snippet: https://publications.goettingen-research-online.de/ID-7446?locale=de]. Fischer prefers Grice's "natural
  meaning" (like smoke meaning fire) over word-like reference; no study has shown arbitrary, conventional use of calls
  by nonhuman primates [read: Fischer PDF above]. Learned flexible vocal production is rare across animals; learned
  comprehension is common [snippet: https://searchworks.jioinstitute.edu.in/articles/eric__EJ902379].
- **Audience effects.** Cockerels give more aerial alarm calls with a companion present than alone; a chick of
  their own species works as audience, another species does not; the ground-predator call shows no audience effect;
  males give more food calls with a hen present [snippet: search summary of Karakashian, Gyger and Marler 1988 and
  Evans and Marler 1994; I did not identify the exact page].
- **Honeybee dance.** Long treated as inborn. Bees reared without a chance to follow dances danced with more
  disorder and larger angle errors, improved by following others and practice, but per the press summary never
  encoded distance correctly [snippet: https://today.ucsd.edu/story/complex-learned-social-behavior-discovered-in-bees-waggle-dance;
  https://labs.biology.ucsd.edu/nieh/papers/DongScience.pdf].
- **Scent marks.** Gosling's scent-matching idea: an intruder compares the scent of marks with the scent of the
  animal it meets; a match means a long-term owner, which is hard to fake because only a resident can have marked the
  whole area; tested by Gosling and McKay 1990 [snippet: search summary of reviews citing Gosling 1982]. The mark
  works as a signal with no learned convention: its honesty is in its spread over the ground.
- **Begging.** The review by Kilner and Johnstone asked whether begging rises with need, whether parents respond
  in proportion, and what begging costs; evidence was mixed on all three in 1997 [snippet:
  https://sciencenews.org/?p=27744]. Begging is also read as scramble competition among siblings [snippet: same search].
- **Contact calls.** Some parrots and bats converge on group-specific contact calls by vocal learning [memory]; most
  mammals' contact calls are inborn in form [memory].

### 1.8 Summary table for Question 1

| Case | Machinery per agent | Conditions for meaning | Cost | Failures seen |
|---|---|---|---|---|
| Urn reinforcement (Lewis) | count table, states x signals | shared payoff, success visible | tiny | partial and total pooling, more so with more states and skewed states |
| Probe and adjust | last act per situation | as above; signals at least states | tiny | drifts when signals are too few |
| Minimal naming game | list of words; delete all but winner on success | success visible through joint action | memory peak about N^0.5 words each; time N^1.5 games | none in the model |
| Talking Heads | scored links, lateral inhibition, concept builder | pointing feedback, slow turnover, simple scenes first | moderate | collapse with noisy pointing or fast turnover |
| MacLennan | 64-rule table | private state, shared channel, credit for matched act | tiny | none reported; partial structure only |
| Cangelosi and Parisi | 5-hidden-unit network | shared interest; categorising pays anyway | small | none reported |
| Grouchy et al. | evolved equations, one number channel | must meet to breed; no conflict | small | 90% stopped at indexical |
| Deep MARL | deep networks, central training | differentiable channel or heavy shaping | very large | signals that nobody listens to; uninterpretable codes |

---

## Question 2. Knowing what another wants or will do, cheaply

(Recognising individuals is in file 02 and not repeated.)

### 2.1 Behaviour reading against mind reading

- **Chimpanzees.** Call and Tomasello found solid evidence that chimpanzees understand others' goals, intentions,
  perception and knowledge, and no evidence that they understand false beliefs: "a perception-goal psychology"
  rather than belief-desire [snippet: https://research-portal.st-andrews.ac.uk/en/publications/does-the-chimpanzee-have-a-theory-of-mind-30-years-later/].
  Later anticipatory-looking studies (Krupenye et al. 2016) suggested apes predict actions from false beliefs
  [memory]; I recall replication attempts with mixed results [memory, not checked].
- **The lean reading.** Penn, Holyoak and Povinelli argue that nonhuman animals reason about observable behaviour and
  its regularities but not about unobservable mental states; the difference is in higher-order relational ability
  [snippet: https://sites.lifesci.ucla.edu/psych-reasoninglab/wp-content/uploads/sites/273/2021/04/Penn-Holyoak-Povinelli.2008.pdf].
  Critics call this unfalsifiable for animals without language [snippet: same].
- **Submentalizing.** Heyes argues that much evidence for automatic mind reading in adults is explained by
  domain-general processes: attention cueing, spatial coding of responses and stimuli, interference, distraction.
  These "could be both a substrate and a substitute" for mentalizing [snippet: https://pubmed.ncbi.nlm.nih.gov/26173251/].

### 2.2 Cooperation with minimal memory

- **Generalised reciprocity.** Rats helped (pulled a lever giving food to a partner) more than 20% more after
  receiving help from anonymous partners. Memory needed: one number, one's own last experience with anyone
  [snippet: https://journals.plos.org/plosbiology/article/info:doi/10.1371/journal.pbio.0050196]. Direct reciprocity
  (partner-specific) gave stronger cooperation in a 2008 follow-up [snippet: same search].
- **Direct reciprocity.** Tit-for-tat needs one bit per known partner: what they did last time [memory].
- **Indirect reciprocity.** Image scoring (help those who helped others) needs a score per other individual and
  observation of third parties [memory]. It survives only with strong drift or very cheap help; "standing" (which
  excuses justified refusals and so needs to know whether the recipient deserved help) is stable or outperforms it
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC1088665]. Standing may demand too much working memory, and
  human players behaved more like image scorers [snippet: same search].

### 2.3 Kin-directed care: simplest mechanisms

Ordered by cost [snippet: https://www.frontiersin.org/article/10.3389/fevo.2020.00077/full]:
1. **Place:** help whoever is in your nest or territory. Cheapest; exploited by brood parasites (warblers that cannot
   tell their own eggs from foster eggs).
2. **Familiarity:** learn the cues of those you grew up with; recognises only familiar kin.
3. **Phenotype matching:** compare others with a template made from oneself and familiar kin; can recognise unfamiliar
   kin; a loose match accepts non-kin.
4. **Recognition alleles** ("green beards"): rare and only listed in the source.

### 2.4 Dominance and coalitions

- **Winner-loser effect.** DomWorld: identical agents, each with one dominance number; winning raises the chance of
  winning next time, losing lowers it. A hierarchy forms from nothing. Removing either the winner-loser effect or
  spatial grouping "markedly" reduced the match to hens' hierarchies [snippet:
  https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8809560/]. Cost: one number per agent, an update per fight; no
  memory of others needed, because spatial structure brings the same pairs together.
- **Transitive rank from watching** (fish) is in file 02.
- **Coalitions.** I found no cheap mechanism in this session; DomWorld work reports that support in fights can
  emerge from the same local rules [memory, not checked].

### 2.5 Computational other-models, by cost

- **Opponent features in one's own network (He et al. 2016).** Observations of the opponent are fed into the agent's
  Q-network; a mixture of experts discovers opponent types without labels; beat plain DQN in a soccer and a trivia
  game [read: https://arxiv.org/abs/1609.05559]. Cost: a bigger input, no separate model.
- **Using oneself as the model (Raileanu et al. 2018).** An agent predicts the other's actions by running its own
  policy with the other's goal as an unknown input, and infers that goal by fitting it to the other's observed
  actions during the episode; it did better in cooperative and competitive tasks [snippet:
  https://arxiv.org/abs/1802.09640]. Cost: one extra run of one's own policy per candidate goal per step, plus a
  small optimisation; nothing new to learn.
- **Machine theory of mind (Rabinowitz et al. 2018).** A network meta-learned from watching many agents (random,
  algorithmic, deep RL) in gridworlds; after a few observations it predicts an agent's traits and mental states and
  passes a Sally-Anne false-belief test [read: https://arxiv.org/abs/1802.07740]. Cost: training over a large
  population of observed agents; three sub-networks [memory].
- **Inverse planning (Baker, Saxe and Tenenbaum 2009).** Goal inference by Bayesian inversion of a rational planner
  in a Markov decision problem [snippet: https://dspace.mit.edu/handle/1721.1/60852]. Cost [memory and inference]:
  one full planning solution (value iteration over the state space) for every candidate goal, then a likelihood per
  observed step for each goal; the belief-desire version needs planning over beliefs, which is far dearer. Cheap
  only if goals are few and solutions are cached.

---

## Question 3. How competing urges are ranked

### 3.1 Tyrrell: second attempt

I could again not open the results. What I did establish: the thesis tests the drive model, Lorenz's hydraulic model
and Maes's network and proposes a new approach [read: https://era.ed.ac.uk/items/f882b365-c98c-417f-b934-ecff1f710e29/full];
the 1994 paper argues that "central aspects of the design" of Maes's mechanism make it unable to deal well with
animal-like selection [read: https://api.semanticscholar.org/graph/v1/paper/DOI:10.1177/105971239400200401?fields=title,abstract,tldr,citationCount];
his 1993 paper argues the problem is intrinsically hierarchical and favours Rosenblatt-Payton free-flow hierarchies
[read: https://api.semanticscholar.org/graph/v1/paper/DOI:10.1177/105971239300100401?fields=title,abstract,tldr].
The only measured score for his winner remains Bryson's replication (8.09 matings in the standard world), already in
file 03. The source with the numbers is the archive named in the header.

### 3.2 Ethology's answers

- **State space and cost (McFarland, Sibly, Houston).** Motivational state is a point in a space of deficits; the
  animal is assumed to choose the sequence that minimises a cost of being away from the comfortable point; a
  quadratic cost was found plausible and used to predict sequences, then revised when wrong [snippet:
  https://www.scilit.net/publications/facae008932a6b8d94becb9d204fff20]. A quadratic cost makes the urgency of a
  need grow with the square of its deficit, so the most deprived need wins more strongly the further it falls
  [memory]. Grafen later offered a model of optimal sequences without internal states [snippet:
  https://users.ox.ac.uk/~grafen/cv/behseqAB.pdf].
- **Time-sharing and displacement** [memory]: McFarland showed in doves that a dominant activity (drinking) can
  "mask" a subdominant one, which runs only when the dominant one is interrupted; displacement activities are read by
  the disinhibition hypothesis as a third activity released when two strong rivals block each other. Modern agent
  models treat these as outputs of motivational conflict in a dynamical system [snippet:
  https://eprints.whiterose.ac.uk/182589/1/Jimenez%202020%20LM%20Motivational%20Dynamics.pdf].
- **Dynamic state-variable models (Houston, McNamara, Mangel, Clark).** The currency is expected future
  reproduction; decisions depend on the animal's state (reserves) and time left, computed backwards by dynamic
  programming [snippet: https://www.bohrium.com/paper-details/towards-a-unifield-foraging-theory/812087520727662593-2963].
  For a 19 g bird there is an optimal reserve level that minimises starvation plus predation; at that level predation
  risk far exceeds starvation risk, and starvation probability falls roughly exponentially with reserves [snippet:
  https://link.springer.com/doi/10.1007/BF00047272]. General results cover both "reach a fixed state" and "survive to a
  fixed time" [snippet: https://ui.adsabs.harvard.edu/abs/1993RSPTB.341..375H/abstract]. The shape of the answer
  [memory]: when reserves are low or time is short, accept predation risk to feed; when reserves are high, buy safety;
  Gilliam's rule (minimise risk per unit of gain) holds when the aim is to reach a size. The ranking of needs is thus
  not fixed weights but a function of state and horizon.
- **Common currency and its critics.** The common currency hypothesis holds that options are reduced to one scalar
  value in the brain (orbitofrontal cortex) [read: https://nivlab.princeton.edu/wp-content/uploads/sites/938/2026/01/nihms-1850023.pdf,
  citing Levy and Glimcher 2012]. Hayden and Niv argue the evidence is weak: "value" neurons held their scale only
  within a choice pair; heuristics without values (the priority heuristic) fit choice data; human striatal signals fit
  policy updating better than value prediction; actor-critic learners choose without computing option values; a bee
  swarm chooses a nest site with no central value [read: same].

### 3.3 Learned or evolved ranking

- **Humphrys (1997), with numbers.** House Robot problem, 8 needs, scores in points per 100 steps [read:
  https://humphryscomputing.com/Publications/h.phd.97.pdf]: one monolithic Q-learner 6.285; best hand-coded strict
  hierarchy 8.612; hierarchical Q-learning (learned switch) 13.641; W-learning on subspaces 13.446; "highest Q wins"
  (W=Q) 15.313; W-learning on the full space 14.871; Negotiated W-learning 18.212 (best). W in its simplest form is the
  difference between what an agent expects from its own preferred act and from the act actually taken; agents that
  lose learn how much losing costs them, and the highest W wins [read: same]. **The relative strengths of the 8 needs
  were not hand-set: a genetic algorithm (population 60, 30 generations) evolved a scale factor per need, judged by a
  global score.** Humphrys reports the search "seemed fairly tractable", with several near-optimal peaks in the same
  region; in one case a badly written global score made the best robot jump in and out of its charger non-stop
  [read: same].
- **Q-decomposition (Russell and Zimdars 2003).** Each need learns its own Q-values; an arbiter takes the act with the
  highest sum. If each learner uses Q-learning, each assumes it alone will choose all future acts ("illusion of
  control") and the sum overestimates; if each uses Sarsa on the act actually taken, the sum equals the optimal joint
  value [read: https://aima.eecs.berkeley.edu/~russell/papers/ml03-qdecomp.pdf]. Equivalent to Sprague and Ballard's
  modular Sarsa [snippet: https://ijcai.org/proceedings/2003/231].
- **Credit from one global reward (Rothkopf and Ballard 2010).** Modules with summed Q-values; when only a total reward
  is given, each module estimates its share from the difference between the total and the other active modules'
  estimates. Converges if the modules are active in varying combinations over time; recovered the true rewards in a
  foraging task and a walkway task (litter 4, avoiding obstacles 1, staying on path 0.8) [read:
  https://www.cs.utexas.edu/~dana/Rothkopf_Ballard.pdf].
- **Hybrid reward architecture (van Seijen et al. 2017).** One value head per reward component, each on a subset of
  features; above-human Ms. Pac-Man; needs the decomposition given [read: https://arxiv.org/abs/1706.04208].
- **Dulberg et al. 2023.** 8x8 grid, 4 to 8 resources each tied to an internal level with a set point; reward is
  drive reduction. Modular agent: one deep Q-network per need, Q-values summed, epsilon-greedy. Monolithic: one network
  on the total drive reduction, parameter-matched. Modular agents reached set points faster with less variance,
  needed almost no exploration schedule, were unaffected when resources moved, and kept homeostasis with up to 8 needs
  while the monolith degraded. Explanation: each module learns from acts it did not choose (free exploration), and
  representations grow linearly, not combinatorially. A rule choosing the module with the most spread in its Q-values
  gave the same pattern. Limits: modules are given, one per need; arbitration is only summing; no learned arbiter
  tested [read: https://www.biorxiv.org/content/10.1101/2022.12.16.520795v1.full].
- **Homeostatic reinforcement learning (Keramati and Gutkin 2014).** Reward is the reduction in drive, a distance
  from the set point; they argue that seeking reward and keeping physiological stability are the same thing [snippet:
  https://elifesciences.org/articles/04811]. With a convex drive, the most deprived need yields the largest rewards,
  which ranks needs without weights [memory].
- **Konidaris and Barto 2006.** Drives kept on comparable scales, with priorities that adapt during the robot's life
  [snippet: https://unpaywall.org/10.1007%2F11840541_29]. Mechanism not seen.
- **Optimal rewards (Singh, Lewis, Barto and Sorg 2010).** Search over reward functions for the one that gives the
  highest fitness across a distribution of environments; each candidate scored over 200 sampled environments and many
  agent lifetimes by near-exhaustive search. The best reward functions differed from fitness: they rewarded opening
  boxes (play) before food appeared, and, where the agent could not see food, rewarded systematic exploration.
  "A major function of intrinsic rewards is to compensate for agent limitations" [read:
  https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf].
- **Evolved rewards in robots (Elfwing, Uchibe, Doya).** Evolution across generations set the behaviour-selection
  policy and shaping rewards while learning ran within lives, in Cyber Rodents that recharge and "mate" [snippet:
  https://repository.gatech.edu/entities/publication/c6daff87-a953-4ce8-ad90-f8d03355bd96].

---

## Endings

### (a) The least machinery under which signals acquired meaning

Found in the sources: a table of counts per agent (urn reinforcement), or only the last act per situation (probe and
adjust), or a word list with "delete all others on success" (naming game). The conditions every working case shared:
1. **Interests shared** (or kin, or a game in which meeting pays both); under conflict only partial, cycling or hybrid
   honesty is known, and nothing is known for reinforcement learners.
2. **Success visible to both through joint action** in the world (handing over the object, meeting, eating); Steels's
   lexicons collapsed when that feedback was noisy at the start.
3. **Something the receiver cannot sense but the sender can** (MacLennan's private situation, the hidden mushroom, the
   blind male).
4. **Slow turnover** and **few states at first**; more states or skewed frequencies raise the chance of pooling.
5. **Lateral inhibition or lock-in** (drop rivals on success, stop probing after success) to escape synonyms.
6. Real animals add: **fixed signal form, learned meaning for listeners** (vervets, green monkeys), and
   **self-checking honesty** (scent marks).
A test that the meaning is real: change the signal and see the listener's act change (Lowe et al.); correlation of
signal with sender's state is not enough.

### (b) Ways to model another agent, cheapest first

| Rung | What is stored | What it explains in real animals |
|---|---|---|
| 1 | Nothing about others; act on place (help who is in the nest) | kin care, brood-parasite exploitation |
| 2 | One number: own last experience with anyone | generalised reciprocity (rats) |
| 3 | One number for self (rank) updated by wins and losses | linear dominance hierarchies (DomWorld, hens) |
| 4 | Familiarity template or self-template | kin recognition by association or phenotype matching |
| 5 | One bit or score per known individual | direct reciprocity; image scoring |
| 6 | Learned regularities of others' behaviour (other as an object with dynamics; others' features in one's own learner) | behaviour reading: gaze following, predicting where a rival goes (the lean account of apes) |
| 7 | One's own policy run with the other's goal unknown | perception-goal psychology: understanding goals and what another sees (chimpanzees per Call and Tomasello) |
| 8 | A learned general model of many agents, or inverse planning over goals and beliefs | false-belief reasoning: not shown in apes by the 2008 review; contested since |

### (c) What the literature says about ranking needs without hand-tuning

1. **Ethology's normative answer:** the ranking is a function of state and time left, not fixed weights. A convex cost
   of deficits, or reward as drive reduction with a convex drive, makes the most deprived need loudest automatically;
   dynamic state-variable models say risk taking should rise as reserves fall or time runs short.
2. **One learner per need beats one learner for all**, repeatedly: Humphrys (best monolith 6.3, best modular 18.2),
   Dulberg et al. (advantage grows with the number of needs and with change). The gain comes from free exploration and
   smaller per-need state, not from a clever arbiter.
3. **The simplest arbiters work about as well as complex ones:** summed Q-values (correct if each module learns on the
   act actually taken), or highest-need-wins; Humphrys's negotiated variant scored best but costs about 2.3 rounds of
   negotiation per step.
4. **Weights can be found without hand-tuning,** by evolution against lifetime success (Humphrys's per-need scales,
   Elfwing's shaping rewards, Singh's optimal rewards) or learned from one global reward if modules are active in
   varied combinations (Rothkopf and Ballard). Each search needs many lifetimes per candidate.
5. **Open:** modules are always given, one per need; no source shows modules forming by themselves; no learned arbiter
   was tested by Dulberg et al.; whether the brain uses a common scalar value at all is disputed (Hayden and Niv);
   and Tyrrell's original measured comparison remains unread here.
