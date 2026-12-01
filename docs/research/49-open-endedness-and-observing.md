# 49. What keeps an evolving, learning population producing new things, survival as the only pressure, and how new habits and instincts have been detected (2 Dec 2026)

Web reading only. Findings, not recommendations and not a design. Files 07 (Part 3 and endings), 05
(summary) and 08 (2.4, table b) were read first; this note does not repeat them. It adds what they
did not have: the actual numbers of the conditions papers, what has passed Bedau's test, why
arms races cycle, what in-world survival-only worlds showed, how culture persists, and which
measures separated inborn from learned and old from new.

**Marks.** [read: URL] means I opened the page or file and it says so. [snippet: URL] means I saw it
only in a search summary. [memory] means recalled, not checked this session. Where a PDF would not
render in the fetch tool I saved it and extracted the text with pdftotext; those count as [read].
Europe PMC full text counts as [read].

**Could not open:**
- The original Soros and Stanley 2014 Chromaria paper (eplex link redirects to a dead host; the Santa Fe
  copy refused the connection). The four conditions below come from search summaries and the 2016
  follow-up, not the paper itself.
- Taylor 2019 (Artificial Life) in full; I read the arXiv v4 abstract page and the HTML of the
  earlier version, which is the same argument.
- Banzhaf et al. 2016 beyond its abstract (the requirements and guidelines themselves are not in what I read).
- Brant and Stanley 2017 beyond abstract-level summaries (no numbers).
- Lehman and Stanley 2010 beyond the abstract.
- Channon 2019, 2003 and 2001 beyond abstracts (Keele PDF returned 403).
- The Bibites: no paper exists that I could find; only player comments and a wiki.
- Nolfi and Parisi 1996, Laland and Williams 1997, Odling-Smee's book, Henrich 2004 text, Dawkins and
  Krebs 1979 itself (the last is quoted inside a paper I did read).
- Nature's page for Lenski 2003 (login redirect); I read a Princeton-hosted copy of the paper.
- PubMed Central pages (bot check); Europe PMC copies worked.
- JaxLife and the 2025 ecology paper: read, but the 2025 paper only to character 100,000 of 129,127 plus the appendix
  ablations; the middle and end of the main text I did not see.

---

## Part 1. Conditions for open-ended evolution

### 1.1 Soros and Stanley 2014 and the 2016 follow-up (Chromaria)

