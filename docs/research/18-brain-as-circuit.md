# 18: The brain as a circuit of parts: body sense, prediction, state, memory, instinct, learning, cost (28 Nov 2026)

Research reader's report. Web only. Findings, not recommendations. The question behind it: how a small brain should
be built as a circuit of parts so that it (a) senses its own body, (b) predicts what acts will do, (c) keeps state and
memory, (d) is born with instincts, (e) learns from the data its own life produces, and (f) is cheap to run.

(Asked for as file 14; that number was already taken by `14-method-and-body-sources.md`, and 15 to 17 exist too, so
this is 18.)

**What this file does not repeat.** Keramati and Gutkin's drive formula, parameters and stated limits (file 09
section 2.1, file 03 section 3.3); Singh, Lewis, Barto (and Sorg) on searched inborn rewards (file 15 section 1.1);
neural episodic control, fast weights, differentiable plasticity as a memory, DreamerV3, GRU cost per size, stream-x
eligibility traces, loss of plasticity (file 13 sections 2, 3, 6, 8.1); evolved plastic networks, Najarro and Risi,
Miconi's two papers, Hinton and Nowlan, Fernando's Baldwin/Lamarck test, DERL (file 11 sections 1.1 and 1.5); Zador
2019 and the genomic bottleneck (file 03 sections 5.1, 5.2); Polyworld's genes, Hebbian rule and cost (file 01
section 4); reservoir computing in outline (file 03 section 4.6); Dyna and prioritised sweeping (file 09 section 4).
Where I add to those, I say so and point back.

**Marks.** [read: URL] I opened the page or PDF and the claim is in it (PDFs were turned into text locally and the
passage read). [abstract: URL] only the abstract was read. [second-hand: source] the claim comes from another paper's
account of it, not from the original. [file NN] already sourced in an earlier notes file. [memory] recalled, not
checked this session. [calc] my own arithmetic from stated sizes.

**Could not open, or only in part.** Hull's *Principles of Behavior* (1943; a book, not opened). Nolfi, Elman and
Parisi 1994 (no copy found; reported through Carse and Oreland's replication, which describes the set-up in detail).
Harvey 1996 (only through Carse and Oreland). Lengyel and Dayan 2007 (abstract only). Izquierdo, Harvey and Beer 2008
(abstract only). Keinan et al. 2004 on Shapley lesion analysis (search summary only; its method is used and described
in Fakhar and Hilgetag 2022, which I read). Beer 1996 and Yamauchi and Beer 1994 (only through Beer 2003 and Blynel
and Floreano 2002). Bellec et al. 2020 (e-prop): the bioRxiv text, but its equations and complexity formulas did not
render; the Nature and PMC copies were blocked. The second half (after 100,000 characters) of Keramati and Gutkin,
Soltoggio et al., SimPLe, Fakhar and Hilgetag, Edlund et al. Konidaris and Barto 2006 (no copy found).

---

## LEAD'S DIGEST (findings that could change a design)

1. A predictor trained on the animal's own data is weakest exactly where it matters most: small, rare or sudden
   things. SimPLe's model let bullets "disappear"; the World Models picture encoder dropped the road tiles that
   mattered and kept brick walls that did not; a careful study found model accuracy "mirrors the distribution of
   training data". A chooser that trusts such a model learns to exploit its errors: in VizDoom the controller found a
   policy under which the dreamed monsters never fired; at low model noise it scored 2,086 in the dream and 193 in
   the real game, worse than random (210). [read: worldmodels.github.io; arXiv 1903.00374; arXiv 2203.09637]
2. What worked against that, in numbers: short imagined runs restarted from real remembered states (SimPLe 50 steps,
   100 slightly worse, no restarts "much worse"; MBPO 1 to 15 steps, 500 "too inaccurate"); more model noise at use
   (temperature 1.15 gave 1,092 real against 193 at 0.1); several models and their disagreement as an error signal
   (Bongard's robot: disagreement correlated with true model error, Spearman 0.425, and choosing acts that maximise
   disagreement found the right self-model in 43% of runs against 23 to 27% for random acts, same 16 physical acts).
   [read: same; arXiv 1906.08253; Science 2006]
3. Rare vital events need either their own store or a skewed replay. UNREAL predicted the next reward from
   a 2,000-step buffer split half rewarding, half not, and with its other auxiliary tasks reached A3C's best Labyrinth
   score 10 times faster (median 11). Prioritised replay halved learning time on Atari at 2 to 4% run-time cost.
   Episodic control (a table of best returns per act, recalled by the 11 nearest keys) learned fastest early but was
   overtaken later and is risk-seeking under noise by design. The updated complementary-systems theory names the same
   job ("marking" salient, rare events so typical ones do not swamp them) and the same danger (runaway replay, as in
   PTSD). [read: arXiv 1611.05397; 1511.05952; 1606.04460; Kumaran et al. 2016]
4. Learning a prediction task during life helped an evolved forager's population, but not for the reason first
   given. In Nolfi, Elman and Parisi's set-up (one network that chooses the next act and also predicts the next
   food distance and angle; only the prediction is trained in life; weights not inherited), mean population fitness
   rose and best fitness did not. A replication found the gain appears only after mutation: lifetime learning buffered
   the damage mutations do, and animals bred with learning did poorly when learning was switched off. [read: Carse and
   Oreland 2000; second-hand for the 1994 original]
5. State without weight change and state with weight change are not interchangeable. Evolved continuous-time
   networks (no plasticity) and evolved plastic networks both solved a learning-like task, but when wall brightness
   changed, the fixed-weight network completed the task in a third of trials (grey) and 1 in 20 (black), and failed on
   the real robot, while the plastic one still worked. A recurrent homeostatic agent showed in-context learning (a
   moving food source) only when it was given its own last act and a short history of its body readings (4 steps
   better than 1); plain body input alone failed. [read: Blynel and Floreano 2002; Yoshida 2025 CCN abstract]
6. A great deal can be inborn in wiring alone. A network searched only for its wiring, with every link set to one
   shared random value, scored 515 on cart-pole swing-up against 7 for a standard network with the same treatment; but
   with each link random it scored 57, so these are not weight-free. On MNIST: 82.0% (s.d. 18.7) with a random shared
   weight, 91.6% for an ensemble of weight values, 91.9% tuned. [read: arXiv 1906.04358]
7. A fixed random recurrent network with only a trained linear readout keeps a short memory whose capacity is bounded
   by its number of units (for independent inputs); the readout can be trained online with recursive least squares
   ("works very well"; plain LMS "converges too slowly"). Cost per step is the sparse reservoir plus the readout.
   [read: Jaeger 2001]
8. Probing can find nothing even in a brain that works. Beer found "no evidence for circle detectors or corner
   detectors" in a 14-neuron evolved agent that discriminates 97% of objects; Marstaller et al. found that the
   information an evolved brain holds about its world beyond its senses correlated with fitness in logic-gate brains
   (Spearman 0.55) but not in neural ones (−0.10, not significant). Single lesions mislead: in a 19-neuron evolved
   game player the connection that single lesions ranked most critical was harmless when cut together with its
   partner. [read: Beer 2003; arXiv 1206.5771; PLoS CB 2022]

---

## 1. Bodily need as the source of reward

### 1.1 Keramati and Gutkin 2014 (detail beyond files 03 and 09)

**Reference.** Keramati, M. and Gutkin, B. (2014). Homeostatic reinforcement learning for integrating reward
collection and physiological stability. *eLife* 3:e04811. https://pmc.ncbi.nlm.nih.gov/articles/PMC4270100/

