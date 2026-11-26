# 15: Needs beyond the body (27 Nov 2026)

Research reader's report for rung 9 and for the open needs list (`PROGRAMME.md` sections 3, 9 and 10, item 3). It does
not repeat Keramati and Gutkin's drive formula, its stated limit ("only rewards with a regulatory system, not social or
novelty"), Juechems and Summerfield, or Morville's objection to experimenter-set drive shapes; those are in file 09
section 2. Earlier files hold the bare one-line forms of novelty bonuses, prediction-error curiosity, learning progress,
bumblebee play and the monkey information result (file 02, sections 1.8 and 2.6).

Marks: [read: URL] the page or PDF was opened and says so ("abstract" when only the abstract was read); [snippet: URL]
search summary only; [memory] recalled, not checked this round; [calc] my arithmetic from stated figures. Symbols: s
state, a act, h history, n(s) visit count, r reward, β weight of a bonus, H the vector of bodily needs.

---

## LEAD'S DIGEST

1. Searching over inborn reward functions for a learning animal found that the best rewards were not fitness: they paid
   for drinking water that earned no fitness, for opening empty boxes, and for doing what had not been done recently;
   in a foraging maze the fitness-only reward ate 1.1 worms per life, random acting 60.5, the best searched reward 408.7
   [read: https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf].
2. The useful non-fitness term sat in a narrow band: in the hungry-thirsty world fitness peaked at a thirst penalty near
   0.04 and fell on both sides, and rewards that valued water or boxes more made the animal stop eating
   [read: https://all.cs.umass.edu/pubs/2009/singh_l_b_09.pdf].
3. The best novelty term read the animal's own history: 1 − 1/(steps since this act was last taken here) [read: Singh
   2010 above].
