# 10. Two candidate brains for many needs: critic-and-doer with a selection contest, and the free-flow hierarchy (27 Nov 2026)

Web research only. Source marks:
- **[read: URL]**: I opened the page or PDF text and it says this.
- **[snippet: URL]**: seen only in a search summary or an abstract; weaker.
- **[memory]**: I believe it but did not confirm it this session.
- **[calc]**: my own arithmetic from numbers given in the cited source.

This file does not repeat what files 03 and 06 already hold: the Tyrrell/Werner criteria, Bryson's Edmund-against-ERP numbers, the outline of Blumberg's thesis, Humphrys' W-learning and House Robot scores, Prescott 2006 headline numbers (78.6% clean selection), Cañamero's m = d + d·α·c, homeostatic RL, Dulberg et al., Rothkopf and Ballard, reward bases only as a name. Where I add detail to those, I say so.

Could not open (full list at the end): Tyrrell's thesis (37 MB, over the 10 MB fetch limit), the two GPR papers of 2001 (paywalled), Barto, Sutton and Anderson 1983 (certificate error), Khamassi et al. 2005 (404; HAL blocks robots), Blumberg's Hamsterdam paper (empty page), Dave Mark's own slides.

---

## PART 1. Critic-and-doer brains with a selection contest

### 1.1 The critic and the doer (actor-critic) with fading marks

