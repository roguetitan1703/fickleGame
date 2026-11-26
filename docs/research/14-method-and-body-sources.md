# 14. How a simulation like ours is judged, and the body sources file 12 could not open

Web research, 27 Nov 2026. Part 1 covers how individual-based models are designed, chosen between, documented, calibrated and compared. Part 2 goes back to the body sources that file 12 marked as unread or as memory. File 12 and `PROGRAMME.md` sections 2 to 4 are not repeated here.

Marks: **[read: URL]** means I opened the page or PDF (PDFs were turned into text locally). **[snippet: URL]** means the claim comes from search-result text, not the page itself. **[memory]** means I believe it but did not confirm it this session. **[calc]** is my own arithmetic from cited inputs.

---

## LEAD'S DIGEST (findings that could change a decision)

1. Fat = 0.075 × M^1.19 kg is confirmed: Calder 1984, 54 eutherian species, R² 0.97, exponent 1.13 to 1.25, a seasonal average. [read: https://ualberta.scholaris.ca/items/548a34a4-a991-48ec-b3bb-4870f62bdbb8]
2. Same source: fasting endurance is 9.30 × M^0.44 days at basal rate (20 at 6 kg); lower critical temperature is 38 − 22.5 × M^0.25 °C (2.8 °C at 6 kg, as in file 12). [read: same; calc]
3. Seasonal fatteners of our size carry 3 to 4 times that average: badgers go from 10.2 to 19 kg and lose 46% over winter; raccoon dogs differ by 3.5 kg between seasons. [read: https://ibs.bialowieza.pl/publications/1382.pdf; read: https://rcin.org.pl//Content/12084/PDF/BI002_2613_Cz-40-2_Acta-T38-nr12-139-150_o.pdf; calc]
4. Sibly 2013 has no worked examples and almost no defaults. It gives the order upkeep, growth, breeding, storage, with everything going to upkeep below a critical reserve, and treats the animal as dead when reserves run out. [read: https://tethys.pnnl.gov/sites/default/files/publications/Sibly-et-al-2013.pdf]
5. That death rule is wrong for mammals: the final phase of rising protein loss is reversible on refeeding, and rats and dogs died at 40 to 50% loss of body mass. [read: https://beckassets.blob.core.windows.net/product/readingsample/10283091/9783642290558_excerpt_001.pdf]
6. The polar-bear model burns fat and spare lean tissue together in a fixed ratio, never burns structure, and kills at zero storage. Fat holds 88.5 to 94% of storage energy. [read: https://ualberta.scholaris.ca/bitstreams/aadd2cb0-a1c6-4221-826e-fb3baa33cd1f/download]
7. Spare wet lean tissue yields about 4.0 kJ/g, not the 5 to 7 kJ/g from memory in file 12. [calc from Molnár 2009]
8. The lean share of mass lost falls as fat rises: 10.4/(10.4 + fat kg) in humans, a split the bank-vole model uses. Protein supplies 2 to 10% of fasting energy in adapted species and 20 to 40% in others. [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2376748; read: https://ecoevorxiv.org/repository/object/8720/download/16260]
9. Choosing a submodel by patterns: fix the patterns first (three or four may do), include a crude null alternative, reject any alternative that misses a pattern, and start with qualitative pass marks. [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3223804/]
10. Trout: "maximise growth" passed 3 of 6 patterns, "maximise survival" 2, "expected maturity" 6. The deciding patterns needed future starvation risk to depend on current reserves. Ten runs per rule. [read: https://research.fs.usda.gov/download/treesearch/7905.pdf]
11. Trust in new conditions requires behaviour from independently set lower-level parts, not fitted parameters. [read: PMC3223804]
12. TRACE separates checking against patterns used in building (verification) from checking against new patterns (corroboration). [snippet: https://centaur.reading.ac.uk/69465/]
13. Thirty seeds is the low edge: 50 to 100 runs were needed for reliable medians on one benchmark; 5 is "insufficient" and 30 can be too few when outcomes are skewed. Authors favour the interquartile mean with bootstrap intervals. [read: https://arxiv.org/pdf/2108.13264; read: https://arxiv.org/pdf/2304.01315]
14. Fairness needs an equal number of tuning settings per method; tuning by hand is common and worse. [read: arXiv 2304.01315]
15. A sensitivity-method comparison found one-factor-at-a-time most informative first; Sobol' misled on skewed output after 17,000 runs. [read: https://www.jasss.org/19/1/5.html]
16. I found no published 5 to 20 kg mammal model with winter fat and lean bookkeeping; the nearest are a polar bear, a bank vole and a muskox. [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC7790657/]

---

# PART 1. METHOD

## 1. Pattern-oriented modelling (POM)

### 1.1 The founding paper (Grimm et al. 2005, Science)

I read the full text [read: https://fenix.ciencias.ulisboa.pt/downloadFile/844562369089361/Pattern-oriented%20science.pdf].

- **What a pattern is.** The paper defines patterns as "observations of any kind showing nonrandom structure". They "need not be striking": qualitative or "weak" patterns "can be powerful in combination". The analogy is picking out a person in a crowd from sex, rough age, hair colour and size, each of which rules out many people.
- **Why more than one.** A single pattern at one scale is not enough to pin down structure or parameters. Watson and Crick needed Chargaff's base-pairing rule together with X-ray patterns and chemistry.
- **The "Medawar zone".** A model built only to answer the problem is too simple. One built to fit all available data is too complex. Building to multiple patterns at different scales and levels tends to land at an intermediate complexity with the best payoff (Fig. 1).
- **Three uses of patterns:**
  - **Structure.** Ask which variables and processes must exist for the patterns to be able to emerge. Beech forest: one cellular-automaton model reproduced only the mosaic of growth stages and was "too poor in structure". A later model added four height classes for the vertical patterns, and individual big trees because gaps come from single trees blowing down. It then predicted canopy age structure and the spread of very old trees, neither used in building it. Fox rabies: patterns were added one at a time to refine the model, not used to fit a fixed design.
  - **Contrasting theories of behaviour ("strong inference").** State alternative decision rules, pick patterns at individual and higher levels, reject rules that fail, then use more discriminating patterns on the survivors.
    - Fish schools: 11 alternative rules were tested against two patterns, polarisation and nearest-neighbour distance. The two "follow one neighbour" rules failed on polarisation but looked fine on distance alone. The paper's lesson is that "looking at one pattern may not be sufficient to falsify weak theory". The nine averaging rules differed widely yet gave the same school, which is robustness.
    - Trout: weak patterns "together" falsified all but one theory of habitat selection.
    - Herders in Cameroon: only the "friend priority" rule (remembering past agreements) reproduced the observed social network.
    - Stock market: "all investors use 25-year memories" failed to reproduce even price volatility.
  - **Parameters.** Brown bear dispersal: 557 random parameter sets were tested against five patterns used as filters. Ten passed, and the model's global sensitivity fell fourfold. Anasazi model: fitted only to the time series of household numbers, it then reproduced the clustering of settlements in space, an independent prediction.

### 1.2 The 2012 follow-up ("multi-scope")

I read the full text [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3223804/].

- **Definition.** POM is "multi-criteria design, selection and calibration of models of complex systems". A pattern is "anything beyond random variation". Fitting a single pattern invites equifinality: many models fit, for the wrong reasons.
- **Strong and weak patterns.**
  - A strong pattern (cycles, spatial structure) is striking and takes equations or a dataset to describe.
  - A weak pattern is a few words or numbers: the direction of a trend, a population persisting, a seasonal change, more use of one habitat.
  - Multiple weak patterns at different levels can give more structural realism, for less effort, than one strong pattern.
- **Choosing patterns.**
  - Pick patterns that come from the mechanisms that matter for the purpose. The test is: "if the model cannot reproduce these patterns, then you would not trust it."
  - The number must be manageable, "sometimes only three or four". Cover different characteristics (distributions, trends, dispersal distances, response times, ranges of state variables). Rank them by importance.
  - Choosing patterns is itself experimental. The strongest sign that they were the right ones is that the model predicts patterns never used in building it, and the authors note this is rare.
- **Pass marks.** Define them precisely enough to repeat. Do not make them "overly quantitative"; start qualitative (visual trends, or whether means fall inside the observed confidence limits). The paper cites Platt: "proof or disproof comes first".
- **The theory-development cycle for a key process (our brain question):**
  1. Write alternative submodels of varying complexity, including at least one "null model" that seems unrealistically simple (random decisions, a linear rule).
  2. Put each, one at a time, into the full model.
  3. Test each against the full pattern set and reject those that fail any pattern.
  4. Repeat, revising submodels and adding more discriminating patterns, possibly from new experiments, until one reproduces all.
  5. If several survive, add patterns to separate them.
- **Calibration.**
  - Pattern-oriented models typically have 10 to 20 parameters.
  - Each pattern acts as a categorical filter on parameter sets.
  - The decisions involved are many: acceptance criteria, which patterns, in what order, and whether to change structure.
  - Rangeland example: 11,316 of 10⁹ parameter sets passed four general patterns. Adaptive management came out better only with the passing sets, not with random sets.
- **Further examples.**
  - Forest fires: a unified model reproduced three patterns but always gave a slope of −1.5 against observed −1.9 to −1.3. That fourth pattern exposed a missing process: fire spread limited by more than fuel.
  - Lynx: splitting the series by region showed constant cycle length and chaotic amplitude, which pointed to prey switching.
  - "Reverse POM" on four economics models: the best addressed only three of six patterns.
  - Goose foraging (Table 1): four decision submodels were tested against five patterns, including seasonal fat deposition. "Incompletely informed foragers with benefits of group foraging" reproduced all five.
- **Shorebirds.** The highly predictive Stillman and Goss-Custard models reproduce many patterns, but "these patterns have not been comprehensively listed and discussed".
- **Limits the authors state:**
  - Pattern choice can look ad hoc; two teams would pick similar but not identical sets.
  - Calibration involves many experimental choices and can be too costly to compute.
  - A POM model should **not** be trusted for new conditions if its key mechanisms come mainly from fitted parameters. It **can** be trusted if its dynamics emerge from lower-level processes (physiology, adaptive behaviour) parametrised and tested independently.
- **Uptake.** Only 14 papers not by the proponents used the term in their abstract by 2011.

### 1.3 The trout and bird worked examples

- **Trout habitat selection (Railsback and Harvey 2002)** [read: https://research.fs.usda.gov/download/treesearch/7905.pdf]:
  - Three objectives were contrasted against six observed patterns: maximise current growth, maximise current survival, or maximise "expected maturity". Expected maturity is predicted survival of starvation and other risks over a future horizon, times the fraction of breeding size reached.
  - Growth reproduced 3 of 6, survival 2, expected maturity all 6.
  - The two patterns only expected maturity explained were habitat shifts with temperature and with food. Both need future starvation risk to depend on current energy reserves and intake.
  - Minimising the ratio of risk to growth was not even tested, because it gives nonsense when growth is negative.
  - Population survival and biomass over 75 days were highest under expected maturity.
  - The results table reports means and SDs of **10 simulations** per objective.
- **Railsback's lecture slides** [read: https://www.imagwiki.nibib.nih.gov/sites/default/files/Railsback_MSM.pdf]:
  - Six patterns: response to high flow, hierarchical feeding, competitor-induced shift, predator-induced shift, higher velocity at higher temperature, response to reduced food.
  - The working rule picks the habitat with the highest expected probability of surviving predation and starvation over the next 90 days, assuming today's conditions persist, and re-decides daily. Full state-based optimisation was rejected as "impossible to solve" inside an individual-based model.
  - A second behaviour (day versus night feeding) was then added and reproduced further observed patterns.
  - Validation lessons: validate "bottom up", submodels first. "Limit expectations": a model that reproduced all observations would be too complex. A failed validation is a research opportunity.
- **Birds in coffee farms (Railsback and Johnson 2011).** Four foraging theories were tested against about nine patterns. "Nearby patch with highest intake" reproduced all but one. Choosing over a large radius gave unrealistic movement distances. One pattern, bird density falling with distance from trees, was matched by no theory, which pointed to a missing process: roosting in trees. A conference abstract says the marginal value theory produced the opposite of the pattern that birds gather where insects irrupt. [snippet: https://catalog.comses.net/publications/8149; snippet: https://eco.confex.com/eco/2012/webprogram/Paper37605.html]
- **Vultures.** I found no vulture POM example in what I could open.

### 1.4 Criticisms and misuse

- **Ad hoc pattern choice and equifinality.** Acknowledged by the proponents (1.2).
- **No statistics in the filtering.** Categorical filters ignore the model's own randomness. Hartig et al. 2011 place POM and approximate Bayesian computation in one framework: summary statistics, a likelihood approximated from them, and efficient sampling. This makes acceptance statistical rather than pass or fail. [snippet: https://www.pubmed.gov/21679289/]
- **Rarely done explicitly.** Gallagher et al. 2021 report that explicit POM use has not grown while the number of agent-based models has. They attribute this to difficulty finding patterns and to the lack of guidance on comparing simulations with observations. [snippet: https://napier-repository.worktribe.com/output/2773214/from-theory-to-practice-in-patternoriented-modelling-identifying-and-using-empirical-patterns-in-predictive-models]
- **Patterns between models.** Sibly et al. 2013 suggest using "stylized facts" (broad empirical generalisations) to choose between whole energy-budget theories, such as DEB's kappa rule against priority rules. They also note that model-selection statistics "may not be without problems". [read: Sibly 2013]

## 2. Documentation standards: ODD and TRACE

**ODD (2006, revised 2010 and 2020)** [read: https://www.jasss.org/23/2/7.html].

- **The seven elements:**
  1. Purpose and patterns. "Patterns" was added in 2020 so that the evaluation criteria come before the entities chosen because of them.
  2. Entities, state variables and scales.
  3. Process overview and scheduling.
  4. Design concepts. There are 11, including emergence, adaptation, objectives, learning, prediction, sensing and collectives [read]; the others are basic principles, interaction, stochasticity and observation [memory].
  5. Initialisation.
  6. Input data.
  7. Submodels.
- **Use.** ODD was updated in 2010 after more than 50 uses. By November 2019 the 2006 and 2010 papers had 2,258 and 1,783 Google Scholar citations.
- **What goes wrong:**
  - Early descriptions were incomplete, so models could not be re-implemented.
  - Users found "state variables" and the design concepts hard to understand.
  - Modellers describe the model in their head, or its story, rather than what the program does. The motto offered is "Describe what the program does, not what you think the model does".
  - Some descriptions explain what but never why. The 2020 revision asks for the basis of every parameter and recommends testing each submodel on its own.
  - Descriptions are long (5 to 10 pages, 30 to 40 for complex models), so they end up in supplements that are "not necessarily reviewed or read".
  - There was no standard way to describe a new version of an existing model.
  - Until 2020 there was no place for the patterns.
- **Extensions.** ODD+D adds human decision making. ODD+2D documents how data were used.

**TRACE** (Schmolke et al. 2010; Grimm et al. 2014) is a standard format for planning and recording the whole modelling cycle [read: ODD 2020 paper]. Its evaluation elements [snippet: https://centaur.reading.ac.uk/69465/; snippet: https://i2insights.org/2016/10/06/trust-in-model/] are:
- data evaluation;
- conceptual model evaluation;
- implementation verification;
- model output verification (against the data and patterns used in design and calibration);
- model analysis (sensitivity to parameters and to how processes are written);
- model output corroboration (against new data and patterns not used before).

Schmolke et al. found that good modelling practice is "long known but often ignored" [snippet: https://pubs.usgs.gov/publication/70003621]. Example TRACE documents exist for a trout model and the porpoise model DEPONS [read: ODD 2020 paper].

## 3. Calibration, sensitivity and replicate runs

- **Pattern filtering and Bayesian fitting.** Thiele, Kurth and Grimm 2014 [read: https://www.jasss.org/17/3/11.html] give a worked guide.
  - **Two styles of calibration:** best fit, which collapses all criteria into one number, and categorical, the POM style.
  - **Samplers:** full factorial grids, Latin hypercube sampling, optimisers, and approximate Bayesian computation (rejection, with or without a regression correction, and coupled with MCMC).
  - **Worked example:** rejection sampling on 30,000 Latin hypercube samples with 30% tolerance. Regression correction narrowed the posteriors and revealed a correlation between two parameters (ρ 0.66). ABC-MCMC took about 40,000 runs.
  - **Replicates:** they ran 10 per parameter set but advise choosing the number by watching the coefficient of variation settle as replicates are added.
  - **How often it is done:** a survey of 2009 to 2010 papers found parameter fitting in 14% (JASSS) and 37% (Ecological Modelling), and systematic sensitivity analysis in only 12% and 24%.
- **Sensitivity method.**
  - Thiele et al. distinguish screening (Morris elementary effects, μ* and σ), local one-at-a-time analysis (results depend on the base values chosen), and global methods [read].
  - ten Broeke et al. 2016 [read: https://www.jasss.org/19/1/5.html] compared three methods: extended one-factor-at-a-time, regression-based variance splitting, and Sobol' decomposition. None gives a complete picture.
    - They recommend one-factor-at-a-time first, because it shows tipping points and which mechanism a parameter acts through.
    - Regression fits poorly for agent models. Even so, 1,000 settings × 5 replicates gave usable first-order indices.
    - Sobol' variance is inflated by outliers and skew. Even with 17,000 runs some intervals included negative values.
- **How many runs.** Lee et al. 2015 [read: https://www.jasss.org/18/4/4.html]:
  - Published agent-model sample sizes are "too low, conveniently selected (sample sizes of 100 or less are common), or exorbitantly high".
  - Lorscheid et al. 2012 choose the run count as the point where the coefficient of variation stops changing by more than a set amount E. Worked example: CVs of 0.42, 0.28, 0.21, 0.21, 0.21 at n = 10, 500, 1,000, 5,000, 10,000 give n = 1,000.
  - Lee et al. warn that the CV method misbehaves for outcomes near zero, and propose tracking when the variance itself stabilises. For a Gaussian outcome that took roughly 400 runs.
- **Pre-registration.** The closest practice is in statistics. Siepe et al. 2024 adapt the ADEMP plan (Morris, White and Crowther 2019) into a template for preregistering simulation studies.
  - Their review found many papers omit any justification of the number of repetitions and of Monte Carlo uncertainty.
  - A 2026 preprint argues preregistration helps late-stage studies of mature methods more than early ones.
  - The main difficulty: because simulated data can always be regenerated, the date of a preregistration is hard to verify, so timestamping (OSF, Zenodo) is suggested.
  - [snippet: https://www.overleaf.com/latex/templates/ademp-prereg-simulation-study-template/dkhtxjtmpbfj; snippet: https://www.uni-marburg.de/en/fb04/team-heck/news/news/new-preprint-why-when-and-how-to-or-not-to-preregister-a-simulation-study]
  - I found no preregistered agent-based ecology study.

## 4. Comparing architectures fairly: lessons from reinforcement learning

- **Henderson et al. 2018** [read: https://arxiv.org/pdf/1709.06560]:
  - Ten runs of one setting, split into two groups of five seeds, gave learning curves from statistically different distributions (t = −9.09, p = 0.0016).
  - Papers often report the best few runs, or fewer than five.
  - Results changed with network architecture, reward scaling and codebase: the same method in different codebases differed.
  - The authors give no fixed number of runs and suggest power analysis and bootstrapping instead.
  - The "most important step" is to report all hyperparameters, implementation details, set-up and evaluation method, for baselines as well.
- **Agarwal et al. 2021** [read: https://arxiv.org/pdf/2108.13264]:
  - 3 to 10 runs are typical. "Folk wisdom" says 20 to 30 are enough. On Atari 100k, reliable 95% intervals on medians needed 50 to 100 runs.
  - Sample medians are biased with few runs.
  - Recommendations: interval estimates by stratified bootstrap, and performance profiles (the fraction of runs above each score, which is robust to outlier runs).
  - The interquartile mean (drop the top and bottom 25% of runs, average the rest) needs fewer runs than the median for the same uncertainty.
  - Probability of improvement is suggested as a further measure.
  - Fixed seeds did not give repeatable runs on GPUs. This does not apply to our deterministic core, where a seed is a true replicate [calc from CLAUDE.md].
- **Patterson et al. 2023/2024** [read: https://arxiv.org/pdf/2304.01315]:
  - **Runs and intervals:**
    - Report spread (standard deviation or tolerance intervals) separately from confidence in the mean. Do not report standard errors.
    - "In almost all cases 5 runs is insufficient", and "even 30 runs can be insufficient" for skewed outcomes.
  - **Tuning:**
    - Tuning on the same runs that are reported causes maximisation bias. The standard two-stage method (sweep, then re-run the winner with fresh seeds) is better than "tuning by hand" but still overconfident. A bootstrapped two-stage version gives the spread of tuned performance.
    - "At a minimum, you should ensure all algorithms have the same number of hyperparameter settings that are tested" (their example: 6 each). With an automatic optimiser, give each method the same iterations, steps and seeds.
    - Default settings "are not necessarily appropriate and certainly not always fair".
  - **Fairness of design:**
    - Experiment length can reorder rankings.
    - Where capacity cannot be matched, vary it for one method and report how results change, or knowingly handicap your own method to get a lower bound.
    - Paired comparisons on shared seeds are more powerful than non-overlapping intervals.

---

# PART 2. BODY SOURCES

## 5. Sibly et al. 2013, read in full

[read: https://tethys.pnnl.gov/sites/default/files/publications/Sibly-et-al-2013.pdf]

**The scheme**
- The animal forages as needed for upkeep, growth and breeding.
- With enough intake, energy goes in priority order to upkeep, growth, breeding, then storage "until its energy stores reach an optimal level".
- In a shortfall the same priorities hold "until reserves fall to a critical threshold below which all are allocated to maintenance".
- Ingestion and allocation rates depend on body mass and temperature.

**Equations**
- Metabolic rate B = B₀ M^c e^(−E/kT), with c near 3/4 and E about 0.65 eV. For animals with a steady body temperature the temperature term folds into B₀.
- Intake follows a Holling type II curve: IGmax × food/(food + k).
- Growth: dm/dt = b(m∞^(1/3) m^(2/3) − m), the von Bertalanffy form.
- Background mortality ∝ M^(−1/4) e^(−E/kT).

**Values given**
- Field rate is about 3 × basal rate.
- Greylag geese swim at 2.2 × basal rate, walk at 1.7 × and fly at 10 ×.
- Assimilation efficiency averages 50 to 60%: over 80% for flesh and seeds, 40 to 70% for young plants. Hendriks gives about 20% for detritivores, 40% for herbivores and 80% for granivores and carnivores.
- Fat holds 39.3 kJ/g against 17.6 for carbohydrate. Making and storing 1 g of fat costs about 54 kJ in total.
- Pre-migration stores reach 25 to 50% of body mass.
- Fat = 75 × M^1.19 g (M in kg), credited to Lindstedt and Schaeffer 2002, Table 3.
- Wet flesh holds about 7 kJ/g, plus about 6 kJ/g to make it after birth.

**Death**
- "The animal may be considered dead when the reserves are exhausted. After this point, muscle protein is consumed, but it is unlikely the animal could then recover if fed."
- A finer option they mention is Persson et al. 1998: split mass into irreversible (bone, organs) and reversible (fat, muscle, gonads), and cap the ratio of the two.

**What it lacks**
- No worked examples.
- No allometric constants beyond pointers to Peters 1983 appendices.
- No heat, water or gut terms.
- The authors list "what happens when food supplies are suboptimal" as a main gap.

## 6. Fat and fasting endurance against body mass

Lindstedt and Boyce 1985, read in full [read: https://ualberta.scholaris.ca/items/548a34a4-a991-48ec-b3bb-4870f62bdbb8].

**The equations**
- Calder (1984) refitted Pitts and Bullard's 1968 data for eutherian land mammals only: **fat mass Mf = 0.075 × Mb^1.19** (kg), R² 0.97, N 54, exponent interval 1.13 to 1.25. The sample was "seasonally heterogeneous".
- Stored energy: E = 2,948 × Mb^1.19 kJ, at 39.3 kJ/g.
- Basal rate: 317 × Mb^0.75 kJ/d.
- **Fasting endurance at basal rate: t = 9.30 × Mb^0.44 days.**
- With cold, from Wunder's model: t = 2,948 M^1.19 / [317 M^0.75 + (Et + |Et|)/2], where Et = 16 M^0.5 × (38 − 22.5 M^0.25 − Ta) kJ/d.

**Their claims**
- Structural proteins are "a final 'desperation' energy source".
- Elephants can go about 200 times longer between refuelling than mice.
- In the cold, doubling body size raises endurance about 60% in small mammals.
- Within a species they predict a steeper slope, because fat is the most variable part of body mass.

**Worked at our sizes [calc]:**

| Mass | Average fat (Calder) | Days at basal rate | Lower critical temp. 38 − 22.5 M^0.25 | Cold cost per °C, 16 M^0.5 |
|---|---|---|---|---|
| 6 kg | 0.63 kg (10.5%) | 20.5 | 2.8 °C | 39 kJ/d |
| 8.5 kg (raccoon dog, autumn) | 0.96 kg | 23.8 | −0.4 °C | 47 kJ/d |
| 19 kg (badger, autumn) | 2.49 kg | 34.0 | −9.0 °C | 70 kJ/d |

**What I could not open**
- **Millar and Hickling 1990.** Later papers cite it only for the general hypothesis [snippet: https://www.duo.uio.no/bitstream/10852/11585/1/Ergon.AmNat.2004.pdf]. I recall that it questioned the exponent, but I am not sure [memory].
- **Calder 1984** (book) was not opened, but its equation is quoted exactly above.

## 7. Structure, storage and death by starvation

**Molnár et al. 2009** [read: https://ualberta.scholaris.ca/bitstreams/aadd2cb0-a1c6-4221-826e-fb3baa33cd1f/download]

- **Two compartments.** "Structure" (bone, brain, lungs and some retained muscle) "cannot be utilized for energy even under extreme starvation". "Storage" is spare fat and protein plus the water and ash that go with them.
- **Fixed composition.** Both compartments have fixed composition ("strong homeostasis"), so structure changes only with growth.
- **Equations:**
  - M = M_STR + M_STO.
  - M_STR = ρ_STR·k·L³, with the product fitted as 14.94 kg m⁻³ from two starved bears.
  - Storage = fat + spare lean, where spare lean is protein, ash and water.
  - Lean is 73.4% water; dry lean is 83.5% protein (values from black and brown bears).
  - Energy densities: fat 39.3, protein 18.0 MJ/kg.
  - A class parameter gives the share of storage energy held in fat: cubs 0.899, yearlings 0.941, adult females 0.943, subadult males 0.935, adult males 0.885.
- **Results:**
  - Storage energy: adult females E = 26.14 M − 390.53 L³ MJ; adult males E = 19.50 M − 291.33 L³. Read as energy per kg of storage, that is 26.1 MJ/kg for females and 19.5 for males [calc].
  - Starved means E = 0, that is M = 14.94 L³.
  - Upkeep is charged on lean mass only (fat's upkeep taken as negligible): dE/dt = −m(M − M_fat).
  - Fasting adult males gave m = 0.050 to 0.175, mean 0.089 MJ per kg lean per day, on average 107% of Kleiber.
  - Body mass ranged from 114 to 366% of structural mass in females.
- **Energy per gram of spare lean tissue = 18.0 × 0.266 × 0.835 = 4.0 kJ/g wet** [calc].

**Molnár et al. 2010** [read: https://ualberta.scholaris.ca/items/37a4447f-fcb2-4342-bbe7-5981d352cc62]

- **The starvation equation:** dE/dt = −m·LBM − (aM^b + cM^d·v). In it:
  - m = 0.089 MJ kg⁻¹ d⁻¹;
  - storage energy density 19.50 MJ/kg, with 43.9% of storage mass as fat (adult males);
  - movement constants a = 0, c = 0.0214 MJ/km, d = 0.684.
- **Time to death.** Integrate until E(T) = 0. For resting bears, energy per kg lean mass alone sets time to death, and the curve is nonlinear.
- **Predicted mortality.** Adult males in western Hudson Bay starving during the fast: 3% at rest and 6% moving 2 km/d over 120 days; 28% and 48% over 180 days.
- **Caveats the authors give.** These estimates are "conservative because death may happen sooner if the strong homeostasis assumption is violated near death". Adult males cannot fast as long as females because more of their storage is lean.

**Penk et al. 2023** [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10281502/] split storage into adipose and spare muscle using data from 31 dissected bears.
- The share of storage that is muscle falls as condition improves, so the fixed ratio is an approximation.
- Adipose tissue was 45 to 75% lipid and muscle 0.3 to 6.8% lipid.
- Muscle energy content varied 262% between the low and high composition bounds.

**General mammal starvation** [read: Lignot and Le Maho, chapter 2 of McCue (ed.) 2012, https://beckassets.blob.core.windows.net/product/readingsample/10283091/9783642290558_excerpt_001.pdf]

- **Phase I** lasts hours to days; protein loss falls.
- **Phase II** is fat-fuelled with "protein sparing". It lasts days in rats and months in fat geese, penguin chicks, bears and seals, depending on initial fat.
- **Phase III** is a rise in protein breakdown. It is "always a very brief phase, since the high daily protein losses quickly lead to the individual's death". Yet "the third phase of fasting is reversible": refed rats regain muscle before fat.
- **Protein's share of energy:** 2 to 10% in fasting-adapted wild species; 20 to 40% in non-adapted species; 7 to 17% in early human and dog studies; up to 50% in the "premortal rise".
- **When death comes:** rats and dogs died after losing 40 to 50% of body weight. Morgulis divided a fatal fast into four stages of about one-eighth of body weight each. In obese humans and rats, a lethal cumulative protein loss arrives "long before the exhaustion of fat stores".
- **Secondary figures:** a later chapter of the same book is quoted as saying a 30 to 50% loss of protein kills mammals and birds, and body mass can fall up to 60% [snippet: search summary citing McCue 2012, https://www.springer.com/de/book/9783642290558].

**How the lean share is set in other models**
- The Forbes rule (human data) makes the lean share of a weight change ΔFFM/ΔBW = 10.4/(10.4 + fat mass in kg) [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2376748].
- The bank-vole model sets the share of adipose and lean mobilised by current body condition "guided by Forbes' theory", using rat data [read: https://ecoevorxiv.org/repository/object/8720/download/16260].

**Where these sources disagree**
- Sibly: death at reserve exhaustion.
- Molnár: death at zero storage, where storage includes spare lean burned alongside fat.
- Physiology: lean loss rises late but is reversible, and death comes after a large share of protein is gone.
- DEB-IBM (file 12): death below 40% of maximum mass.

## 8. Water

- I could not open Nagy and Peterson 1988. One secondary source quotes an exponent of 0.795 for herbivorous eutherians (n = 7); a coefficient quoted elsewhere was garbled, so I give none. Another notes the dataset leans towards small herbivores. Desert eutherians had water-economy indices about 55% of non-desert ones. [snippet: search summaries of citing papers]
- **Lethal water loss.** A lecture citing Adolph puts it at about 18% of initial body weight, from animal experiments [snippet: https://core.ac.uk/download/75906319.pdf].
- **Days without water by body size.** I found no table.

## 9. Seasonal fattening and moult

- **Raccoon dog, Finland** (1,515 carcasses, 1986 to 1990) [read: Kauhala 1993]:
  - Adults were heaviest in October and November and lightest March to June. Males are fattest in October, females in November, and juveniles a month later because they grow first.
  - Inner fat in May was 25% of the late-autumn value.
  - Mean weight difference between seasons was 3.5 kg; maximum measured fat in late autumn was 2.6 kg.
  - Non-pregnant females weighed 4.4 to 5.8 kg in March, varying by year.
  - Southeastern Russia: 4 to 6 kg in summer and 6 to 10 kg in winter.
  - Spring weather and vole numbers explained most year-to-year variation in fat.
  - Another paper quotes Kauhala as saying they roughly double their weight between June and November [snippet: Kauhala 1995, https://bioone.org/journals/wildlife-biology/volume-1/issue-1/wlb.1995.004/Population-ecology-of-the-raccoon-dog-in-Finland/10.2981/wlb.1995.004.full].
  - **Rate [calc]:** about 3.5 kg over roughly July to October (about 120 days) is about 29 g/d. At 54 kJ per g of fat stored and assuming adipose is about 85% lipid, laying it down costs about 1.3 MJ/d, roughly one basal day for a 6 kg body.
  - **Endurance [calc]:** 2.6 kg of fat at 39.3 kJ/g is about 68 days of basal rate at 8 kg.
- **Badger, Białowieża** [read: https://ibs.bialowieza.pl/publications/1382.pdf]:
  - Adults weighed 10.2 kg in spring (SD 0.9, n 14) and 19 kg in late autumn, then lost about 9 kg (46%) over winter.
  - They were active on 100% of days from April to October, 47% in November, and largely inactive in December and January.
  - Across 15 Palaearctic sites, the seasonal gain ran from 25 to 27% in western Europe to 117% in northeast European Russia. The colder the January, the larger the gain and the longer the winter sleep. North of 60° N badgers are active six months and "had to double their weight".
  - **[calc]:** 8.8 kg over about 180 days is about 50 g/d. If the 9 kg winter loss were all adipose (33.5 kJ/g), it would cover about 2.0 MJ/d over 150 days, close to the basal rate of 2.2 MJ/d at 15 kg.
- **Arctic fox** [read: Prestrud 1991, https://pubs.aina.ucalgary.ca/arctic/Arctic44-2-132.pdf]:
  - Body mass is 3 to 4 kg.
  - Winter fur depth rises up to about 200% at some body sites.
  - Lower critical temperature in winter fur is "well below −40 °C"; one fox held at −80 °C for an hour kept its rectal temperature.
  - Basal rate in winter did not differ on average from summer but varied more.
  - Fat is about 20% in November and December and about 6% in June and July (Prestrud and Nilssen 1992) [snippet: https://core.ac.uk/download/249947582.pdf].
- **Snowshoe hare moult** [read: Zimova et al. 2014, https://umt.edu/coop-unit/documents/mitchell_publications/Proc%20%20R%20%20Soc%20%20B-2014-Zimova-.pdf]:
  - Spring and autumn moults each last "about 40 days".
  - Onset is "presumably initiated by photoperiod" and largely fixed within a site; the same hare differed by 0 to 10 days between two autumns.
  - Snow cover shifted spring completion by only about 3 days and temperature by about 1 day.
  - Sites 330 km apart differed by 1 to 2 weeks in autumn onset.
- **Marmots.** Juvenile yellow-bellied marmots grew 24 to 33 g/d, or 21 to 49 g/d with extra food, and all stopped gaining about two weeks before hibernation even with food available [snippet: https://bioone.org/journals/journal-of-mammalogy/volume-84/issue-3/BRG-106/EFFECT-OF-FOOD-SUPPLEMENTATION-ON-JUVENILE-GROWTH-AND-SURVIVAL-IN/10.1644/BRG-106.full]. I found no adult rate.

## 10. Published models with full energy bookkeeping to check against

| Model | Body state | Death rule | Calibration | Mark |
|---|---|---|---|---|
| Polar bear fasting (Molnár 2009, 2010) | Structure from length; storage = fat + spare lean, fixed ratio | Storage energy reaches 0 | Starved bears, dilution data | read |
| Pattern-Informed Energetics, bank vole (Gallagher et al.) | Adipose and lean mass; split of tissue lost or gained by Forbes' theory | Daily starvation chance from storage level, calibrated curve | 12 parameters; ABC against 16 patterns; 30 best sets checked against 11 more patterns; 500 repetitions for scenarios; 30-minute steps; order of costs: basal, travel, breeding, lean growth | read |
| Muskox DEB-IBM (Desforges et al. 2021) | DEB reserve, structure and breeding buffer; body temperature corrects rates | Logistic chance of death on scaled reserve density | Earlier DEB calibration | read: https://pmc.ncbi.nlm.nih.gov/articles/PMC7790657/ |
| Little brown bat hibernation (Boyles and Brack 2009) | Body and fat mass per individual | Fat exhausted | Not seen | snippet: https://bioone.org/journals/Journal-of-Mammalogy/volume-90/issue-1/08-MAMM-A-205.1/Modeling-Survival-Rates-of-Hibernating-Mammals-with-Individual-Based-Models/10.1644/08-MAMM-A-205.1.full |
| ALMaSS roe deer (Jepsen and Topping 2004) | A condition threshold for nursing appears; no energy budget seen | Not seen | Not seen | snippet: https://projects.au.dk/fileadmin/dmu.dk/en/animalsplants/almass/species/roedeermodeldescription.pdf |
| ALMaSS hare | Foraging sets intake, growth and survival of young | Not seen | Not seen | read (mentioned in Sibly 2013) |

**Muskox detail.** All muskoxen ran an energy deficit from October. Heterothermy conserved mass and reserves, and its benefit depended on whether feeding rate also falls with body temperature [read]. The companion paper reports 20 to 30% higher survival [snippet: search summary].

I found no individual-based model of a raccoon dog, badger, red fox, wild boar, beaver or hare through winter with fat and lean bookkeeping that I could check equations against.

---

## Could not open

- Grimm et al. 2006 and 2010 ODD papers (covered through the 2020 update).
- Grimm et al. 2014 TRACE; Schmolke et al. 2010 (abstracts and summaries only).
- Railsback and Grimm textbook chapters.
- Gallagher et al. 2021 Biological Reviews (Wiley and Napier blocked).
- Hartig et al. 2011 (Wiley blocked; abstract only).
- Wiegand et al. 2003 and 2004 (used through Grimm 2005).
- Lorscheid et al. 2012 (used through Lee 2015).
- Railsback and Johnson 2011 (abstracts only).
- Any vulture POM paper (not found).
- Millar and Hickling 1990; Calder 1984 (book); Lindstedt and Schaeffer 2002.
- McCue 2010 review; Cherel et al. 1992.
- Nagy and Peterson 1988.
- Prestrud and Nilssen 1992; Kauhala 1995 full text.
- Mills et al. 2013 hare moult; adult marmot fattening series.
- Hobbs 1989; the companion muskox survival paper; Boyles and Brack 2009 full text.