**What bears on the circuit, not already in file 09** [read: same]:
- *Body sense.* The internal state is assumed known exactly: the physiological state "can be represented as a point
  in this space", and partial observability is listed as future work. There is no interoceptive sensor in the model.
- *A predictor is built in.* Before an outcome is absorbed, "the orosensory properties of food and water provide the
  animal with an estimate" of its after-effect. Reward is computed on that estimate. Where the estimate comes from
  ("prior learning... or evolutionary mechanisms") is left open. This is how the model explains McFarland's result that
  only oral, not intragastric, water reinforces a thirsty animal.
- *Rare extremes.* The text says the agent "never visits states with a deviation of more than 40 units after 10^6
  trials" and learns to avoid instability "without ever exploring how good or bad they are". (File 09 records a
  largest excursion of 61 from a different passage or figure; I did not resolve which run each number belongs to.)
- *Several needs.* Equation 8 lets deprivation of one need lower the reward of other outcomes; there is still no
  simulation with more than one dimension.
- The exact m used with n = 4 is not in the text I could read (as file 09 found).

**Implies.** Reward can be computed inside the animal from the body state and a predicted after-effect; the
predicted after-effect is a learnable part separate from the value learner. **Does not show.** Anything with more
than one need, noisy body sensing, or a learned estimate of after-effects.

### 1.2 Singh, Lewis and Barto (and Sorg)

**References.** Singh, S., Lewis, R. L. and Barto, A. G. (2009). Where do rewards come from? *Proceedings of the 31st
Annual Conference of the Cognitive Science Society*. https://all.cs.umass.edu/pubs/2009/singh_l_b_09.pdf. Singh, S.,
Lewis, R. L., Barto, A. G. and Sorg, J. (2010). Intrinsically motivated reinforcement learning: an evolutionary
perspective. *IEEE Transactions on Autonomous Mental Development* 2(2):70-82.
https://web.eecs.umich.edu/~baveja/Papers/IMRLIEEETAMDFinal.pdf. Both read and summarised in file 15 section 1.1; not
reopened here.

**What bears on the circuit.** The inborn reward is a separate, evolved part from the learner; the best searched
rewards read the animal's own history (steps since an act was last taken here), and paid for a need (thirst) that
earned no fitness, within a narrow band [file 15]. **Does not show.** A breeding population, or a reward that changes
in life.

### 1.3 Drive reduction (Hull)

Hull's 1943 drive-reduction theory is the ancestor that the homeostatic papers cite (Yoshida's 2025 abstract cites
"Hull, 1943; Ashby, 1952" for homeostasis [read: CCN 2025 abstract below]). I did not open Hull. Keramati and Gutkin's
reward (the fall in drive caused by an outcome) is the formal version of it [file 09].

### 1.4 Body history as input: Yoshida 2025

**Reference.** Yoshida, N. (2025). Meta-reinforcement learning in homeostatic regulation. Two-page abstract,
Cognitive Computational Neuroscience 2025.
https://2025.ccneuro.org/abstract_pdf/Yoshida_2025_Meta-Reinforcement_Learning_Homeostatic_Regulation.pdf

**Built** [read: same]. One energy variable, set point 0, death if |x| ≥ 1; metabolism −0.05 a step, food +0.12; three
arms, food in one with probability 0.9 of delivery, food moves with probability 0.01 a step; a rest act; lives up to
2,000 steps. Drive (x − x*)², reward 100 × the fall in drive. Network: one ReLU layer, then an LSTM, then policy and
value; PPO. Compared: body reading only (K = 1); body readings of the last K = 1 or 4 steps plus the last act; and an
"upper bound" given body reading, last act and last reward.

**Results** [read: same]. Body reading alone "failed to achieve long-term survival". With the last act added, the agent
reached the full 2,000 steps; K = 4 did better than K = 1, which the author attributes to reward being a function of
body readings over two steps. The behaviour shown tracks the moving food. Numbers only in a figure (20 runs, 95%
intervals).

**Implies.** With homeostatic reward, the body readings already carry the reward signal; feeding a recurrent core the
recent body history plus its own last act was enough for learning in the recurrent state in this task. **Does not
show.** More than one need, any world beyond a three-armed bandit, or lives longer than 2,000 steps; it is an abstract.

### 1.5 Attention over body senses: Grimbly et al. 2026

**Reference.** Grimbly, S. J., Kuske, N., Boonstra, E. A., et al. (2026). Interoceptive attention as dynamic
homeostatic prioritization in a foraging agent. arXiv 2608.04232 (accepted at SAB 2026).