4. When such reward weights evolve in a breeding population, the main food reward settles the same way in every run
   while minor rewards (for moving, for poor or poisonous food) wander between runs [read:
   https://arxiv.org/html/2406.15016v1].
5. Every curiosity signal that is consumed by experience fades; agents lose frontiers they have used up (detachment)
   and cannot get back to them through their own random acts (derailment) [read: https://arxiv.org/pdf/1901.10995].
6. Raw prediction error is captured by anything random the agent can watch or cause (the noisy TV); predicting a fixed
   random function, learning progress, or features limited to what the agent controls avoid most of it [read:
   https://arxiv.org/pdf/1810.12894; http://www.pyoudeyer.com/ims.pdf].
7. In the one open-ended survival-and-crafting test that tried them, none of three curiosity bonuses raised score and one
   (E3B) lowered it; the authors' reason was that dense rewards already taught the agent and the bonus distracted it [read:
   https://arxiv.org/pdf/2402.16801].
8. A curiosity-only agent with no death signal still avoided dying, because death returned it to familiar, boring
   places [read: https://arxiv.org/pdf/1808.04355].
9. Monkeys gave up 20% and 33% of offered water to learn a gamble's outcome early, when the knowledge changed nothing
   [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4320007].
10. Hunger increases exploration of novel objects in mice through a dopamine route, so exploration is not simply a
    luxury of the fed [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC12712896].
11. Wild infant macaques kept playing under moderate food restriction, paying in growth (up to 50% of growth variance),
    against the surplus theory of play [read, abstract:
    https://pmc.ncbi.nlm.nih.gov/articles/PMC4643810].
12. Ten hours of social isolation raised midbrain responses to social cues the way ten hours of fasting raised them to
    food cues (n = 40) [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC8580014].
13. Across 123 countries, each need's link to well-being was largely independent of whether other needs were met: no
    strict ladder [read, abstract: https://doi.org/10.1037/a0023779].
14. A bounded homeostatic reward with a cheap act that refills it was gamed: tasks solved fell from 71 of 80 seeds to 2
    of 80; a small cost per use restored them [read, abstract: https://arxiv.org/abs/2611.01183].
15. No agent found with several bodily needs and a non-bodily drive has been measured for what it does once fed; play
    has not appeared unwritten in any simulated animal found [searches this round].

---

## 1. Rewards that serve fitness without being fitness

### 1.1 Singh, Lewis and Barto 2009; Singh, Lewis, Barto and Sorg 2010

**Framework.** For an agent A with a space of reward functions R_A, environments drawn from a distribution E, and a
fitness F over a lifetime history h, the optimal reward is r*_A = argmax over r in R_A of E_{E}[F(h(A, r, E))]. Reward
search is an outer loop (evolution's stand-in) over an inner loop of ordinary learning within one life. The space must
contain the fitness-based reward, so the optimum can never do worse than it [read:
https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf]. The authors regard intrinsic rewards as primary,
inborn rewards, not as learned secondary ones; they cite the finding that exploration keeps its pull without re-pairing
with food, where a secondary reinforcer would extinguish [read: same].

**Hungry-thirsty (2009).** 6×6 grid in four rooms, food and water in two random corners, Q-learning, γ = 0.99, life of
75,000 steps. Eating gives one step of not-hungry (fitness +1 per such step); water gives no fitness, but a thirsty
agent cannot eat; not-thirsty turns thirsty with probability 0.1 per step. Reward functions mapped the four
hunger-by-thirst states to values in [−1, 1]; 3,240 were searched exhaustively, each at its best learning rate and
exploration rate. Best: hungry and thirsty −0.05, hungry and not thirsty −0.01, not hungry and thirsty 1.0, not hungry
and not thirsty 0.5. Every reward that beat the best fitness-based one had a positive thirst penalty, and fitness peaked
at a penalty of 0.04 in a narrow region; rewards that kept the agent not-thirsty more often "prevent the agent from
eating often enough". All comparisons p < 10⁻⁵ [read: https://all.cs.umass.edu/pubs/2009/singh_l_b_09.pdf].

**Boxes (2009, 2010).** Two boxes in random corners; open, then eat on the next step while half-open; an open box closes
with probability 0.1. 54,000 reward functions over box states and hunger. In the "step" condition food appears only
after step 10,000 of 20,000, so the first half is pure play. Best reward (step): satiated 0.5 with both boxes open, 0.3
with one; hungry with one box half-open −0.01; otherwise hungry −0.05. It pays relatively for opening boxes, so the
agent learns box routes before food exists and harvests at a near-constant rate from step 10,000. Rewards that kept
boxes open even more often scored worse because the agent did not stop to eat. Mean over 200 sampled environments
[read: both URLs above].

**Foraging (2010).** 3×3 grid of three dead-end corridors; a worm appears at a random corridor end, visible only when
the agent stands on it; the agent plans fully on a learned model that wrongly assumes it sees the whole state. Reward
r(s, a, h) = β_F·F(s) + β_c·(1 − 1/n_c(s, a, h)), where F is 1 when satiated and n_c is the number of steps since a was
last taken in s. Search over directions on the unit circle. Results over 200 environments, life 10,000 steps:
fitness-based reward 1.086 ± 0.037 worms (it "gets stuck"), random acting 60.51 ± 0.868, best reward (β_F = 0.147,
β_c = 0.989) 408.70 ± 13.685 [read: https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf]. The best reward
weighs recency about 6.7 times food [calc]. The authors' explanation: intrinsic rewards "compensate for agent
limitations", here a wrong model and short lives; potential-based shaping cannot do this because it fades with learning
and leaves the optimal policy unchanged [read: same].

**What they conclude.** Intrinsic and extrinsic differ only in how distally they relate to fitness; regularities shared
across environments go into the inborn reward, regularities of one place go into learned values; the agent's own inner
state (its history) is the most stable thing across environments, which is why the evolved novelty term reads it
[read: same].

**Limits found in the text.** One or two needs; tiny tabular worlds; exhaustive search over at most 54,000 settings;
no breeding population; no reward that changes within a life.

### 1.2 Learning the reward during a life (Sorg) and other search methods

- **PGRD (Sorg, Lewis and Singh 2010).** The planner turns reward into behaviour, so reward parameters can be treated as
  policy parameters and climbed by policy gradient on the designer's objective, online, within one life; with planning
  depth 0 it is the OLPOMDP policy-gradient method. Same foraging world: for depths below 6 (6 is enough to see any
  worm) the reward-adapting agent beat the non-adapting one; with a deliberately wrong model (no internal walls) all
  depths still converged to the best return, but learning was over 10 times slower; rewards and parameters capped to
  [−1, 1]; averages over 130 and 36 trials [read: https://web.eecs.umich.edu/~baveja/Papers/SorgSinghLewisNIPS2010.pdf].
- **Gradient through a life (Dabney and Barto 2010, report).** Back-propagation through the learning history to get the
  gradient of fitness with respect to reward; competitive with exhaustive search on hungry-thirsty and boxes; stated
  drawback: no gradient until some fitness is observed in a life [read:
  https://web.cs.umass.edu/publication/docs/2010/UM-CS-2010-052.pdf].
- **Genetic programming (Niekum, Barto and Spector 2010).** Evolved reward programs over hunger, thirst and position in
  hungry-thirsty; gain over fitness reward "statistically significant but slight" in a fixed world, larger when the
  world changes and when lives are short [read, bibliography annotation only:
  https://gpbib.cs.ucl.ac.uk/gp-html/Niekum_2010_ieeeTAMD.html]. Paper itself not opened.
- **Meta-gradient rewards across lives (Zheng et al. 2020).** Learned intrinsic rewards store "what to aim for", carry
  over to other agents and to changed dynamics [read, abstract: https://arxiv.org/abs/1912.05500].
- **Evolved in a breeding population (Kanagawa and Doya 2024).** About 130 to 150 agents, death and birth from energy and
  age, children inherit two reward weights with mutation; r = w_food·(food eaten) + w_act·|action|; PPO learner reset
  at birth; 300 to 400 generations, five seeds. Food weight positive in all runs (mostly above 4); the action weight
  split into positive in two seeds and slightly negative in three; with dense food little evolved (weak selection);
  rewards for poor and poisonous food spread widely across seeds while the normal food reward stayed stable. Stated
  limits: metabolism tuned so populations rarely die out, one food type, asexual [read:
  https://arxiv.org/html/2406.15016v1].

## 2. Wanting to know: mechanisms with formulas

| Signal | Computed from | Formula (plain form) | Tested on | Failure noted by its authors or later |
|---|---|---|---|---|
| Novelty (count) | visits to a state | r_i = β/√(n(s) + 0.01) | Atari via pseudo-counts | fades; needs counts that generalise |
| Pseudo-count | a density model ρ | N̂ = ρ(1−ρ′)/(ρ′−ρ), ρ′ the probability after one more look | Montezuma: 15 rooms vs 2 without bonus at 50M frames; score 3,439 at 100M | value net could not track the bonus without mixed returns |
| Recency | own history | 1 − 1/(steps since a was taken in s) | Singh 2010 foraging | not tested beyond 9 cells |
| Prediction error | a forward model | r_i = (η/2)·‖φ̂(s′) − φ(s′)‖² | VizDoom, Mario | noisy TV |
| Random distillation | a fixed random net f | r_i = ‖f̂(s′) − f(s′)‖² | Montezuma, 22 of 24 rooms | still drawn to some stochastic transitions; scale drifts |
| Learning progress | error history per region | LP = mean error θ steps ago − mean error now, per region | AIBO playground | regions must be built; memory grows |
| Compression progress | a compressor | r_i = bits to code history before − after learning | thought experiments | costly to compute |
| Information gain | a Bayesian model | r_i = η·KL(belief after ‖ belief before) | continuous control (VIME) | posterior intractable; approximated |
| Salient-event surprise | an option model | r_i = τ·[1 − P_o(s′ | s)] when s′ is a salient event | playroom | needs a list of salient events |
| Empowerment | action-to-sensor channel | max over p(aⁿ) of I(Aⁿ; S′) | grid, maze | cost exponential in horizon |

Sources for the rows: count bonus and pseudo-count, formula (N̂ + 0.01)^−½ and Montezuma figures [read:
https://arxiv.org/pdf/1606.01868]; prediction error with a scaling factor η and inverse-model features [read:
https://arxiv.org/pdf/1705.05363]; random network distillation [read: https://arxiv.org/pdf/1810.12894]; learning
progress [read: http://www.pyoudeyer.com/ims.pdf; the windowed formula itself is [memory], the PDF's equation did not
extract]; compression progress, Schmidhuber 1991 and later [memory]; VIME, r′ = r + η·KL[q(θ; φ_{t+1}) ‖ q(θ; φ_t)]
[read: https://arxiv.org/pdf/1605.09674]; salient events [read:
https://web.eecs.umich.edu/~baveja/Papers/FinalNIPSIMRL.pdf]; empowerment [read:
https://uhra.herts.ac.uk/id/eprint/300/1/901933.pdf].

### 2.1 Details that matter for building

- **Why prediction error misleads.** Burda and colleagues list four sources of error: too little data (the useful one),
  randomness in the target, a model class too weak, and the optimiser. Randomness gives the noisy TV: "a TV showing white
  noise would be such an attractor, as would a coin flip". RND sidesteps the second and third by predicting a
  deterministic target inside the predictor's own class [read: https://arxiv.org/pdf/1810.12894]. With sticky actions,
  a forward-model agent in Montezuma oscillated between two rooms at a boundary, an irreducible error [read: same].
- **A literal noisy TV.** Adding a channel-changing TV to a maze "drastically slows down learning", though agents
  sometimes recovered given long enough [read: https://arxiv.org/pdf/1808.04355]. ICM, whose features are trained to
  predict the agent's own act, was unaffected by a fixed patch of white noise covering 40% of the image, because it
  cannot predict acts from that patch [read: https://arxiv.org/pdf/1705.05363].
- **How RND kept the bonus in proportion.** Two value heads (intrinsic and extrinsic), different discounts (0.99 and
  0.999 tried for intrinsic), intrinsic treated as never-ending while extrinsic stops at game over, and the intrinsic
  reward divided by a running standard deviation of intrinsic returns. Best runs: mean 10,070 with 1,024 parallel
  environments; one run visited all 24 rooms; about 1.6 to 2 billion frames [read:
  https://arxiv.org/pdf/1810.12894].
- **Learning progress in a body.** IAC splits the sensorimotor space into regions as exemplars accumulate and rewards
  the drop of prediction error within a region, which keeps the robot away from both the mastered and the unlearnable.
  The authors call it a drive "in the same sense that food level maintenance or heat maintenance are drives" but over
  "an abstract dynamic cognitive variable". In 200 simulated AIBO runs on a play mat, a period of repeated successful
  biting appeared in 100%, of successful bashing in 78%, the full staged sequence in 34%; simple acts were explored
  before complex ones and non-affordant before affordant ones; ε = 0.35. To combine with other rewards they give only a
  weighted sum. Memory estimate: 3 million 20-dimensional exemplars (about 34 days of the robot) ≈ 230 MB [read:
  http://www.pyoudeyer.com/ims.pdf].
- **Detachment and derailment.** Curiosity is "a consumable resource": once an area's reward is used up the agent may
  drift elsewhere and never find its way back to the edge it left, and the random part of its own acting knocks it off
  long precise routes back to a promising place. Go-Explore answers by remembering places and returning to them before
  exploring [read: https://arxiv.org/pdf/1901.10995].
- **When curiosity does not help.** Craftax-1B (a survival and crafting world, 65 achievements, food and drink and
  enemies): PPO with RND, ICM or E3B did not beat plain PPO, and E3B "significantly reduced the reward"; authors'
  hypothesis: the reward is dense enough, and the bonus may "distract the agent". E3B nonetheless did best at the hard
  achievement EAT_PLANT, which the memory agent ignored [read: https://arxiv.org/pdf/2402.16801].
- **Curiosity and death.** With the end-of-life signal removed, "death is just another transition to the agent, to be
  avoided only if it is boring"; agents avoided dying because it sent them back to well-known starts [read:
  https://arxiv.org/pdf/1808.04355]. Two curious agents playing both sides of Pong lengthened rallies until the
  emulator broke [read: same].
- **Salient-event surprise as boredom.** In the playroom, intrinsic reward for an event falls as its option model
  learns to predict it; the agent "gets bored … and moves on", but keeps doing old acts when they are steps toward newer
  events; an agent with this reward learned a 14-step extrinsic task far faster (100 repetitions) [read:
  https://web.eecs.umich.edu/~baveja/Papers/FinalNIPSIMRL.pdf]. The authors' own limit: it "cannot account for what
  makes many forms of exploration and manipulation interesting" [read: same].
- **Empowerment's cost and meaning.** In an open grid with five acts, n-step empowerment is log₂ of the cells reachable,
  log₂(2n² + 2n + 1): 2.3 bits at one step, 5.93 bits at five [read:
  https://uhra.herts.ac.uk/id/eprint/300/1/901933.pdf]. In a maze it is roughly the inverse of mean shortest distance to
  all other cells; the authors note the two would part if a predator were added [read: same]. Exact computation
  enumerates |A|ⁿ action sequences (5⁵ = 3,125 for five steps) and runs Blahut-Arimoto iterations on that channel
  [calc, from the definition read above]. The survey calls it "a task-independent utility function" measuring control
  over what one can perceive and offers a fast approximation for continuous domains [read, abstract:
  https://arxiv.org/abs/1310.1863].

### 2.2 Cheap tabular forms (as specified in the sources)

Count: one counter per banded state (or state-act); recency: one timestamp per state-act; learning progress: per region
a short ring of θ recent errors and the same θ steps back; salient surprise: one predicted probability per event and
context; empowerment with deterministic moves and position-only senses: a count of reachable cells within n steps
[read: sources in the table]. For 10,000 banded states and 10 acts, counts or timestamps are 100,000 integers per
animal and one lookup per candidate act per decision [calc].

## 3. Wanting one's acts to work: competence, mastery, play

- **Effectance.** White (1959) argued for a motive to have effects on the environment, separate from drives [memory].
- **Competence signals beat knowledge signals for learning many skills.** On a simulated arm learning several reaching
  skills, "intrinsic reinforcements purely based on the knowledge of the system are not appropriate", and "the stronger
  the link between the IM signal and the competence of the system, the better the performance" [read, abstract:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3824099/]. Their best signal is the change in a predictor of whether the
  chosen skill will succeed [memory].
- **Play's definition.** Burghardt's five criteria: not fully functional in the form or context shown, spontaneous or
  rewarding in itself, different in form or timing from serious use, repeated, and begun in a relaxed, healthy, low-stress
  setting [snippet: https://phys.org/news/2010-10-ut-professor-turtles-recess.pdf]. His surplus resource theory names
  health, diets able to sustain activity, play partners, and parental care that gives the young spare time and energy
  [snippet: https://nifplay.org/comparison-matters-curiosity-bears-surplus-energy-and-why-reptiles-do-not-play/].
- **Who plays.** Most mammals, many birds; also reported in turtles, fish, cephalopods, crabs and ants [read:
  https://phys.org/news/2015-08-linked-sluggish-growth-infant-monkeys.html]; bumblebees roll balls (file 02).
- **Play falls when times are bad** in calves at weaning and monkeys short of food [read: same]. A pronghorn fawn that
  did not play could weigh 7% more by week 12; play in kittens costs at most 9% of daily energy; seal pups at play are
  taken by predators [read: same].
- **But play is not only surplus.** Seventeen wild Assamese macaque infants: play sped motor skill and slowed growth;
  "even under moderate natural energy restriction, investment in locomotor play accounted for up to 50% of variance in
  growth", contradicting the surplus view [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC4643810]. The
  popular account gives 30% slower growth [read: https://phys.org/news/2015-08-linked-sluggish-growth-infant-monkeys.html].
- **Models of when play pays.** Dynamic programming over forage, play and rest with energy and an ability variable: when
  ability lowers predation while foraging, play stays optimal if foraging's death rate is about six times play's (0.0012
  against 0.0002); when ability raises foraging success, play appears early (about 40% of individuals in the first 30
  steps) and stops after weaning; when ability raises breeding success, play persists even when its benefit is tiny and
  its energy cost high [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10507573]. The same paper states play "occurs
  only when the animal is free from external stressors and threats" [read: same].
- **Play in simulation.** Auerbach, Kanarek and Burghardt (2015) inserted play as a mutant act that costs energy and
  raises death risk; it became fixed at a low rate, which they relate to resources running down faster for
  non-players; when play raised foraging skill it spread and then collapsed [snippet:
  https://trace.tennessee.edu/utk_ecolpubs/69; read, as described in https://pmc.ncbi.nlm.nih.gov/articles/PMC10507573].
  Tamura et al. (2012) gave artificial lives "plays or hobbies" by design and found group performance steadier [read,
  abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC3518964]. An LLM coding assistant placed in a virtual body with no
  task stacked towers, drew mandalas and ran physics experiments across 13 agents over 30-hour runs [read, abstract:
  https://arxiv.org/abs/2610.07130]; this is not a cheap mechanism and not an animal. In none was play an unwritten
  consequence of a drive in an embodied animal.

## 4. Curiosity in real animals, with numbers

- **Information has value of its own.** Two monkeys chose a cue that revealed the size of a coming water reward over a
  random cue, about 80% and near 100% of choices, though the choice did not change the water; 47 dopamine neurons
  signalled the expected value of information as they did water; within one monkey neural and behavioural preference
  correlated (ρ = 0.44) [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2723053/]. Two other monkeys paid an average 33%
  and 20% of offered water for advance information (indifference at about 74 and 44 µl less), choosing it 83% at equal
  water; orbitofrontal neurons coded water and information separately rather than as one value [read:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4320007].
- **Dopamine and novelty.** Kakade and Dayan read novelty responses as a bonus added to reward,
  δ = r + n(u, T) + v(t+1) − v(t), with n falling over trials (hyperbolically or exponentially; "the precise form of decay
  is irrelevant"). Such a bonus "distorts" the reward landscape and can harm behaviour "if they do not decrease to 0
  adequately quickly"; a potential-based shaping bonus does not distort the best policy and is learned away. Salient novel
  stimuli activate dopamine cells "for between a few and many trials" [read:
  https://sites.socsci.uci.edu/~lpearl/courses/readings/KakadeDayan2002.pdf].
- **Hunger and exploration.** Hungry mice explore novel objects more, through hunger neurons acting on dopamine in the
  tail of the striatum [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC12712896]. The older rat literature
  is split: deprivation raised preference for the novel half of an apparatus in one study, did not change maze
  exploration in another, lowered it in a third [snippet: https://www.nature.com/articles/209432a0].
- **Neophobia evolves.** 1,439 birds of 136 species: neophobia differs consistently between individuals and species;
  diet specialists and migrants are more neophobic [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC12520376].
  In hyenas, more varied exploration solved puzzles and neophobia blocked success (file 02).
- **Boredom as a need.** Mink in barren cages (n = 16) against enriched (n = 13): faster to contact all ten stimuli
  (P = 0.003), longer with ambiguous ones, more treats eaten (P = 0.037, not surviving correction), no difference in fear;
  read as boredom, a state of seeking stimulation, not apathy; locomotor stereotypy went with lower interest
  [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3498363/]. Across 35 carnivore species in zoos, larger wild home range
  predicted more pacing and higher infant mortality in captivity [snippet:
  https://www.scientificamerican.com/article/zoo-life-problematic-for/]; a reanalysis found home range explained the
  apparent travel-distance effect on stereotypy [snippet: https://core.ac.uk/download/83928971.pdf]. Burn's 2017 review
  of animal boredom was not found [memory of its existence only].
- **People.** In Wilson et al. 2014, many people chose mild self-shocks over 15 minutes alone with their thoughts (6 of
  24 women; the men's figure, 67% in my memory, not verified) [snippet: https://pubmed.ncbi.nlm.nih.gov/24994650/];
  a critique notes 57% never shocked themselves and 17% gave more than two [snippet:
  https://www.frontiersin.org/articles/10.3389/fpsyg.2014.01427].

## 5. Social needs with set points

- **Social homeostasis, the proposal.** Matthews and Tye treat social connection as an "innate need" with a detector, a
  control centre comparing to a set point, and effectors that restore contact, by analogy with energy and fluid
  balance [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC7593988]. A 2026 follow-up proposes a "dynamic
  range" set by past experience, within which social input varies without triggering correction [read, abstract:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC12940460].
- **Loneliness neurons.** In mice, dorsal raphe dopamine neurons change after acute isolation, fire more on social contact
  after isolation, are needed for rebound sociability, and when driven increase social preference while causing place
  avoidance (an aversive state that drives contact); the size of their effect is predicted by social rank [read,
  abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC4752823].
- **Isolation like fasting.** Forty people after 10 hours of isolation or fasting: midbrain responses selective to social
  cues after isolation and food cues after fasting, correlated with craving; "deprivation narrows and focuses the brain's
  motivational responses to the deprived target" [read, abstract: https://pmc.ncbi.nlm.nih.gov/articles/PMC8580014].
- **Care as a drive.** Rat mothers bar-press for pups (Lee, Clancy and Fleming 1999); early postpartum mothers prefer a
  pup-paired chamber over a cocaine-paired one, late postpartum mothers the reverse (Mattson et al. 2001) [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2430092]. The drive's strength thus changes with the stage of breeding.
- **Reciprocity.** Twenty fasted vampire bats over two years: food received was the best predictor of food given, 8.5
  times more important than relatedness; 64% of sharing pairs unrelated [snippet:
  https://datadryad.org/stash/dataset/doi:10.5061/dryad.tg7b1].
- **Rank.** Found only as a quantity updated by wins and losses (winner and loser effects) that feeds back on stress
  [snippet: https://ar5iv.labs.arxiv.org/html/1712.03407; snippet: https://elifesciences.org/articles/71401v1]. No
  source found treats rank as a regulated variable with a set point.
- **Models.** One agent model (NetLogo, six agents, 30,000 steps, 24 runs per condition) gives each animat Energy (set
  point 0.7) and Socialness (0.8) drives; behaviour intensity is deficit times cue; touching restores Socialness; a
  cortisol-like signal shifts the energy set point, an oxytocin-like signal raises the stress threshold and flattens
  perceived rank. Lifespans: allostatic +13% over homeostatic, social allostatic +29% over homeostatic, gap widening in
  more variable worlds; no learning of acts reported; costs of allostasis not modelled [read:
  https://arxiv.org/html/2508.12791v1]. No homeostatic reinforcement-learning treatment of a social variable was found.

## 6. Humans once basic needs are met

- **Maslow's ladder.** Wahba and Bridwell (1976) reviewed ten factor-analytic and three ranking studies and found only
  partial support for the hierarchy, little for the order, more for basic needs than higher ones [snippet:
  https://colab.ws/articles/10.1016%2F0030-5073%2876%2990038-6]. Tay and Diener, 123 countries: basic needs went most
  with life evaluation, social and respect needs with positive feelings, and the link of each need to well-being was
  "largely independent of whether other needs were fulfilled"; the order of psychosocial needs was fairly consistent
  across countries, while basic and safety fulfilment depended on the country [read, abstract:
  https://doi.org/10.1037/a0023779]. Kenrick and others keep the base of the pyramid, tie each motive to immediate
  threats and opportunities, and ground it in evolution [read, abstract:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3161123]; their top layers are mate acquisition, mate retention and
  parenting, with lower motives staying active rather than being left behind [memory].
- **Three needs of self-determination theory** (autonomy, competence, relatedness; Deci and Ryan [memory]). Chen and
  others, Belgium, China, USA, Peru (N = 1,051 in study 2): effects of need satisfaction and frustration on well-being
  were equivalent across the four countries and not moderated by how strongly individuals said they wanted each need
  met [snippet: https://link.springer.com/article/10.1007/s11031-014-9450-1].
- **Adaptation.** Brickman and others (1978) found lottery winners not much happier than controls a year on [memory].
  Diener, Lucas and Scollon list five revisions: set points are not neutral, differ between people, differ between
  components of well-being, can change, and people differ in adapting [read, abstract:
  https://doi.org/10.1037/0003-066x.61.4.305]. Income: the 2023 joint reanalysis found well-being rising with log
  income for most people and flattening only for the least happy [snippet:
  https://knowledge.wharton.upenn.edu/article/does-money-buy-happiness-heres-what-the-research-says/]; a 2024
  preprint contests the threshold choice [snippet: https://arxiv.org/html/2401.05347v1].
- **Status.** Controlling for own income, higher neighbours' earnings go with lower happiness (Luttmer 2005) [snippet:
  https://www.nber.org/papers/w10667]. Solnick and Hemenway's survey asked people to choose between worlds of higher
  absolute or higher relative standing [snippet: https://ideas.repec.org/a/eee/jeborg/v37y1998i3p373-383.html]; the
  figure that about half chose the relatively better world is [memory]. Veblen's conspicuous consumption is a hypothesis
  these support in part [memory].
- **Time with affluence.** US men's weekly leisure rose by about six to nine hours from 1965 to 2003, women's by four to
  eight; from 1985 to 2005 men without high school gained 8 hours while college men lost 6 [snippet:
  https://www.nber.org/papers/w12082].
- **Foragers' time.** Lee's !Kung: 2.2 to 2.4 hours a day of subsistence work, but 44.5 (men) and 40.1 (women) hours a week
  of all work including tools and housework [snippet: https://en.wikipedia.org/wiki/Original_affluent_society]. Ache
  men forage over 6 hours daily, women under 2 [snippet: https://link.springer.com/article/10.1007/BF00888378]. Kaplan
  (2000) disputes how well fed and leisured foragers are [snippet: https://www.gwern.net/doc/sociology/2000-kaplan.pdf].
  Agta camps doing more farm or wage work had substantially less leisure, mostly through women; leisure was about a
  third of daylight hours [read, abstract: https://doi.org/10.1038/s41562-019-0614-6; snippet for the third:
  https://discovery.ucl.ac.uk/id/eprint/10091712/3/Dyble_Agta%20time%20budgets%20MS.pdf]. Ache men forage beyond their
  family's needs and the surplus is shared widely, which Hawkes read as gaining standing (the "show-off" account)
  [memory].

## 7. Bodily and non-bodily drives in one agent

- **Curiosity as one more deficit.** Cos, Cañamero, Hayes and Gillies: three homeostatic variables (nutrition, stamina,
  restlessness), each decaying and each driving one drive (hunger, fatigue, curiosity); interacting with any object
  restores the curiosity variable; the most urgent drive wins [read:
  https://uhra.herts.ac.uk/id/eprint/4123/1/CosCanameroHayesGillies_AB_2013_Final_camera.pdf]. Lewis and Cañamero found
  that pleasure tied to and pleasure untied from physiological needs both improved a robot's viability and flexibility
  [snippet: https://uhra.herts.ac.uk/id/eprint/5545/1/Published_Version.pdf].
- **Adaptive priorities.** Konidaris and Barto (2006) keep drive levels comparable and adapt each drive's priority over
  the robot's life; a later critic says priority was set from outside [snippet: https://arxiv.org/pdf/1705.05172;
  snippet: https://arxiv.org/pdf/2302.09759]. Paper not opened.
- **Curiosity with homeostatic regulation.** Magrans de Abril and Kanai add a homeostatic term to a curiosity reward
  [snippet: https://arxiv.org/abs/1801.07440]. Yu, Chang and Kanai pair boredom (a homeostatic devaluation) with
  curiosity (progress in devaluation); boredom-enabled agents built better world models [read, abstract:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC6349823].
- **How a bounded need gets gamed.** With an act that resets needs cheaply, PPO agents under a homeostatic satiation
  reward solved DoorKey in 2 of 80 seeds against 71 of 80 without that act, KeyCorridor 0 of 20 against 20 of 20; a
  self-fillable satisfaction signal did worse than none (1 of 20 against 11 of 20); a cost of 0.1 per press restored
  performance in every seed [read, abstract: https://arxiv.org/abs/2611.01183].
- **The Sims.** Objects advertise what they offer for each need; each need has a response curve so a fridge's appeal is
  near zero when full and dominant when starving; distance discounts; the highest scoring offer wins [snippet:
  https://users.cs.northwestern.edu/~forbus/c95-gd/lectures/The_Sims_Under_the_Hood_files/outline.htm]. Fun and Social are
  needs of the same kind as Hunger [memory]. The Sims 2 added wants and fears drawn from aspiration, age and personality,
  moving an aspiration meter whose collapse brings breakdown [snippet:
  https://www.thesimswiki.com/wiki/Aspiration_bar]. File 00 records an unconfirmed claim that objects were made worse on
  purpose to keep play interesting; no documented account of what broke was found.
- **Artificial-life worlds.** Creatures had a boredom drive among its instincts (file 01). The only population study
  where a non-food reward evolved is Kanagawa and Doya (section 1.2). No world found in which well-fed agents turned to
  something other than surviving and breeding without that being written in.

## 8. Needs that shift across generations without a designer

- **Evolved rewards track the world they evolved in**: the hungry-thirsty and boxes terms exist because water and boxes
  were constant across environments [read: https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf]; with
  centred food almost nothing evolved, and with food that moved periodically the action reward turned mostly negative
  [read: https://arxiv.org/html/2406.15016v1]. Reward search helps most when environments vary, change, or lives are
  short [read, annotation: https://gpbib.cs.ucl.ac.uk/gp-html/Niekum_2010_ieeeTAMD.html].
- **Mismatch.** Herring gull chicks peck harder at a thin red rod with white rings than at a real bill; oystercatchers
  prefer a dummy egg five times normal size [snippet: https://en.wikipedia.org/wiki/Supernormal_stimulus]. An inborn
  reward tuned to a past world can be over-satisfied by a new object, as sugar is held to be for people [memory].
- **Copying wants.** Rats come to prefer foods smelled on a companion's breath (Galef) and female guppies copy others'
  mate choices (Dugatkin) [memory]: preferences, not only skills, pass socially.
- **Niche construction.** Animals and people change the world their descendants are selected in (Odling-Smee, Laland
  and Feldman) [memory]; a need met reliably by built things stops selecting.

---

## Endings

### (a) Candidate non-bodily drives

| Drive | Computed from | Formula | Cost per decision (tabular) | Known failure | Real-animal evidence |
|---|---|---|---|---|---|
| Recency novelty | own history | 1 − 1/(steps since a in s) | one timestamp read per candidate act | not tested past toy worlds | dopamine novelty responses that fade over trials [read: Kakade and Dayan] |
| Count novelty | visit counts | β/√(n + 0.01) | one counter read | fades; detachment, derailment | mice and rats explore novel objects; neophobia varies by species [read: ManyBirds] |
| Prediction error | forward model | ‖predicted − actual‖² | one model prediction | noisy TV | monkeys value information [read: Bromberg-Martin] |
| Learning progress | error history per region | old mean error − new mean error | a ring of errors per region | needs regions; memory grows | human free exploration fits a progress term (file 02) |
| Information seeking | belief before and after | KL(after ‖ before) | posterior update per option | costly; approximate | monkeys pay 20 to 33% of water for early information [read: Blanchard] |
| Competence | predictor of skill success | change in predicted success | one predictor per skill | needs a skill list | macaque play builds motor skill at a growth cost [read: Berghänel] |
| Empowerment | action-sensor channel | max I(Aⁿ; S′) | |A|ⁿ sequences [calc] | expensive; misses danger | none direct found |
| Boredom (stimulation deficit) | time since last new or varied input | restlessness variable rising with time, reset by interaction | one variable | can be filled by any interaction; gameable | barren-caged mink seek all stimuli [read: Meagher and Mason]; pacing in wide-ranging carnivores [snippet] |
| Company | contact received | set point minus recent contact | one variable per animal | none modelled with learning | isolation craving like hunger [read: Tomova]; loneliness neurons [read: Matthews 2016] |
| Care | contact with own young | drive scaled by breeding stage | one variable | none modelled | mothers bar-press for pups; pup over cocaine early postpartum [snippet] |
| Reciprocity balance | received minus given, per partner | ledger per known individual | one number per partner | none modelled | vampire bats: received predicts given 8.5× more than kinship [snippet] |
| Standing | wins and losses | updated rank | one number | not found as a set point | winner and loser effects [snippet] |

### (b) Keeping them in proportion to bodily needs, as the sources state it

- **The weight is narrow and searched, not reasoned.** The best thirst term sat at 0.04 with fitness falling on both
  sides; larger non-fitness rewards stopped the animal eating [read: Singh 2009]. Yet in the foraging maze the best
  novelty weight was larger than the food weight [read: Singh 2010]. Evolution left minor reward weights scattered
  across runs [read: Kanagawa and Doya].
- **Separate streams.** RND kept curiosity in its own value head, with its own discount, and scaled by a running
  standard deviation [read: Burda 2018 RND].
- **Fading by design.** Novelty bonuses distort unless they decay; shaping bonuses do not distort [read: Kakade and
  Dayan]. But a fading bonus cannot carry a skill across a long empty period, which needs a lasting inborn reward [read:
  Singh 2010].
- **Satiety gating holds for play, not for exploration.** Play is described as beginning in a relaxed, safe, healthy
  state and falling in hard times [snippet: Burghardt; read: phys.org], but wild macaques kept playing under moderate
  restriction [read: Berghänel], and hunger raises exploration [read: Kamath 2025]. Models make play depend on how much
  safer it is than foraging [read: Mallpress and Špinka].
- **No strict ladder in people.** Need effects on well-being are largely independent of other needs' fulfilment [read:
  Tay and Diener]; need effects do not depend on how much people say they want them [snippet: Chen 2015].
- **Deprivation narrows.** A deprived need focuses motivational responses on its target [read: Tomova].
- **Winner takes all or curves.** Robots: most urgent drive wins [read: Cos 2013]; The Sims: per-need response curves
  scale offers [snippet].
- **A cheap refill was gamed.** A bounded need with a cheap self-refill was exploited until each refill had a cost
  [read: Metoyer 2026].
- **Dense rewards crowd out curiosity**, and curiosity distracts when they are dense [read: Craftax].

### (c) What nobody has shown

- An agent with several bodily needs and any non-bodily drive, measured on what it does once its body is comfortable.
- Optimal-reward search with more than two needs, with social terms, or across generations of bodies.
- Play appearing, unwritten, from drives in a simulated animal (it has been inserted, designed in, or produced by a
  large language model).
- A homeostatic learner for company, care, reciprocity or rank; status as a regulated variable in animals.
- A tested way to set the relative weights of bodily and non-bodily drives other than search; Morville's unit objection
  (file 09) applies to every table row above.
- A boredom variable that produces stereotypy in a model, as barren cages do in mink and carnivores.
- Any simulation where what people do changes, unwritten, as easy needs become met.

### Could not open

- IEEE TAMD page and the UVic mirror of Singh 2010 (the Michigan copy was read in full).
- Niekum, Barto and Spector 2010 full text; the AAAI version (bot wall).
- Konidaris and Barto 2006 (no free copy found).
- Berghänel 2015 full text (PMC verification page; abstract read through Europe PMC).
- Bhui and others 2019 on forager work time (403).
- Hawkes and others 1985 "How much is enough" (scanned, no text).
- The play chapter at arpi.unipi.it (403); Harcourt 1991 on fur seal play deaths.
- Burn 2017 on animal boredom; Clubb and Mason 2003 and Wahba and Bridwell 1976 full texts; Brickman 1978; Lucas 2007;
  Solnick and Hemenway 1998 full text; Auerbach and others 2015 full text; Lewis and Cañamero full text.
- Documented post-mortems of The Sims' needs system.
