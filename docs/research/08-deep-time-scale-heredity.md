# 08. Deep time, joining scales, heredity that makes new kinds, and plants and food that pose problems

Research for hard parts H, C and B in `docs/PROBLEM.md` section 11. Web only, 27 Nov 2026. It does
not repeat `docs/research/04-world-body-scale-goals.md` (Madingley's cohorts, predator-prey
stability, plant growth rates, Dwarf Fortress basics, speed engineering); where that file
already covers something, this one points to it.

**Marks.** [read: URL] means I opened the page or the PDF text and it says this. [snippet: URL]
means I saw it only in a search summary. [memory] means recalled, not checked this session.
[calc] is my own arithmetic from the figures given.

**Could not open:** the Sunshine-Hill and Badler alibi paper (core.ac.uk and upenn.edu refused;
AAAI page behind a bot wall); Brom et al. 2007 "Simulation level of detail for virtual humans"
(only the earlier 2006 IVE paper was read); the Tarn Adams chapter in *Game AI Pro* (O'Reilly
refused) and the Dwarf Fortress wiki (rate-limited again); the full Strigul et al. 2008 and
Purves et al. 2008 PPA papers; Moorcroft et al. 2001 (ED); Sol et al. 2005 and 2007 full texts
(Europe PMC returned errors); Dudley 2007 on the Illinois corn experiment; Trut's own fox
papers; Lister 1989 full text; Clune et al. 2013 full text; any primary account of Species:
ALRE, Polyworld or The Bibites speciation timing, Songs of Syx off-screen simulation, Kenshi's
vanilla off-screen rules, or Ultima Ratio Regum.

---

## Question 1. Thousands of years that a person can watch

### 1.1 Lumping individuals: super-individuals and cohorts