**Barto, Sutton and Anderson 1983.** Two neuron-like elements learn to balance a pole on a cart from a failure signal alone. The state is cut into 162 boxes (one active at a time) [memory; 162 inputs confirmed only as a diagram label: snippet: https://mysite.cs.cf.ac.uk/C.L.Mumford/papers/ReinfControl.pdf]. The rules, as I remember them [memory]:
- Critic (ACE): prediction p(t) = Σ v_i x_i(t). Internal reinforcement r̂(t) = r(t) + γ p(t) − p(t−1). Critic weights v_i += β r̂(t) x̄_i(t), with input trace x̄_i(t+1) = λ x̄_i(t) + (1−λ) x_i(t).
- Doer (ASE): action y(t) = sign(Σ w_i x_i(t) + noise). Weights w_i += α r̂(t) e_i(t), with eligibility e_i(t+1) = δ e_i(t) + (1−δ) y(t) x_i(t).
- Values I recall: α = 1000, β = 0.5, δ = 0.9, λ = 0.8, γ = 0.95.
- Result: the pair outperformed Michie and Chambers' BOXES; the doer without the critic did not reach BOXES' level [snippet: https://www.cs.utexas.edu/~shivaram/readings/b2hd-BartoSA1983.html and search summary]. A real rig later was "not straightforward" [snippet: https://mi.eng.cam.ac.uk/reports/abstracts/jervis_tr115.html].
- Cost [calc]: per step, 2 updates per box; with one active box, constant time; memory 4 numbers per box (v, w, e, x̄).

**Sutton and Barto 2018, chapter 13 (actor-critic with eligibility traces)** [memory, standard pseudo-code]:
- δ = R + γ V(S′) − V(S)
- critic trace z_V ← γ λ_V z_V + ∇V(S); V weights w ← w + α_V δ z_V
- doer trace z_π ← γ λ_π z_π + ∇ ln π(A|S); preferences θ ← θ + α_π δ z_π
- with a softmax over preferences h(s,a) and one-hot or sparse binary features, ∇ ln π(a|s) = x(s,a) − Σ_b π(b|s) x(s,b): the chosen act's links go up by δ, every other act's go down in proportion to its probability.
- Stored: one value weight per feature, one preference weight per feature per act, one trace for each. Cost per decision: O(active features × acts).

**Mapping onto the brain.** Schultz, Dayan and Montague (1997): dopamine neurons fire to unexpected reward, move their response to the earliest predicting cue with learning, and dip when a predicted reward is omitted, matching δ [memory]. Houk, Adams and Barto (1995): striosome (patch) cells as the critic feeding dopamine neurons, matrix cells as the doer [memory]. Joel, Niv and Ruppin (2002) review these and conclude that critic circuits built on reciprocal dopamine-striatum links "cannot be implemented" in those connections, which are asymmetric; and that Barto's 1995 critic needs one group of striatal cells to give both fast excitation and delayed inhibition to dopamine cells, which they call unlikely. They note actor models are "usually modeled at the striatal level with very little detail", and point out that dopamine has two roles, teaching and triggering behaviour switches, which no reviewed model covered [read: https://nivlab.princeton.edu/wp-content/uploads/sites/938/2025/10/1-s2.0-S0893608002000473-main.pdf].

### 1.2 The basal ganglia as the contest (GPR model)

**Idea** (Redgrave, Prescott and Gurney 1999; Gurney, Prescott and Redgrave 2001). Each action has a channel. The output nuclei (GPi/SNr) fire tonically and hold every motor programme back; the winner is the channel whose output is pushed lowest. Striatum gives focused inhibition per channel; the subthalamic nucleus (STN) gives diffuse excitation to all channels: an "off-centre, on-surround" network. STN and GPe form a negative feedback loop that scales STN output down as more channels compete ("capacity scaling"), so selection keeps working whatever the number of options. A stronger new input raises STN drive to all outputs, cancelling the old winner while its own striatal inhibition picks the newcomer [read: https://arxiv.org/pdf/2104.14364].

**Equations** as used in the robot (Prescott et al. 2006, from Gurney 2001 plus Humphries and Gurney's 2002 thalamic loop) [read: https://eprints.whiterose.ac.uk/107037/1/Prescott%20Neural%20Networks%202006%20Preprint1.pdf]:
- Every unit: da/dt = −k (a − u); output y = L(a, ε) = 0 if a < ε; (a − ε) if ε ≤ a ≤ 1+ε; 1 above. Piecewise linear, no exponentials.
- Salience s_i enters cortex: y_ssc = L(s_i, 0); motor cortex y_mc = L(y_ssc + y_vl, 0).
- Striatum D1: u = (1+λ)·½(y_ssc + y_mc), threshold 0.2. Striatum D2: u = (1−λ)·½(y_ssc + y_mc), threshold 0.2.
- STN: u = ½(y_ssc + y_mc) − y_gp, threshold −0.25.
- GPe: u = 0.9 Σ_j y_stn,j − y_d2,i, threshold −0.2.
- GPi/SNr: u = 0.9 Σ_j y_stn,j − y_d1,i − 0.3 y_gp,i, threshold −0.2.
- Thalamus (VL): u = y_mc − y_snr − 0.125 y_trn,i − 0.4 Σ_{j≠i} y_trn,j; a reticular nucleus (TRN) layer gives inhibition between channels.
- λ (tonic dopamine) = 0.2; k = 25; Euler step 0.012; run to convergence (smallest change < 0.0001) at each robot step.
- Motor gating: e_i = L(1 − y_snr,i / 0.169, 0), where 0.169 is the tonic output with no input. Selected fully if e ≥ 0.95, partly if 0.05 ≤ e < 0.95.

**Stored and cost** [calc]: about 9 activations per channel; the sums over channels (Σ y_stn, Σ y_trn) are one shared sum each, so each iteration is O(channels). Girard et al. ran at most 4 iterations per sensor update instead of convergence [read: https://eprints.whiterose.ac.uk/107036/1/Girard_et_al.pdf]. With 25 acts and 4 iterations, that is roughly 1,000 multiply-adds per decision. Nothing is learned in the model itself.

**Where the salience comes from.** Hand-set weighted sums. Example: cylinder-seek s = −0.12 p_cyl − 0.12 p_grip − 0.06 m_fear + 0.45 m_hunger; cylinder-pickup adds a "busy" term 0.78 b_pick + 0.25. The weights were "selected by hand… then tuned whilst observing the robot" [read: Prescott 2006].

**Measured (adds to file 03).**
- Disembodied 100 × 100 sweep: clean selection only fails for evenly matched saliences above 0.6. A channel at 0.2 to 0.6 resists a "rising tide" in a rival until the rival is "substantially stronger", most at middle salience [read: Prescott 2006]. A 2024 sweep found challengers needing up to 176% of the incumbent's salience [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10967936].
- Robot, 5 trials × 300 s: 84% clean selections; hysteresis in 10.1% of competitions; foraging sequences lasted 23.7 to 126.4 s (median 36.6 s); transitions dominated by the standard sequence seek, pickup, wall-seek, wall-follow, deposit [read: Prescott 2006].
- Raising every salience by +0.4: (i) slowed, distorted acts; (ii) a "behavioural trap": pickup was interrupted prematurely, the robot switched back and forth between seek and pickup, repeatedly failing to grasp. Cause: the busy signal depended on thalamic feedback that the distortion removed. The authors list Hinde's conflict outcomes (alternation, ambivalence, incomplete acts) as the animal parallel, and frame it as the Yerkes-Dodson inverted U [read: Prescott 2006].
- Dopamine sweep (2024): λ 0.20 to 0.28 gave 89 to 95% clean selection and all trials succeeded; λ ≤ 0.12 failed every trial (slow, inactive: 38 s still per 120 s trial at λ 0.03); λ ≥ 0.40 failed over half, 100% at 0.46; at λ 0.40 to 0.43 bouts were 21.3 per trial against 9.2 for winner-take-all [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10967936]. So one global number sets the whole contest and has a narrow good range.

**Two-resource survival test against winner-take-all** (Girard, Cuzin, Guillot, Gurney and Prescott 2003) [read: https://eprints.whiterose.ac.uk/107036/1/Girard_et_al.pdf]:
- Robot with two internal variables: Potential Energy (loaded on dark tiles) and Energy (converted from potential on bright tiles); dies at Energy 0. Acts: Wander, AvoidObstacle, ReloadOnDark, ReloadOnBright; later Grooming (no physiological effect) and Rest (half the energy cost). Saliences use transfer functions (1 − x), √(1 − x²) and multiplicative "sigma-pi" terms, e.g. reload-on-dark only when dark AND low potential, because otherwise the self-reinforcing loop could hold a useless act until death. The GPR version adds a persistence input P (weights 0.4 to 0.6) from the thalamic loop; the WTA version is identical without it. Parameters "hand-crafted".
- Experiment 1 (9 GPR runs, 10 WTA runs): all survived over 1 hour. GPR bouts longer (reload-on-dark median 253 against 141; reload-on-bright 212 against 139, p < 0.01); WTA acted more often (wander 434 against 273 per hour). Median Energy (0.78 against 0.77) and Potential (0.75 against 0.77) did not differ. GPR held Potential above 95% for 25% of the time against under 13%.
- Experiment 2: with Grooming tuned to compete, WTA "necessarily oscillates"; GPR "by appropriate tuning of the Persistence weights" did not. No numbers given.
- Experiment 3 (5 against 6 runs): rest bouts 1,728 against 485 (p < 0.01); GPR median Potential 0.937 against 0.81, over 95% charge more than 45% of the time; WTA kept slightly higher Energy (0.80 against 0.78).
- Authors' limits: persistence and salience weights "still tuned by hand"; adding persistence to WTA needs a control loop "to avoid overload"; the GPR is an actor to which a critic "should be added".

**Learning added to this contest.** Khamassi et al. (2005) compared four actor-critic schemes for the same artificial-rat project on a plus-maze; coordinating several critic-doer modules by a mixture of experts weighted by each module's performance "did not allow solving our task"; a later fix with self-organising maps gave "very variable results" [snippet: https://www.ece.uvic.ca/~bctill/papers/learning/Khamassi_etal_2005.pdf; snippet: https://typeset.io/pdf/combining-self-organizing-maps-with-mixtures-of-experts-1v7a39gmh3.pdf]. Gurney, Humphries and Redgrave (2015) give a full rule for dopamine-gated corticostriatal plasticity that drives learning and extinction of selections [read: retrospective above]. Spaun adds corticostriatal plasticity to a GPR contest so the model can relearn state-action links per task [read: retrospective].

**Selection as an optimal test** (Bogacz and Gurney 2007). The cortex-basal-ganglia layout can compute the multiple sequential probability ratio test, asymptotically optimal for choosing among several options from accumulating evidence [snippet: https://pubmed.ncbi.nlm.nih.gov/17206871/]. In this reading striatal input is momentary evidence and output is the negative log of each option's posterior; a choice is made when one output falls below a threshold [read: retrospective]. The form I recall is output_i = −y_i + log Σ_j exp(y_j) [memory]. It needs exp and log, which the project bans in the simulation; an integer table would be required [inference]. Its domain is "highly practiced tasks" [snippet: PubMed above].

### 1.3 Separate go and no-go weights (OpAL, Collins and Frank 2014)

Two doers share one critic. From a public implementation [read: https://ttpy.readthedocs.io/en/latest/_modules/model/OpAL.html]:
- critic: δ = r − V(a); V(a) += α_C δ (cue-normalised; clamped at 0 in that code);
- go: G(a) += α_G · G(a) · δ;
- no-go: N(a) += α_N · N(a) · (−δ);
- choice: Act(a) = (1+ρ) G(a) − (1−ρ) N(a); softmax with β; G and N start at 1.
The multiplicative G·δ term is the "Hebbian factor": G separates options that are often rewarded, N separates options that often fail [snippet: https://elifesciences.org/articles/85107]. ρ stands for dopamine level: high dopamine weighs benefits, low weighs costs [snippet: same]. Stored: two numbers per act per situation plus a critic. Not tested on survival tasks in anything I found.

### 1.4 More than one teaching signal

- **Distributional dopamine** (Dabney et al. 2020): single dopamine neurons in mouse VTA differ in how they weigh positive against negative errors ("optimistic" or "pessimistic"), so their reversal points differ, as distributional RL predicts and standard TD does not [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7476215]. In the algorithm each channel uses learning rates α+ and α− and settles at the expectile τ = α+/(α+ + α−) of the outcome distribution [memory]. This is many signals about one quantity, not one per need.
- **Feature-specific errors** (Lee, Engelhard, Witten and Daw 2024): value and prediction error are vectors over features; heterogeneous dopamine responses to task variables but uniform outcome responses fit this [snippet: https://collaborate.princeton.edu/en/publications/a-feature-specific-prediction-error-model-explains-dopaminergic-h/].
- **Reward bases** (Millidge, Song, Lak, Walton and Bogacz 2024) [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC11614280]:
  - reward r = Σ_i m_i r_i; one value per basis V_i learned by δ_i = r_i + γ V_i(x′) − V_i(x); choice by V = Σ_i m_i V_i with the current need weights m_i;
  - m_i may be set proportional to set-point minus current level (negative when over the set-point);
  - a variant scales the teaching signal itself, δ̃_i = m_i δ_i, needed to fit devaluation data;
  - evidence: 19 dopamine neurons from one monkey; a gradient of juice-versus-food selectivity; 7 of 19 had a significant identity-by-value term (p < 0.001 against shuffles);
  - limits stated: bases given in advance, linear combination only, drives assumed known, one monkey.
- **Need-specific dopamine in mice.** Grove et al. (2022): dopamine subsystems track different modalities and stages of ingestion over seconds to tens of minutes; food- and water-encoding VTA populations are "largely non-overlapping" by a lab summary, and the hydration population is needed for post-ingestive learning [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9365689]. A December 2025 preprint (Mamaligas, Berke, Kreitzer and Knight) finds the opposite at the cue stage: most neurons respond to both food and water cues (72% and 62%), with gain set by the current need (food-deprived: food cue 1.48 z against water 0.51 z; water-deprived: water 2.02 z against food 0.62 z); chemogenetic AgRP activation in sated mice raised food trials from 21.9% to 64.8% and food-responsive neurons from 54.5% to 86.5%, leaving water cue responses unchanged [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC12802398/]. So: either separate populations or one population with need-gated gain; the data disagree by stage.

### 1.5 Inborn responses and learning laid over them

- **Instinctive drift** (Breland and Breland 1961): raccoons trained to deposit coins began rubbing and dipping them; pigs rooted and flung them; chickens developed unplanned scratching. The Brelands called it a "clear and utter failure of conditioning theory" [read: https://en.wikipedia.org/wiki/Instinctive_drift].
- **Prepared learning** (Garcia and Koelling 1966): nausea paired with taste produced strong aversion; paired with light and sound ("bright noisy water") it did not [read: https://en.wikipedia.org/wiki/Conditioned_taste_aversion]. The reverse pairing for shock (sound-light yes, taste no) and the hours-long delay are [memory]; file 02 covers delays.
- **Pavlovian bias in an RL model** (Dayan, Niv, Seymour and Daw 2006): the inborn ("Pavlovian") act gets the state value v as its push, the learned advantages q − v get the rest: propensity(Pavlovian act) = ω v + (1−ω)(q_G − v); others = (1−ω)(q − v); softmax with steepness β. With β = 5 and ω = 0.2 or 0.8 this reproduces negative automaintenance (pigeons keep pecking a key whose pecks cancel food); in a maze a light associated with food "warps" paths, and for large ω seduces the agent from almost anywhere [read: https://www.cns.nyu.edu/~daw/dnsd06.pdf]. ω is read as the reliability given to the inborn values.
- **Go/no-go × win/avoid** (Guitart-Masip et al. 2012, 2014): propensity w(go) = Q(go) + b + π V(s), w(no-go) = Q(no-go); Q and V by Rescorla-Wagner with sensitivity ρ and rate ε; choice softmax mixed with lapse ξ. With instructions and practice people exceed 95% correct; when learning, "go to avoid losing" and "no-go to win" are impaired, some subjects below chance in no-go-to-win [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3989998].
- **How models give a policy inborn structure** (found): an additive inborn term in the doer's propensity (b, π V, ω v); salience weights set by hand (GPR); evolved weights (file 06: Humphrys, Elfwing; Montes-González et al. 2006 evolved urgency weights for a basal-ganglia robot by genetic algorithm [snippet: https://link.springer.com/doi/10.1007/11925231_111]). I did not find a many-need survival study that starts a critic-doer from inborn links and measures what learning adds.

### 1.6 Hypothalamic need signals as teachers

- **AgRP hunger neurons** (Betley et al. 2015): mice learned to avoid stimulation of these neurons; thirst neurons likewise; inhibiting AgRP conditioned flavour and place preference; activity falls fast on food cues. The authors propose need neurons teach by the drop of a negative signal when need is met [snippet: https://pubmed.ncbi.nlm.nih.gov/25915020/; snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4567040].
- **Thirst neurons** (Allen et al. 2017): dehydration-activated median preoptic neurons make a "scalable, persistent, and aversive" state; silencing cut drinking, activating made sated mice drink, and mice lever-pressed only to switch stimulation off [snippet: https://www.pubmed.gov/28912243/].
- For the design this is the same shape as reward = drop in drive (file 03, Keramati and Gutkin), with one signal per need before any merging [inference].

---

## PART 2. The free-flow hierarchy and its descendants

### 2.1 Rosenblatt and Payton 1989; Tyrrell 1992 to 1994

- Rosenblatt and Payton: a hierarchy that "does not make decisions at every level"; behaviours vote for or against actions and an arbiter fuses commands [snippet: https://www.bohrium.com/paper-details/the-use-of-hierarchies-for-action-selection/812016246617800705-2868; snippet: https://u.cs.biu.ac.il/~galk/teach/current/intsys/readings/DAMN_AAAI.pdf]. I could not open the 1989 paper.
- **Tyrrell 1992** names the fault the free-flow hierarchy fixes [read: https://escholarship.org/uc/item/8xv670r5]:
  - Maes, Tinbergen, Lorenz and the drive model all choose a sub-problem first, then the best act for it; so no compromise act can win (move top-left, which both avoids the hazard and nears food).
  - Maes and Tinbergen pass the world in only as true/false, so they cannot prefer a nearer or larger food.
  - Lorenz's only inner input is a constant "dripping tap", so it cannot handle a need that rises from outside, such as overheating.
  - He classifies sub-problems by: homeostatic or not; driven by outer or inner stimuli; periodic or not; continual or occasional; urgency; prescriptive ("do this") or proscriptive ("not that"). Six examples: food, escaping predators, avoiding hazards, cleaning, mating, sleeping in the den at night.
- **Tyrrell 1993 (Adaptive Behavior)**: thirteen sub-problems in the simulation; free-flow hierarchies suit action selection better than non-hierarchical mechanisms and better than hierarchies that decide at each level [snippet: search summary of https://www.bohrium.com/paper-details/the-use-of-hierarchies-for-action-selection/812016246617800705-2868]. The software page says 15 sub-problems and 35 actions [read: https://www.cs.cmu.edu/afs/cs.cmu.edu/Web/Groups/AI/areas/agents/animals/0.html]; the count differs between the paper and the thesis.
- **The comparison table** sits in the thesis around page 247 and I could not open it. Indirect numbers: Bryson's first, crude Edmund program (lived under half a day, fitness slightly over 2.0 matings) "immediately" beat "Tyrrell's best implementation of Maes", so Maes scored under 2.0; the ERP scored 8.09 in the standard world [read: https://www.joannajbryson.org/s/hierarchy-and-sequence-vs-full-parallelism-in-action-selection.pdf]. ERP extensions: penalties for delay and uncertainty, consummatory-over-appetitive penalties, and max-of-supporters with min-of-opponents instead of sums (file 03).
- **Doubt about compromise** (Crabbe 2007): empirical support for compromise is "rather thin"; in his spatial scenarios optimal compromise usually gave little benefit; he suggests it may matter more between high-level behaviours [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2042525, the Prescott, Bryson and Seth introduction]. Bryson won world 3 by removing her one compromise element (file 03).

### 2.2 Blumberg (Hamsterdam 1994; Silas 1996)

The Hamsterdam paper names its lessons as modelling inhibition and fatigue, hierarchy with information sharing, and a common currency for needs and opportunities [snippet: https://typeset.io/pdf/action-selection-in-hamsterdam-lessons-from-ethology-4vubdr7jyv.pdf]. My recollection of the rule [memory]: each behaviour's value combines its releasing mechanisms and internal variables (summed or multiplied), minus a level-of-interest fatigue; behaviours in a group inhibit each other with gains above 1, so the winner runs away from rivals ("avalanche"), and the winner's inhibition gain sets persistence. Learning in the 1996 thesis (reinforcer = change in an internal variable, learned contexts become new releasers) is in file 03. I found no numerical survival results for either.

### 2.3 Cañamero's line: the two-resource problem and its measures

- The two-resource problem (Spier and McFarland 1997) is called "a widely used standard" for comparing selectors [snippet: https://unpaywall.org/10.1007%2F978-3-540-39432-7_79]; I could not open either paper.
- Avila-García, Cañamero and te Boekhorst (2003) compared winner-take-all and voting on it [snippet: same]. The measures, from Avila-García and Cañamero (2002) as restated by Ho, Avila-García and Nehaniv (2005) [read: https://uhra.herts.ac.uk/id/eprint/12720/1/900832.pdf]:
  - **Life span**: mean lifetime over runs, in steps.
  - **Overall comfort**: mean value of all essential variables.
  - **Physiological balance**: inverse of the mean variance of the essential variables.
- **Ho et al. 2005**: large virtual world with seasons, caves, river, desert; four essential variables (energy, moisture, glucose, temperature, which must stay within a band); three selectors:
  - static threshold: consume until full;
  - winner-take-all: motivation = deficit + deficit × cue;
  - voting: behaviour score = Σ motivation_k × rate_k over the variables the act serves.
  - 10 runs per setting × 4 settings of apple nutrition; about 15 minutes per run on a 2 GHz PC.
  - Results (from figures; no table): static threshold and WTA had about the same life span; threshold had higher comfort, WTA lower variance. The authors' account: thresholds over-consume, while WTA makes "dynamic thresholds".
  - Voting was "significantly sensitive" to the relative food rates: at one rate it ignored apples entirely, at another it ate only apples.
- Over-opportunism killing robots in competition, and hormones lowering α, are in file 03.

### 2.4 De Sevin and Thalmann 2005

Fourteen motivations for a virtual human in an apartment (hunger, thirst, toilet, rest, sleep, wash, cook, clean, read, communicate, exercise, water plants, a default of watching TV). Four levels per motivation: internal variable, motivation, motivated behaviour (sequences from a hierarchical classifier system), actions; activity flows freely and the choice is made only at the action level. Each motivation has a threshold T1 (below it, the comfort zone, the motivation is ignored) and T2 (above it, the danger zone, the motivation is amplified), plus a hysteresis that keeps "a portion of the motivation from the previous iteration" so the act persists until the variable is back in comfort. Claimed result: no oscillation among 14 motivations, with compromise (eat and drink at the table) and opportunism seen. No numbers. Stated limits: every motivation has equal importance; the most active act is always done, never delayed [read: https://infoscience.epfl.ch/record/99009/files/Sevin_Thalmann_AISB_05.pdf]. The hysteresis formula is in an image I could not read; I believe it is m_t = (1−a) m_{t−1} + a·f(variable) [memory].

### 2.5 Learned or evolved weights of such hierarchies

Found:
- Humphrys' per-need scales by genetic algorithm (file 06).
- Bryson's random search over six thresholds (file 03).
- Seth's evolved two-battery links (file 03).
- Montes-González et al. 2006: GA on urgency weights for a basal-ganglia robot [snippet: https://link.springer.com/doi/10.1007/11925231_111]. The related paper I could open evolved the behaviours themselves (wall-seek after 11 generations, wall-follow after 18), not the saliences [read: https://www.rcs.cic.ipn.mx/2005_17/Evolving%20Robot%20Behavior%20for%20Centralized%20Action%20Selection.pdf].
- Blumberg's in-loop learning (file 03).

Not found: a learned or evolved free-flow hierarchy in Tyrrell's world with scores.

### 2.6 Game practice descended from this

- **The Sims** (Forbus and Wright 2001) [read: https://qrg.northwestern.edu/papers/Files/Programming_Objects_in_The_Sims.pdf]:
  - Objects carry behaviours, each with a test procedure and advertisements naming which needs it satisfies. A Sim picks, from all behaviours in all objects, the one that "maximizes their current happiness".
  - Needs: energy, comfort, hunger, hygiene, bladder, room, social, fun, mood. An advertisement has a range (a toilet gives Bladder 0 to 70) scaled linearly by a personality trait (feeding fish gives Fun 1 to 11 by Playful), plus distance attenuation (none, low, moderate, high, or custom).
  - **What breaks:** "Creating addictive objects is relatively easy": high advertisements make one act chosen "over and over". Early Joy Booths were used until Sims "collapsed"; even tuned, they crowded out social acts. The hard part is "collections of objects that are balanced".
  - The authors propose "Skeptical Sims" that compare advertised with actual effects and rescale: the advertisement is not learned in the game.
  - The motive curves (hunger weight near zero when full, very high when starving; fun and social rising as the Sim gets happier) come only from an unattributed video transcript [snippet: https://amara.org/subtitles/cVoJS4OdmVql/en/1/download/The%20Genius%20AI%20Behind%20The%20Sims.en.txt]. The Sims 3 chose by a Boltzmann rule whose temperature is low when the Sim is happy and high when it is doing badly [read: https://en.wikipedia.org/wiki/Utility_system].
- **Utility AI** (Dave Mark; Mark and Lewis, Infinite Axis Utility System, GDC 2015):
  - Each consideration maps an input through a response curve to 0 to 1, and an action's score is the product; any consideration at 0 vetoes the action [read: Wikipedia above; snippet: https://www.gamedeveloper.com/design/gdc-2010-day-1-2-ascending-the-ai-summit].
  - Products shrink with more considerations (nine at 0.9 give 0.39), so a compensation factor is applied: mod = 1 − 1/n; score += (1 − score) × mod × score per consideration [snippet: https://carloslab-ai.github.io/UtilityIntelligence/UtilityIntelligence/considerations/].
  - Curves and weights are set by hand per agent type. I found no published measurement of failure rates.

---

## (a) The smallest complete version of each architecture

**A. Critic-and-doer with a contest** (assembled from 1.1 to 1.6; the assembly is mine, each part is sourced above)

Stored per animal:
1. Need levels h_k and set-points h*_k (body); drive D_k = f(h*_k − h_k).
2. Situation features x (the sparse banded cells of BRAIN.md, or any feature set), with a fading mark z_j per active feature.
3. Critic: one table V_k[j] per need k (reward bases), or a single V[j].
4. Doer: preference H[j][a] per feature per act; optionally split into G[j][a] and N[j][a] (OpAL).
5. Inborn table B[sense][a]: fixed links from detectors to acts (hand-fed now, genes later).
6. Contest state: a few activations per act (GPR), or one "current winner and its bonus".

Per decision:
1. Read features; set marks z_j ← γλ z_j, plus 1 for active features.
2. Salience s_a = Σ_j∈active H[j][a] + Σ B[sense][a] + Pavlovian term ω·V(x) for approach acts + persistence bonus if a is the current winner.
3. Contest: winner-take-all with hysteresis, or 1 to 4 iterations of the GPR equations (piecewise linear, integer-friendly).
4. After the act: r_k = D_k(before) − D_k(after) per need. δ_k = r_k + γ V_k(x′) − V_k(x). Combined δ = Σ m_k δ_k with m_k = current drive.
5. V_k[j] += α δ_k z_j; H[j][a_chosen] += α_H δ z_j, others −= α_H δ π(a) z_j (or G += α_G G δ, N −= α_N N δ).

Cost [calc]: with F active features, K needs, A acts, about F·(K + A) multiply-adds to score plus the same to update, plus 4·9·A for a GPR contest. F = 16, K = 7, A = 25 gives about 1,000 + 1,000 + 900 steps; memory per feature row is K + A numbers (as BRAIN.md estimates).

**B. Free-flow hierarchy**

Stored:
1. Need nodes: activation from deficits, each through its own curve (threshold T1 comfort, T2 danger amplification) and a hysteresis m_t = (1−a) m_{t−1} + a·f(h).
2. Stimulus nodes: graded, with distance and certainty penalties (Tyrrell).
3. Intermediate nodes (sub-systems) and leaf action nodes, with fixed weights on each link (ERP: 264 weights, 37 distinct values; file 03).
4. Combination rule per node: max of supporters minus (or combined with) min of opponents (Tyrrell), or sum (Rosenblatt and Payton), or product of 0 to 1 considerations (utility AI).
5. Optional learning: advertised effect against measured effect (Skeptical Sims), or a GA over weights between lives.

Per decision: one forward pass, from top to leaves, over all links; pick the leaf with the highest activation; add the persistence term. Cost = number of links (about 300 for the ERP, file 03). Nothing changes in life unless option 5 is added.

## (b) Evidence for and against on many-need survival tasks

**For the critic-and-doer with a contest:**
- On a real two-resource robot, a contest with hysteresis survived as well as winner-take-all and kept reserves fuller (over 95% for 25% against under 13% of the time; 45% when Rest existed). It rested in long bouts and avoided forced oscillation (Girard 2003).
- Hysteresis and capacity scaling come from the circuit, not from extra rules (Prescott 2006; retrospective).
- Need-weighted value bases revalue instantly when a need changes (Millidge 2024).
- Real brains do carry need-specific or need-gated dopamine and aversive need neurons that teach (Grove 2022; Mamaligas 2025; Betley 2015; Allen 2017).
- One learner per need beats one for all with up to 8 needs (file 06: Humphrys, Dulberg).

**Against:**
- Every robot test had hand-set saliences; no test combined learned saliences with the contest on a survival task.
- The contest breaks into distortion and behavioural traps under strong, evenly matched drives (Prescott 2006), and works only within a narrow tonic-dopamine band, λ 0.20 to 0.28 (Prescott 2024).
- A self-reinforcing loop can hold a useless act until death without multiplicative gating (Girard 2003).
- The actor-critic mapping is anatomically contested (Joel, Niv and Ruppin 2002).
- Combining module learners by mixture of experts failed on a maze (Khamassi 2005).
- Inborn biases can override learning against the animal's interest (Breland; Dayan 2006; Guitart-Masip).
- Largest needs count tested with this circuit on a robot: 2 to 3 variables.

**For the free-flow hierarchy:**
- The ERP was Tyrrell's best of five on the hardest benchmark, with Maes under 2.0 matings and ERP 8.09 (Bryson's numbers).
- It handles compromise, graded stimuli and proscriptive needs that choose-the-need-first schemes cannot (Tyrrell 1992).
- A 14-motivation virtual human ran without oscillation (de Sevin 2005, no numbers).
- The same pattern underlies The Sims' 8 to 9 needs, a commercial success.

**Against:**
- Edmund, a simpler ordered hierarchy, beat the ERP in 3 of 4 worlds (file 03).
- Compromise gives little measured benefit (Crabbe 2007).
- Weights are hand-set and many (264 for the ERP).
- Voting is sensitive to resource rates and can ignore a whole resource (Ho 2005).
- Addiction to over-advertised acts is easy and balance is hard (Forbus and Wright).
- Nothing is learned in life in Tyrrell's or de Sevin's versions.

## (c) Standard test situations used to compare selectors

1. **Tyrrell's simulated environment**: 13 or 15 sub-problems, 35 acts, noisy senses, four world variants. Score: matings per lifetime (also life length). Needs about 6,000 runs to separate mechanisms (Bryson; file 03).
2. **Two-resource problem** (Spier and McFarland; Cañamero's group; Girard). Scores:
   - survival, with success at 1 hour or more;
   - life span;
   - overall comfort (mean essential variable);
   - physiological balance or variance;
   - medians of each variable;
   - percentage of time above 95% charge;
   - resource extracted per second;
   - bout durations and frequencies, compared by Mann-Whitney U.
3. **Dithering probe**: add an act with no physiological effect, tuned to compete (Grooming). Score: oscillation between it and the needed act (Girard Exp 2).
4. **Idle or energy-saving probe**: add a cheap Rest act. Score: rest bout length, energy spent, reserves (Girard Exp 3).
5. **Disembodied two-channel salience sweep**: 100 × 100 grid, held state between steps. Score: percentage of clean, partial, distorted, multiple and no selection; hysteresis boundary (Prescott 2006).
6. **High-salience conflict**: all saliences +0.4. Score: distortion measure d_w, efficiency e_w, rapid switching, incomplete sequences (Prescott 2006).
7. **Sequence integrity in foraging**: share of transitions on the canonical sequence; foraging sequence durations; bouts per trial (Prescott 2006).
8. **Tonic-dopamine sweep**: success rate per level, inactivity seconds, bouts, time to switch, against winner-take-all (Prescott 2024).
9. **Competitive two-robot and prey-predator scenarios**. Score: viability, comfort; deaths from over-opportunism (Avila-García and Cañamero; file 03).
10. **Large seasonal world** with four essential variables, 10 runs × 4 resource-rate settings. Score: life span, overall comfort, physiological variance (Ho 2005).
11. **House Robot**, 8 needs. Score: points per 100 steps (Humphrys; file 06).
12. **Grid with 4 to 8 resources and set points**. Score: time to set points, variance, robustness to moved resources (Dulberg; file 06).
13. **Two-battery world with traps**. Score: judged against the Tyrrell/Werner list (Seth; file 03).
14. **Tyrrell's 1992 probe situations**: hazard plus food (does a compromise move win?); two foods of different value and distance; overheating as a need raised from outside.
15. **Compromise scenarios**: prescriptive and proscriptive goals; a predator between two prey. Score: payoff of optimal compromise against no compromise (Crabbe 2007).
16. **Apartment with 14 motivations**. Score: qualitative absence of oscillation, presence of compromise and opportunism (de Sevin 2005).
17. **Pavlovian conflict probes**:
    - omission schedule (negative automaintenance): equilibrium probability of the withheld act;
    - maze with a food-associated light: "event horizon", the share of starts captured by the light;
    - go/no-go × win/avoid: accuracy per cell (Dayan 2006; Guitart-Masip).
18. **Learning-speed tests for critic-doer**: pole balancing (trials to balance; Barto 1983); plus-maze (trials to find reward; Khamassi 2005).
19. **Game balance check** (The Sims): does any object get chosen "over and over"? Judged by eye.

---

## Could not open, or only partly

- Tyrrell 1993 thesis (era.ed.ac.uk, 37 MB PDF over the fetch limit; the CMU copy is compressed PostScript plus a tar archive, not downloaded) and his 1993 *Adaptive Behavior* paper (connection reset). The five-mechanism results table remains unread.
- Gurney, Prescott and Redgrave 2001 parts I and II (paywalled): equations taken from Prescott 2006, which restates them.
- Barto, Sutton and Anderson 1983 (incompleteideas.net certificate error); Sutton and Barto 2018 chapter 13 (not fetched; from memory).
- Khamassi et al. 2005 (404; HAL blocked).
- Bogacz and Gurney 2007; Collins and Frank 2014 full texts (used an implementation instead).
- Dabney et al. 2020; Lee et al. 2024; Grove et al. 2022; Betley et al. 2015; Allen et al. 2017: abstracts only.
- Blumberg 1994 Hamsterdam (blank page).
- Spier and McFarland 1997; Avila-García et al. 2003 ECAL; Rosenblatt and Payton 1989; Crabbe 2007 full text.
- Montes-González 2006 GA salience paper.
- De Sevin's hysteresis formula (an image).
- Dave Mark's GDC slides; a primary source for The Sims' motive curves.
- Schultz, Dayan and Montague 1997 and Houk, Adams and Barto 1995: not fetched, from memory.
