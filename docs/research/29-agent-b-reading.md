# 29. Agent B's reading

One entry per source, added as I go (owner's direction, 30 Nov 2026). Each says how it was read, the measurement of
mine it was read for, what it says, what I took and built (or why nothing), and the measured effect against the
prediction. "From memory, not checked" marks a claim I have not read in the source itself. Searches carry only the
general scientific question.

## Sources leaned on before this file began

### Keramati and Gutkin 2014, "Homeostatic reinforcement learning for integrating reward collection and physiological stability", eLife 3:e04811
https://elifesciences.org/articles/04811 (read in part: the first part of the PMC copy, PMC4270100).
- Read for: why a paid drink is a weak signal (remedy 3: mean reward 0.045 against a spread of 0.18 over moving acts;
  most drinks at water 0.28 of 1.5).
- Says: drive D(H) = (sum over needs of |setpoint - h|^n)^(1/m) with n > m > 1; reward of an outcome is the drop of
  drive it causes, D(H) - D(H + K). Reward is concave in the outcome's size, and the same outcome pays more the deeper
  the deficit. With a discount below 1, maximising discounted reward is the same as minimising discounted deviation;
  the discount is what makes the shortest path to the setpoint best. Their simulations use a model-free learner on
  action values and, for the oral/fistula studies, a model-based one.
- Took: for one need the drive is |deficit|^(n/m), a power just above 1, so it rises nearly in a straight line from
  the setpoint. My remedy 3 drive was the square, which is flat at the bottom: a drink at a mild deficit pays almost
  nothing. That is the reason for the straight-line weight beside the square (water and reserve), now on the list
  for selection (remedy 3 selection, remedy 4).
- Effect: pending (remedy 3 selection; remedy 4 rerun).

### Barto, Sutton and Anderson 1983, "Neuronlike adaptive elements that can solve difficult learning control problems", IEEE SMC 13
From memory and from our file 10 part 1; not checked.
- Read for: the remedy 3 design (critic and doer with fading traces).
- Says (from memory): an adaptive critic learns a prediction of reinforcement and gives the doer an internal signal
  (the TD error); the doer's leanings move by that signal times a fading trace of what it did. Pole balancing needed
  many trials.
- Took: remedy 3's design. Measured: one life is not enough for the leanings to move (drink ranked first 1.6% on
  day 1, 1.5% on day 3), and the links never made drinking depend on thirst (628,879 of 629,218 water take-ins while
  sated). Consistent with its known slowness.

### Collins and Frank 2014, "Opponent actor learning (OpAL)", Psychological Review 121
From memory, via our file 10 part 1; not checked.
- Read for: remedy 3 (separate go and no-go leanings).
- Says (from memory): two actor weight sets for go and no-go, updated by the critic's error with opposite signs and a
  multiplicative (Hebbian) term, so that the balance of the two can be shifted by dopamine level.
- Took nothing: one actor was the smaller change; the measured failure (the links not moving) is not the one OpAL
  addresses.

### Dayan, Niv, Seymour and Daw 2006, "The misbehavior of value and the discipline of the will", Neural Networks 19
From memory, via our file 10 part 1; not checked.
- Read for: inborn leanings (Pavlovian bias) beside learned ones.
- Says (from memory): Pavlovian responses (approach what predicts reward, withdraw from what predicts punishment)
  compete with instrumental choice and can override it, which looks like misbehaviour but is cheap prior knowledge.
- Took: the act priors on the inborn list, set by selection, are my form of such a bias. The 40-day selection of the
  remedy-1 brain packed one (rest +0.78, take in +0.72, move on -1.15); frozen from birth it did not live.

### Yoshida et al. 2025 (homeostatic recurrent agent)
From our file 18 section 1; not checked in the source.
- Read for: what state a homeostatic learner needs.
- Says (as our file reports it): an agent given the history of its body readings and its last act survived, and one
  given the present readings alone did not.
- Took: the fading units fed the readings, their change and the last act (kept in remedies 3 and 4).

## Sources read for the fallback (episodic control)

### Blundell, Uria, Pritzel, Li, Ruderman, Leibo, Rae, Wierstra and Hassabis 2016, "Model-free episodic control", arXiv:1606.04460
https://arxiv.org/abs/1606.04460 (read in part, through a text copy of the full paper).
- Read for: the lead's fallback, and my causes 1 and 2 (the flood of futile one-minute take-ins; a futile try barely
  moving its preference).
- Says: a table per action of the best discounted return ever seen after that action in that state, written after
  each episode, Q(s,a) = max(Q(s,a), R). An unseen state takes the mean of its k nearest neighbours (k = 11 on Atari,
  50 on Labyrinth) in a 64-number random projection of the screen. Up to a million entries per action; the least
  recently used is dropped. Faster early than DQN, A3C and prioritised replay on five Atari games. On Forage and Avoid
  A3C needed over 40 million steps to reach what episodic control reached in under 3 million. The authors' own warnings:
  the max rule is "not suited" to stochastic worlds and is risk-seeking there; storing the plain return did worse in
  their trials; the advantage fades in longer runs, and parametric learners overtook it on some games.
- Took: remedy 4. One case per (look, act), read by nearness of the readings. I keep the mean, not the max, because
  our worlds vary. The worth is written at once and refined as the minutes pass, instead of after an episode: an
  animal has one life and no episodes.
- Effect: pending (remedy 4 E-B1 rerun; prediction in 27, "Remedy 4").

### Lengyel and Dayan 2007, "Hippocampal contributions to control: the third way", NIPS 20, pp. 889-896
https://proceedings.neurips.cc/paper/2007/hash/1f4477bad7af3616c1f933a02bfabe4e-Abstract.html (abstract only; the full
text did not load).
- Read for: the lead's fallback.
- Says (abstract): a third controller beside the model-based and the habitual ones, using episodic memory, is most
  useful in complex settings with inferential noise and early in learning, before habits form.
- Took: support for using episodic worth early in life, which is exactly where my animals die (thirst, median day 4).
  Nothing else could be checked.

### Pritzel, Uria, Srinivasan, Puigdomenech, Vinyals, Hassabis, Wierstra and Blundell 2017, "Neural episodic control", arXiv:1703.01988
https://arxiv.org/abs/1703.01988 (read in part, through a text copy).
- Read for: whether remedy 4's choices (the mean, a worth that bootstraps at first and less later) have a precedent.
- Says: one memory per action of (key, value). An existing key's value moves by Q += alpha (Q_N - Q) with a high alpha,
  which is a running mean, not MFEC's max. The target is an N-step return (N = 100, discount 0.99) plus the discounted
  best estimate at step N. Values are read from the 50 nearest keys with kernel 1/(d^2 + 0.001), heavy-tailed so that
  no single point takes all the weight. A mix of returns and backed-up estimates "worked better" than MFEC's pure
  returns. Median human-normalised score at 1 million frames: 16.7% against MFEC's 12.8%, A3C's 0.4% and DQN's -0.7%.
- Took: support for two choices already in remedy 4: the mean (here a sum and a count per case), and a worth that
  leans on the critic at first and less as the minutes pass. My kernel is also heavy-tailed: 1/(1 + d^2/width^2),
  squared. I took nothing new from it. Its cases are written N steps late; mine are written at once and refined.
