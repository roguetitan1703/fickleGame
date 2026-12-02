# Caching interactions, coarse bodies, adaptive resolution, surrogates and rare events: what is known, with numbers (2 Dec 2026)

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Questions.** The project wants organisms built from many units, in populations of thousands, evolving for thousands of generations in a
large changing environment, and cannot compute unit-level, organism-level and environment-level interactions all at full detail. Two
ideas are examined against the literature. IDEA 1: cache the result of an interaction that has been played out in full before, return the
cache, and with small probability play it out in full anyway to keep the cache honest. IDEA 2: treat a multi-unit organism as a whole,
using a summary derived from its unit-level description, when the question is at organism level. Section 7 was added by the lead
during the reading: how coarse physical properties are derived from fine structure, and how error is used to refine.

**What the project already holds, not repeated here.** Note 65 (many organisms over deep time), note 67 (new primitives and
unit-based organisms), note 68 (interaction, individuality, heredity, feedback; its section 1.1 holds jaw and food mechanics, so I only point to
it where a body's response to a load matters). Where I lean on them I write "(note NN)". I do not reopen them.

**Marks.** [read: URL] I opened the source and it says so; I say each time whether it was the paper itself, only an abstract, or a
secondary page. [snippet: URL] only a search summary. [memory] recalled from training, not checked. [calc] my own arithmetic.
Where I used the page fetcher, its small-model summary sits between me and the page; that is stated at the mark.

**How the reading went.** Papers opened as full text through curl and pdftotext: Gosper 1984 (from a university copy), Kevrekidis et al.
2003 (KTH copy), the HMM preprint of E and Engquist (arXiv), Praprotnik, Delle Site and Kremer 2005, Delgado-Buscalioni and Coveney 2004,
Ha and Schmidhuber 2018, Janner et al. 2019 (MBPO), Koos et al. (the short introduction, arXiv), the Koos/Mouret behavioural-repertoire
paper (arXiv), Jakobi 1997 (a course-site copy), Sastry, Pelikan and Goldberg 2004, Wolpert et al. (arXiv), Giles 2008, Kanit et al. 2003,
Schneider et al. 2021, the first-principles homogenisation paper arXiv 1012.1351, Sousa et al. 2008 (DEB), Ellner and Rees 2006 (skimmed only),
and, from PubMed Central web pages, Flack 2017 and Lloyd-Smith et al. 2005. Pages through the fetcher: the Rokicki Dr Dobb's article
(read as a saved web page, not through the model), RAND's catalogue page for Hillestad and Juncosa, and Bay 12's Dwarf Fortress development log
(through the fetcher, so summarised by a small model). The DTIC server was "under maintenance"; the RAND PDF returned a file
download that the browser pane would not display; two Texas (Oden) URLs failed with a certificate error. An attempt to fetch a PDF with
a browser-style User-Agent was refused by the harness's permission check and I did not retry it. No encyclopaedia page was used as a source.

---

## 1. Memoisation of the simulation itself

### 1.1 Gosper's Hashlife (1984): exactly what is cached

**Claim.** Hashlife memoises a pure function of space-time blocks. It is exact: it caches the result of a deterministic update, not an
estimate. [read: https://usr.lmf.cnrs.fr/~jcf/m1/gol/gosper-84.pdf, the paper itself, six pages, Physica 10D 75-80]

**What is cached, from the paper.**
- Space is a quadtree of "macro-cells". A macro-cell of size 2^n by 2^n (n at least 0) holds pointers to its four quadrants and, "if we
  are lucky", a RESULT: the concentric 2^(n-1) by 2^(n-1) macro-cell that the parent determines alone after 2^(n-2) time steps
  (the light-cone argument: a block's centre cannot be affected by anything outside it within that time). A macro-cell therefore
  needs five storage units whatever its size, not 2^(2n). [read: Gosper 1984, section 2]
- Canonicalisation ("hash"): a macro-cell is never created if one with the same four quadrants already exists; the hash returns the old one,
  which "may already know its RESULT, while the new one cannot". At the bottom there are at most two 1x1 cells (Life has two states) and at
  most 16 2x2 cells. [read: Gosper 1984]
- Time is compressed by the same mechanism: a macro-cell of size 2^n (n at least 2) can only be created when its x, y and time coordinates are
  multiples of 2^(n-2), so large cells are created rarely. An empty universe of diameter 2^32 is 33 macro-cells; editing one cell of a 2^32
  by 2^32 universe creates at most 33 new macro-cells. [read: Gosper 1984]
- The recursion needs thirteen "scoopings" (half-size sub-computations) per RESULT, five of them on artificially shifted quadrants; the
  re-excavated overlaps are cheap because "the reexcavated cells will remember their RESULTs". Without memory the recursion would
  recompute the same results "a number of times proportional to the diameter of the outermost macro-cell". [read: Gosper 1984]
- Side effects stated by Gosper: simulated time is decoupled from simulator time, so displaying the state "flat" gives
  incomprehensible pictures (time "appears to run backwards in fixed places"); the cure he proposes is to let the observation drive the
  computation (a SHOW message that is "only logarithmic in the time coordinate" when no RESULTs need computing); an aborted large
  computation is not wasted because intermediate RESULTs are kept; and independent experiments on similar configurations "may accelerate as
  the hash-table accumulates 'smart' macro-cells". [read: Gosper 1984]

**Numbers.**
- Gosper: a Symbolics 3600 ran his puffer train "several million steps, at a rate which doubled every two or three minutes, once the
  initial explosion settled into oscillation". [read: Gosper 1984, acknowledgements]
- Rokicki (Dr Dobb's, 2006): for a 256x256 universe a plain quadtree has 65,536 leaves and 16,384+4,096+1,024+256+64+16+4+1 = 21,845
  non-leaf nodes [calc: 21,845 checks]. On the "breeder", whose population grows with the square of the generation number, the time per generation
  is constant under memoisation; Hashlife runs it to one trillion generations "in less than a second" and prints the population
  1,302,083,334,180,208,337,404. For most patterns it runs slower than a conventional algorithm during a "warmup" because of hashing, then
  "runs away", computing exponentially increasing numbers of generations per unit time. [read: https://jacobfilipp.com/DrDobbs/articles/DDJ/2006/0604/0604b/0604b.html,
  the web copy of the article itself, read as saved text]
- Rokicki's account of the build-up: first make nodes immutable and canonical (space), then store one result pointer per node (time-saving
  memoisation), then compute 2^(n-2) generations per call (time compression). A purely functional update is what makes the memo valid.
  [read: same page]

### 1.2 Why it fails on chaotic or random patterns

**Claim.** The speed-up depends on the number of distinct blocks that occur, not on the size of the universe. Golly's own help states that
Hashlife "performs very poorly on highly chaotic patterns" and recommends the conventional QuickLife there. [read: https://sources.debian.org/data/main/g/golly/2.1-1/Help/Algorithms/HashLife.html, Debian's copy of Golly 2.1's help page]
A secondary description says Hashlife can use "significantly more memory" on moderate-sized, high-entropy patterns or patterns badly aligned
to quadtree bounds, and that chaotic and explosive rules run much worse. [snippet: https://en.wikipedia.org/wiki/Hashlife, via a search summary; I did not open it]

**Arithmetic on why.** A 4x4 block of a two-state automaton can take 2^16 = 65,536 values; an 8x8 block 2^64, about 1.8x10^19 [calc].
For a random fill essentially every block above the smallest sizes is new, so there are no repeats to reuse. Gosper's own bound (at most 2 and 16
distinct 1x1 and 2x2 cells) is the only level at which repetition is guaranteed. This is my arithmetic, not a measurement from a source.

### 1.3 What the Hashlife result does not show

- It is exact for a deterministic automaton with a finite light-cone. Nothing in the paper concerns approximate equality of blocks or stochastic
  rules; "indistinguishable scenarios" means identical blocks. [read: Gosper 1984]
- It has no refresh step and needs none: a pure function's cached value cannot go stale. Idea 1's small-probability replay has no counterpart in
  Hashlife. This is a statement about Hashlife's design, not a finding that replay is unnecessary elsewhere.
- Memoisation covers only what the key contains. Hashlife's key is the whole block of states; any hidden state (random-number stream,
  history not in the block) would break the equality, so a key that omits it is no longer a pure function. [calc: inference from the paper's definition]
- Gosper himself notes the decoupling of simulated time from simulator time as a cost when one wants a view "evolving flatly". [read: Gosper 1984]

### 1.4 Other deterministic simulators, lazy evaluation, and games

**Memoisation elsewhere in simulation.** I did not find, in what I opened, a source reporting memoised sub-simulations inside agent-based
models. The nearest items found are (a) fitness caching and inheritance (section 4), (b) the multilevel Monte Carlo coupling of coarse and fine
paths (section 6 and 7), and (c) Golly's macrocell format. [snippet: search results only; no source opened for any further memoised ABM]

**Lazy and event-driven evaluation.** Gosper's SHOW message is a lazy scheme: the observation window pulls only the parts of the future cone
it needs. [read: Gosper 1984] For games, Bay 12's development log describes three resolution levels for non-historical populations (in
play; abstract building or dungeon populations; abstract site populations), individuals elevated to "historical" status because historical
figures cost more, travellers who walk off the map handled abstractly "at roughly the same speed afterward", and army-to-army fighting not
simulated unless the player is involved. [read: https://www.bay12games.com/dwarves/dev_2013.html, through the page fetcher, so a small-model summary of the 2013 log]

**What breaks, in the same log (same mark).** Populations returned "in duplicating ways" so population accounting had to be rebuilt (15 Dec 2013);
repeatedly realising an area made wilderness populations "slowly vanish" (6 May 2013); when an area is offloaded and everyone is abstracted a
body's discovery cannot always be tied to a witness (26 Feb 2013); conversations cannot be resumed in all cases; multiple groups acting
on one site at once remains a complication. The entries are the author's own notes of defects he was fixing, not measurements.

**Simulation level-of-detail in games, secondary.** A 2019 AIIDE paper (Diamanti and Thue) states the problem as converting a detailed state to an abstract
one, an abstract state to a detailed one, and deciding when to switch using what the player can observe; it notes that some games use a single level
of detail everywhere and waste effort. A 2016 Trinity College dissertation describes "Simulation LOD" for off-screen agents with the aim of an accurate
model of the full-detail simulation. [snippet: https://ojs.aaai.org/index.php/AIIDE/article/view/5219 and https://publications.scss.tcd.ie/theses/diss/2016/TCD-SCSS-DISSERTATION-2016-055.pdf, search summaries only]
I found nothing citable on how Rimworld, Stellaris, X4 or Kenshi abstract off-screen simulation; my search returned only Dwarf Fortress and academic papers. [snippet]

### 1.5 What Section 1 leaves

Exact memoisation has a documented large gain (a constant time per generation on a growing regular pattern; trillions of generations in under a second) and a documented
failure (chaotic input). No source gave a hit-rate figure for a stochastic or approximate cache. No source gave a controlled study of
game level-of-detail errors; what exists is developers' lists of defects.

---

## 2. Deriving the coarse level from short bursts of the fine level

### 2.1 Equation-free computation (Kevrekidis et al. 2003)

**Claim, in the authors' words (paraphrased closely).** When a closed macroscopic evolution equation "conceptually exists" but is not available,
one can obtain what a continuum code needs by "appropriately initialized" short runs of a fine-level simulator, the wrapper acting as "a
system identification based, 'closure-on-demand' computational toolkit". [read: https://www.csc.kth.se/~olofr/Publications/eqfree.pdf, the paper itself, Comm. Math. Sci. 1(4) 715-762, 2003]

**Machinery (all [read: same paper]).**
- Restriction M maps a fine description u to coarse variables U = Mu (densities, moments, cumulative distributions are given as instances).
- Lifting Phi maps U to a consistent fine description, "consistent" meaning M(Phi U) = U. For many fine descriptions the lifting is not unique.
- The coarse time-stepper is lift, evolve the fine model for a short time, restrict. Projective integration estimates the coarse time derivative
  from successive restricted values and takes a large step. Gap-tooth and patch dynamics run the fine model only in small boxes ("teeth") or patches,
  with boundary conditions interpolated from the coarse field.
- Condition stated: after an initial transient the fine dynamics "heal" the lifting error, the fast modes being slaved to the slow ones. The authors'
  worked two-variable linear example (one fast, one slow variable) shows the coarse step agreeing better with the full solution when the fast variable relaxes faster or the burst is longer, and the text says it "assumes fast off-manifold dynamics lead to quick healing of the lifting error directly". A spectral gap
  (slow eigenvalues separated from a cluster of fast ones) is the picture in the section on projective integration.
- Reported truncation error for the gap-tooth scheme on diffusion: O(H^2 + tau) independent of tooth width h; in general
  O(H^p0 + tau^p1 + |H^q - h^q|); for reaction-diffusion p0 = q = 2 and p1 = 1, so the order is asymptotically independent of h. With a numerical fine solver
  inside the tooth a further term in (h/Nf)^r0 and dt_f^r1 appears. Stability must hold at both the coarse and the fine level. [read: same paper]

**What breaks: "closure failure".** The authors say the key premise is that a closed coarse equation exists, "This basic premise requires validation
during any computation", and name closure failure as the new failure mode beyond ordinary discretisation error: for example chemical kinetics may need pair
probabilities as well as densities; in fluid mechanics stresses may need to become independent variables as the Deborah number grows. They say such constitutive
failures can be tested numerically on the fly and call that "one of the strong points" of the framework. [read: same paper, section on validation]

**Application to agent-based and other models, secondary.** An agent-based market model reduced to a slow coordinate with fast noise (Liu, Siettos, Gear, Kevrekidis);
a civil-violence agent model reduced to two coarse variables with computation time cut by a factor of about 20 (Zou et al., Phys. Rev. E 2012); a gene regulatory network
treated by an equation-free approach (Erban, Kevrekidis, Adalsteinsson, Othmer 2006). [snippet: search results from collaborate.princeton.edu, me.ucsb.edu and link.aps.org; none opened]
I found no ecological or evolutionary application in the results. The Kevrekidis and Samaey Annual Review of Physical Chemistry review (2009) was not opened.

### 2.2 The heterogeneous multiscale method (E and Engquist)

**Claim.** A macroscale solver whose missing data (a flux, a stress) are obtained from a microscale model run locally and for short times,
with a "compression" in space and time. [read: https://arxiv.org/pdf/physics/0205048, the arXiv preprint "The Heterogeneous Multi-Scale Method", not the journal version]

**Conditions and errors (same preprint).**
- If macroscopic and microscopic spatial scales are separated, evaluation can be reduced "to a unit of microscopic size on each macroscopic cell".
- Accuracy and stability depend on three things: consistency of the macroscale scheme with the macroscale model, stability of the macroscale scheme,
  and the "compression error" F-tilde(U) minus F(U).
- Temporal compression error depends on how the microscale relaxes to local equilibrium: with strong relaxation no temporal averaging is needed; with weak
  relaxation the error "depends strongly" on the temporal or ensemble averaging used. A consistency failure example: if the macroscale model has viscous terms
  but only convective flux is probed, the scheme is inconsistent. The preprint states an error theorem for a variational homogenisation problem in which an inconsistency at element faces adds a term depending on the micro-to-macro size ratio; I did not check its exact form.

### 2.3 What Section 2 does not show

- Neither paper reports a biological or evolutionary test. The ABM cases are secondary and unopened.
- Both assume a coarse description already chosen; the equation-free paper says the premise must be tested rather than showing that it holds. [read: both]
- "Short bursts" are short relative to the slow scale; the papers give no rule for how many bursts or ensemble members are needed for a stochastic fine model
  beyond the statement that an ensemble of consistent initial conditions is used (the paper's "lifting of a macroscopic initial condition to an ensemble of
  consistent microscopic ones"). [read: Kevrekidis et al. 2003]

---

## 3. Adaptive resolution

### 3.1 AdResS: atoms and coarse-grained molecules exchanged at a boundary

**Claim.** In a simulation box with an atomistic region, a transition (hybrid) layer and a coarse-grained region, each molecule changes its number of degrees
of freedom as it crosses, and the coarse-grained and atomistic systems "have the same statistical properties at the same physical conditions". [read: https://arxiv.org/pdf/cond-mat/0510223, the paper itself, J. Chem. Phys. 123, 224106 (2005), tested on a liquid of tetrahedral molecules]

**How it is done (same paper).**
- The coarse-grained (one-site) effective pair potential is derived from the centre-of-mass radial distribution function of the all-atom system through the potential of mean
  force, U_cm(r) approximately -kT log g(r), and then "fine-tuned until the RDFs and pressures of the reference atomistic and coarse-grained systems match";
  the paper states that the potential is "in general temperature and density dependent".
- Equilibrium across the boundary needs equal chemical potential, pressure and temperature in the two regions ("analogous to two phase coexistence"); the
  free-energy difference between the descriptions behaves like a latent heat.
- Force between two molecules: F = w(X) w(X') F_atom + [1 - w(X) w(X')] F_cm, with a weight function w running from 1 (atomistic) to 0 (coarse). The paper stresses that
  the number of degrees of freedom "is not a conserved quantity", while the number of molecules is, so sampling is in the nVT ensemble.
- Remapping on entering the hybrid layer: the centre-of-mass position is kept, an orientation is drawn at random, atomic positions are copied from a randomly chosen molecule in the atomistic
  region, each atom receives the centre-of-mass velocity so linear momentum is kept, and internal rotational and vibrational velocities are taken from a random atomistic molecule with its net linear momentum subtracted, so that kinetic
  energy follows equipartition (kT/2 per quadratic degree of freedom). Leaving to the coarse region, the molecule becomes a point with the centre-of-mass velocity.

**Documented error.** With interface width 2d = 10.0 a 5% drop in density occurs in the transition layer, compensated by a slight rise elsewhere; with 2d = 2.5 the profile
oscillates around the reference density 0.1 by an amount the extracted text gives as about 0.050 (units unclear). The paper traces it to a pressure rise when hybrid molecules sit at a constant weight w (largest at w = 1/2),
an artefact of the linear mixing of forces, "within a 5% error", and says similar artefacts "at the boundary of two domains with different level of detail" occur in other hybrid schemes. [read: same paper]

**What it does not show.** The test is a simple, equilibrium, single-component liquid. The coarse-graining is built once from the atomistic model and tuned to reproduce equilibrium structure and pressure; the
paper reports no test where a quantity absent from the coarse model (a new internal degree of freedom, a rare event) matters. [read: same paper]

### 3.2 Hybrid atomistic-continuum coupling

**Claim.** A molecular dynamics region and a Navier-Stokes region exchange mass, momentum and energy through fluxes of the conserved densities, not by matching states. [read: https://arxiv.org/pdf/physics/0401093, Delgado-Buscalioni and Coveney, a review paper, the paper itself]
- Authors state that matching fluxes (as proposed by Flekkoy et al. 2000 and generalised in their 2003 work) was shown "to provide" better behaviour than coupling through state for flows with energy transfer.
- Mass continuity is enforced by inserting or removing particles at the interface cell at a rate set by the continuum mass flux; kinetic energy balance by drawing new particles from the proper Maxwellian; the potential-energy balance
  is the hard part, handled by a purpose-built "usher" algorithm that places a particle with the desired potential energy; heat conduction into the particle region is injected.
- Their Table 1 lists constraints on the coarse-grained time and length scales (signal-to-noise of the measured flux must exceed one), so the particle region must be averaged over enough time and cells for the continuum side to receive a usable flux.
  [read: same paper]

### 3.3 Aggregation and disaggregation in military and traffic simulation

**Claim from the RAND catalogue page.** Hillestad and Juncosa, "Cutting Some Trees to See the Forest" (RAND MR-189, 1993): aggregation should account for the specific capabilities of the opponent; grouping like systems (partial
aggregation) and disaggregating earlier aggregate results are consistent "only when certain restrictions on the relative attrition capabilities of weapon systems hold"; when they hold, non-arbitrary weightings exist. [read: https://www.rand.org/pubs/monograph_reports/MR189.html, only the catalogue abstract, through the page fetcher; the report PDF was not opened]
The Davis introductory report (R-4252-DARPA) and Bigelow and Davis (MR-1750) were identified but not opened. [snippet: search results listing https://www.rand.org/content/dam/rand/pubs/monograph_reports/2005/MR1750.pdf; the DTIC copies returned "under maintenance"]
I found no traffic-simulation source with numbers.

### 3.4 Adaptive mesh refinement and multiscale tissue models

I did not open an AMR or hybrid continuum-cell tissue paper. Berger and Oliger's local-refinement scheme and the use of an error indicator to decide where to refine are described in section 7(c) from memory only. For multiscale tissue and organ models with cellular patches I have no opened source. [memory]

### 3.5 What Section 3 leaves

AdResS and the hybrid fluid schemes show that a region can change description while keeping mass and momentum, at a cost of a weight-mixing artefact of a few percent in an equilibrium liquid. The military literature (abstract only) says consistency on switching
holds only under restrictions. For the game cases the only dated evidence is a developer log of defects. None of these opened sources deals with a population in which the switched-off region contains selection acting on what it contains.

---

## 4. Surrogate models in evolutionary computation and what happens when selection acts on them

### 4.1 Fitness inheritance and how often the true function must be called

**Claim.** In a genetic algorithm an offspring can be given an estimated fitness (from its parents, or from sub-solution statistics) with an inheritance probability p_i, and only the rest are evaluated.
[read: https://arxiv.org/pdf/cs/0405065, Sastry, Pelikan and Goldberg, IlliGAL Report 2004010, the paper itself]

**Numbers (same paper).**
- With simple inheritance (offspring fitness equal to the average of parental fitness), earlier analysis predicted a maximum speed-up of 30% when 50% of offspring received inherited fitness; Chen et al. predicted 25% at 50-55%. Smith, Dike and Stegmann reported a larger empirical gain, as cited.
- With an estimate built from sub-solution (building-block) fitness in an estimation-of-distribution algorithm (eCGA), on additively separable problems "fitness inheritance reduces the number of function evaluations to about half and yields a speed-up of about 1.75-2.25".
- The model is not valid near p_i = 1: empirically, at p_i = 0.95 the speed-up was 1.8-2.0, but at p_i = 1.0 (never evaluate) the number of function evaluations was four times that without inheritance (speed-up 0.25). The paper concludes the optimal inheritance probability lies near the value where the model's prediction deviates.
- The population size needed rises linearly with p_i and deviates for p_i of about 0.85 and above, "because the noise introduced due to inheritance increases significantly at higher p_i values because of limited number of individuals with evaluated fitness".
- The error from inheritance is modelled as external noise added to true fitness. The bad outcome at p_i = 1.0 occurs because the estimator itself is trained from evaluated individuals; with none, it has nothing.
[calc: the consulted fraction is 1 - p_i, so the working range reported is a consulted fraction of about 5% to 50%, and 0% failed; these are for two test functions, one-max 100 bits and 4-bit traps, not for open-ended problems.]

**What it does not show.** The estimator is not adversarially exploited here; selection works on a fixed, separable problem, so the question "does evolution find the estimator's holes?" is not tested.

### 4.2 Surrogate-assisted evolutionary algorithms and evolution control

**Claim (secondary).** Jin's 2005 survey (Soft Computing 9:3-12) and 2011 review (Swarm and Evolutionary Computation 1:61-70) are the standard reviews; they distinguish individual-based and generation-based evolution control, in which some individuals or
whole generations are evaluated with the real function. The best sampling strategy in individual-based control "performed well" according to a summary. [snippet: search summaries about https://link.springer.com/article/10.1007/s00500-003-0328-5 and https://pub.uni-bielefeld.de/record/2978603; the 2005 preprint URL I was given returned HTTP 404; I could not open either review]
**Claim (patent text).** The Jin, Olhofer, Sendhoff framework (IEEE TEVC 6(5):481-494, 2002) is described in a patent by the same authors as managing approximate models in generation-based evolution control; the
approximate model "may be of low fidelity and may even introduce false optima", so "measures need to be taken to guarantee the correct convergence"; the approximate model "can be refined (updated) on every use of the original fitness function". [snippet: https://patents.justia.com/patent/7043462, a patent, not the peer-reviewed paper; not opened]
I have no opened source giving the fraction of individuals re-evaluated in evolution control. [memory: the reviews report that fractions in the range of a few tenths to one-half of a population were used; I cannot give a figure]

### 4.3 Model-based reinforcement learning: policies exploiting model error

**Ha and Schmidhuber 2018, world models.** [read: https://arxiv.org/pdf/1809.01999, the paper itself] The controller C was trained inside a learned dream of the environment M (an RNN with a mixture density output). The authors write that "our agent discovered an adversarial policy": in VizDoom
the agent moved so that monsters in the generated environment never shot a fireball. They write that M "will occasionally generate trajectories that do not follow the laws governing the actual environment", so M "will be exploitable by C", and that
granting C access to M's hidden states gives it access to "internal states and memory of the game engine".
Their DoomTakeCover table (virtual score from the dream, actual score from the real game, mean and standard deviation over trials):

| Temperature tau | Virtual score | Actual score |
|---|---|---|
| 0.10 | 2086 +- 140 | 193 +- 58 |
| 0.50 | 2060 +- 277 | 196 +- 50 |
| 1.00 | 1145 +- 690 | 868 +- 511 |
| 1.15 | 918 +- 546 | 1092 +- 556 |
| 1.30 | 732 +- 269 | 753 +- 139 |

A random policy scored 210 +- 108 and the best reported prior result was 820 +- 58. At tau = 0.1, "mode collapse" meant the monsters never fired whatever the agent did; the policy then "will achieve a perfect score of 2100 most of the
time" in the dream but "underperform even a random policy" in reality. Raising the sampling temperature made exploitation harder; too high made the dream too hard to learn from. [read: same paper]

**Janner et al. 2019, MBPO.** [read: https://arxiv.org/pdf/1906.08253, the paper itself] The authors state that ensembles of models "have shown to be effective in preventing a policy or planning procedure from exploiting such inaccuracies" and that "a combination of model ensembles with short model rollouts is sufficient to prevent model exploitation". They measured that model
error grows with the divergence between the current policy and the policy that collected the data. Their analysis finds that a pessimistic bound is maximised at rollout length k = 0; the best Hopper schedule rose from k = 1 to 15, while fixing k = 1 throughout also worked. [read: same paper; the schedule is
from its appendix as cited in the body text]

**What these do not show.** They show that policies exploit model error and which mitigations worked on those tasks. They do not give a rule for how often the real environment must be consulted; MBPO's mitigation is short rollouts started from real states, which is a rate of real-state resets, not a probability of a full replay of one interaction.

### 4.4 The reality gap in evolutionary robotics

- **Koos, Mouret, Doncieux, short introduction.** [read: https://arxiv.org/pdf/1307.1870, the paper itself] On a quadruped, the best controller in simulation covered 1294 mm (sd 55 mm, ten runs) and the same controller on the robot 411 mm (sd 425 mm). They ran 5,500 experiments on the real robot and 5,500 in simulation to map both landscapes: the simulated landscape had four main peaks and one global optimum,
  the real landscape was "noisier but simpler" with one important peak, and "the main high-fitness zones match only a small zone". Their approach is two-objective (fitness and an approximated transferability, learned by regression from a few real tests); budget about 10 real evaluations (a comparison used 20 tests for direct optimisation on the robot, 4 individuals by 5 generations).
  They note the simulator is least reliable for non-trivial contacts and unstable dynamical gaits, "the more unstable a system is, the more sensitive it is to small inaccuracies".
- **Koos/Mouret repertoire paper.** [read: https://arxiv.org/pdf/1308.3689, the paper itself, only the abstract-level statement and one passage] "only 11 tests on the physical robot and 200,000 evaluations in simulation".
- **Jakobi 1997.** [read: https://www2.cs.sfu.ca/~vaughan/teaching/889/papers/jakobi_radical.pdf, the paper itself, opening sections] A controller crosses the reality gap if it depends only on a "base set" of robot-environment interactions modelled accurately ("base-set exclusive"); aspects of the simulation outside the base set ("implementation aspects") must be hidden under noise so that evolution cannot depend on them. The 2013 paper above says Jakobi gave no generic method to choose what to noise. [read: Koos et al.]

**What these do not show.** The reality gap is a gap between a simulator and physical reality, with a fixed physical truth. The evolutionary robotics studies are small-population, low-dimensional cases and give a count of real tests (about 10 to 20; 11) for a learned correction, not a rate per evaluation.

### 4.5 What Section 4 leaves

Three sources opened as papers show exploitation or failure of an estimate: the p_i = 1 failure of inheritance, the Doom dream, and the quadruped's gap. Three mitigations recur: keep checking against the true function (inheritance, MBPO resets, transferability tests), add noise or uncertainty (temperature, Jakobi), and restrict the horizon (MBPO k).
No source opened gives the minimum fraction of true evaluations that prevents exploitation in general.

---

## 5. Coarse-graining an organism

### 5.1 How ecology summarises an individual

- **Dynamic Energy Budget.** [read: https://www.bio.vu.nl/thb/research/bib/SousDomi2008.pdf, Sousa, Domingos and Kooijman 2008, the paper itself, skimmed] An organism is represented by structure V, reserve E and maturity E_H (maturity "represents neither mass nor energy"), with mass and energy conserved and fluxes tied to surface areas; the "standard" model has one reserve and one structure; differences between species are "reduced to differences in the set of parameter values";
  life-history events occur at threshold values of maturity. The summary is a fixed list of state variables and parameters set by assumption. [read: same paper; the parameters are quantified by indirect methods, per the Kooijman and Sousa abstract] [snippet: https://www.bio.vu.nl/thb/research/bib/KooySous2008.pdf]
- **Integral projection models.** [read: https://eprints.whiterose.ac.uk/1410/1/reesm16_Ellner_and_Rees_Am_Nat_2006.pdf, Ellner and Rees 2006, skimmed only] Individuals are described by continuous state (size, age, a latent quality) and a population projection kernel is built from a small number of fitted regression equations; the density-dependent version assumes a population-level density feedback; the authors say continuous domains must be bounded and note assumptions "very similar" to matrix models. I did not check the treatment of demographic stochasticity.
- **Trait-based approaches.** [memory] Not opened.

### 5.2 Evaluating a morphology once and caching its capabilities

I searched for "phenotype caching" and caching by genome hash in evolutionary robotics and artificial life and found no source that reports it as a named technique. The transferability work stores the behaviours and real tests it has seen to fit its regression (section 4.4) [read]; fitness inheritance stores fitness estimates (section 4.1) [read]. A Hashlife-style canonical
node is the only exact memo found (section 1) [read]. Beyond that: [memory] that many evolutionary-robotics implementations skip re-evaluation of identical genomes, but I opened no source for it.

### 5.3 From tissue-level structure to organism-level performance

[memory] Standard biomechanics derives organism performance from tissue properties through models such as a lever's mechanical advantage (ratio of in-lever to out-lever), Hill's force-velocity relation for muscle, and beam bending for bone. None was opened for this report. Note 68 section 1.1 holds the jaw-mechanics reading. The computational-homogenisation sources in section 7 are the opened ones for deriving a body's effective response from its fine structure.

### 5.4 Coarse-graining as statistical physics, and novelty arising at the fine level

- **Wolpert, Grochow, Libby, DeDeo, "Optimal high-level descriptions of dynamical systems".** [read: https://arxiv.org/pdf/1409.7403, the paper itself, a "preliminary report"] Defines "State Space Compression": choose the high-level description by the purpose, namely predicting observables of interest "with as high accuracy as possible, while minimizing the computational cost",
  and says high-level descriptions are "often ... constructed without considering the ultimate reason for needing them". The coarse description is thus relative to the observable and the cost.
- **Flack 2017.** [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC5686398/, the paper itself, PMC full text] Distinguishes coarse-graining imposed by a scientist from "endogenous coarse-graining" by the system itself. She writes that because adaptive systems are imperfect information processors "coarse-graining in Nature is unlikely to be a 'true' simplification of the microscopic details as it is the physics sense", and that how good
  coarse-grainings need to be to be useful predictors is "an open question". Effective downward causation requires aggregate properties that are predictive of the future state (slow variables); coarse-graining is "an integration over component behaviour". The paper is conceptual; it gives no algorithm and no numbers on error.
- **Discovering coarse variables automatically (secondary).** Nadler, Lafon, Coifman and Kevrekidis (math/0503445) and the 2008 Coifman et al. paper use leading eigenfunctions of a diffusion operator (diffusion maps) as coarse coordinates and define lifting and restriction between diffusion-map space and the original; the abstract claims optimality in mean squared error. [snippet: https://arxiv.org/pdf/math/0503445 and https://collaborate.princeton.edu/en/publications/diffusion-maps-reduction-coordinates-and-low-dimensional-represen/; not opened]
- **Equation-free paper on closure failure.** [read, section 2.1] A fixed set of coarse variables can stop closing when conditions change (pair correlations appear); the proposed remedy is a numerical test while running.

**What is not shown.** None of these opened sources gives an automatic test that detects a new fine-level feature that was never in the chosen coarse variables, other than the authors' statement that closure tests can be run. Whether a diffusion-map style discovery finds a novelty that arises mid-run was not in anything I opened.

---

## 6. Statistical validity: what is lost replacing a played-out interaction by a sample

### 6.1 What a cached outcome or distribution loses (analysis, with arithmetic)

- A single cached outcome returns no variance. A cached distribution returns variance, but only that of the sample it was built from. If a rare event of probability p was never seen among B played-out interactions, the cache cannot return it: probability absent = (1-p)^B [calc]. For p = 0.001: B = 100 gives 0.905, B = 1000 gives 0.368, B = 5000 gives 0.0067 [calc].
- Independence: drawing from a cached distribution makes consecutive interactions independent; if the real interaction depends on history (an earlier injury, a depleted reserve), the correlation is gone. [calc: inference; no opened source measured it for a biological system]
- Cost bound for a probabilistic refresh: with cost c_full per full play-out and c_hit per cache hit, and refresh probability r, expected cost per interaction is r c_full + (1-r) c_hit, so the speed-up cannot exceed 1/r when c_hit is negligible: 100 at r = 0.01, 20 at r = 0.05 [calc].
- Detecting drift: a refresh at rate r gives on average one fresh sample per 1/r queries; to see a change in an outcome probability that changes by delta needs roughly 1/delta^2 fresh samples for a signal of that size (standard binomial estimate) [calc, the standard error of a proportion p is sqrt(p(1-p)/n)]. At r = 0.01 and delta = 0.05 that is about 400 samples, about 40,000 queries [calc].

### 6.2 Documented cases where neglected variation or rare events changed the answer

- **Superspreading.** [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC7094981/, Lloyd-Smith, Schreiber, Kopp, Getz, Nature 2005, the paper itself, PMC full text] Replacing the offspring distribution by its mean changes the extinction probability. Branching process with R0 = 3: probability the outbreak dies out q = 0.06 if every case is equally infectious (negative binomial dispersion k to infinity); q = 0.33 if k = 1; q = 0.76 at k = 0.16, the estimate for SARS in Singapore (90% interval 0.11-0.64). In that outbreak 73% of cases had individual reproductive number below 1 and 6% above 8.
  "The expected number of cases before extinction is hardly affected by k"; "when individual variation is large, extinction occurs rapidly or not at all". As k goes to 0, q goes to 1 even for very large R0. A model built on the mean (Poisson with mean R0) cannot reproduce the observed transmission patterns. The mean was right and the distribution wrong.
- **Demographic stochasticity.** Melbourne and Hastings (Nature 454:100-103, 2008) report that in flour beetle populations with controlled environments, demographic stochasticity dominated the variance, and that extinction risk "depends strongly" on which factors are assigned to stochasticity. Press accounts speak of underestimates by large factors; the figure is the press's framing. [snippet: https://ideas.repec.org/a/nat/nature/v454y2008i7200d10.1038_nature06922.html and press pages; not opened]

### 6.3 Importance sampling and rare-event simulation, in outline

[memory] Importance sampling draws from a proposal q and reweights by p/q; the estimator stays unbiased if q covers the support of p, and its variance falls when q puts weight where the event is. Splitting methods clone trajectories that approach the rare event. Neither was opened for this report.

### 6.4 Multilevel Monte Carlo as an established way of mixing coarse and fine

**Claim.** Giles 2008 estimates E[P] with a telescoping sum of corrections between coarse and fine discretisations computed on the same random path: E[P_L] = E[P_0] + sum over l of E[P_l - P_(l-1)], with many cheap coarse samples and few expensive fine ones. [read: https://people.maths.ox.ac.uk/gilesm/files/OPRE_2008.pdf, the paper itself, Operations Research 56(3):607-617]
- Conditions in Theorem 3.1: (i) bias |E[P_l - P]| at most c1 h_l^alpha; (ii) the telescoping expectation; (iii) variance V[Y_l] at most c2 N_l^-1 h_l^beta; (iv) cost C_l at most c3 N_l / h_l. Then the mean square error is below epsilon^2 at computational cost C at most c4 epsilon^-2 if beta > 1; c4 epsilon^-2 (log epsilon)^2 if beta = 1; c4 epsilon^(-2-(1-beta)/alpha) if 0 < beta < 1. [read: same paper; the theorem's symbols were garbled in extraction and I wrote the three cases from the standard form of the result; the abstract's reduction is confirmed]
- The abstract states the cost of the standard estimator for accuracy epsilon with an Euler discretisation is O(epsilon^-3) and falls to O(epsilon^-2 (log epsilon)^2). [read]
- Samples per level are chosen in proportion to a function of the per-level variance V_l and step h_l (the extracted text is garbled; the standard result is N_l proportional to the square root of V_l h_l [memory]), so sampling effort is allocated from measured per-level variance. [read: the statement that N_l is set from V_l h_l]
- Key requirement: coarse and fine estimates must be coupled (same Brownian path); the variance of their difference, not of either, sets the number of fine samples.

**What it does not show.** It is a method for an expectation, with a known fine model as ground truth and a coupling between levels. It says nothing about a population evolving under selection.

### 6.5 What Section 6 leaves

Two read cases show a distribution-free replacement (mean offspring number) gave a different qualitative answer (extinction 0.06 versus 0.76 with the same mean). The arithmetic shows a cache of B samples hides any event rarer than about 1/B. MLMC is a worked-out cost and variance theory for mixing levels, valid for averages.

---

## 7. Deriving coarse physical properties from fine structure, and refining by error

### 7(a) Computational homogenisation, RVE and FE-squared

**Claim.** The effective property of a heterogeneous material is computed on a volume element of its microstructure subject to uniform or periodic boundary conditions. Kanit, Forest, Galliet, Mounoury and Jeulin define the size quantitatively. [read: https://matperso.minesparis.psl.eu/Donnees/data04/464-kanit03.pdf, the paper itself, Int. J. Solids Struct. 40:3647-3679, 2003]
- RVE size "can be associated with a given precision of the estimation of the wanted overall property and the number of realizations" and depends on "the investigated morphological or physical property, the contrast in the properties of the constituents, and their volume fractions".
- Method: a two-phase three-dimensional Voronoi mosaic; finite elements in linear elasticity and thermal conductivity; homogeneous strain, stress or periodic boundary conditions.
- Results: "the effective properties can be determined for large volumes and a small number of realizations. Conversely, smaller volumes can be used providing that a sufficient number of realizations are considered"; "a bias ... is observed for too small volumes for all types of boundary conditions"; the variance of apparent properties defines the precision, related to the volume through the integral range. High contrast (their example Young's modulus ratio 100) needs larger volumes.
- Schneider, Josien and Otto 2021: [read: https://arxiv.org/pdf/2103.07627, the paper itself, abstract and introduction; the rest skimmed] an improper treatment of particles cut by the cell boundary affects the accuracy of effective properties; at high filler content the standard deviation of snapshots decays more slowly than the central-limit scaling because of long-range correlations; periodised ensembles are less affected. The theory assumes a stationary and ergodic random field.

**Conditions (same sources).** Statistical homogeneity (stationarity and ergodicity), a volume large enough that the property converges, and (not shown in the abstracts but the premise of the field) a macroscopic variation slow relative to the microstructure. Sections 2.2 and 7(b) carry the scale-separation statement from HMM and from the metamaterial paper.

**FE-squared (secondary).** The nested scheme puts a finite-element micromodel at every integration point of a macroscopic finite-element model; sources describe "extreme computational cost" and neural-network surrogates trained on RVE data computed beforehand. [snippet: search summaries of arXiv 2504.12159, arXiv 2109.08419 and PMC8198178; none opened]
Illustrative cost, my numbers: 10^4 macro integration points, 5 Newton iterations, 1 s per micro solve is 5x10^4 s, about 14 hours per macro load step [calc, invented figures for scale only].

**Where it fails, with what I read.** [read: Kanit et al.; Schneider et al.] Bias at small sizes, boundary-cell particle treatment, correlations at high volume fraction. [memory: Geers, Kouznetsova and Brekelmans 2010 on localisation, softening and failure; the abstract summary I saw says the review covers continuous-discontinuous multiscale for damage, which is not the same as a statement of the limit. I did not open it.] That localisation, fracture, contact and strongly history-dependent response break the RVE idea is
stated in the literature I know [memory], but no opened source gave a number.

### 7(b) Can an effective response be measured once and reused? Structure whose function depends on arrangement

- **Mechanical and thermal.** For linear properties the effective tensor is a one-off computation reused at every macro point [read: Kanit et al., "linear properties ... reached a high level of sophistication"]. For nonlinear, history-dependent response the micro state must be carried at every macro point, which is the FE-squared cost above.
- **Optical (metamaterials).** [read: https://arxiv.org/pdf/1012.1351, a first-principle homogenisation paper, abstract and parts of the text] A homogenised description requires the unit cell to be "sufficiently smaller" than the wavelength so that fields vary slowly in a cell and a Taylor expansion applies; spatial dispersion (response depending on the wave vector) can persist and, in the authors' words, "inherently requires considering frequency and spatial dispersion effects at the lattice level"; a single-permittivity description "may hide inherent spatial dispersion effects and nonphysical features". Magnetoelectric coupling can arise at the unit-cell level. A 2016 paper is summarised as arguing that a particular negative-index metamaterial cannot be homogenised over some wavelength range. [snippet: https://link.aps.org/accepted/10.1103/PhysRevB.93.024418]
- **Arrangement-dependent function (lens, lever).** [calc: analysis, no source states it for a lens or lever] A homogenised response describes how a volume of material responds where structure is small against the scale of the loading; a lens focuses because of how structure varies across the whole body, and a lever works through arm lengths of the whole body. In both the scale of the arrangement is the body's own scale, so the scale-separation premise in 2.2 and the metamaterial paper does not hold for it. A gradient-index lens or a graded bone is describable as a macroscopic field of local effective properties; the information then sits in the field, not in a single summary number. [memory for the gradient-index case]

### 7(c) A posteriori error estimation and adaptive refinement

- **The principle.** [read: Giles 2008] The correction E[P_l - P_(l-1)] is itself measured; its variance V_l sets how many fine samples are needed; an estimated bias bounds the finest level used. [read: Equation-free paper] The coarse prediction is compared with fine bursts and closure failure detected "adaptively".
- **Model adaptivity.** Oden and Prudhomme (J. Comput. Phys. 182:496-515, 2002) distinguish modeling error from approximation error and extend a posteriori estimation to estimate the error of a coarse model in a quantity of interest against a finer model. [snippet: https://portal.mardi4nfdi.de/wiki/Publication:1868571 and search listing for the paper; the PDF at jtoden.oden.utexas.edu failed with a certificate error, so I did not open it]
- **AMR error indicators.** [memory] Refine where an indicator (local truncation error estimate, gradient, or residual) exceeds a tolerance; Berger and Oliger (1984) and Babuska and Rheinboldt (1978) are the usual references. Not opened.
- **Applied in learning.** [read: Janner et al.] model error measured on real data against the current policy's distribution shift governed how long rollouts were allowed.

### 7(d) Switching a region between fine and coarse description while conserving

- **AdResS.** [read: Praprotnik et al.] Number of molecules conserved; degrees of freedom not; momentum conserved at remapping; kinetic energy re-distributed by equipartition using a random atomistic molecule's internal velocities; free-energy difference acts as latent heat, handled by thermodynamic equality of chemical potential, pressure and temperature; 5% density artefact.
- **Hybrid MD-continuum.** [read: Delgado-Buscalioni and Coveney] Fluxes of mass, momentum and energy matched across a buffer; particle insertion and removal to carry mass flux; Maxwellian insertion for kinetic energy and a dedicated algorithm for potential energy; time and cell averaging to beat noise.
- **Military and game cases.** [read: RAND abstract; Bay 12 log] Consistency only under restrictions (abstract); developer-reported duplication and vanishing of populations on repeated switching.

### 7(e) What Section 7 leaves

The opened sources give a quantitative definition of how big a sample of microstructure is needed (RVE and integral range), a cost theory for combining fine and coarse (MLMC), and two conservation-handling schemes for switching. They do not give a worked case in which a biological body, a lens or a lever was replaced by a measured summary and then tested.

---

## Endings

### (a) Idea 1: closest established techniques, validity conditions, failure modes

1. **Exact memoisation (Hashlife, nextGeneration caching).** [read: Gosper 1984; Rokicki 2006] Valid for a pure, deterministic function whose inputs are fully contained in the key; gain depends on how many distinct blocks occur. Fails (very poor performance, large memory) on chaotic or random inputs; needs a warmup.
2. **Fitness inheritance and fitness caching.** [read: Sastry et al. 2004] Valid when the estimate is trained on true evaluations; the consulted fraction of about 5% to 50% worked; 0% (inherit always) was four times worse in evaluations; noise from inheritance grows with p_i.
3. **Coarse time-stepper (equation-free, HMM).** [read: Kevrekidis et al. 2003; E and Engquist preprint] Valid with a closed coarse description, fast healing of lifting error, a spectral gap, consistent restriction and lifting; fails by closure failure, by weak relaxation (averaging error), by inconsistency between macroscale model and probed data.
4. **Surrogate with true-function checks (evolution control, transferability).** [snippet: Jin reviews; read: Koos et al.] Valid when the surrogate is refreshed from true evaluations; failure by false optima [snippet] and by a gap that is largest where the optimiser looks (quadruped: 1294 mm vs 411 mm).
5. **Model with uncertainty and short horizons (MBPO, world-model temperature).** [read: Ha and Schmidhuber; Janner et al.]
6. **Switching schemes (AdResS, hybrid, aggregation).** [read: Praprotnik et al.; RAND abstract]

None of these is a cache of interaction outcomes with a replay probability in a population simulation; the closest in form is evolution control with individual-based re-evaluation [snippet] and the transferability approach's real tests [read].

### (b) Idea 2: closest established techniques, validity conditions, failure modes

1. **Computational homogenisation, RVE.** [read: Kanit et al.; Schneider et al.] Valid for statistically homogeneous microstructure with scale separation; bias for too-small volumes, boundary treatment, correlations; high contrast needs large volumes.
2. **DEB and IPM summaries.** [read: Sousa et al. 2008; skimmed: Ellner and Rees] Valid as models with assumed state variables and fitted parameters; the state variables are fixed by assumption.
3. **Equation-free and HMM coarse variables.** [read] Valid if the chosen coarse variables close.
4. **Optimal high-level description.** [read: Wolpert et al.] The description is chosen from the observable and the cost.
5. **Effective-medium description of structured media.** [read: arXiv 1012.1351] Valid when the cell is much smaller than the wavelength; spatial dispersion and unit-cell-level coupling when not.
Failure modes common to these: novelty at the fine level absent from the coarse variables (closure failure); arrangement at the scale of the body; localisation and history (memory).

### (c) How often must the full-detail computation be consulted?

- Fitness inheritance on two test problems: about 5% consulted gave 1.8-2.0 times speed-up; 50% consulted gave about 30% speed-up with simple averaging; 0% consulted gave a four-fold increase in evaluations. [read: Sastry et al. 2004; one problem class, one estimator]
- Transferability: about 10 to 20 real tests (11 in the repertoire paper) against 5,500 or 200,000 simulated. [read: Koos et al.] This is a count for learning a correction, not a rate.
- MBPO: rollouts of length 1 to 15 from real states. [read: Janner et al.]
- Hashlife: zero, because exact. [read: Gosper 1984]
- Equation-free: closure is to be tested "adaptively" during the run, with no rate stated. [read: Kevrekidis et al. 2003]
- Detection of drift at a refresh rate r: about 400 fresh samples to detect a 0.05 change in a probability, 40,000 queries at r = 0.01. [calc]
- Evolution control fractions: not obtained.
No opened source gives a single rate that prevents exploitation across problems.

### (d) Risks when selection acts on outcomes from a cache or surrogate

1. **Exploitation of the estimate's holes.** [read: Ha and Schmidhuber] An adversarial policy found a way for monsters never to fire; at tau = 0.1 the dream score of 2086 became 193 in reality, below a random policy's 210. Patent text: surrogates "may even introduce false optima". [snippet]
2. **The gap grows where the optimiser goes.** [read: Koos et al.] High-fitness zones in simulation matched a small zone of reality; the best simulated controller dropped from 1294 to 411 mm, with a standard deviation of 425 mm.
3. **Model error grows with policy shift.** [read: Janner et al.]
4. **Noise from the estimator reduces selection's power.** [read: Sastry et al.] Inheritance noise modelled as external noise; at p_i = 0.85 and above the model failed and at 1.0 the estimator had no data.
5. **Hidden state.** [read: Ha and Schmidhuber] Granting the controller the model's hidden states let it manipulate the engine's internals; a cached interaction exposing internal state could do likewise (inference).
6. **Cache absence of rare events.** [calc] An event with p = 0.001 is absent from a 1,000-sample cache 37% of the time; selection that depends on it would see none. Superspreading shows the mean can hide a different answer. [read: Lloyd-Smith et al.]
7. **Coarse variables fixed in advance.** [read: Flack; Kevrekidis et al.] A novelty absent from the coarse variables cannot be selected for or against through them.
8. **Switching artefacts.** [read: Praprotnik et al.; Bay 12 log] A few percent density artefact at the boundary; populations that duplicate or vanish on repeated switching.

### (e) What nobody has reported (in what I opened or found)

- A cache of interaction outcomes with a small probability of full replay, used inside an agent-based or evolutionary simulation, with a measured rate at which stale entries are found.
- A minimum fraction of true evaluations that prevents evolution from exploiting a surrogate, as a general result.
- A test of homogenisation, DEB, IPM or equation-free reduction against a population of evolving multi-unit organisms whose fine structure changes by mutation.
- An automatic detector for a novelty arising at the fine level that was not among the coarse variables (apart from the equation-free authors' statement that closure can be tested).
- A genome-hash phenotype cache reported with hit rates in artificial life.
- Quantified consistency errors on switching individual and aggregate models in traffic or crowd simulation (the RAND abstract states conditions, not magnitudes).
- How Rimworld, Stellaris, X4 or Kenshi abstract off-screen simulation, from developers' own words.
- A worked case of replacing a lens or lever by a measured effective response.

### Can a multi-unit body be replaced by a coarser body whose physical responses are measured from the fine one? Under what conditions, and what is lost?

From the opened sources, a coarse stand-in is supported when all of the following hold (each tied to a mark above):
1. The response of interest varies slowly across the body relative to the unit size (scale separation; HMM, equation-free, the metamaterial paper) [read].
2. The stand-in is measured under loads that cover what it will meet, with a volume or sample large enough that the apparent property has converged, and the bias at small sizes is checked (Kanit et al.) [read].
3. The fine system relaxes fast, so a short run gives the response (healing; strong relaxation in HMM) [read]; when relaxation is weak the averaging used sets the error [read].
4. The coarse variables close; this must be tested during the run (equation-free) [read].
5. Mass and energy bookkeeping is kept at the switch (AdResS, flux coupling) [read].

What is lost, per the sources: the response to loads the sampling did not include; correlations and history (inference for biological bodies, stated in sources only for response that is history-dependent [memory]); function that depends on arrangement at the body's own scale, such as a lens or lever (my analysis, [calc]); spatial dispersion in structured media [read]; rare events not seen in the sample (the (1-p)^B calculation) [calc]; and any novelty not among the coarse variables [read]. The opened sources test none of this on an evolving population.

---

## Could not open (full list)

- Jin 2005 and Jin 2011 surrogate reviews; Jin, Olhofer, Sendhoff 2002 (the 2005 preprint link returned 404; the others are closed access).
- Davis 1993 (R-4252-DARPA), Hillestad and Juncosa report PDF (DTIC "under maintenance", RAND PDF refused by the browser pane), Bigelow and Davis MR-1750, the National Academies chapter (fetch redirected and not completed).
- Oden and Prudhomme 2002 and the 2005 ICES report (certificate rejected).
- Kevrekidis and Samaey 2009 Annual Review; Erban et al. 2006 (download failed); Liu et al. market model; Zou et al. 2012; Coifman et al. 2008 and Nadler et al. 2006; the journal version of E and Engquist (I read the arXiv preprint).
- Geers, Kouznetsova and Brekelmans 2010; Feyel and Chaboche 2000; the FE-squared surrogate papers (summaries only); the Metamaterial 2016 paper.
- Melbourne and Hastings 2008 (summaries only); Ellner and Rees 2006 (skimmed only, kernel derivation not checked); Kooijman and Sousa 2008.
- Any source on Rimworld, Stellaris, X4 or Kenshi simulation; Diamanti and Thue 2019 and the Trinity dissertation (summaries only); Chenney 2001; Osborne and Dickinson.
- Berger and Oliger 1984, Babuska and Rheinboldt 1978; Glasserman's book and importance-sampling references; Gosper's code; Hill 1963.
- Wikipedia's Hashlife page (summary only, and by design not used as a source).