**Built and found** [abstract: https://arxiv.org/abs/2608.04232]. An active-inference forager with four needs in a grid
world; each step a fixed budget of "precision" on body estimates is moved to the most-needed channel. Survival while
learning 0.414 against 0.199 for uniform precision (11 layouts, 32 seeds each, p ≤ 10⁻⁴); withholding the sharpened
likelihood from the planner removed about half the gain; aiming it at the least-needed channel was worse than uniform;
the attended channel learned its own dynamics about twice as fast.

**Implies.** How sharply each need is sensed can itself be a variable the brain sets, and it pays mainly during
learning. **Does not show.** Anything outside active inference; I read only the abstract page.

---

## 2. Learning a predictor from one's own experience and choosing with it

### 2.1 World Models (Ha and Schmidhuber 2018)

**Reference.** Ha, D. and Schmidhuber, J. (2018). World models. arXiv 1803.10122; interactive version
https://worldmodels.github.io/ (NeurIPS 2018 as "Recurrent world models facilitate policy evolution").

**Built** [read: worldmodels.github.io]. Three parts trained separately. V: a picture encoder (VAE) from 64×64 colour
frames to 32 numbers (CarRacing; 4.3M weights) or 64 (VizDoom; 4.4M). M: an LSTM of 256 units (CarRacing; 422,368
weights) or 512 (VizDoom; 1.68M) that predicts the next code as a mixture of 5 Gaussians (VizDoom also predicts death).
C: a linear controller of 867 weights (CarRacing) or 1,088 (VizDoom), trained by CMA-ES (population 64, each
candidate run 16 times). Data: 10,000 random-policy rollouts. CarRacing's controller was trained in the real game and
VizDoom's entirely inside M's dream [memory for the CarRacing part; the VizDoom part read].

**Numbers** [read: same]. CarRacing over 100 trials: full model 906 ± 21; picture code only 632 ± 251; picture code
with a hidden layer 788 ± 141 (solved = 900). VizDoom (survive up to 2,100 steps; solved = 750), dream score against
real score by model noise τ: 0.10: 2,086 / 193; 0.50: 2,060 / 196; 1.00: 1,145 / 868; 1.15: 918 / 1,092; 1.30: 732 /
753. Random policy 210.

**Failures stated** [read: same]. The controller found "an adversarial policy that fools the monsters inside the
world model into never launching any fireballs"; "our world model will be exploitable by C". At low τ the model
collapsed to one mode. The encoder "failed to reproduce task-relevant tiles on the road" while modelling irrelevant
wall bricks. Harder tasks need the controller to explore to improve the model; catastrophic forgetting named.

**Implies.** A predicted short state (M's hidden state) as input made a tiny linear chooser work (632 to 906). A
chooser trained against a model will exploit its errors unless the model is noisy enough. Picture-reconstruction
training spends capacity on what is big, not what matters. **Does not show.** Learning within one life (all training
is offline on 10,000 rollouts), or any need-driven reward.

### 2.2 PlaNet and Dreamer (Hafner et al. 2019, 2020)

**References.** Hafner, D. et al. (2019). Learning latent dynamics for planning from pixels. ICML. arXiv 1811.04551.
Hafner, D., Lillicrap, T., Ba, J. and Norouzi, M. (2020). Dream to control: learning behaviors by latent imagination.
ICLR. arXiv 1912.01603.

**PlaNet built** [read: https://ar5iv.labs.arxiv.org/html/1811.04551]. Recurrent state-space model: a GRU of 200 units
(the part that carries memory) plus a 30-number stochastic state; other parts two layers of 200. Planning by the
cross-entropy method each step: horizon 12, 10 iterations, 1,000 candidate act sequences, refit to the best 100. Five
random seed episodes, then one new episode per 100 updates; 1,000 episodes per task; 10 to 20 hours on one V100. About
200 times less data than D4PG and A3C (per-task factors 40 to 500+). A purely deterministic transition "can't represent
multiple futures" and the planner exploits it; the agent "does not learn without" the stochastic part; a purely
stochastic one has trouble holding information over many steps.

**Dreamer built** [read: https://ar5iv.labs.arxiv.org/html/1912.01603]. Same world model (sizes by reference to PlaNet;
30-number stochastic state; other layers 300), plus an actor and a value net trained only on imagined runs of 15 steps
(10 in discrete tasks). Batches of 50 sequences of 50 steps. About 33 hours per million steps on one V100.

**Numbers** [read: same]. Mean over 20 control tasks at 5 million steps: Dreamer 823, PlaNet 332, D4PG 786 at 100
million steps, A3C 244 at 100 million. Representation learning: pixel reconstruction "performs best for the majority
of tasks"; contrastive "solves about half"; learning from reward alone "was not sufficient in our experiments". In
Atari and DMLab, learning purely through the world model was "not yet competitive".

**Implies.** The predictor needs both a deterministic memory path and a noise path; a value estimate at the end of a
short imagined run removes the need for long runs. Reward alone is too thin a teaching signal for the predictor's
inner code. **Does not show.** Compounding error is not measured; nothing on rare events; training cost in the tens of
GPU-hours per task.

### 2.3 Short imagined runs, restarts, and how error compounds

**SimPLe.** Kaiser, L. et al. (2020). Model-based reinforcement learning for Atari. ICLR. arXiv 1903.00374.
[read: https://ar5iv.labs.arxiv.org/html/1903.00374] A picture-predicting model (about 74M weights, the figure garbled
in the text) learned from 100,000 real steps (about two hours of play) over 15 rounds of 6,400 real steps; the agent
then trained on about 15.2M imagined steps. Imagined runs default to 50 steps, restarted from real stored states; 25
"roughly on par", 100 "slightly worse"; without random restarts (1,000-step runs on Seaquest) "much worse". Failures:
"bullets are so small that they tend to disappear"; large global changes (scene teleports) not captured; in Freeway a
policy that "decayed too rapidly" gave a poor model in which the chicken "disappears". A loss floor (no gradient from a
pixel predicted above 97% confidence) was used so training would focus on "small but important areas". Fewer samples
than tuned Rainbow on most games, but lower final scores than the best model-free methods.

**MBPO.** Janner, M., Fu, J., Zhang, M. and Levine, S. (2019). When to trust your model: model-based policy
optimization. NeurIPS. arXiv 1906.08253. [read: https://ar5iv.labs.arxiv.org/html/1906.08253] The bound on the gap
between model and real return grows linearly with imagined run length k; a nonzero k pays only if the model's error on
the current policy's states is low. Ensemble of 7 probabilistic nets (4 hidden layers, 200 or 400 wide); 400 imagined
runs per real step; k grew from 1 to 15 on Hopper; k = 1 kept much of the benefit; 500-step runs "too inaccurate for
effective learning". Model error rose as the policy moved away from the data's policy, more slowly with more data.
Ant at 300,000 steps matched SAC at 3 million.

**Lambert, Pister and Calandra.** (2022). Investigating compounding prediction errors in learned dynamics models.
arXiv 2203.09637. [read: https://ar5iv.labs.arxiv.org/html/2203.09637] One-step models (predicting the change of state
or the state; plain or 5-member ensembles) against linear and always-zero baselines, on a 3-state linear system,
simulated cart-pole, quadrotor, reacher, the Lorenz system, a real small quadrotor and a real quadruped (3,800 points).
The system's own stability "is the strongest factor" in how error grows; for stable systems error falls then levels
off; model choice mattered less and its ranking changed between systems; linear and zero models are "extremely strong
baselines" for compounding error; accuracy "mirrors the distribution of training data, which is not necessarily
correlated with the task of interest"; about 10 trajectories sufficed for convergence.

**Self-correcting models.** Talvitie, E. (2017). Self-correcting models for model-based reinforcement learning. AAAI.
arXiv 1612.06018. [read: https://ar5iv.labs.arxiv.org/html/1612.06018] Train the model also on its own predicted states
as inputs, with the true next state as target ("hallucinated" training). In a deterministic shooting game with
moving targets, one-step training compounded errors and was "not useful for planning"; the self-correcting version
gave a good policy. With fixed targets, one-step training did better. Only learning curves, no tables; only
deterministic worlds are covered by the bound.

**Implies, taken together.** One-step prediction is the safest thing to learn; how far it can be chained depends on
the world's own stability; restart imagined runs from real remembered states; small or rare important things need
extra weight in the loss. **Does not show.** Any test where the rare thing is a death or a bodily crisis.

### 2.4 One-step prediction in a space shaped by what the animal can affect (Pathak et al. 2017)

**Reference.** Pathak, D., Agrawal, P., Efros, A. A. and Darrell, T. (2017). Curiosity-driven exploration by
self-supervised prediction. ICML. arXiv 1705.05363.

**Built** [read: https://ar5iv.labs.arxiv.org/html/1705.05363]. A 288-number code from four small convolution layers;
an inverse model (two codes in, 256 units, the act out) trains the code, so it has "no incentive" to encode what the
agent's acts cannot affect; a forward model (code and act in, 256 then 288 out) predicts the next code. Weights:
inverse 0.8, forward 0.2 of the predictor loss. Very sparse VizDoom: plain A3C and pixel-prediction curiosity never
succeeded; this "achieves a perfect score in 66%" of runs. With 40% of the view replaced by noise, it still reached a
perfect score while pixel prediction "suffers significantly" (figure only).

**Implies.** A forward model is cheaper and more robust if it predicts a code limited to what acts change. **Does not
show.** Use of the forward model for choosing acts; it is used only as a curiosity bonus.

### 2.5 Predicting one's own body: Bongard, Zykov and Lipson 2006

**Reference.** Bongard, J., Zykov, V. and Lipson, H. (2006). Resilient machines through continuous self-modeling.
*Science* 314:1118-1121. https://static.ias.edu/pitp/archive/2012files/Resilient_Machines%28Science06%29.pdf

**Built** [read: same]. A real four-legged robot with 8 motors, 8 joint-angle sensors and 2 tilt sensors. Loop: act,
fit 15 candidate self-models (explicit simulations of limb layouts) to the sensor data, choose the next act that makes
the candidates disagree most, repeat for 16 physical acts (about 250,000 model simulations), then optimise a gait in
the best model and run it.

**Numbers** [read: same]. Over 30 runs each: correct body layout found in 13 (43.3%) with disagreement-chosen acts,
against 7 (23.3%) and 8 (26.7%) for two random-act baselines; mean model error 7.31 against 9.62 and 9.7 cm. After a
leg was shortened: 2.17 against 5.60 and 4.55 cm. Disagreement among models correlated with real model error (Spearman
0.425, P < 0.02). Gaits from the model moved forward on the real robot; random gaits did not.

**Implies.** Several competing predictors give a free estimate of how wrong the prediction is, and that estimate can
choose exploratory acts. **Does not show.** Neural models (the authors say they used explicit simulations because
neural ones would be harder to check), or any need-driven behaviour.

### 2.6 Prediction as the lifetime task of an evolved forager: Nolfi, Elman and Parisi 1994, re-run by Carse and
Oreland 2000

**References.** Nolfi, S., Elman, J. L. and Parisi, D. (1994). Learning and evolution in neural networks. *Adaptive
Behavior* 3(1):5-28 (not opened). Carse, B. and Oreland, J. (2000). A note on learning and evolution in neural
networks. GECCO 2000. https://gpbib.pmacs.upenn.edu/gecco2000/GA071.pdf

**Built** [read: Carse and Oreland; second-hand for the original]. 10×10 grid, food replaced every 50 acts, lives of
5,000 acts, fitness = food eaten. One network: inputs the current act (2 bits) and distance and angle to the nearest
food; outputs the next act (2 bits) and the predicted next distance and angle. In life, backpropagation (rate 0.2)
trains only the prediction, through the hidden layer, so it also changes the chosen acts. Weights are not inherited.
Population 100; the best 20 make 5 copies each; 5 weights per copy get noise in [−1, 1]; 50 generations (the
replication); 20 runs.

**Results** [read: same]. Confirmed: lifetime prediction learning raised mean population fitness but not best
fitness. New: before mutation, mean fitness with and without learning was "virtually identical"; the gain appears only
after mutation, so learning was "diminishing the detrimental effect of mutation" rather than guiding evolution.
Animals evolved with learning "perform poorly when learning is removed". Harvey's alternative (relearning weights
pushed off by mutation) did not appear to operate here. Tentative explanation: outputs thresholded into discrete acts
make a cliff-like fitness landscape, and learning moves outputs away from the threshold.

**Implies.** A predictor trained in life on the animal's own sensory consequences can share hidden units with the
chooser and change behaviour; breeding then builds brains that depend on the learning. **Does not show.** That
prediction learning makes the animal better than evolution alone at its best; no rare events; tiny network.

---

## 3. Rare but vital events in an agent's own data

### 3.1 Prioritised experience replay (Schaul et al.)

**Reference.** Schaul, T., Quan, J., Antonoglou, I. and Silver, D. (2016). Prioritized experience replay. ICLR. arXiv
1511.05952 (first posted 2015).

**Built** [read: https://ar5iv.labs.arxiv.org/html/1511.05952]. Store of 10⁶ transitions (sliding window). Priority by
the size of the last prediction error: proportional (|δ| + ε, exponent α = 0.6) or by rank (1/rank, α = 0.7). The bias
is corrected by weights (1/(N·P(i)))^β, β raised to 1 over training (from 0.4 or 0.5). Step size cut by 4. Sum-tree
(proportional) or heap (rank) gives O(log N) cost; overhead 2 to 4% of run time.

**Numbers** [read: same]. Atari, human-normalised: DQN median 48% to 106% with rank-based (41 of 49 games improved);
Double DQN 111% to 113% (rank) and 128% (proportional), mean 418% to 454% and 551%. Reached the baseline's final level
in 38 to 47% of training time ("learning is twice as fast").

**Failures stated** [read: same]. Transitions with a low first error "may not be replayed for a long time"; greedy
priority "is sensitive to noise spikes"; "lack of diversity" leads to overfitting; the error "can be a poor estimate"
with noisy rewards or unlearnable transitions.

**Implies.** A cheap, general way to replay surprising events more often. **Does not show.** Rare events that were
never surprising to the predictor at the time (a priority based on error cannot find what the predictor already got
wrong silently), or behaviour with a store far smaller than 10⁶.

### 3.2 Skewed replay for predicting reward (UNREAL)

**Reference.** Jaderberg, M. et al. (2017). Reinforcement learning with unsupervised auxiliary tasks. ICLR. arXiv
1611.05397.

**Built** [read: https://ar5iv.labs.arxiv.org/html/1611.05397]. Beside an A3C agent, a small buffer of the most recent
2,000 steps. Reward prediction: three consecutive frames in, a 128-unit layer, out a three-way class for the next
reward (zero, positive, negative); the buffer is split into rewarding and non-rewarding steps and sampled "equally
from both subsets", so half the training examples are rewarding. Also value replay (not skewed) and a "pixel control"
task (learn to change parts of the view).

**Numbers** [read: same]. Labyrinth, 13 levels: mean human-normalised 54% (A3C) to 87%, median 45% to 92%; A3C's best
reached 10 times faster on average (median 11, up to 18). Atari: 880% mean, 250% median. Picture reconstruction sped
early learning but lowered final scores ("too much focus on reconstructing irrelevant parts").

**Implies.** A 50/50 split by event class is a very cheap way to stop rare events being swamped, with a store of only
2,000 steps. **Does not show.** Which task contributed how much (only figures); a skewed sample for anything but reward.

### 3.3 Episodic control (Blundell et al. 2016; Pritzel et al. 2017 in file 13)

**Reference.** Blundell, C. et al. (2016). Model-free episodic control. arXiv 1606.04460.

**Built** [read: https://ar5iv.labs.arxiv.org/html/1606.04460]. Per act, a table from key to the best discounted return
seen after taking that act there; after each episode, walk backward and keep max(old, new). Unseen keys: average of
the 11 nearest stored keys (50 in Labyrinth). Capacity 10⁶ entries per act (Atari) or 10⁵ (Labyrinth); the least
recently used entry is dropped. Key: 64 random projections of the pixels, or the 64 numbers of a 32-dimension VAE code
trained on a million random frames.

**Numbers** [read: same]. Faster than DQN, prioritised DQN and A3C early in all five Atari games shown; overtaken later
on two. Labyrinth "Forage and Avoid": A3C needed over 40 million steps to reach what this reached in under 3 million.
Double-T-maze with sparse reward: A3C never above zero; this positive after 20 to 30 million frames. Fewer than 0.1% of
Labyrinth states repeat exactly, so recall rests on the key's generalisation.

**Failures stated** [read: same]. "not suited to rational action selection in stochastic environments": the max rule
stores the best return seen, so it is risk-seeking; late performance limited.

**Neural episodic control** (file 13): up to 5×10⁵ entries per act, 50 nearest keys, learned keys; fast early, behind
prioritised replay by 40M frames.

**Implies.** Rare good outcomes can be kept and reused from a single experience; the key is the whole design question.
**Does not show.** Rare bad outcomes (max keeps good ones only), stochastic worlds, or stores of a few thousand.

### 3.4 Complementary learning systems

**References.** McClelland, J. L., McNaughton, B. L. and O'Reilly, R. C. (1995). Why there are complementary learning
systems in the hippocampus and neocortex. *Psychological Review* 102(3):419-457.
https://stanford.edu/~jlmcc/papers/McCMcNaughtonOReilly95.pdf. Kumaran, D., Hassabis, D. and McClelland, J. L. (2016).
What learning systems do intelligent agents need? Complementary learning systems theory updated. *Trends in Cognitive
Sciences* 20(7):512-534. https://web.stanford.edu/~jlmcc/papers/KumaranHassabisMcClelland16FinalMS.pdf

**1995, what was built** [read: 1995 PDF]. Rumelhart's semantic network (concept and relation units in, a group of 8
concept representation units, a hidden layer, attribute units out), trained 500 epochs on facts about plants and
animals. Then taught that the penguin is a bird that swims and cannot fly. Focused (penguin facts only) learned fast
but made the network treat all animals, and to a lesser extent plants, as swimming non-fliers; interleaved (penguin
added to the full set) learned slowly with "very little interference". Reducing overlap between patterns avoids
interference "at the cost of a dramatic reduction in the exploitation of shared structure". Hence: a fast store for
single events, and a slow learner taught by interleaved replay.

**2016 revisions** [read: 2016 PDF]. (1) Information consistent with what is already known can be learned quickly by
the slow system; in the same network, schema-consistent facts produced large weight changes and were learned fast
without disruption, inconsistent ones needed interleaving. (2) Replay is biased: toward rewarded places, non-local,
and can stitch new shortcuts. (3) The fast store has a role in "marking" salient but statistically infrequent
experiences so they are not "swamped by the wealth of typical experiences"; the same reweighting can run away ("a
unique aversive experience may be transformed into a persistent and dominant representation"). (4) DQN's replay is
named as this design; turning replay off dropped DQN to "at best ~30%" of its score; prioritised replay is cited as
the reweighting.

**Implies.** A slow shared learner needs interleaved replay to avoid overwriting; a small fast store should hold the
rare and salient; reweighting needs a brake. **Does not show.** Store sizes or keys for a small agent; these are
theories, with toy networks.

### 3.5 Lengyel and Dayan 2007

**Reference.** Lengyel, M. and Dayan, P. (2007). Hippocampal contributions to control: the third way. NIPS 20.
https://proceedings.neurips.cc/paper/2007/hash/1f4477bad7af3616c1f933a02bfabe4e-Abstract.html

**Claim** [abstract: same]. Episodic control is a third controller beside model-based and habit; most useful in
complex, noisy environments "especially in the early stages of learning". No numbers on the page.

---

## 4. Cheap state without full LSTM training

### 4.1 Echo state networks (Jaeger 2001)

**Reference.** Jaeger, H. (2001). The "echo state" approach to analysing and training recurrent neural networks.
GMD Report 148, German National Research Center for Information Technology. https://www.ai.rug.nl/minds/uploads/EchoStatesTechRep.pdf

**Built** [read: same]. A fixed random recurrent network; only the weights into the output units are computed, by
linear regression on recorded states. Condition: largest singular value below 1 guarantees echo states; spectral
radius above 1 rules them out; in practice scale the random matrix between the two. Example networks: 100 units, and
400 units with 1.25% connectivity (weights 0, ±0.4) and spectral radius 0.908. A leaky-integrator version (decay 0.9,
time constant 0.44) for slow signals, because plain sigmoid units "have no memory" and slow dynamics are hard.

**Numbers** [read: same]. Periodic signals: test errors near 10⁻¹⁵. Mackey-Glass chaotic series (400 units): 84-step
prediction error 0.11 (delay 30, 3,000 training steps), 0.032 (21,000 steps); for delay 17, 0.00028 and 0.00012, about
"two orders of magnitude better" than prior methods. Memory capacity for independent inputs "is bounded by the number
of network units". Online readout: recursive least squares "works very well"; LMS "converges too slowly". The author
grants a 20-unit trained network might do what a 400-unit reservoir does, but the same reservoir can serve many
readouts. Open problems listed: stability of trained networks, how to prepare a "rich" reservoir, its limits.

**Implies.** Short memory can be bought with fixed random recurrence; only the readout learns. **Does not show.**
Control or reward learning (all tasks are signal prediction and generation); memory longer than about the unit count.

### 4.2 GRU against LSTM (Chung et al. 2014)

**Reference.** Chung, J., Gulcehre, C., Cho, K. and Bengio, Y. (2014). Empirical evaluation of gated recurrent neural
networks on sequence modeling. arXiv 1412.3555.

**Built and found** [read: https://ar5iv.labs.arxiv.org/html/1412.3555]. Matched weight counts: music, tanh 100 units,
GRU 46, LSTM 36 (about 20,000 weights each); speech, 400, 227, 195 (about 169,000). Gated units "clearly outperformed"
plain tanh units on speech (for example 0.88 GRU, 1.26 LSTM, 7.62 tanh on one set; 2.70 LSTM, 3.59 GRU, 6.44 tanh on
the other). On music all three "performed closely". Conclusion: "not conclusive in comparing the LSTM and the GRU".

### 4.3 Leaky units are the root of gates (Tallec and Ollivier 2018)

**Reference.** Tallec, C. and Ollivier, Y. (2018). Can recurrent neural networks warp time? ICLR. arXiv 1804.11188.

**Found** [read: https://arxiv.org/pdf/1804.11188]. Asking a recurrent net to be unaffected by a change of time scale
gives a leaky unit h ← α·tanh(...) + (1 − α)·h, with α the inverse time scale; asking it to be unaffected by varying
speeds gives a learned, input-dependent α, which is a gate (a GRU-like "LSTM-lite" with tied input and forget gates
already showed "perfect robustness" to warping in their tests). Practical rule ("chrono" start): set forget-gate biases
to log(U[1, T_max − 1]) where T_max is the longest dependency wanted; it "heavily outperforms" the usual start on copy
and adding tasks (LSTM 128 units).

**Implies.** A bank of leaky units with fixed, spread time constants is the ungated special case; a gate is a learned
time constant. **Does not show.** Reinforcement learning.

### 4.4 Online training of recurrent nets without unrolling (e-prop)

**Reference.** Bellec, G. et al. (2020). A solution to the learning dilemma for recurrent networks of spiking neurons.
*Nature Communications* 11:3625. Preprint https://www.biorxiv.org/content/10.1101/738385v3.full

**Found** [read: bioRxiv, equations not rendered]. The gradient is split into a per-synapse eligibility trace (local,
forward in time) times a per-neuron learning signal; backpropagation through time needs "storing the intermediate
states of all neurons" and a backward pass, while e-prop's cost "is just simulating the RNN" plus the traces; real-
time recurrent learning was rarely used because its cost grows steeply with neuron count. Sizes: 800 and 2,400 neurons
(speech); 400 (Pong, reward-based, with an extra filtered trace per synapse); 300 (Fishing Derby). It "approximates
the performance" of backpropagation through time on speech; on a cue-counting task it "just needs a bit more time".
Real-time recurrent learning costs on the order of n⁴ per step for n units [memory: Williams and Zipser 1989].

**Implies.** A recurrent core can learn online in life at about the cost of running it, if one extra number per
weight is kept. **Does not show.** Small non-spiking cores in a homeostatic task.

### 4.5 Learning in the activity versus in the weights (Blynel and Floreano 2002; Izquierdo et al. 2008)

**Reference.** Blynel, J. and Floreano, D. (2002). Levels of dynamics and adaptive behavior in evolutionary neural
controllers. SAB 2002. https://infoscience.epfl.ch/record/63942/files/blynel_sab02.pdf

**Built** [read: same]. Simulated Khepera robot. Continuous-time recurrent networks (each neuron: time constant,
threshold, 11 link weights, 5 bits each, 325-bit genome) against plastic networks (per neuron: sign and one of four
Hebbian rules with a rate; weights random at birth). Population 100, 100 or 200 generations, best 20 copied 5 times,
10 runs each. Tasks: a reinforcement-signal T-maze-like task, and the light-switch task (file 11).

**Numbers** [read: same]. Both solved both tasks. Changed wall brightness: the fixed-weight network completed the
sequence in one third of trials (grey) and 1 in 20 (black); the plastic one still solved it, more slowly. Moved
targets: both coped. Transfer to the real robot: fixed-weight networks failed; plastic ones worked with a small drop.
Their reading: plasticity helps where "both sensory and motor adaptation is required".

**Izquierdo, Harvey and Beer 2008.** *Adaptive Behavior* 16(6):361-384. [abstract: https://api.crossref.org/works/10.1177%2F1059712308097316]
Continuous-time networks with no plasticity evolved to associate temperature with food; for a fixed set of
temperatures the best circuits behaved like a finite-state machine; for a continuous range, a "continuous state
machine". (Yamauchi and Beer 1994 first evolved reinforcement-learning-like behaviour without weight change
[second-hand: Blynel and Floreano 2002].)

**Implies.** Activity-only memory (fixed weights) can produce learning-like behaviour but fails when the senses
themselves change; plastic links adapted. **Does not show.** Long lives or many needs.

### 4.6 Cost per step in multiply-adds [calc]

Assumptions: I inputs, H units; multiply-adds per step, biases ignored. Two cases: I = H, and I = 16 fixed (about seven
needs and nine senses). "Train" is the extra per-step cost of learning online, roughly.

| Part | Formula | H=16, I=H | H=32, I=H | H=64, I=H | H=16, I=16 | H=32, I=16 | H=64, I=16 | Train online, extra |
|---|---|---|---|---|---|---|---|---|
| Leaky traces of inputs, k time scales | k·I | 48 (k=3) | 96 | 192 | 48 | 48 | 48 | none (fixed) |
| Plain or leaky recurrent layer | H(I+H) | 512 | 2,048 | 8,192 | 512 | 1,536 | 5,120 | backprop through T steps: about 2× forward × T, store T states |
| GRU | 3H(I+H) | 1,536 | 6,144 | 24,576 | 1,536 | 4,608 | 15,360 | same as above, ×3 |
| LSTM | 4H(I+H) | 2,048 | 8,192 | 32,768 | 2,048 | 6,144 | 20,480 | same, ×4 |
| Echo state reservoir, 10% links, fixed | 0.1·H² + H·I | 282 | 1,126 | 4,506 | 282 | 614 | 1,434 | readout only: O·H by LMS, O·H² by RLS |
| Fast-weight matrix (file 13) | H² per update + H² per inner step | 512 | 2,048 | 8,192 | 512 | 2,048 | 8,192 | included |
| Eligibility trace per learned weight | 2 per weight | twice the weight count of whatever learns | | | | | | included |
| Real-time recurrent learning | about H⁴ | 65,536 | 1.0 M | 16.8 M | | | | (it is the training) |

For scale: a one-step forward model with inputs I + A (A = 6 acts), one hidden layer of 32 and I outputs costs
(16 + 6)·32 + 32·16 = 1,216 per prediction [calc]; trying every act one step ahead costs A times that, 7,296; a k-step
look-ahead over one act sequence costs k times. Brute-force recall from an episodic store of M keys of width d costs
M·d per query: 16,000 for 1,000 keys of 16 numbers, per act table [calc]. Prioritised replay's sum tree costs about
log₂N steps, 20 for N = 10⁶ [calc].

---

## 5. Instinct as inborn wiring plus learning in life

### 5.1 Hinton and Nowlan 1987 (adds to file 11)

**Reference.** Hinton, G. E. and Nowlan, S. J. (1987). How learning can guide evolution. *Complex Systems* 1:495-502.
https://www.cs.toronto.edu/~hinton/absps/evolution.htm

**Built** [read: same]. 20 potential links, each gene 1, 0 or "?" (set by learning, which tries random settings until
the single good network is hit, then freezes). Pure evolution never solved it; with learning, expected good offspring
went from "below 1" to "above 1". "very little selective pressure" fixed the last few genes. The web text omits the
numbers; initial gene shares of 25% right, 25% wrong, 50% "?", population 1,000, 1,000 learning trials and fitness
1 + 19n/1000 (n trials left) are [memory]. Caveats: "an extreme (and unrealistic) case"; the learner must be able to
"recognize" when it has the good net. File 11 adds a later re-run arguing it shows selection for learning ability.

### 5.2 Born to learn (Soltoggio, Stanley and Risi 2018)

**Reference.** Soltoggio, A., Stanley, K. O. and Risi, S. (2018). Born to learn: the inspiration, progress, and future
of evolved plastic artificial neural networks. *Neural Networks* 108:48-67. arXiv 1703.10371.

**What adds to file 11** [read: first 100,000 characters of https://ar5iv.labs.arxiv.org/html/1703.10371]. The review
gives almost no neuron counts; the largest scale named is adaptive ES-HyperNEAT making plastic networks "with
thousands of connections"; most tasks are T-mazes, bandits and foraging. Chalmers (1990) rediscovered the delta rule
in 20% of runs. Fast few-shot learning is "currently still missing". The inborn/learned balance is asked, not settled.
**Does not show.** Any evolved plastic network above a few hundred neurons learning in a rich world.

### 5.3 Weight-agnostic networks (Gaier and Ha 2019)

**Reference.** Gaier, A. and Ha, D. (2019). Weight agnostic neural networks. NeurIPS. arXiv 1906.04358.

**Built** [read: https://ar5iv.labs.arxiv.org/html/1906.04358 and the PDF]. NEAT-style search over wiring and unit
types only; every link uses one shared weight, each network scored at shared values −2, −1, −0.5, 0.5, 1, 2; ranked by
mean score and by link count. Population 192 to 960, 1,024 to 4,096 generations. Champions: swing-up 52 links, biped
210 (using 17 of 25 inputs), car racing 245 (on a 16-number picture code), MNIST 1,849.

**Numbers** [read: same], mean over 100 trials (random per-link weights / random shared / best shared / tuned per link):
swing-up 57 / 515 / 723 / 932, against a standard 71-weight network 21 / 7 / 8 / 918; biped −46 / 51 / 261 / 332
against −129 / −107 / −35 / 347; car racing −69 / 375 / 608 / 893 against −82 / −85 / −37 / 906. MNIST (16×16): 82.0%
± 18.7 random shared weight, 91.6% ensemble over weight values, 91.9% best shared.

**Stated limits** [read: same]. They "do fail when individual weight values are assigned randomly"; feed-forward only;
far from tuned performance on MNIST.

**Implies.** Wiring alone can carry a working inborn behaviour that tuning then improves (515 to 932). **Does not
show.** Recurrent or learning-in-life versions; costly search (hundreds of thousands of evaluations).

### 5.4 Other entries on the starting list (in earlier files)

- **Najarro and Risi 2020** (evolved per-link Hebbian rules, weights random each life, no reward in life): file 11
  section 1.1, read there.
- **Miconi et al. 2018** (differentiable plasticity) and 2019 (network sets its own learning rate): file 11 section 1.1
  and file 13 section 2, read there.
- **Zador 2019** (genome too small to list weights; inborn scaffolds with learned content): file 03 section 5.1, read
  there.

### 5.5 Small evolved learning rules (Méndez Salinas, Weissing and Kozielska 2023)

**Reference.** Neural network models for the evolution of associative learning. bioRxiv 2023.07.21.549996.

**Found** [read: first 100,000 characters of https://www.biorxiv.org/content/10.1101/2023.07.21.549996.full]. Tiny
networks (2 inputs: current estimate and reward; up to a 3-unit layer) evolved for 500,000 generations at population
1,000 to update a value estimate. They often passed through a Rescorla-Wagner-like stage; the simplest networks with a
bias reached optimal updating on fixed-length tasks; on variable-length tasks only non-linear ones given a count input
(1/s) beat Rescorla-Wagner. "Performance alone can be misleading": equal scores did not mean equal rules.

---

## 6. Brains for artificial animals that were actually run

### 6.1 Polyworld

File 01 section 4: up to about 200 neurons from inherited group sizes, densities and per-pathway Hebbian rates; inputs
a one-pixel-high strip of vision, energy (an explicit body input) and a random value; seven outputs; no inherited
weights. Nothing new read here.

### 6.2 Beer's minimally cognitive agent

**Reference.** Beer, R. D. (2003). The dynamics of active categorical perception in an evolved model agent. *Adaptive
Behavior* 11(4):209-243. https://www.cs.swarthmore.edu/~meeden/DevelopmentalRobotics/beer03.pdf (agent first in Beer
1996).

**Built** [read: same]. A circular agent moving sideways under falling circles (catch) and diamonds (avoid). Seven
distance rays into 7 sensory neurons, 5 fully connected interneurons, 2 motor neurons: 14 continuous-time neurons,
about 70 links [calc from the stated wiring]. Weights, biases and time constants evolved by a genetic algorithm.

**Numbers** [read: same]. 7 of 14 evolution runs passed 90%; the best agent 99.83% on its 24 evaluation trials after 80
generations and 97.08% on 10,000 random starts. It scans the object side to side before deciding. Cutting the
interneurons' slowness ("decreasing the time constants") made discrimination drop "sharply". A timed lesion (cutting
interneuron 12 to 9 during the last scan) turned a catch into an avoid, as the analysis predicted.

**On representation** [read: same]. "no evidence for circle detectors or corner detectors", no "straightforward neural
correlate of the agent's 'decision'"; the distinction "arises over time" only in the coupled body and world.

**Implies.** A 14-neuron recurrent circuit with slow units can make a sensing-by-acting decision; analysis by timed
lesions works, a search for detector units did not. **Does not show.** Learning in life; more than one task.

### 6.3 Logic-gate brains from the digital-evolution line (Avida's lab)

Avida's organisms are programs, not brains [memory]; the animat brains from the same research group are "Markov
brains" of evolved logic gates.

**Marstaller, Hintze and Adami 2013.** The evolution of representation in simple cognitive networks. *Neural
Computation* 25(8):2079-2107. arXiv 1206.5771. [read: https://ar5iv.labs.arxiv.org/html/1206.5771] Same catch-or-avoid
task in a 20×20 grid; 4 sensors with a blind spot, 10 hidden, 2 motor nodes; Markov brains against evolved-topology
neural nets. Population 100, 10,000 generations, 200 runs. 18 of 200 Markov-brain runs reached perfect fitness, no
neural run did (best 77 of 80). Representation R (what internal states tell about four chosen world features beyond
what the sensors tell) correlated with fitness for Markov brains (Spearman 0.55, P = 2.5×10⁻¹⁷) but not neural nets
(−0.10, P = 0.15). R one and two steps back exceeded R now: memory. Limits: the four world features are the
experimenters' choice and "certainly underestimate" what could be found.

**Edlund et al. 2011.** Integrated information increases with fitness in the evolution of animats. *PLoS
Computational Biology* 7(10):e1002236. [read: https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1002236]
12-bit animat: 6 sensors (including a door beacon), 4 hidden, 2 motors; maze of walls with one door each; population
300, 50,000 generations, 64 runs. All information measures correlated positively with fitness; integrated information
best, predictive information weaker and "sometimes fails". Fitness above 70% needed the beacon (a memory of it).
Integrated information over all partitions "scales faster than exponential"; computed up to 18 nodes.

### 6.4 Explicit body input in agents

Found: Polyworld's energy input (file 01); Yoshida's homeostatic agents (file 13 section 5 and 1.4 above); Grimbly et
al. (1.5 above); Dulberg's modular agents given their need levels (file 13 section 5). I found no paper that removes the
body input from a homeostatic learner and reports the drop as a controlled ablation; Yoshida 2025's "body reading only"
arm is the nearest (it failed, but the comparison is with adding the last act, not with removing the body input).

---

## 7. Checking such a brain

### 7.1 Lesions

- **Timed single-link lesion to test a stated mechanism** (Beer 2003, 6.2): prediction confirmed.
- **Fakhar and Hilgetag 2022.** Systematic perturbation of an artificial neural network: a step towards quantifying
  causal contributions in the brain. *PLoS Computational Biology* 18(6):e1010250.
  [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC9246164] A NEAT-evolved Space Invaders player: 12 inputs (two frames
  compressed to 6 numbers each), 6 outputs, 19 neurons and 51 links after pruning; score 337 against 148 random. Single
  lesions (512 samples each) ranked a neuron's self-link most critical, yet removing that neuron with all its links
  changed nothing; Shapley-value lesion analysis (1,000 sampled orderings, about 70,000 lesion combinations, each 512
  trials of 16 games) ranked it correctly and found a link with negative contribution; cutting the self-link alone broke
  behaviour, cutting it with its partner restored it. Limits: exact analysis needs 2^N combinations; one small fixed
  network. (Method from Keinan et al. 2004, *Neural Computation* 16:1887-1915 [abstract only].)
- **Morcos et al. 2018.** On the importance of single directions for generalization. ICLR. arXiv 1803.06959.
  [read: https://ar5iv.labs.arxiv.org/html/1803.06959] Cumulative unit ablation (clamp to zero). Networks that memorise
  were more fragile; robustness to ablation tracked test accuracy (Spearman 0.914 over 200 CIFAR networks).
  Class-selective units were not more important (Spearman 0.095 on MNIST, −0.428 on CIFAR).
- **Switching learning off** (Carse and Oreland 2000, 2.6): animals bred with learning did poorly without it.
- **Truncating memory** (Wijmans, below): memoryless agents near 0% success.

### 7.2 Probes

- **Hewitt and Liang 2019.** Designing and interpreting probes with control tasks. EMNLP. arXiv 1909.03368.
  [read: https://ar5iv.labs.arxiv.org/html/1909.03368] A probe can score highly by memorising; run it also on a
  "control task" (random labels per input type) and report the difference ("selectivity"). A one-hidden-layer probe
  reached 92.8% on the control task (selectivity 4.5); a linear probe 71.2% (selectivity 26.0); shrinking the probe's
  hidden layer to 10 raised selectivity to 16.6 at equal accuracy; dropout did not reliably help.
- **Wijmans et al. 2023.** Emergence of maps in the memories of blind navigation agents. ICLR. arXiv 2301.13261.
  [read: https://ar5iv.labs.arxiv.org/html/2301.13261] An agent with only position, compass and goal inputs (3-layer
  LSTM, 512 wide; about 2 billion training steps) reached the goal in 95.1% of unseen-house episodes. Memory ablation:
  memoryless near 0%; performance kept rising up to about 1,000 steps of memory. Probes: collisions decoded at 98%
  (chance 50%), 96% from the top 10 of 3,072 units; a map decoded from memory at 32.5% overlap against 12.5% from an
  untrained agent's memory; a probe given the agent's memory took shortcuts (path efficiency 85.0% against the agent's
  62.9%). Controls used: empty memory and untrained-network memory.
- **Marstaller's R and Edlund's integrated information** (6.3): information measures computed along the line of
  descent, correlated with fitness; both depend on the experimenter's choice of world features and are costly beyond
  about 18 nodes.

### 7.3 Measurements the works above reported

Survival or food over a life and over generations, mean and best separately (Nolfi; Carse); success over many random
starts (Beer, 10,000); performance in changed worlds (Blynel: wall brightness, moved targets, real robot); dream score
against real score (Ha); model error against data distance and rollout length (MBPO; Lambert); model disagreement
against true error (Bongard); time to reach a baseline (PER, UNREAL); ablation curves and probe selectivity with
controls (Morcos; Hewitt; Wijmans); information about the world beyond the senses (Marstaller).

---

## Endings

### (i) Design options per part, with the evidence

| Part | Option | Evidence for | Evidence against or limits |
|---|---|---|---|
| Body sense | Need levels given exactly | Keramati-Gutkin assume it; Dulberg, Polyworld input it (files 09, 13, 01) | Keramati-Gutkin list partial observability as unsolved; no ablation found |
| Body sense | Recent history of need levels (K steps) plus own last act | Yoshida 2025: needed for learning in the recurrent state; K=4 better than K=1 | One need, a bandit, an abstract |
| Body sense | Precision over needs set by need size | Grimbly 2026: survival while learning 0.414 vs 0.199 | Active inference only; abstract read |
| Drive | Fall in distance from set points (homeostatic reward) | Keramati-Gutkin (file 09); Yoshida robot (file 13) | Not simulated with several needs; drive shape experimenter-set (file 09) |
| Drive | Searched inborn reward with non-fitness terms | Singh et al. (file 15) | Tabular, one or two needs, no population |
| Predictor | One-step forward model of senses or body | Lambert: one-step models compound slowly in stable systems; Nolfi: trainable in life, changes behaviour; Bongard: of one's own body | Accuracy follows data distribution; rare things missed (SimPLe, Ha) |
| Predictor | Predict a code limited to what acts change | Pathak: 66% perfect where pixel prediction 0; robust to 40% noise | Used only as curiosity, not for choosing |
| Predictor | Predicted after-effect of an outcome (taste estimate) | Keramati-Gutkin: explains oral vs gut water | Not learned in their model |
| Predictor | Several models, disagreement as error | Bongard: ρ = 0.425 with true error; 43% vs 23-27% correct | Explicit models, 16 acts, one robot |
| Predictor use | Short imagined runs restarted from real states | SimPLe 50 steps; MBPO 1-15; Dreamer 15 with value at the end | Long runs fail (500 steps; no restarts) |
| Predictor use | Noise in the model at use | Ha: τ 1.15 real 1,092 vs τ 0.1 real 193 | Too much noise stops learning (τ 1.3: 753) |
| Short state | Leaky traces with fixed spread time scales | Tallec: leaky unit is the ungated special case; Jaeger leaky ESN | No RL test found |
| Short state | Fixed random reservoir, trained readout | Jaeger: capacity ≤ units; RLS online works | Signal tasks only; no reward learning shown |
| Short state | GRU (3H(I+H)) or LSTM (4H(I+H)) | Chung: both beat plain units; no consistent winner | Training through time costly; file 13: in-context learning shown only to a few thousand steps |
| Short state | Evolved continuous-time net, fixed weights | Beer 14 neurons, 97%; Izquierdo; Blynel solved tasks | Blynel: failed when senses changed (1/3, 1/20, real robot) |
| Long memory | Plastic links (Hebbian or modulated) | Blynel: survived sensory change; files 11, 13 | Search spaces large (file 11) |
| Long memory | Episodic table, best return per act, nearest-key recall | MFEC: fastest early; 3M vs 40M steps on one task | Risk-seeking by design; overtaken late; 10⁵-10⁶ entries per act |
| Long memory | Small buffer replayed, skewed to rare events | UNREAL: 2,000 steps, 50/50 split, 10× faster; PER 2× faster | PER misses rare events not yet surprising; runaway reweighting (CLS 2016) |
| Long memory | Slow learner taught by interleaved replay | CLS 1995: focused learning overwrote, interleaved did not; DQN without replay at best ~30% | Toy networks; schema-consistent facts can go fast (2016) |
| Chooser | Small linear or one-layer readout on a predicted state | Ha: 867 weights, 906 on CarRacing | Trained offline by CMA-ES |
| Chooser | Plan over the predictor (sampling act sequences) | PlaNet: 1,000 candidates × 12 steps × 10 rounds | Cost; exploits model errors |
| Chooser | Value-based act choice | Keramati-Gutkin; files 09, 10 | Needs new experience to revalue |
| Inborn part | Wiring searched, weights shared | WANN: 515 random shared vs 932 tuned | Random per-link weights fail; costly search |
| Inborn part | Inborn starting weights plus learning in life (Baldwin) | Hinton-Nowlan; Fernando; DERL (file 11) | Fixed facts lead evolution to turn learning down (file 11) |
| Inborn part | Inborn learning rules, random weights | Najarro-Risi, Floreano (file 11) | 10⁵+ lives to evolve (file 11) |
| Learning signal | Reward = fall in drive | Keramati-Gutkin; Yoshida | See drive |
| Learning signal | Sensory prediction error (self-supervised) | Nolfi: population mean up; Dreamer: reconstruction best; Pathak | Carse: buffer against mutation, not guidance; reconstruction spends capacity on the irrelevant (Ha, UNREAL) |
| Learning signal | Next-reward prediction on skewed sample | UNREAL | One class split only |
| Learning signal | Eligibility trace × global signal (online) | e-prop; file 11 three-factor rules | Approximate; slower than backprop through time |

### (ii) Open questions nobody here seems to have answered

1. How to learn a predictor of one's own body and world inside one life, from one stream, with a store of thousands
   (not millions) of steps, such that rare deaths and crises are predicted; every predictor above trains on 10⁴ to
   10⁸ steps and misses small or rare things.
2. Whether a chooser that uses a learned predictor still exploits its errors when the predictor is of the animal's own
   needs rather than of the world; no paper tested exploitation on interoceptive predictions.
3. What key an episodic store should use when the senses are a set of untyped things plus need levels; MFEC used random
   projections of pixels, NEC learned keys on pixels.
4. How to keep a rare event weighted without runaway (CLS 2016 names the danger; no mechanism measured in an agent).
5. Whether evolution, given a brain with both activity memory and plastic links, splits the work as Blynel's results
   suggest; nobody evolved both together and measured which carried what.
6. Whether lifetime prediction learning in a bred population makes later generations better at their best, or only
   protects against mutation (Carse), when worlds change between generations.
7. How many needs a homeostatic learner can handle; Keramati-Gutkin simulated one; Grimbly four, in active inference;
   Dulberg two (file 13).
8. Whether removing the body input from a homeostatic learner hurts as much as expected; no controlled ablation found.
9. How to probe a small evolved brain without the experimenter choosing the features to look for (Marstaller's own
   caveat; Beer found none of the expected detectors).
10. Exact Shapley lesion analysis needs 2^N runs; nobody has shown which cheaper lesion design is enough for a brain of
    50 to 500 units.

### Corrections to the starting list

- "Intrinsically motivated RL: an evolutionary perspective" (2010) has a fourth author, Jonathan Sorg; "Where do rewards
  come from?" is the 2009 Cognitive Science Society paper by Singh, Lewis and Barto.
- Keramati and Gutkin do not model interoception: the internal state is assumed exactly known, and no simulation has
  more than one need.
- World Models trained the controller inside the dream only for VizDoom; for CarRacing it was trained in the real
  game [memory for CarRacing]. The dream result needed extra model noise (τ = 1.15); with low noise the dream policy was
  worse than random in reality.
- Schaul et al. was posted in 2015 and published at ICLR 2016.
- The 1995 complementary-systems demonstration of interference used Rumelhart's semantic network (penguin facts), not a
  general memory benchmark, and the 2016 update revises it: schema-consistent facts can be learned fast by the slow
  system.
- Jaeger's memory-capacity bound is announced in the 2001 report as proven elsewhere; the 2001 report itself has no RL.
- Weight-agnostic networks are not weight-free: with each link given its own random weight they fail (swing-up 57, biped
  −46); they need one shared weight of consistent sign.
- Avida evolves programs, not brains; the brain work from that group is Markov (logic-gate) brains, read here instead.
- Beer's minimally cognitive agents were not shown to contain representations; Beer reports the opposite.
- Hinton and Nowlan's web text does not contain the numbers usually quoted; the authors call their case "extreme (and
  unrealistic)".