- **Method.** Each simulated individual carries one extra number: how many real individuals
  it stands for. The same model then runs anywhere from one-per-animal to one-per-cohort to
  "all animals equal" without changing its rules (Scheffer, Baveco, DeAngelis, Rose and van
  Nes 1995, *Ecological Modelling* 80:161) [snippet: https://dare.uva.nl/id/f9112ea8-31b6-447b-b442-3d7ad05af8ae].
- **Measured consistency (Parry and Evans 2008, aphid model, spatially explicit).** With up to
  500,000 aphids, every super-individual run was faster; a scale factor of 100,000 gave over
  500 times the speed. But below 10,000 aphids the lumped runs gave population densities "much
  lower" than the individual model. Only one setting (10,000 aphids as 1,000 super-individuals,
  scale factor 10) stayed inside the individual model's 95% band for the whole run, and even
  that one had the wrong spatial pattern: lumps clustered in fewer cells near the start point.
  The authors warn that "errors in spatial distribution may be hidden in super-individual
  models validated temporally". The cause is that a whole lump dies at once (they chose that
  rule; the alternatives were shrinking the count or keeping the number of lumps fixed).
  Usable scale factors were 10 to 100, giving 100 to 300 times speed-up for 100,000 to 500,000
  individuals [read: https://eprints.whiterose.ac.uk/id/eprint/4129/1/evansa1.pdf].
- **Cohorts in vegetation models.** LPJ-GUESS groups trees by functional type and age into
  cohorts that do not compete among themselves, and runs 50 or 100 replicate patches per grid
  cell to capture random gap disturbance. The GAPPARD shortcut (undisturbed runs plus a
  patch-age distribution set by the disturbance rate) matched 100-patch output in an Alpine test
  at about one tenth of the time (another report: one eighth) [snippet: https://gmd.copernicus.org/preprints/7/1535/2014/gmd-2014-7-manuscript-version4.pdf].
  A 2026 canopy paper notes the standard scheme has no horizontal structure in the canopy
  [snippet: https://gmd.copernicus.org/articles/19/3595/2026/gmd-19-3595-2026.pdf].
  Madingley's cohort merging is in file 04 section 2.2.

### 1.2 Switching between individuals and lumps during a run

- **Wallentin and Neuwirth 2017** built six designs of a lake model (fish as agents, plankton as
  stocks) that switch reversibly between individuals and aggregates. Findings: the most
  plausible design kept plankton as spatial stocks and let fish switch between individuals and
  "school-agents" when schools of at least 50 had formed; more aggregation did not always run
  faster (the best design took about 15 minutes, second fastest); and switches triggered by
  something that had emerged (a school forming) lost less information than switches on a fixed
  count. The documented failure: when fish were lumped into a stock, their positions were lost;
  on switching back they were placed at random, took time to re-form schools, and since only
  schooled fish bred, growth was delayed and collapse became more likely. Storing the spatial
  layout to restore it works only while the system is stable [read: https://ccl.northwestern.edu/2017/eco.pdf].
- **Thresholds.** Epidemic hybrids run agents while cases are few and switch to equations past a
  count [snippet: https://arxiv.org/html/2407.20993v1]. A 2026 paper states that choosing
  switching thresholds to control error for a given measure "remains an open challenge", and
  targets extinction probability in a stochastic predator-prey test [snippet: https://arxiv.org/pdf/2601.12712].

### 1.3 Equation-free and heterogeneous multiscale methods, in plain terms

- **Idea.** Keep only the detailed simulator. To advance the coarse picture, build a detailed
  state that matches the coarse numbers ("lifting"), run the detailed model briefly over small
  patches, read the coarse numbers back ("restriction"), and extrapolate the coarse numbers a
  long step forward before lifting again. The aim is a "closure on demand": coarse equations
  that are never written down [read: https://arxiv.org/abs/physics/0209043; snippet for lifting
  and restriction: https://arxiv.org/pdf/1610.01071]. "Patch dynamics" or "gap-tooth" does the
  same in space: detailed patches separated by gaps, coupled through their boundaries [read for
  the term: https://arxiv.org/abs/0806.1621].
- **Limits.** E and Vanden-Eijnden conclude there are "severe limitations to the specific
  implementation", while the philosophy is shared with other concurrent multiscale methods
  [read: https://arxiv.org/abs/0806.1621]. The method assumes the coarse numbers really do
  determine the future (fast detail settles quickly onto the slow numbers) [memory]. A world
  whose history turns on one animal's innovation breaks that assumption by design [memory].

### 1.4 Emulators trained on detailed runs

- Gaussian-process emulators are the usual stand-in for agent models in calibration; one study
  found they "can struggle to fit the output of even moderately complex ABMs", and neural nets
  and boosted trees beat them in most scenarios of one comparison [snippet: https://arxiv.org/pdf/2005.02077].
  A PLOS One paper cautions that surrogates cannot fully replace the original model [snippet:
  same search, https://pmc.ncbi.nlm.nih.gov/articles/PMC8830643]. I found no ecological emulator
  used to run forward history in place of the detailed model; uses are calibration and
  parameter sweeps.

### 1.5 Patch occupancy

- Levins's metapopulation reduces each patch to occupied or empty, with colonisation and local
  extinction rates; Huffaker's mites (file 04, 2.4) are the classic case [memory]. Cost is one
  bit per patch per species; what is lost is everything inside the patch, including which
  individuals and what they learned [memory].

### 1.6 Game and research practice on level of detail

- **IVE (Šerý, Poch, Šafrata and Brom 2006).** Places form a tree; the tree is cut by a
  "membrane" of detail. Each object has an existence level and a view level, and important
  objects (the player) press detail down around them; detail is spread into neighbouring places
  as a "crater" so places expand before the player arrives. Processes have the same tree: a
  process runs atomically at coarse detail and expands into sub-goals at fine detail; if detail
  drops while it runs, it is "stopped, partially evaluated and discarded". Expanding a place
  generates its contents (their example: flowers in a garden); shrinking forgets the subtree, and
  objects specific to that place "cease to exist" and are generated again later. Shrinking is
  batched in a periodic clean-up to avoid thrashing at borders. The paper names the problem as
  "scenic inconsistencies" and claims to minimise them but gives no measurements [read:
  https://artemis.ms.mff.cuni.cz/main/papers/IVE-LOD-2006.pdf]. Two later AAMAS papers on
  adaptive detail report a large CPU gain for "a very limited loss of consistency" [snippet:
  https://cs.huji.ac.il/%7Ejeff/aamas11/papers/C5_B67.pdf].
- **Alibi generation (Sunshine-Hill and Badler 2010).** Build a realistic simulation, derive a
  cheaper "perceptual" one that is statistically indistinguishable to a viewer; agents start with
  minimal information and are given an "alibi" (goals and back-story) only when looked at
  closely [snippet: https://ojs.aaai.org/index.php/AIIDE/article/view/12389; https://core.ac.uk/download/76364699.pdf].
  This is consistency with what was seen, not with what would have happened.
- **S.T.A.L.K.E.R. A-Life.** Characters within a radius of the player (usually about 150 m)
  run "online"; all others run "offline", which the designer calls "the LoD of the online":
  no animation or detailed paths, routes on a global graph, combat resolved by turns with "a
  formula and the random factor". Off-screen events reach the player as generated news.
  Situations depending on ammunition shortage were cut because "all characters received
  unlimited ammo" [read: https://www.gamedeveloper.com/game-platforms/interview-inside-the-ai-of-i-s-t-a-l-k-e-r-i-].
  In *S.T.A.L.K.E.R. 2* (2024) players reported offline life effectively missing at launch,
  with spawning and despawning at about 60 to 120 m; patch 1.1 was reported to restore it
  [snippet: https://gamingbolt.com/s-t-a-l-k-e-r-2-heart-of-chornobyls-a-life-2-0-isnt-working-heres-why].
- **X3 out-of-sector.** In view, ships are physical; out of sector, combat is turn-based on
  summed weapon power with no collisions, in 30-second turns (5 s while the sector map is
  open). Worked example: 50 light fighters against one heavy ship lose about 20% out of sector,
  while in view flak would "likely annihilate" them. Area damage, multi-target turrets and
  collisions are missing out of sector, and the step size changes the result, so watching the
  map changes the outcome [read: https://x3.solasistim.net/index.php/OOS].
- **Dwarf Fortress.** History is generated before play by the game "essentially playing a
  strategy game with itself" [snippet: https://www.pcgamer.com/games/strategy/the-challenges-of-developing-the-colony-sim-from-dungeon-keeper-to-dwarf-fortress-and-beyond/].
  Before version 0.40.01 the world stopped after generation; since then it continues during
  play "though much more slowly", e.g. abandoned fortresses can be reclaimed [snippet:
  https://dwarffortresswiki.org/World%20activities; https://www.dwarffortresswiki.org/index.php/World].
  The fortress itself is the detailed scale; the rest of the world runs at the history-generation
  grain (armies and figures as records, not bodies) [memory].
- **Caves of Qud.** Deliberately not a simulation: the generator "first decides that a particular
  historical event will occur, then it rationalizes a cause" from the figure's state, and when no
  cause exists it can alter the state to invent one ("the effect causes the cause"). The
  authors contrast this with Dwarf Fortress, which can be interrupted at any point and so "must
  remain agnostic as to what's past and what's present". Coherence rests on players' habit of
  seeing patterns; there is no causal record [read: https://pcgworkshop.com/archive/grinblat2017subverting.pdf].
- **Kenshi.** Per player reports, squads from a town are stored when the player leaves the area;
  "homeless" wilderness squads are deleted and respawned; named characters generally do not
  return; gate guards respawn so towns do not die out [snippet: https://steamcommunity.com/app/233860/discussions/0/3276942988970004699].
  A 2019 review says the world simulation consumes much of the processing [snippet:
  https://www.theregister.co.uk/2019/05/31/kenshi_sandblasted_swordpunk_where_the_dungeon_master_wants_everyone_dead/].
- **Songs of Syx.** The developer's post describes regions that yield taxed resources and goods
  arriving every two days, with supply-and-demand trade; nothing on how unseen regions are
  simulated [read: https://songsofsyx.itch.io/songs-of-syx/devlog/157425/the-world-and-beyond].

### 1.7 Time compression

- **How time is stepped changes answers, not only speed.** An ecology comparison found that
  discrete versus continuous time gave quantitative differences in all cases and, for
  competition between species, a different winner [snippet: https://orca.cardiff.ac.uk/id/eprint/182127/1/1-s2.0-S0304380013001701-main.pdf].
  Synchronous updating produces artefacts that asynchronous updating removes [snippet:
  https://jasss.soc.surrey.ac.uk/3/1/2.html]. The X3 case above is the same effect in a game.
- **Event-driven jumps** skip quiet time and usually run faster than fixed steps; fixed steps
  introduce artificial synchrony [snippet: https://arxiv.org/pdf/2511.05637]. Dwarf Fortress
  uses event timers and dirty flags (file 04, 3.3).
- **Coarse long steps.** Madingley could afford a daily step only for single cells and short runs
  and used a monthly step otherwise (file 04, 2.2). Running generations fast loses whatever the
  coarse model does not hold: in every case above, that was positions, individual identity,
  learned state, or rare mechanics.

---

## Question 2. Heredity that yields new kinds within a watchable time

### 2.1 The arithmetic

- **A new advantage usually dies out.** A single copy of a mutation with advantage s fixes with
  probability about 2s (Haldane 1927); a 10% advantage has only a 20% chance [snippet:
  https://www.zoology.ubc.ca/~bio301/Bio301/Lectures/Lecture24/Overheads.html]. More generally
  about 2s divided by the variance in offspring number [snippet: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8648686/].
- **Once it takes, a sweep lasts about (2/s)·ln(2N) generations** (Durrett 2002) [snippet:
  https://arxiv.org/pdf/math/0411071]. Example [calc]: s = 0.05, N = 1,000 gives 40 × 7.6 ≈ 300
  generations; s = 0.2 gives about 76.
- **Haldane's cost of selection (1957).** A substitution costs selective deaths of about 30 times
  one generation's size; at 10% selective deaths per generation that is one substitution per 300
  generations, and two species differing at 1,000 loci would need 300,000 generations
  [read: https://en.wikipedia.org/wiki/Haldane%27s_dilemma]. Later work treats this as a loose
  bound: Nunney's simulations gave "dramatically different" results, and selected deaths in
  artificial plant populations "far exceeded the 10% limit" [read: same page].

### 2.2 Experiments with counts

- **Lenski's E. coli.** Twelve populations, 6.64 generations a day, 1% transferred daily, up to
  500 million cells per flask; over 80,000 generations by 2024. Hundreds of millions of mutations
  arose in the first 20,000 generations, yet only 10 to 20 beneficial ones fixed per population;
  every single point mutation has probably occurred many times. Citrate use appeared in one
  population of twelve, first detectable about generation 31,500; it came from a 2,933-base
  duplication that put a silent transporter under a new promoter, with an initial benefit of
  about 1%. Replays gave 19 re-evolutions, all from clones after generation 20,000; the rate was
  about one per trillion cell divisions even then. Under direct selection in a citrate-only
  medium another group got 46 independent citrate users in 12 to 100 generations
  [read: https://en.wikipedia.org/wiki/E._coli_long-term_evolution_experiment]. [calc]:
  31,500 generations is about 4,700 days; at roughly 5 × 10^8 divisions a day that is about
  2 × 10^12 divisions in the population, the order of the measured rate.
- **Belyaev and Trut's foxes.** Founders 30 males and 100 vixens (collection began 1952); fewer than 20% bred each generation; about 45,000 foxes bred in 40 years. "Elite"
  tame foxes: 18% at generation 10, 35% at generation 20, 70 to 80% at generation 30. Floppy
  ears and piebald coats appeared at generation 10; shorter tails and legs and changed bites at
  15 to 20 in "a very small percentage" [read: https://en.wikipedia.org/wiki/Domesticated_silver_fox;
  snippet for 18%: https://www.pbs.org/newshour/science/domesticated-foxes-genetically-fascinating-terrible-pets].
- **Illinois corn (from 1896).** 106 generations for high oil and 105 for high protein by 2005;
  low lines hit limits, high lines had not; progress was "much greater than could have been
  predicted" [snippet: https://agris.fao.org/search/en/records/65df37b00f3e94b9e5d61ba5; read
  for the quote: https://en.wikipedia.org/wiki/Illinois_long-term_selection_experiment].
  Oil rose from under 5% to around 20% [memory; not checked].

### 2.3 Speciation and size change in nature

- **Lake Victoria cichlids:** about 500 species within about 15,000 years after the lake dried
  out (contested; one genetic estimate puts the common ancestor much older) [snippet:
  https://eawag.ch/en/info/portal/news/news-detail/explosive-diversification-explained-by-network-analysis;
  https://doi.org/10.1023/b:hydr.0000026503.59198.c5].
- **Sticklebacks:** in Cook Inlet lakes about 40% of known freshwater-adaptive alleles rose from
  about 1% to high frequency "within a few generations"; in Lake Washington fully plated fish
  went from 6% in the late 1960s to 49% by the 2000s [snippet:
  https://elifesciences.org/content/4/e05290-download.pdf; https://www.fredhutch.org/en/news/center-news/2008/05/threespine-stickleback-fish.html].
  Armour loss reuses an old low-armour allele at one gene each time [snippet: same].
- **Apple maggot fly:** shift from hawthorn to apple within about 200 years; partial isolation
  as "host races", not full species [snippet: https://www.nature.com/articles/336061a0.pdf].
- **Island dwarfing:** red deer on Jersey fell to one sixth of body weight in under 6,000
  years; a quantitative-genetic simulation gave a median of 395 generations [snippet:
  https://www.nature.com/articles/342539a0.pdf; https://www.iris.unina.it/handle/11588/851142].
- **Theory:** in Gavrilets, Li and Vose's model (384 loci, mating only if differing at no more
  than K loci, 200 to 800 individuals in 2 to 8 demes), several hundred generations sufficed for
  reproductive isolation; in an 8-deme chain 70 of 92 runs split; about a quarter of runs stayed a
  continuum to generation 3,000; more demes, less migration and more mutation all helped
  [read: https://ar5iv.labs.arxiv.org/html/adap-org/9807006].

### 2.4 What simulated evolution needed

- **Sims 1994 (competing creatures).** Population typically 300, one fifth surviving; 100
  generations took about 4 hours on a 32-processor CM-5 (≈30,000 evaluations per run [calc]).
  Some runs found a working strategy in 10 to 20 generations; others never did. Most creatures
  behaved the same whatever the opponent did; Sims suggests evolution adapted more easily than
  individuals became adaptive [read: https://www.cs.swarthmore.edu/~meeden/DevelopmentalRobotics/sims.pdf].
- **Cheney et al. 2013 (soft robots, CPPN encoding).** 35 runs per treatment, population 30,
  1,000 generations, 10×10×10 voxels, four materials. The pattern encoding "far outperforms"
  a direct one (5,000 numbers per robot), whose performance "barely improves". Distinct gaits
  (L-walker, inchworm, push-pull, jitter, jumper, wings) appeared, and different costs (per voxel,
  per muscle voxel, per contact face) selected different body plans [read: https://www.uvm.edu/neurobotics/pubs/pdf/2013_CheneyMacCurdyCluneLipson_UnshacklingEvolution_GECCO.pdf].
- **Cheney et al. 2018 (the stagnation measured).** Population 50, 5,000 generations, 30 runs.
  Without protection, gross body changes "tend to be absent after generation 50" and fitness did
  not improve from generation 1,000 to 5,000. Protecting a new body from selection until its
  controller had re-adapted raised distance by about 47% (5×5×5) and 86% (10×10×10) and more than
  doubled the number of distinct best bodies (24 against 10) [read: https://ar5iv.labs.arxiv.org/html/1706.06133].
- **Kriegman et al. 2018 (bodies that change in life).** Population 30, 10,000 generations, 30
  runs, 48 voxels. With development, robots moved over 5 body lengths a second against about 1,
  and found the fast rolling design in 25 of 30 runs against 6 of 30. Body traits became fixed
  while control stayed plastic ("differential canalisation") [read: https://ar5iv.labs.arxiv.org/html/1711.07387].
- **Strgar et al. 2024 (lifetime learning by gradient).** 10,000 parents plus 10,000 offspring
  per generation, 1,000 generations, 10 runs, about 10 million robots on four H100 GPUs. Bipeds
  often emerged on rugged ground, three or four legs on flat. Evolution favoured bodies that
  learn well; a trap of tall bodies that tip over appeared [read: https://arxiv.org/html/2405.14712v2].
- **Evolution Gym 2021.** 5×5 voxel robots, population 25, 250 to 750 robots per run each trained
  by reinforcement learning, several to twenty hours on 80 CPUs; all methods failed the hardest
  tasks [read: https://ar5iv.labs.arxiv.org/html/2201.09863].
- **EcoSim (Gras et al.).** 1000×1000 world, about 250,000 individuals at a time, generation of
  6 to 8 steps, analysed to step 20,000 (≈2,500 to 3,300 generations [calc]); about 55 species
  with selection against tens of thousands of "species" without it. Each run took about 2
  processor-months; 50 runs used 65,000 hours and 175 TB [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4570812/fullTextXML].
- File 04 records Ecosystem (Slug Disco): capable swimmers in about ten generations.

### 2.5 Body recipes and why they stall

- **Sims's directed graphs.** A node is a part; links can loop back, so one node can make a chain
  of repeated segments up to a recursive limit; a "terminal-only" link makes a hand or tail at
  the end of a chain; each copied part carries a copy of its local nerve circuit [read: Sims above].
- **L-systems (Hornby and Pollack 2001).** Grammar-encoded tables and creatures reached an order
  of magnitude more parts than earlier generative systems, with higher fitness and faster than a
  direct encoding; creatures had hundreds of parts [snippet: https://gpbib.cs.ucl.ac.uk/gp-html/hornby_2001_taggepd.html;
  https://gpbib.cs.ucl.ac.uk/gp-html/hornby_cag_01.html].
- **CPPNs** give symmetry and repetition with variation (Cheney 2013 above). **Development**
  (Kriegman above) and **lifetime learning** (Strgar above) both widened what evolution found.
- **Known failure: bodies freeze early** because a body change breaks the controller tuned to the
  old body (Cheney 2018 above).
- **Modularity from a cost.** Networks selected for performance plus a cost per connection were
  more modular, performed better and adapted faster to new environments than networks selected
  for performance alone [snippet: https://arxiv.org/pdf/1207.2743].
- **Duplication.** Duplicate genes arise at about 0.01 per gene per million years and are also
  lost fast (Lynch and Conery 2000) [snippet: https://www.bibsonomy.org/bibtex/291df84a9d86bd47486a446c5a8944176/rouault];
  Ohno predicted most duplicates are lost or decay [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC3857721].
  Lenski's citrate innovation was itself a duplication (2.2). Hox genes set segment identity
  along the body, and their duplications accompany new body plans [memory].

### 2.6 Keeping species apart in simulations

- **NEAT:** distance from unmatched genes and weight differences; a genome joins the first
  species within a threshold; fitness is divided by species size so new structures get time to
  improve [read: https://www.cs.cmu.edu/afs/cs/project/jair/pub/volume21/stanley04a-html/node3.html].
  One paper used threshold 3.0, raised by 0.3 whenever there were more than 10 species
  [snippet: https://www.cs.cmu.edu/afs/cs/project/jair/pub/volume21/stanley04a-html/node9.html].
  NEAT's species are bookkeeping for selection, not limits on mating in a world.
- **EcoSim:** a species is a cluster around an average genome, split in two by 2-means when it
  spreads too far. Only one treatment blocked mating between dissimilar parents; otherwise mating
  was free and isolation came from sister species drifting apart in space (30% more separation
  within 100 steps after a split; about 90% of hybridisation within 100 steps of a split)
  [read: EcoSim above].
- **Gavrilets:** a hard mating threshold in loci (2.3). **Sims:** species were fixed groups that
  could not die out [read: Sims above]. **aDGVM2 plants:** a genetic algorithm with "different
  levels of reproductive isolation" [snippet: https://meetingorganizer.copernicus.org/EGU2013/EGU2013-5995.pdf].
  A York page notes that species read off a simulation are partly the observer's choice unless
  a hard barrier exists [snippet: https://www.york.ac.uk/anthropocene-biodiversity/news/2020-21/simulating-speciation/].
  I found nothing primary on how Species: ALRE, Polyworld or The Bibites decide compatibility.

### 2.7 The handover's unchecked calculation [calc]

From `PROBLEM.md` section 7: 50 animals, one pen day in about 0.5 s. If a generation were one
year (365 pen days), one generation of 50 animals takes about 3 minutes; 100 generations about
5 hours; 1,000 generations about 51 hours, before the brain grows dearer. The real cases above:
visible change in foxes in 10 generations, in sticklebacks in a few to tens, Jersey dwarfing in
about 400, isolation in Gavrilets's model in several hundred, new body plans in robot runs in
50 to 1,000 generations with 30 to 20,000 bodies per generation. A rare innovation like
citrate use needed about 10^12 tries.

---

## Question 3. Plants as living things, and a world rich enough to pose problems

### 3.1 Plant models that keep individuals without drowning

- **Gap models (JABOWA 1972, FORET 1977).** Every tree is an individual, but only on a plot of
  about 0.01 ha (10 m × 10 m), small enough to treat as one neighbourhood; all later gap models
  descend from these two [snippet: https://www.canr.msu.edu/csis/archive/Individual-based_simulation_models.pdf].
  Landscapes are made of many independent plots (LPJ-GUESS's 50 to 100 patches, 1.1).
- **SORTIE to the perfect plasticity approximation (Strigul, Pristinski, Purves, Dushoff and
  Pacala 2008).** SORTIE simulates every tree with rigid crowns in space. Assuming instead that
  crowns move perfectly into gaps gives equations in size and a single canopy height above which
  trees get full light. Parameterised from tree-level growth and death rates, it predicted the
  timing and size of basal-area change and succession on four soil types, and the form of
  100-year diameter distributions [snippet: https://collaborate.princeton.edu/en/publications/scaling-from-trees-to-forests-tractable-macroscopic-equations-for/;
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2579370]. Some biomass mismatches remained, put down
  to heterogeneity [snippet: https://www.fs.usda.gov/nrs/pubs/jrnl/2014/nrs_2014_zhang_001.pdf].
- **Ecosystem Demography (Moorcroft, Hurtt and Pacala 2001).** A gap model whose average is
  replaced by size- and age-structured equations plus a distribution of patch ages since
  disturbance; it tracked the individual model across South America [snippet:
  https://collaborate.princeton.edu/en/publications/a-method-for-scaling-vegetation-dynamics-the-ecosystem-demography/].
- **Functional-structural plant models (organ by organ, L-system style).** A review gives
  LIGNUM-style memory of about 25 MB per tree of 50,000 units, about 75 GB per hectare at 3,000
  trees; the largest cited run was GroIMP with about 700 beech and spruce over 11 years at a
  yearly step; ECOPHYS ran 64 poplars hourly for 8 years. Most models cover "just a few tree
  individuals" [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8557364/fullTextXML].
- **Trait-based plants that evolve (aDGVM2).** Each plant has its own trait values; traits are
  inherited by a genetic algorithm; rooting strategies emerged that track soil and rainfall
  [snippet: https://meetingorganizer.copernicus.org/EGU2013/EGU2013-5995.pdf].
- **Numbers on the ground.** Soil seed banks are densest in arable land, then tropical and
  temperate grassland; one grassland site held about 28,950 germinable seeds per m² [snippet:
  https://agris.fao.org/search/en/records/65df03af4c5aef494fdef6ff]. [calc]: at that density
  a 96 m square holds about 2.7 × 10^8 seeds.

### 3.2 Plants as sources of problems for animals

- **Chemical defence and arms races.** Ehrlich and Raven 1964: plant chemicals are defences; a
  plant that evolves a new one escapes its eaters and radiates, and eaters that overcome it
  radiate in turn [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2775342; https://reflectionsonpaperspast.com/?p=289].
- **Learning what to eat.** Herbivores learn food preferences from after-effects; secondary
  compounds cap how much of one plant can be eaten, so animals mix plants detoxified by
  different routes and end with a diet richer in nutrients and lower in toxins than the average
  on offer; animals raised without variety eat a narrower diet [snippet:
  https://smallfarms.cornell.edu/2018/10/more-than-a-matter-of-taste; https://digitalcommons.usu.edu/behave/127].
- **Fruit, seeds and pollination** set timing and place problems (ripening windows, dispersed
  trees); I found no new figures this session [memory].

### 3.3 What makes learning and cognition pay

- **Fruit versus leaves.** Milton compared fruit-eating spider monkeys with leaf-eating howlers:
  fruit is patchier, spider monkey ranges were about ten times larger, and she proposed large
  brains serve mental mapping [snippet: https://www.scientificamerican.com/article/food-for-thought-do-we-owe-our-large-primate-brains-to-a-passion-for-fruit/;
  https://www.smithsonianmag.com/science-nature/what-really-made-primate-brains-so-big-180962717/].
- **DeCasien, Williams and Higham 2017.** Over 140 primate species: diet predicted brain size,
  measures of sociality did not, after body size and phylogeny; fruit-eaters had about 25% more
  brain than leaf-eaters [snippet: https://www.nature.com/articles/s41559-017-0112;
  https://www.npr.org/sections/thesalt/2017/03/27/521423216/what-gave-some-primates-bigger-brains-a-fruit-filled-diet].
  Powell, Isler and Barton 2017 found links with home range, diet and activity period in two
  datasets but instability between them, and doubt that brain-size correlations reveal which
  pressure selected for cognition [snippet: https://dro.dur.ac.uk/23296]. Dunbar objects that
  whole brain rather than neocortex was used [snippet: Smithsonian above].
- **Rosati 2017, "foraging cognition".** Specific abilities track specific food features:
  chimpanzees remember hidden food locations better than bonobos; golden lion tamarins
  (dispersed foods) beat marmosets on spatial memory; fruit-eating ruffed lemurs (over 90% fruit)
  beat leaf-eating sifakas on three memory tests including recall after a week; chimpanzees are
  more patient and more risk-seeking than bonobos; across 13 primates, species travelling farther
  waited longer for larger rewards; orangutans and chimpanzees (seasonal fruit, extractive
  foraging) are risk-prone where gorillas and bonobos are not; capuchins, which use tools and
  hunt, resemble chimpanzees. Caching birds have better spatial memory and larger hippocampi
  [read: https://stolkarjen.github.io/social-intelligence/readings/Rosati17.pdf].
- **Extractive foraging (Parker and Gibson 1977).** Seasonal, local, high-energy foods hidden
  in shells or wood are proposed as the driver of manipulation and tool use; field support is
  mixed, and embedded insects were eaten mostly when fruit was scarce, as a fallback [snippet:
  https://rd.springer.com/referenceworkentry/10.1007/978-3-319-16999-6_3104-1;
  https://carta.anthropogeny.org/node/308834].
- **Cognitive buffer (Sol).** Across introduced birds, larger-brained species established more
  often, mainly through greater innovation; larger relative brains go with lower adult mortality
  in birds; a review calls the evidence "clearly insufficient" to make it a main explanation
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC556234; https://pmc.ncbi.nlm.nih.gov/articles/PMC2657766].
- File 04 (2.6) has Stephens 1991: learning pays when change happens between generations but
  regularity holds within a life.

### 3.4 Procedural worlds with ecological structure

- **Cordonnier et al. 2017.** Layered terrain and vegetation with two-way feedback between
  erosion and plant growth, validated against real terrain, usable for static scenes or change
  over time [snippet: https://cs.purdue.edu/cgvlab/www/publications/cordonnier2017authoring].
- **Ecormier-Nocca et al. 2021.** Builds a steady-state ecosystem level by level up the food
  chain: plants as cover per grid cell, animals as density per confinement region, counted in
  "population units" (for animals the smallest typical herd); each level's surplus is the food
  of the next; daily paths between resources are computed and erode trails; individuals are
  instanced only for display [read: https://www.cs.purdue.edu/homes/bbenes/papers/Nocca21ToG.pdf].
  It cites Deussen et al. 1998 (plant distributions from competition) and Makowski et al. 2019
  (layered ecosystems) [read: same].

---

## (a) Methods for joining a detailed place to a coarse map, and their documented problems

| Method | Where used | Documented consistency problem | Cost or gain |
|---|---|---|---|
| Super-individuals | Scheffer 1995; aphids | Wrong spatial pattern even when totals match; whole lump dies at once; fails below about 10,000 individuals | 100 to 300 times faster at usable scale factors 10 to 100 |
| Cohorts and replicate patches | LPJ-GUESS, Madingley, ED | No competition inside a cohort; no horizontal canopy structure | GAPPARD about 8 to 10 times faster than 100 patches |
| Switching individuals and stocks | Wallentin and Neuwirth 2017 | Positions lost on aggregation; random re-placement delayed breeding and raised collapse risk | Most aggregated design not the fastest |
| Threshold switching | Epidemic hybrids | Choosing thresholds to bound error "remains an open challenge" | |
| Equation-free / patch dynamics | Physics and chemistry | Assumes coarse numbers determine the future; "severe limitations" in implementation | Short bursts of detail stand in for long runs |
| Emulators | Calibration of agent models | Struggle with moderately complex models; not full replacements | |
| Membrane of detail with generated contents | IVE | Place-specific objects are discarded and regenerated; running processes cut and "partially evaluated" | No figures |
| Alibis on observation | Sunshine-Hill and Badler | Consistent with what was seen, not with what would have happened | |
| Online radius, offline formula | S.T.A.L.K.E.R. | Offline lacks resources (unlimited ammunition); sequel's offline layer reported missing at launch | Radius about 150 m |
| Statistical off-screen combat | X3 | About 20% losses off-screen against near-annihilation on-screen; result depends on step size and on watching | 30 s against 5 s steps |
| Pre-play history then slow background history | Dwarf Fortress | Background continues "much more slowly" than in world generation | |
| Effects first, causes invented | Caves of Qud | No causal record; coherence depends on players | Cheap |
| Store town squads, delete wanderers | Kenshi (player reports) | Named characters gone for good; guards respawn | |

## (b) Generations and population sizes that produced visible novelty

| Case | Population | Generations | What appeared |
|---|---|---|---|
| E. coli, citrate | Up to 5 × 10^8 per flask, 12 flasks | About 31,500 (one flask of 12) | New food use, via duplication; about 10^12 divisions |
| E. coli, citrate under direct selection | Lab cultures | 12 to 100 | 46 independent citrate users |
| Silver foxes | 130 founders; under 20% bred; about 45,000 in 40 years | 10 (ears, coat); 20 (35% elite); 30 (70 to 80% elite) | Tameness, floppy ears, piebald |
| Illinois corn | Field lines | 100+ | Continued response in high lines; limits in low lines |
| Sticklebacks, Cook Inlet | Lake populations | A few | Freshwater alleles from 1% to high frequency |
| Lake Washington sticklebacks | One lake | About 40 years | Fully plated 6% to 49% |
| Apple maggot fly | Wild | About 200 years | Partially isolated host races |
| Jersey red deer | Island | Median 395 (model); under 6,000 years | One sixth body weight |
| Lake Victoria cichlids | Lake | About 15,000 years (contested) | About 500 species |
| Gavrilets model | 200 to 800 in 2 to 8 demes | Several hundred to about 1,300 | Reproductive isolation; 76% of 8-deme runs split |
| Sims 1994 | 300, one fifth survive | 10 to 100 | Competing strategies and counter-strategies |
| Cheney 2013 | 30 | 1,000 | Distinct soft-body gaits |
| Cheney 2018 | 50 | Body change stops after about 50; protection keeps it going to 5,000 | 2.4 times more distinct best bodies |
| Kriegman 2018 | 30 | 10,000 | Rolling body in 25 of 30 runs with development |
| Strgar 2024 | 10,000 plus 10,000 | 1,000 | Bipeds on rough ground; about 10^7 robots |
| EcoSim | About 250,000 | About 2,500 to 3,300 | About 55 species; 2 processor-months per run |
| Ecosystem (game) | | About 10 | Capable swimmers (file 04) |

## (c) Features of food and environment linked to richer behaviour

- **Patchy in space:** foods spread over many places (fruit, dispersed prey, caches) go with
  better spatial memory and larger ranges (Milton; Rosati's chimpanzee-bonobo, tamarin-marmoset
  and lemur comparisons; caching birds).
- **Patchy in time but regular:** seasonal, ripening foods go with patience and risk-taking
  (Rosati; orangutans and chimpanzees), and learning pays when change outpaces genes but holds
  within a life (Stephens, file 04).
- **Hidden or protected:** foods in shells, wood or skins go with manipulation and tool use
  (Parker and Gibson; capuchins), often as fallback when preferred food is scarce.
- **Defended:** toxins that cap intake of any one plant force mixed diets and learning from
  after-effects (Provenza), and drive arms races (Ehrlich and Raven).
- **Diet over group size** as the better predictor of primate brain size (DeCasien), with the
  caveat that results are unstable between datasets (Powell et al.).
- **Novel or changing environments** favour larger-brained, more innovative birds (Sol), with
  evidence judged insufficient as a general explanation.
- **Spatial structure and refuges** keep predator and prey alive (file 04, 2.4), and food
  limits plus regrowth spread agents into niches (Neural MMO, file 04, 2.6).