**The four conditions.** I could not open the 2014 paper. Search summaries give: (1) individuals
must meet a nontrivial minimal criterion (MC) before they can reproduce; (2) the evolution of new
individuals should create novel opportunities for satisfying the MC; (3) individuals decide
for themselves how they interact with the world; (4) the potential complexity of the phenotype is
not limited by its representation [snippet: https://stars.library.ucf.edu/scopus2010/9117 and a
2024 summary surfaced in the same search]. The O'Reilly essay (1.3) lists the same four
[read: https://www.oreilly.com/radar/open-endedness-the-last-grand-challenge-youve-never-heard-of/].
The 2014 abstract says Chromaria "stagnates when one of the four conditions is not met" [snippet:
same stars page]. I have no numbers from the 2014 ablations; I could not read them.

**What Chromaria is** [read: https://www.uvm.edu/neurobotics/pubs/pdf/2016_SorosCheneyStanley_HowTheStrictnessOfTheMinimalCriterionImpactsOpenEndedEvolution_ALIFE.pdf].
A Chromarian's body is a small picture of RGB pixels. It has 100 colour sensors, an 8-slice compass
and an evolved network with four outputs (turn left, turn right, speed, "plant myself"). The world
has a coloured ground. To reproduce, a Chromarian must walk away from its birth spot and plant
itself where its body colours match the ground colours above a threshold; planting in the first 25
ticks is void. If it fails it is removed and has no children. If it succeeds, it freezes where it
is (becoming part of the ground) and is given an offspring. There is no competition: everyone who
meets the bar is guaranteed an offspring, queued so that every parent in the queue reproduces before a newcomer.
So here, "survival" is a bar, not a ranking.

**The 2016 experiment (the numbers).** 350,000 reproductions per run, each run 5 to 7 days of wall
clock. 50 runs total, from the same seed, varying only the colour-match threshold: 20 runs at 87.5%
(the 2014 setting), 10 at a strict 95%, 10 at a forgiving 75%, and 10 controls with no criterion at
all (every individual gets an offspring whatever it does).
- Strict (95%): few disjoint colour clusters (1.34) and only 51 of 216 colour bins ever filled. The
  world stays near the starting magenta and blue. The authors call this "genetic homogeneity" and "an
  effective equilibrium".
- Moderate (87.5%): 2.24 clusters, 178.5 of 216 bins filled.
- Forgiving (75%): 8.59 clusters, all 216 bins filled.
- No criterion: all bins filled and 12.16 clusters, but planting success falls to zero: nobody even asks to plant,
  and "the world nevertheless actually eventually stops changing entirely". Under any criterion,
  planting success rises over the run and roughly doubles.
- Their own summary: too strict gives stagnation by slowness; none gives chaos and "degenerate
  behaviours"; between is where steady divergence with a rising skill happened. They say strictness
  acts like selection pressure in a normal evolutionary algorithm: the stricter, the more convergent.
- Limits stated: one world design, one behaviour (plant in the right place), measures are
  colour-space coverage not behavioural novelty; they chose not to use Bedau's activity statistics
  because the control runs have no genotypic advantage to measure. They say the idea "may" generalise
  to other worlds; it was not shown.

**What it does NOT show.** It does not show endless novelty: 350,000 reproductions in a 216-bin
colour space is a finite space that the moderate runs nearly filled (178.5 of 216). It does not
test a world where the bar is moved by other creatures; the bar there is fixed by the ground.

### 1.2 Taylor 2016 to 2019, and Banzhaf et al. 2016

- **Taylor** separates three kinds. *Exploratory*: new combinations inside the current model (new allele mixes, a
  differently proportioned limb). *Expansive*: needs a model change but uses concepts already present (a
  new metabolite, a species filling a new niche, legs in a system that only had snake-like movement).
  *Transformational*: a new concept (flight, vision, new levels of individuality) [read:
  https://arxiv.org/html/1806.01883v4]. His formal account of generation, evaluation and reproduction with
  variation "relate[s] to exploratory open-endedness only" [read: https://arxiv.org/abs/1806.01883].
  For the other two he lists, tentatively: components with properties in several domains (mechanical,
  chemical, electrical), bridges between domains so that a part chosen for one use gains another
  (exaptation), and compositions that are non-additive (arrangement creates a function that no part
  has alone) [read: the v4 HTML]. His limits: tentative, weak on drift and neutral networks, behaviour
  under-developed, and most computational systems have single-property parts and poor environments [read].
  *Not shown*: no simulation here; the paper is a framework.
- **Banzhaf et al. 2016** split novelty into variation, innovation and emergence and offer a
  meta-model for levels of structure [read: https://www-users.york.ac.uk/~ss44/bib/ss/nonstd/tbs16.htm,
  abstract only].
- **The 2019 editorial** to the two special issues adds two things I read [read: Artificial Life 25(2),
  "An Overview of Open-Ended Evolution", saved from https://arxiv.org/pdf/1909.04430]. (i) Hintze built a
  tiny system that produces an ongoing stream of new entities, but they are "statistically very much
  the same": the newness "is neither geometric, nor dynamic, nor functional". The editors use it to argue
  that counting new things is not enough; one needs a definition of which new things are interesting.
  (ii) "Indefinitely scalable complexity has become a hallmark of OEE systems, essentially considered a
  necessary condition": the complexity a region of world can hold should grow in proportion to the space-time volume of the world.
  The editors also state the measuring trap: statistics can be gathered only for kinds of entity named
  in advance; Bedau et al.'s patent study avoids it with a learning algorithm that finds the structure
  after the fact [read, same].

### 1.3 Stanley, Lehman and Soros 2017 essay

[read: https://www.oreilly.com/radar/open-endedness-the-last-grand-challenge-youve-never-heard-of/]
The essay defines open-endedness as indefinite production of novelty and complexity. It names Tierra,
Avida, Polyworld, Geb and others as having shown "limited" open-ended dynamics. It says algorithms usually
explore a fixed space and do not create new problems "as trees did for giraffes". It states that no
consensus on measuring exists and that interestingness is partly subjective. It describes novelty search,
quality diversity and coevolution as steps, and describes minimal criterion coevolution (MCC) with mazes
and solvers. *Does not show*: no new experiments; it is a position piece.

### 1.4 Minimal criterion novelty search and minimal criterion coevolution

- **Lehman and Stanley 2010.** Adds a minimal criterion to novelty search so that novelty is only
  rewarded among those who pass the bar. In two maze experiments it found solutions more consistently
  than raw novelty search and than fitness-based search; a later review says choosing the criterion needs
  domain knowledge and restricts the space [snippet: https://stars.library.ucf.edu/scopus2010/1038 and
  search summary]. I have no run counts.
- **Brant and Stanley 2017.** Two populations, mazes and navigator networks. A maze may reproduce only if at
  least one navigator solves it; a navigator may reproduce only if it solves at least one maze. Reported
  result: a broad range of maze shapes and routes in a single run, and the mazes grow more complex while the
  networks keep adapting, with no behaviour descriptor or novelty archive needed [snippet:
  https://stars.library.ucf.edu/scopus2015/7496]. A 2020 follow-up on diversity preservation "through
  resource limitation" exists [snippet, same search]; I did not open it. No numbers read.
  *Not shown*: it is a maze world with a designed pairing; there is no ecology, no energy, no learning in life.

### 1.5 Bedau's activity statistics and what has passed

- **The test (1998, read in 07).** Three statistics (diversity, new activity, mean cumulative activity)
  put long-run dynamics into classes. Echo, an adaptively neutral "shadow" of Echo, and the Phanerozoic
  fossil record were the three data sets; only the fossil record showed unbounded growth in adaptive
  activity [snippet: https://people.reed.edu/~mab/papers/alife6.pdf, and the 07 note]. A later critique
  says Bedau applied the statistics to Tierra, Echo and Evita and none showed the top class
  [snippet: https://ar5iv.labs.arxiv.org/html/nlin/0004026]. Sources disagree on the number of classes.
- **Geb (Channon 2001, 2003).** Channon reports Geb as the first autonomous artificial system to show unbounded
  activity; the first normalisation was criticised, and the 2003 paper repairs it with
  "component-normalised" statistics, counting production rules (alleles) as the components, not whole
  genotypes [snippet: https://gpbib.cs.ucl.ac.uk/gp-html/Channon_2001_PAT.html; search summary of the
  Birmingham record]. Geb is a world of creatures, each driven by an evolved neural network, with no
  fitness function; selection is by what other creatures do [snippet; the editorial in 1.2 calls it
  "coevolutionary feedback arising via biotic selection rather than abiotic fitness functions", read].
- **Geb 2019 scaling result.** Scaling world length (which bounds population size) alone, or the
  maximum neurons per creature alone, gives a ceiling on maximum individual complexity. Scaling both together gave no
  ceiling in the range tested, over "years of runtime and billions of reproductions per run", and the
  maximum individual complexity grows only logarithmically with the lower of the two limits [snippet:
  https://eprints.keele.ac.uk/5900/; confirmed in the editorial, read]. I could not read run counts.
  *What it does not show*: logarithmic growth is slow; the editors themselves ask how to improve on it.
  It shows growth of the largest network, not new habits or instincts a watcher would name.
- **Hintze's warning and the Chromaria authors' choice** (1.1, 1.2) show the same thing from two sides:
  a passing activity score and a "new thing" a person cares about are different questions.

### 1.6 POET and Enhanced POET (numbers)

[read: https://arxiv.org/pdf/2003.08536] A set of environment-and-agent pairs. A new environment enters only if it is
neither too easy nor too hard for all agents made so far (the minimal criterion), and a measure called ANNECS counts
environments created and later solved. New environments are tried every 150 iterations; transfers between
pairs are tried every 25. Results in the paper: 15 target environments sampled from early, middle and late
stages of 5 runs; direct optimisation (ES and PPO) and a hand-made "ground interpolation" curriculum solved
early ones but "significantly underperform[ed]" on middle and late ones (p < 0.01). In the ANNECS plot
(median of 5 runs) original POET "gradually lose[s] steam and plateau[s] after around 20,000 iterations";
Enhanced POET "maintain[s] momentum", though the authors say its growth slows after about 30,000 iterations
because challenges become harder to solve, not because the space is exhausted, and they expect a flatline
eventually in a space as simple as one walker on obstacle courses. The original POET paper's abstract
says some challenges cannot be solved by direct optimisation or a direct-path curriculum and that transfer
between environments was essential [read: https://arxiv.org/abs/1901.01753; abstract only, no numbers].
*Not shown*: this is one body, one world type, with a designer-supplied environment generator; it is not
creatures competing to live.

---

## Part 2. Survival as the only pressure, inside a world

For each: the bar, size, what kept extinction away, what emerged, when novelty stopped.

**Tierra (Ray 1991).** Self-copying programs in a block of memory; when memory fills, the oldest are
removed. Programs sped up their copying; parasites (short programs that need hosts), resistance and
hyper-parasites emerged. Each run "eventually reach[es] a state of stasis in which only selectively neutral
variations were seen" [read: Taylor, Evolution in Virtual Worlds, saved from
https://arxiv.org/pdf/1710.06055, citing Ray 1992, 2011]. Another source says Standish measured no
growth in informational complexity [snippet: https://en.wikipedia.org/wiki/Tierra_(computer_simulation)].
No extinction guard is needed: the bar is simply to copy before the reaper reaches you.

**Avida (Lenski, Ofria, Pennock, Adami 2003).** Here the pressure was not survival alone: copying speed was
rewarded for completing logic tasks. Every population began with 3,600 identical copies of a 50-instruction
ancestor that could copy but do no logic. 50 populations under identical settings: 23 evolved EQU, the
five-NAND function; EQU first appeared at depth 51 to 721 mutation steps. In 36 regimes (10 populations
each) with one or two simpler functions unrewarded, 124 of 360 (34%) still evolved EQU; when only EQU was
rewarded, 0 of 50 did. Along the case-study line of descent, 18 deleterious mutations occurred; two were
essential: undoing the one just before EQU first appeared removed EQU [read: https://www.cs.princeton.edu/courses/archive/fall24/cos597C/bib/598-2017/adami03Nature.pdf].
Taylor's review adds that the "drive for increased complexity was engineered into the environment" by
nine progressively harder rewards, so it addresses origin of a feature, not self-generated drive
[read: Taylor chapter]. What it shows for open-endedness: complex things appeared only where simpler things already paid;
it also shows that the search space is large (5.6 x 10^70 genotypes) and populations explore a sliver.

**Echo (Holland).** Agents can never encode more than the designer's fixed actions (offence, defence,
trade, mating) because the system interprets their specification [read: Taylor chapter]. Bedau found
no unbounded activity (1.5).

**Polyworld (Yaeger 1994).** [read: a 2024 review slide deck of the paper, https://cis.temple.edu/tagit/presentations/PolyWorld.pdf; and
Taylor's chapter.] Agents with genetically set networks (Hebbian learning inside life), vision rendered from the
creature's view, energy, fighting, mating. The population has an upper limit set by computation and a
**lower limit "to prevent global extinction"**. The run reports only "successful" simulations, meaning ones where the
population became self-sustaining; early on a fitness-based mode is used to seed the population, after which
"the only fitness function is survival" [snippet: search summary of Yaeger's own write-up]. Recurring
"species" of strategy were reported (a "Frenetic Joggers" type that ran, "Indolent Cannibals" that stayed near parents and mated constantly, "Edge Runners",
"Dervishes" that persisted for hundreds of generations) and behaviours such as slowing near food, circling
food, fleeing or fighting back when attacked. Yaeger admits "no quantification of the species has been
attempted", and one early failure: an offspring was a "free energy" source until parents were made to
transfer energy to the child [read: the review]. Taylor: interactions use a small fixed set of actions (move,
turn, eat, mate, attack, light, focus), so evolvability is bounded [read]. Population "typically in the
hundreds" [snippet: https://en.wikipedia.org/wiki/Polyworld].
*Not shown*: no population stats, no novelty measure, no long-run test.

**Geb.** See 1.5: in-world selection among creatures, tested at scale, with a logarithmic ceiling on complexity.

**The Bibites.** No paper. Player reports in itch.io comments: a host-parasite relation with a virus strain
in which brains evolved to suppress immunity near infected neighbours, and a population that turned in
spirals when full of energy; other players report herding never appearing and runs stalling with passive
creatures; the developer lists "open-ended evolution" as planned [snippet: https://thebibites.itch.io/ and comment pages].
Anecdote only, not measured.

**JaxLife (Lu et al. 2024).** [read: https://arxiv.org/html/2409.00853v1] 128 agents plus 32 hand-designed bots in the main run
(scaling study 32, 64, 128, 256 agents), 65,536 steps on one A100; terrain from Perlin noise with energy
cells. Brains are attention plus LSTM networks whose weights are fixed in life, so memory carries within-life adaptation.
Reproduction is asexual with a minimum energy and weight noise; **no explicit fitness function**; if all agents die the population is
re-seeded with random networks. Reported: a period where agents build diagonal stripes of terraformed
cells that bring food (a "bridge" that later collapses), bots moving along them, and a slowly rising
sensitivity of actions to messages ("communication saliency"), which stays near zero at 256 agents; at 32
agents no pattern, at 256 stripes and boom-and-bust. No generation count. Authors state: no repeated runs
or seed variance, no ablations, no formal complexity measure, agents identical in body, bots not evolved,
results vary widely with initial conditions, and mathematics, language and culture are not shown. *Does not show*: the
words "agriculture" and "tool use" rest on single-run action plots.

**Large ecology paper (Bejjani et al. 2025, arXiv 2510.18221).** [read: https://arxiv.org/html/2510.18221] Grids from 64x64
to 1024x1024 (over a million cells); starting populations scale with area (128 to 32,768) and exceed 60,000;
each agent a memoryless MLP of about 10,000 to 25,000 weights, mutation only (Gaussian, sigma 0.03), no
crossover; reproduction is single-parent and needs surplus biomass handed to the child; agents get no rewards;
runs end at 2 million steps or extinction; **no extinction guard**, extinction is a measured
outcome. What emerged: "mining" (walk inland, haul biomass back to water) in all seeds from 256x256 up, less
consistently smaller; vision-based foraging with larger, steadier populations; predation with about a
75% kill rate for vision agents; some behaviours appear only in large worlds, and large worlds go
extinct less. Without a compass, mining was rare. Ablations in the appendix: starting population size
barely mattered because the population falls to a carrying capacity; splitting the same cells and agents
into many small worlds cut mining and raised extinction, so a large world is not an average of small ones;
mutation too low or too high led to extinction; vision range beyond 7x7 gave little. They report **no
novelty or diversity measure**; they use population size, biomass use, rates of moving, eating and
attacking, and survival (Kaplan-Meier) curves with Cox hazard models. Limits stated: four seeds mostly,
GPU nondeterminism, memoryless agents, a fixed mining threshold, explanation of the blind-agent clustering unclear.
*Does not show*: any run in which behaviour keeps changing; each behaviour appears and then
the paper reports population-level rates. When novelty stopped is not reported.

**Neural MMO (Suarez et al. 2019), the contrast.** [read: https://ar5iv.labs.arxiv.org/html/1903.00784] Agents get reward 1 per tick alive
and are trained by reinforcement learning, not evolved; 16 to 128 agents per world on maps such as 80x80;
food forests regrow at 2.5% per tick on scrub; 1, 2, 4 or 8 populations with unshared weights. Result:
more agents per world gave more exploration; more populations gave niche formation (populations settling in different parts of the
map); small-population policies were brittle. Up to 100 million agent lifetimes on 100 cores in about a
week. It is survival-only reward, but there is no inheritance, so it shows what learning alone, with
food limits, does. *Does not show*: any change over generations.

**Summary of what held extinction away.** Polyworld: a floor on population. JaxLife: restart with random
networks. Chromaria: the criterion is generous enough and no one competes. Tierra: the reaper takes the
oldest, so a lineage survives by copying. The 2025 paper: nothing; they let runs die and measure it, and bigger worlds survive more.

---

## Part 3. What drives lasting change in nature that the simulations lack

### 3.1 Coevolution and arms races

- **Nolfi and Floreano 1998** [read: https://infoscience.epfl.ch/record/63899/files/nolfi.co-evol.pdf]. Predator and prey robots, two populations of 100 co-evolved for 100 generations, each tested against the best
  competitors of the ten previous generations. Their master tournament (each generation's best against every
  other generation's best of the opponent species) shows phases of rising performance
  "sometimes followed by sudden drops"; averaged over replicates, performance "does not increase at all",
  and later generations do not necessarily beat much earlier opponents. They found cycling of a few
  strategies, and that a richer environment (parts of the world not themselves coevolving) lowers the chance of falling into cycles,
  because a sudden strategy shift is more likely to lose something that is still needed against the
  non-coevolving part. They also report that coevolution can solve problems that single-population evolution cannot.
- **Simione and Nolfi 2019** [read: https://arxiv.org/pdf/1909.08303]. They state that "the most common outcome" of competitive coevolution
  is a limit cycle in which "qualitatively similar strategies are abandoned and rediscovered over and over", citing
  Cliff and Miller, Nolfi and Floreano, Watson and Pollack; they quote Dawkins and Krebs (1979) that the
  outcomes of an arms race include extinction of one side, a mutual local optimum or "a theoretically endless
  limit cycle". An archive of all past champions (hall of fame) gave progress against ancient opponents but
  worse solutions than the plain method (premature convergence). They report their own fix (80 agents, 100
  generations per phase, 1,500 phases; each phase splits populations into training and validation sets and rejects "opportunistic" variations that gain against current
  opponents and lose against others) gives lasting global progress and more complex behaviour. They also say
  progress in score is "not always accompanied by behaviour complexification". Natural cycling example they
  cite: side-blotched lizards (Sinervo and Lively 1996).
  *What this does not show*: the progress was obtained by an experimenter's filter and a performance
  measure, not by survival in a world.
- **Cliff and Miller 1995** introduced CIAO plots (current individual against ancestral opponents); Cartlidge and
  Bullock later showed that tartan-like CIAO plots can come from irregular cycling or even drift
  [snippet: https://eprints.soton.ac.uk/261441/2/ciao.pdf and search summary]. So a plot reading as "progress" can mislead.
- **Olson, Knoester, Adami 2013 / 2016** [read: https://ar5iv.arxiv.org/html/1310.6012]. Prey of 250 networks (Markov networks, 64 states) in a 736 x 736 m world,
  100 replicates, 40,000 generations. The pressure is a survival-time fitness with density-dependent
  capture (capture probability 1 over prey within 30 m). Swarming (mean neighbours within 30 m of 15
  or more) evolved when predators were faster than prey; a variant without density-dependent predation
  never swarmed in 10,000 generations. The evolved controllers were reduced to truth tables (all 2^24 sensor inputs) and
  mostly read "turn until a front sensor fires, then go forward". In the coevolution variant, 100 + 100 genomes,
  1,200 generations. Authors: predators idealised, other grouping benefits left out, no claim to match nature.
  *Note*: this is a genetic algorithm with a survival-time score, not births and deaths in a world.
- **Nisioti and Moulin-Frier 2023** [read: https://arxiv.org/abs/2305.09369v1; abstract only]: with multiple diverse niches and evolving
  plasticity and niche-constructing behaviour, populations showed "mass extinctions, arms races, and
  oscillations".
- **Red Queen, Dawkins and Krebs, Van Valen** [memory]: not read in primary form; Dawkins and Krebs's list of outcomes was
  quoted above from a paper I read.

### 3.2 Niche construction

- **Chiba, Suzuki, Arita 2020** [read: Europe PMC copy of Frontiers in Robotics and AI, PMC7805702]. Prey creatures survive a predator by building structures of
  objects in a 2D physics world; a deep auto-encoder extracted the defining features of structures
  automatically. With no inheritance of structures, the number of available resources set how many kinds of
  adaptive structure appeared. With inheritance of structures and of birthplace, the combination had "strong
  effects on the diversity of emerging structures and the adaptivity". An earlier version found a U-shaped
  fitness curve against how fast inherited objects weather: structures that worked in one generation became
  non-adaptive if inherited unstably. Limits: fitness is a measured score (being touched by a
  predator costs), a fixed small task, one builder type. They cite Taylor 2015 for niche construction as a source of
  continuing drive by changing the adaptive landscape.
- **Nisioti and Moulin-Frier 2023** (above): niche construction "diversifies niches" and interacts with adaptability, affects
  genomic diversity and dispersal [read: abstract].
- **Taylor's individual-based model** reportedly saw more genes evolve when niche-constructing traits changed environment states
  in complex ways [snippet, second-hand via the same search]; not opened.
- JaxLife's stripes (Part 2) are an uncontrolled instance: terrain edited by agents, but no test of inheritance of it.

### 3.3 Ecological opportunity, radiation, sexual selection, isolation

Covered with numbers in 08 (Gavrilets, EcoSim, sticklebacks, cichlids). From this session, three additions: Avida's
EQU shows that opportunity opens only when the simpler step already paid (Part 2); the 2025 ecology paper
shows spatial scale changing what appears (Part 2); Neural MMO shows more populations giving separate map
regions (Part 2). Phylogenetic structure papers report that selection pressure, spatial structure and ecology
leave characteristic signatures in tree shapes (Moreno et al. 2024) [read abstract: https://arxiv.org/abs/2405.07245]. I found no simulation that tested sexual
selection as a driver of lasting behavioural novelty.

---

## Part 4. Culture as a second inheritance

**Great tits (Aplin et al. 2015).** [read: Europe PMC full text of Nature 518:538, PMC4344839] Wild birds in sub-populations with puzzle boxes. From
two trained birds per sub-population the technique spread through the social network to an average
75% of individuals, with 508 knowledgeable birds performing 58,975 solutions. Sub-populations stayed
biased toward the technique first introduced, and the local traditions were "stable over two generations,
despite high population turnover": the boxes were re-installed the next winter, when on average only
40% of each sub-population were birds present the year before, and no new demonstrators were trained.
Birds showed conformity: they took the most common local variant when first learning and kept favouring
social information afterwards. Limits: one species, one site, one task, two generations.

**Guppies.** Founders trained to take one of two routes to food; untrained fish joined, followed the
trained fish while shoaling, and learned the same route; with founders gradually replaced, the route
tradition persisted, still strongly shaped by founders three days after all founders were removed;
group size, turnover and disruption affected how long it lasted [snippet: St Andrews research portal
results for Laland and Williams 1997/1998; Stanley et al.]. Duration was days, not generations of the
fish, and the 1997 paper itself was not opened.

**Henrich's population-size model.** Models skill transmission with copying error; larger populations keep more skills [memory], built
to explain loss of complexity in Tasmania. Powell, Shennan and Thomas 2009 revised it for Upper
Palaeolithic timing; Vaesen et al. 2016 argue the population-size link holds only under specific
conditions and that empirical tests fail, including Tasmania; Henrich and colleagues rebutted that census
population is the wrong measure compared with connected learner pools [snippet:
https://pmc.ncbi.nlm.nih.gov/articles/PMC4843435 and neighbouring results]. Contested; I did not read the model.

**Minimal copying in simulation.** Two items I could open:
- *Bhoopchand et al. 2023* (DeepMind) trained reinforcement-learning agents with memory to imitate a
  third-person expert in real time; cultural transmission "generalises outside the training distribution"; agents
  recall the demonstration after the expert leaves; robust transmission appeared only when several training components
  acted together, per the ablations [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC10684502]. It is within-episode
  copying learned by training, not multi-generation inheritance; I could not read the ratchet claims.
- *JaxLife* (above) had messages between agents and a saliency measure of how much actions depend on them; it
  stayed near zero at 256 agents.
I did not find a simulation in which copying arose purely from survival and births and was followed over many
generations with a control for the genes. [memory: Henrich-type and Boyd-Richerson-type models exist, but all
set the copying rule by hand.]

**What minimal copying has been shown to be enough for, in animals:** two seeded individuals and ordinary
foraging contact were enough for a technique to spread to 75% and then to persist through 60% turnover
(great tits); following the shoal was enough to carry a route (guppies). In neither is there cumulative
improvement; they show persistence of arbitrary variants, not growth in skill.

---

## Part 5. Detecting what is new without a designer's list

### 5.1 Behaviour, novelty and archive measures
- **MAP-Elites (Mouret and Clune 2015)** keeps one best solution per cell of a user-chosen map of traits; shown on modular networks and
  simulated and real soft robots [read: https://arxiv.org/abs/1504.04909, abstract only]. It was built to search, not to watch; the user picks the dimensions.
  I did not find a use of it as a passive observer of a running ecology.
- **ANNECS (POET)** counts environments created and solved under a bar (1.6). It needs a solver and a set of problems; it has no analogue for
  habits unless the problems exist.
- **Chromaria's colour bins and disjoint clusters** (1.1) are coverage of a space defined in advance.
- **ASAL (2024)** has three modes (target, open-endedness, illumination) over Boids, Particle Life, Life, Lenia and neural
  cellular automata, using vision-language models to score novelty and match text; read in 07
  [snippet here: https://arxiv.org/abs/2412.17799]. It works on images of the simulation.
- **JaxLife's measures**: energy used per agent (borrowed from the Kardashev scale), total terrain energy production, action
  distribution, and input saliency (partial derivative of actions with respect to inputs), [read]. These are generic
  and need no list of behaviours; they detect a regime change, not the name of what changed.
- **2025 ecology paper**: rates of eating, moving, attacking, homicides per attack, survival curves [read].

### 5.2 Lineage trees and activity
- **Phylogenetic metrics** (Dolson, Lalejini, Jorgensen, Ofria): lineage length, mutation accumulation, phenotypic volatility,
  and tree shape measures from biology (depth of the most recent common ancestor, richness, divergence,
  regularity); proposed as hallmarks of open-ended evolution [snippet: https://peerj.com/preprints/26883 and
  search summary]; Phylotrack is the library. Moreno et al. 2024 report selection, space and ecology each leave characteristic
  tree signatures, but they are "complex and not always intuitive", low-resolution reconstructions bias some
  metrics, and separating the drivers needs more work [read: https://arxiv.org/abs/2405.07245, abstract].
- **Bedau activity statistics** (1.5): component activity, which needs a defined component class (Channon
  found alleles worked and whole genotypes did not).
- **Evolutionary activity needs a component list**, so it faces the editorial's trap (1.2).

### 5.3 Telling learned from inborn, and Baldwin shift
- **Hinton and Nowlan 1987, re-examined (2017)** [read: https://ar5iv.labs.arxiv.org/html/1702.08411]. The 2017 paper
  argues the 1987 run showed that learning ability is selected for, not the Baldwin effect itself. Its measure is
  the fixation probability of the correct genotype (counted over 10^5 to 10^8 runs) and the mean time to fixation. Numbers at population
  1,000 and 20 loci: no learning, about 10^-7; with 1,000 learning guesses, about 0.167 and 2,026 generations: about six orders of
  magnitude. If the correct allele is already common (0.5), learning lowers the chance. The best number of guesses
  scales about 2^(0.4 L). Omits mutation and environmental change. Learned-to-innate is shown by the scaffolding alleles being gone after fixation.
- **Nolfi and Parisi 1996** [snippet: search summary]: learning vs no learning compared in changing environments; the frequency of
  environmental change matters; a later paper in cyclic environments reports learning speeds or slows the
  evolution of the target genes and a "Baldwin veering" where plasticity changes which genotype evolves
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC6728028 and neighbouring results]. Not opened beyond summaries.
- **Mery and Kawecki 2002 (fruit flies, PNAS)** [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC137874]: 51 generations selecting under conditions where
  associative learning of oviposition sites would pay; from about generation 15 the selected lines avoided
  cue-marked substrates; the avoidance itself did not change (so recognition of the cue had not improved);
  control lines without the cue as comparison; generation 43 tests on two novel media; later work reports
  costs of the learning ability and that both faster learning and longer memory had evolved.
- **Aplin et al.** (Part 4) separated learned from inherited by seeding with trained demonstrators and by
  measuring first-learning and later behaviour; because the birds are wild and unrelated across winters, local
  tradition cannot be genetic.
- **Cross-fostering or "learning-off" tests inside an evolving-creature simulation**: I searched and found none described as such. What exists:
  Soltoggio, Stanley and Risi's review of evolved plastic networks frames the question "learn, or be born knowing?" [snippet: arXiv 1703.10371], but
  I did not find in the summaries a method such as switching plasticity off or raising naive offspring; Polyworld
  has Hebbian learning but its review reports no such test [read]. In the studies above the nearest things were control lines (flies),
  a no-learning baseline (Hinton and Nowlan, Nolfi and Parisi), and input saliency (JaxLife).

---

## Endings

### (a) Conditions that recur where novelty kept arising

1. **A bar to reproduce, not a ranking**, set where a non-trivial fraction passes: Chromaria's strict 95% gave 51 of 216 bins and
   homogeneity, 87.5% gave 178.5, none gave collapse of planting to zero [read]; Enhanced POET and MCC both use
   "neither too easy nor too hard" [read; snippet].
2. **The environment includes other evolving things**, so new individuals create new problems: Geb's biotic selection, MCC, POET's generated environments,
   Tierra's parasites (read, read, snippet, read).
3. **Large populations and large spaces together**: Geb's complexity ceiling lifted only when world length and neuron cap grew together
   [snippet, confirmed by editorial]; the 2025 ecology paper's behaviours appeared consistently only from 256x256 and a large world was not the average of small ones [read]; JaxLife stripes only at 256 agents [read].
4. **Earlier simpler steps that already pay**: Avida's EQU evolved when simpler functions were rewarded (23 of 50; 124 of 360; 0 of 50 with EQU alone) [read].
5. **Richness of the part of the world that is not coevolving**: Nolfi and Floreano found it lowered cycling [read].
6. **Protection of a new variant until it has adapted**: Cheney et al. 2018 in file 08 (body change stops after about 50 generations without it).
7. **Inheritance of the changed world** (ecological inheritance), where Chiba et al. found diversity and adaptivity depended on the combination of inherited structures and birthplace [read].

### (b) Why worlds settle, with evidence

- **A closed rule space gets used up**: Tierra runs reach stasis with only neutral change (Ray via Taylor, read); Chromaria's moderate runs nearly fill 216 bins (read); Enhanced POET's authors expect a flatline in a simple world (read); Taylor: formal process explains exploratory novelty only (read).
- **Too strict a bar**: slows to equilibrium (Chromaria 95%, read).
- **Too loose a bar**: degeneracy, and the world stops changing (Chromaria control, read).
- **Arms races cycle**: strategies abandoned and rediscovered (Nolfi and Floreano; Simione and Nolfi; Dawkins and Krebs list; read), and archives of past champions can make solutions worse (read).
- **Fixed menu of actions**: Echo and Polyworld interactions limited to a small primitive set (Taylor, read).
- **Trivial novelty**: Hintze's system makes endless entities that are statistically the same (editorial, read).
- **Extinction**: in the 2025 ecology paper, runs end at extinction and small worlds go extinct more; mutation too high or low leads to extinction (read). JaxLife needs a reset to random networks if all die (read).
- **Seed variance**: both 2024-25 world papers report big differences between runs (four seeds; one run) (read).
- Not measured anywhere I read: how long novelty lasted in the 2025 ecology or JaxLife runs.

### (c) Measures that actually told inborn from learned, and old from new

Inborn from learned:
- Fixation probability and time to fixation of the correct genotype with and without learning (Hinton and Nowlan 2017; read).
- Selected lines versus control lines, with the cue-recognition behaviour shown not to have changed, and a test at a later generation on new media (fruit flies; snippet).
- Trained seeds, a naive population, and a return a year later with 40% of the original birds (Aplin; read); founders replaced in turn (guppies; snippet).
- Reducing an evolved network to a truth table over all inputs (Olson; read): shows the rule, not whether it was learned.
- Input saliency (JaxLife; read): shows dependence of action on a channel.
Old from new:
- Master tournament and its cousins (best of each generation against every opponent's best): showed progress did not accumulate in Nolfi and Floreano (read); CIAO plots can mislead (snippet).
- Bedau activity statistics with the right component class (Geb; snippet).
- ANNECS with a minimal criterion (POET; read).
- Colour-space coverage and cluster counts (Chromaria; read).
- Phylogenetic and lineage measures (Dolson et al.; snippet).
- The learning-algorithm-after-the-fact route for kinds of entity not named in advance (Bedau et al. patent study; editorial, read).

### (d) What nobody has shown (that I found)

- A world where creatures are born, live, die and are selected only by that, in which newly appearing habits were named, dated and traced over many generations with a control that separates inheritance from learning. The 2025 and JaxLife papers have the world but measure rates, not named habits; Aplin and the guppy studies have the culture control but are animals.
- A cross-fostering or learning-off test inside an evolved-creature simulation (none found).
- Persistence of a learned habit across generations in a simulation where the copying rule arose by selection rather than being written in or trained (none found).
- Novelty that stays open past the first hundred thousand reproductions without a designer-made generator: Enhanced POET has a generator; Geb's gain is logarithmic; Chromaria's space is finite.
- Evidence that sexual selection or niche construction alone keeps a survival-only world changing (only the Chiba and Nisioti studies touch niche construction, with scored fitness or abstract results).
- A measure of interesting newness that does not need a prior list of entity kinds and has been checked against what people actually notice (the editors call this open; Hintze shows a pass can be empty).
- A replicated scaling law for novelty in survival-only worlds beyond four seeds (the 2025 paper) or one run (JaxLife).
