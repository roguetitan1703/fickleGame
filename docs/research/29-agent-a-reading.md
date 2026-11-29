# 29: Agent A's reading, one entry per source (started 30 Nov 2026)

Each entry: the source and how it was read; the measurement of mine it was read for; what it says;
what I took and built (commit), or why nothing; the measured effect against the prediction.
"Read via file NN" means I read our own research file's account of the source, not the source itself.

---

## Jaderberg et al. 2017, "Reinforcement learning with unsupervised auxiliary tasks" (UNREAL), ICLR, arXiv 1611.05397

- Read: via file 18 section 3.2 (that file's author read the paper); the paper itself not opened by me.
- For: claim (1), the slow part's first-meeting guess at 1.10 times a plain mean's error
  (`27-agent-a-log.md`, "The slow part against a plain mean"); half of all take-ins give nothing.
- Says: beside the agent, a 2,000-step buffer split into rewarding and non-rewarding steps, sampled
  equally from both, trains a three-way guess of the next reward (zero, positive, negative). With the
  other auxiliary tasks it reached A3C's best Labyrinth score about 10 times faster (median 11).
- Taken: the plan to split the guess into the chance a take-in gives anything and the amount when it
  does, the chance trained on a balanced draw. Not built yet (claim (1) comes after claim (2)).
- Effect: not yet measured. Prediction written in the log: 0.95 to 1.02 times the mean after the split.

## McClelland, McNaughton and O'Reilly 1995; Kumaran, Hassabis and McClelland 2016 (complementary learning systems)

- Read: via file 18 section 3.4.
- For: the same measurement as above; also why the fast memory carries the brain.
- Says: a slow shared learner taught only the newest facts overwrites what it knew (the penguin
  example: focused learning made all animals swimmers); taught by interleaved replay it keeps the
  shared structure. A fast store should mark rare, salient events so typical ones do not swamp them.
- Taken: (a) the brain's existing split, a slow part and a fast memory keyed by look, already follows
  it; (b) planned: the slow part to learn from a small replay of past meetings, interleaved. Not built
  yet.
- Effect: not yet measured. Prediction in the log: 0.85 to 0.95 times the mean with (a) and (b).

## Sutton 1990 (Dyna); Sutton, Szepesvári, Geramifard and Bowling 2008 (linear Dyna)

- Read: via file 09 section 4; Dyna's maze figures there are from that file's author's memory; the
  2008 paper was read by that author.
- For: claim (2), food behind one act; and file 28 finding 4 (a learned estimate of the far future gave
  credit to the wrong act: in my brain rest "led to" drinks, so its weight is 0).
- Says: learn a model of what an act does and use it for short look-aheads (Dyna: extra one-step
  updates from the model after each real step; 5 planning steps cut a maze from about 25 episodes to
  about 5). Linear Dyna learns a matrix that predicts the next features and plans with it.
- Taken: the direction for claim (2): a learned model of what an act makes appear, used for a one- or
  two-step look-ahead at choice time, instead of a cached future value. Design in the log; build
  follows.
- Effect: to come.

## Yu and Dayan 2005, "Uncertainty, neuromodulation, and attention", Neuron 46

- Read: from memory, not checked.
- For: the fast memory's surprise reset (KAPPA), designed at the plan stage.
- Says (from memory): expected uncertainty (known noise) should lower trust in each single outcome;
  unexpected uncertainty (a change in the world) should make the learner drop old beliefs. The two are
  carried by different signals.
- Taken: the fast memory resets a key when an outcome falls further than KAPPA from its guess, and
  otherwise averages. Built at af88ebd.
- Effect: not measured on its own. Selection moved KAPPA from 3 to 4.6 (generation 9's best), that is
  toward fewer resets.

## Behrens, Woolrich, Walton and Rushworth 2007, "Learning the value of information in an uncertain world", Nature Neuroscience 10

- Read: from memory, not checked.
- For: the fast memory's learning rate, which falls with the count of meetings and has a floor.
- Says (from memory): people raise their learning rate when the world is volatile and lower it when it
  is stable, close to a Bayesian learner that tracks volatility; the anterior cingulate's activity
  follows the estimated volatility.
- Taken: a floor on the fast memory's rate (C0 and the floor root), so a key never stops learning.
  Built at af88ebd. No volatility estimate was built.
- Effect: not measured on its own. Selection moved the fast part's lowest rate number from 4 to 4.9.

## Keramati and Gutkin 2014, "Homeostatic reinforcement learning for integrating reward collection and physiological stability", eLife 3

- Read: via file 09 section 2.1.
- For: the value of an outcome by the present needs (the drive in the chooser).
- Says: reward is the drop in a drive D(H) = (sum |h* - h|^n)^(m/n), n > m > 1; this makes the most
  deprived need count most per unit and gives risk aversion. Shown in one dimension.
- Taken: the chooser values a predicted change by need-weighted gains toward the line of danger (S x A
  x change over distance), a different shape with the same purpose. Built at af88ebd.
- Effect: the water part's shape mattered most: "water counts for nothing under one drink of debt",
  turned off, dropped day-30 survival from 39 to 16 of 96 (log, ablation table).
