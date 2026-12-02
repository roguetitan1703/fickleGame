# 64. A map of the fields that bear on a generated planet, and what the notes do not yet name

Research date: 2 Dec 2026. Web reading plus the project's own notes. Findings, not recommendations, and not a design.
The owner's instruction, taken literally: find what is missing.

## How to read the marks

- `[read: URL]` means I opened that page and it says the claim. Pages were read through the fetch tool, which returns a
  digest of the page, so a claim marked this way is the digest's statement; where the digest said the page did NOT
  contain something, I say so.
- `[snippet: URL]` means I saw only a search-engine summary.
- `[memory]` means I believe it from training and did not confirm it in this session. Treat these as leads.
- `[notes NN]` means the project's own research note NN says it (I read headings, counts of terms by keyword search,
  and the context of a sample of hits; I did not read the notes in full, and notes 19 to 45 were not read as asked).
- A concept count such as "0 hits" means a case-insensitive keyword search over files 01 to 18 and 46 to 58 found
  no match. A keyword miss can hide a covered idea under another name; I checked the likely alternative spellings.

## Sources I could not open, and limits of this note

- Wikipedia pages for "Metabolism-replacement system", "Dissipative adaptation", "Sensory drive" and "Thermal
  performance curve" returned 404. For those I use [memory] or a search snippet.
- Several pages were cut off by the reader (Cambrian explosion, Extended evolutionary synthesis, Dual inheritance
  theory, Red Queen hypothesis, RNA world, Horizontal gene transfer, Free energy principle): only the first 100,000
  characters were read. The Cambrian digest listed headings but not the detail of each proposed cause.
- I did not open the primary papers (Krakauer et al. 2020; Laland et al. 2014; Wray et al. 2014; Lynch 2010; Hubbell
  2001; Chesson 2018; Gánti 1971; Rosen 1991; Maturana and Varela 1980). I saw their bibliographic records or encyclopedic
  summaries only. The Krakauer paper's content below is from a search snippet.
- Files 59 to 63 did not exist in the folder when I looked. Files 19 to 45 were not read, as instructed; some
  concepts below may be covered there.
- The fetch tool's summariser sometimes could not confirm named critics (for example, it did not find Aguilera or
  Colombo in the free-energy-principle page). Where I name a critic not seen on the page, it is marked [memory].
- I did not search for the primary literature on neuroethology, developmental neuroscience, comparative psychology,
  GPU simulation or procedural generation. Those entries in Part 2 are [memory] and are kept short.

---

## Part 1. What the notes already hold (one line per file)

- 01 prior art internals: Creatures, Bibites, Polyworld, EcoSim, Geb, Ackley and Littman; recurring failure modes. [notes 01]
- 02 animal abilities and minimal models: a ladder of real abilities and the cheapest mechanism proposed for each. [notes 02]
- 03 whole-animal architectures: action selection, motivation as body chemistry, homeostasis, allostasis (Sterling). [notes 03]
- 04 world, body, scale and goals: DEB, world content, scale engineering, Gause/Huffaker predator-prey persistence. [notes 04]
- 05 making and custom: tool making, trait pools, cumulative culture models (Lewis and Laland). [notes 05]
- 06 signals, other minds, urges: signals gaining meaning from use, theory of mind, urge ranking. [notes 06]
- 07 recorder and watching: finding what is new without a designer's list; what keeps a person watching. [notes 07]
- 08 deep time and scale: joining detailed and coarse maps; generations needed for novelty; plants and rich worlds. [notes 08]
- 09 successor representations, homeostatic RL, Dyna, tile coding. [notes 09]
- 10 critic-and-doer brains and free-flow hierarchies. [notes 10]
- 11 inherited self-rewiring networks and learning classifier systems. [notes 11]
- 12 body energy, water, heat over a life; DEB; winter strategies; ageing. [notes 12]
- 13 deep-learning brain; meta-learning in recurrent state; world-model heads. [notes 13]
- 14 method: pattern-oriented modelling, ODD and TRACE, calibration and replicates; body-energy bookkeeping sources. [notes 14]
- 15 needs beyond the body: curiosity, competence, social needs, niche construction in one line. [notes 15]
- 16 habit and foresight; test batteries. [notes 16]
- 17 Tyrrell (1993) action selection. [notes 17]
- 18 the brain as a circuit of parts. [notes 18]
- 46 inherit and learn together; Baldwin effect; when evolution favours learning. [notes 46]
- 47 real brains as survival machines; neuromodulators; UAL as a marker of consciousness. [notes 47]
- 48 genomes that describe body and brain together; evolvable senses. [notes 48]
- 49 open-ended evolution (Bedau, Taylor, MODES statistics), survival as sole pressure, niche construction, culture, novelty detection. [notes 49]
- 50 food chains, fleeing, pack hunting, kleptoparasitism, what sustains a food chain; Lotka-Volterra fixes. [notes 50]
- 51 how genes build bodies; neutral networks and robustness; mutation rates per kind of change; modes of reproduction. [notes 51]
- 52 artificial bodies from building blocks; protocell-like particles; stated failures. [notes 52]
- 53 instinct and learning, one material or several. [notes 53]
- 54 Protozoa: one regulatory network that builds and runs a body; darwins and haldanes; random Boolean networks. [notes 54]
- 55 gene regulation, cell types, evolution by repurposing. [notes 55]
- 56 major transitions, multicellularity, division of labour, cancer as parasite lineage, kin versus multilevel selection. [notes 56]
- 57 how a single cell lives and decides. [notes 57]
- 58 working laws of evolution (Price equation, drift, nearly neutral theory, shifting balance), rates, species concepts, speciation, adaptive radiation, Red Queen / Court Jester / Black Queen, coevolution, genetic algorithms against real genetics. [notes 58]

The notes are strongest on three things: the animal's mind and body-energy ledger (01 to 18, 46, 47, 53), the genome to
body path (48, 51, 54, 55), and evolution's basic working laws (58). They are thin on the planet, on chemistry below the
cell, on ecology above the food chain, on large-scale evolutionary pattern, and on the question of what the instrument
measures.

---

## Part 2. The map: disciplines and the concepts a specialist would expect to see named

Each concept: a one-sentence definition, then one sentence on why it bears on this project.

### 2.1 Origin of life and protocell research

- **Autocatalytic sets and RAF theory (Kauffman; Hordijk and Steel).** A set of molecules in which every reaction is catalysed by a member of the set and every member is made from a food set; sets of this kind become likely in random reaction systems once molecular complexity is high enough [read: https://en.wikipedia.org/wiki/Autocatalytic_set]. It bears on what the "first organisms" of a generated planet could be if chemistry is simulated at all, and on whether they would be able to evolve.
- **Chemoton (Gánti).** A model of the minimal living unit with three coupled subsystems: a metabolic cycle, a membrane and a template that carries information; the metabolic cycle alone has no hereditary variation [read: https://en.wikipedia.org/wiki/Chemoton]. It states what must be coupled before selection can act on a unit.
- **Quasispecies and the error threshold (Eigen, Schuster).** Selection acts on a cloud of related sequences, and above a critical copying error the cloud loses coherence and spreads over all sequences [read: https://en.wikipedia.org/wiki/Quasispecies_model]. It bears directly on the limit to mutation rate in any simulated replicator.
- **Eigen's paradox.** Long genomes need accurate copying, and accurate copying needs enzymes that need long genomes to encode [memory]. It frames why a first replicator in a planet simulation cannot simply start with a rich genome.
- **RNA world and its rivals.** The hypothesis that self-replicating RNA preceded DNA and proteins, with open problems in prebiotic synthesis, and alternatives (metabolism-first, lipid world, RNA-peptide coevolution) [read: https://en.wikipedia.org/wiki/RNA_world]. It marks that the origin of heredity itself is an open scientific question, not a given.
- **Protocells (Szostak and others).** Lipid vesicles that grow and divide and can enclose replicating polymers [memory]. It supplies the minimal case of a "body" before cells, which this project's bodies skip.
- **Prebiotic chemistry and energy gradients (hydrothermal vents, Lane and Martin).** The idea that proton gradients across mineral membranes fed the first metabolism [memory]. It makes the point that life starts from a pre-existing disequilibrium, which a simulated planet must supply.

### 2.2 Theoretical biology of the living individual

- **Autopoiesis (Maturana, Varela).** A system that produces the components that produce it, is bounded as a unit, and is structurally coupled to its environment; critics say it neither defines nor explains life, and it says little about reproduction or evolution [read: https://en.wikipedia.org/wiki/Autopoiesis]. It offers a definition of "alive" that does not mention fitness.
- **(M,R) systems and closure to efficient causation (Rosen).** A formal model in which metabolism, repair and replacement are mutually produced, from which Rosen argued that life is not computable [memory; the Wikipedia page for this topic returned 404]. It poses the question whether a simulated organism can be alive in the sense the owner intends, as opposed to a described one.
- **Organisational closure and constraint closure (Moreno, Mossio; Kauffman).** Living systems are networks of constraints that each depend on others for their existence [memory]. It gives an operational test for "organism" that does not depend on genomes.
- **Constructor theory and the constructor theory of life (Deutsch, Marletto).** A reformulation of physics in terms of which transformations are possible or impossible, applied to why life is possible; the source page is tagged fringe and relies on the authors' own papers [read: https://en.wikipedia.org/wiki/Constructor_theory]. It is a candidate foundation for "what must a world permit for self-replicators to exist".
- **Von Neumann's universal constructor and self-reproducing automata.** An automaton with a description and a constructor that copies both, which separates the description from the machine [memory]. It is the classical statement of what a genome is for.
- **Assembly theory (Cronin, Walker).** Complexity measured as the minimum number of joining steps to build an object, proposed as a biosignature; critics say abiotic minerals exceed the proposed threshold and that it adds nothing to algorithmic complexity [read: https://en.wikipedia.org/wiki/Assembly_theory]. It is a candidate instrument for detecting "life-like products" without a designer's list, and a disputed one.
- **Free-energy principle and active inference (Friston).** A variational principle in which a system with a Markov blanket minimises free energy, with perception as inference and action as fulfilling predictions; its author has said it cannot be falsified [read: https://en.wikipedia.org/wiki/Free_energy_principle]. Critics (Aguilera and others, Colombo and Wright) question the Markov blanket's applicability to real organisms [memory]; the project's notes mention active inference in passing [notes 47].
- **Information-theoretic individuality (Krakauer, Bertschinger, Olbrich, Flack, Ay, 2020).** Individuals are aggregates that keep temporal integrity by carrying information from their past into their future; three forms are named, organismal, colonial and driven, and individuality is continuous and nested [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7244620]. It offers a measurable test for where one individual ends, which the project needs for any joined units.
- **Dissipative adaptation (England).** The claim that driven systems tend to self-organise into configurations that absorb and dissipate work efficiently [memory; page returned 404]. It is a physics-first argument for the appearance of life-like structure and is contested [memory].
- **Maximum power principle and maximum entropy production (Lotka, Odum).** Systems that organise to maximise useful energy conversion are favoured; the status as a law is called moot, and it is better viewed as a heuristic [read: https://en.wikipedia.org/wiki/Maximum_power_principle]. It is a proposed organising statement for ecosystem energetics.

### 2.3 Systems biology

- **Metabolic networks and flux balance analysis.** Metabolism as a stoichiometric network whose steady-state fluxes are found by optimisation under mass balance [memory]. It is the standard way to make "energy and matter closure" explicit in a cell model.
- **Network motifs, feedback and bistability.** Small recurring circuits (feed-forward loops, toggle switches) that give switching, memory and noise filtering [memory]. Note 55 covers regulatory networks; motif-level analysis was not seen under that name.
- **Robustness, canalisation and Waddington's landscape.** Phenotype stays stable against genetic or environmental perturbation [memory]. Covered at the level of the landscape [notes 54, 55].
- **Stochastic gene expression and noise.** Identical cells in identical environments differ because of molecular randomness, which can be selected on [memory]. It decides whether "same genome, same body" holds.

### 2.4 Evolutionary developmental biology

- **Developmental bias (Uller, Moczek, Arthur).** Development favours some phenotypic paths over others, shaping the direction and rate of evolution, with evidence from uneven snail shells and centipede segment counts [read: https://en.wikipedia.org/wiki/Developmental_bias]. It means variation is not uniformly random in phenotype space whatever the mutation process.
- **Modularity, pleiotropy, heterochrony, allometric growth.** Semi-independent developmental units, one gene affecting many traits, and shifts in timing or rate of development [memory]. Pleiotropy and modularity are touched in 51 and 55; heterochrony has 0 hits.
- **Evolvability.** The capacity of a lineage to generate heritable adaptive variation, which itself can change [memory]. Noted in 51 and 58 as robustness and neutral networks.
- **Constructive neutral evolution (Stoltzfus 1999).** Complex dependencies become entrenched by drift once an interaction makes a loss of independent function harmless, a ratchet that produces complexity without benefit and a null hypothesis for adaptive claims [read: https://en.wikipedia.org/wiki/Constructive_neutral_evolution]. It is the main counterweight to reading every complex feature as adaptation.
- **Deep homology and the toolkit.** Shared regulatory genes reused for non-homologous structures [memory]. Covered in 55 under repurposing.

### 2.5 Evolutionary theory beyond the standard synthesis

- **Extended evolutionary synthesis.** It adds developmental bias, plasticity-led evolution, niche construction, inclusive inheritance and multilevel selection to the standard account [read: https://en.wikipedia.org/wiki/Extended_evolutionary_synthesis]. The 2014 Nature exchange, Laland et al. "Yes, urgently" against Wray et al. "No, all is well", argued whether existing theory already absorbs these [snippet: https://www.doi.org/10.1038/514161A]. Note 49 cites Laland; the debate itself is not named.
- **Inclusive inheritance.** Heredity through epigenetic marks, parental effects, ecological and cultural legacies as well as genes [memory]. Epigenetics has some coverage [notes 51, 53]; ecological inheritance has 0 hits.
- **Niche construction.** Organisms alter the selective environment of their descendants [notes 15, 49].
- **Multilevel selection and kin selection.** Selection at several levels versus inclusive fitness [notes 56, 58; both mentioned as an open dispute].
- **Evolution of mutation rates (Lynch's drift-barrier hypothesis).** Mutation rate is pushed down by selection until the benefit is too small to beat drift, so larger populations evolve lower rates [read: https://en.wikipedia.org/wiki/Drift-barrier_hypothesis]. It bears on any run where the mutation rate is a fixed parameter.
- **Genetic load, mutational meltdown, Muller's ratchet.** Accumulation of harmful mutations in small or asexual populations [notes 51 for meltdown, one mention; ratchet appears 6 times in the corpus].
- **Evolutionary rescue.** A population that would go extinct persists because heritable variation allows adaptation; limited variation can block it [read: https://en.wikipedia.org/wiki/Evolutionary_rescue]. It frames what happens after a sudden environmental change.

### 2.6 Macroevolution and palaeobiology

- **Species selection (Stanley, Gould, Vrba).** Differential speciation and extinction driven by species-level properties; such properties are hard to document and clades are not independent [read: https://en.wikipedia.org/wiki/Species_selection]. It names a possible selection process that exists only at the level of lineages.
- **Disparity versus diversity.** Disparity is phenotypic variation within a group, diversity is the count of taxa; birds have nearly twice as many species as mammals but mammals span more varied forms [read: https://en.wikipedia.org/wiki/Morphological_disparity]. It is a measurement that could be applied to simulated lineages.
- **Morphospace occupation (Raup).** The portion of possible form space that real organisms fill [memory]. The question whether empty regions are impossible or merely unfilled is the structuralist-selectionist dispute [read: https://en.wikipedia.org/wiki/Developmental_bias].
- **Red Queen, Court Jester, Black Queen.** Biotic arms races against abiotic drivers against gene loss through community leakage [read: https://en.wikipedia.org/wiki/Red_Queen_hypothesis]. Named in 58.
- **Extinction selectivity and mass extinction.** Which lineages survive depends on traits at the time, and rules in mass extinctions can differ from background [memory]. One mention of mass extinction [notes 49].
- **Key innovations and adaptive radiation.** [notes 58, short].
- **Cambrian explosion: proposed causes.** Digest headings: rising oxygen, ozone, snowball Earth, seawater chemistry, predator-prey arms races, sensory and cognitive abilities, burrowing as ecosystem engineering, a complexity threshold; disputes: suddenness, preservation bias, dating error up to about a factor of two, and whether geochemical markers are cause or effect [read: https://en.wikipedia.org/wiki/Cambrian_explosion]. It is the natural test case for whether a simulation can show body-plan origination.
- **Taphonomy and the record problem.** What gets preserved is biased, so a recorded "fossil record" has a sampling model [read: same URL]. Bears on how the simulation's own record is kept.

### 2.7 Quantitative and population genetics

- **Breeder's equation, G matrix, genetic correlation.** Response to selection equals heritability times selection differential; correlated traits constrain the direction of response [memory]. Breeder's equation: 5 hits in 2 files; G matrix: 0.
- **Neutral and nearly neutral theory, drift, Wright's shifting balance.** [notes 58].
- **Linkage, recombination, epistasis, fitness landscapes.** [notes 58, 51; epistasis only 2 hits].
- **Effective population size.** The size of an idealised population with the same drift as the real one, usually far smaller than census size [memory]. The notes mention population size, not effective size under spatial structure.

### 2.8 Ecology

- **Community assembly and neutral theory (Hubbell).** Species treated as equivalent give abundance distributions by random walk, and it works mainly as a null model [read: https://en.wikipedia.org/wiki/Unified_neutral_theory_of_biodiversity]. 1 file mentions neutral theory only in the genetics sense.
- **Modern coexistence theory (Chesson).** Coexistence needs stabilising mechanisms that increase niche differences to overcome fitness differences left by equalising mechanisms; the two classes are not cleanly separable [snippet: https://www.journals.uchicago.edu/doi/10.1086/705347]. 0 hits in the notes for competitive exclusion or coexistence theory.
- **Metacommunity theory.** Four paradigms (patch dynamics, species sorting, mass effects, neutral) in which dispersal and spatial structure decide who is where [read: https://en.wikipedia.org/wiki/Metacommunity]. 0 hits.
- **Eco-evolutionary dynamics and feedbacks.** Heritable trait change that alters ecological interactions that then alter selection, with rotifer-algae chemostat and guppy mesocosm evidence [read: https://en.wikipedia.org/wiki/Eco-evolutionary_dynamics]. 0 hits for the term; Hendry is cited only for rates.
- **Ecological stoichiometry.** Mass balance of elements (C:N:P) between consumer and food; consumers hold fixed composition while plants vary, and mismatches shape growth and nutrient cycling [read: https://en.wikipedia.org/wiki/Ecological_stoichiometry]. 0 hits.
- **Ecosystem engineers.** Species that build or alter habitat, autogenic (own bodies) or allogenic (transform materials) [read: https://en.wikipedia.org/wiki/Ecosystem_engineer]. 0 hits.
- **Regime shifts and alternative stable states.** Abrupt persistent change when feedback loops flip, with hysteresis and critical slowing down as possible early warnings [read: https://en.wikipedia.org/wiki/Regime_shift]. 0 hits for the terms.
- **Food webs and trophic structure.** [notes 50, 04, short on network structure]. Network properties (connectance, trophic level, stability) were not seen.
- **Parasites, pathogens, immunity.** Parasite is a common word but the epidemiology of host-pathogen dynamics is not treated beyond cancer as a parasite lineage [notes 56]. [memory]
- **Decomposers and nutrient cycling.** 4 hits for "decompos", mostly meaning something else [notes 06].

### 2.9 Biogeography and macroecology

- **Species-area relationship and island biogeography.** S = c A^z, with the slope set by the balance of immigration and extinction and by habitat heterogeneity [read: https://en.wikipedia.org/wiki/Species%E2%80%93area_relationship]. 0 hits for the relationship; island appears 12 times in other senses.
- **Latitudinal diversity gradient, range-size distributions, abundance-body size relations.** Standard macroecological patterns that any planet-scale simulation can be tested against [memory]. 0 hits for latitudinal.
- **Extinction debt.** Delayed extinction after habitat loss [read: same URL; named only as a link]. 0 hits.

### 2.10 Physiology and ecophysiology

- **Dynamic Energy Budget theory.** Reserve, structure, maturity, reproduction buffer [notes 04, 12, 14].
- **Metabolic theory of ecology and Kleiber's law.** Metabolic rate scales with mass to about the 3/4 power and with temperature by a Boltzmann factor; the exponent (3/4 or 2/3) and the network explanation are disputed [read: https://en.wikipedia.org/wiki/Metabolic_theory_of_ecology]. Kleiber is in 3 files.
- **Thermal performance curves.** Performance of an ectotherm as a function of body temperature, with minimum, optimum and maximum [memory; page returned 404]. 0 hits; thermoregulation is in 12.
- **Allostasis and homeostasis.** [notes 03, 47].
- **Biomechanics and the square-cube law.** Surface and strength scale differently from mass, limiting body form [memory]. 0 hits for square-cube or biomechanics; locomotion 12 hits.

### 2.11 Behavioural ecology

- **Optimal foraging and the marginal value theorem.** [notes 04 or 12, one file each; short].
- **Risk-sensitive foraging, state-dependent life history.** Choice shifts with energy state and variance of outcomes [memory]. 0 hits for risk-sensitive.
- **Evolutionary game theory and ESS.** Strategies stable against invasion [memory]. Note 58 names hawk-dove (its page was a 404 there).
- **Signalling theory, handicaps, sexual selection, sensory drive.** Signals evolve with receivers' senses and the transmission environment (Endler) [memory; page returned 404]. Signalling is covered [notes 06]; sensory drive has 0 hits.
- **Sexual conflict and anisogamy.** [notes 51 for anisogamy; sexual conflict 0].
- **Evolution of senescence (Medawar, Williams, Kirkwood).** Disposable soma: investment in growth and reproduction reduces repair, and lower extrinsic mortality favours slower ageing [read: https://en.wikipedia.org/wiki/Disposable_soma_theory_of_aging]. Ageing appears in 12 as a mechanism, not as a result that depends on extrinsic mortality.

### 2.12 Neuroscience and cognition

- **Neuroethology and comparative neuroscience.** Study of how particular nervous systems solve species-specific tasks [memory]. Note 47 covers the vertebrate and insect plans.
- **Developmental neuroscience, critical periods, activity-dependent wiring.** Brain wiring is set by genetic programmes plus activity, with windows of sensitivity [memory]. Critical period: 0 hits.
- **Comparative psychology, animal cognition.** [notes 02, 47 as UAL].
- **Sleep, play, emotion.** [notes 53 and others for sleep; emotion 6 hits].

### 2.13 Social and cultural evolution

- **Dual inheritance theory and gene-culture coevolution.** Genes and culture are two interacting inheritance systems; transmission biases (conformist, prestige) and the lactase persistence example; critics doubt cultural units are true replicators [read: https://en.wikipedia.org/wiki/Dual_inheritance_theory]. Culture in notes 05, 49.
- **Cumulative culture.** [notes 05, 49].
- **Evolution of cooperation and cheating.** [notes 56 for cheaters; reciprocity 8 files].

### 2.14 Complex systems and modelling method

- **Self-organisation, criticality, phase transitions, scaling.** [notes 55, one mention of criticality; phase transition 0].
- **Computational irreducibility (Wolfram).** Some processes can be known only by running every step; criticised and refined by later work [read: https://en.wikipedia.org/wiki/Computational_irreducibility]. 0 hits. It bears on what a run can tell the owner.
- **Pattern-oriented modelling, ODD, TRACE.** [notes 14]. Pattern-oriented modelling is the field's answer to equifinality, where several models fit the same data [snippet: https://jasss.soc.surrey.ac.uk/20/2/8.html].
- **Equifinality and structural realism.** [snippet: same URL]. Not named under that word in the notes.

### 2.15 Artificial life

- **Open-ended evolution and its statistics (Bedau; Taylor; Dolson).** [notes 49, 07].
- **Artificial chemistries.** Simulated molecule-level reaction systems from which organisation can emerge [memory]. 3 hits in 1 file.
- **Digital evolution (Avida, Tierra), evolutionary robotics, morphogenetic engineering, quality-diversity.** [notes 49, 52, 07].
- **Individuality and multicellularity in artificial life.** [notes 56].

### 2.16 Machine learning that touches the project

- **Reinforcement learning, meta-learning, world models, neuroevolution, intrinsic motivation.** [notes 09, 13, 15, 16, 18]. Continual learning (catastrophic forgetting) has 0 hits and intrinsic motivation has 0 hits under that name, though curiosity is covered in 15.

### 2.17 Simulation engineering

- **Determinism, floating-point reproducibility, GPU agent simulation, level of detail, spatial data structures, procedural generation.** [notes 04, 08, 14 and project CLAUDE.md for determinism]. Physics and fluid terms are present but sparse.

### 2.18 Philosophy of biology

- **What an individual is; function (selected-effects versus causal-role); units of selection; emergence; novelty.** [memory]. Individuality and units of selection are mentioned in 56; function in the philosophical sense, 0 hits.
- **Moral status of simulated organisms.** A small literature on artificial life and suffering in simulations; some views grant status by function, others require a biological substrate, and most authors favour precaution under uncertainty [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9700595]. 0 hits for ethics or welfare.

---

## Part 3. The comparison

### List A. Covered by the notes (note number)

- Energy budgets over a life, DEB, allometry, water, heat: 04, 12, 14.
- Allostasis, homeostatic RL, motivation as body chemistry: 03, 09, 15, 18, 47.
- Action selection among many needs: 03, 10, 17.
- Habit and foresight, test batteries: 16.
- Neuromodulators, real brain evolution, UAL: 47.
- Inherited versus learned behaviour, Baldwin effect: 46, 53.
- Genome to body: gene regulation, evolution by repurposing, Hox toolkit: 48, 51, 54, 55.
- Evolutionary rates (darwins, haldanes), Price equation, drift, nearly neutral theory, shifting balance, speciation, species concepts, adaptive radiation, Red Queen, Court Jester, Black Queen, coevolution, genetic algorithms against real genetics: 58.
- Major transitions, multicellularity, division of labour, cancer as parasite lineage: 56.
- Single-cell chemistry, sensing, memory: 57.
- Open-ended evolution (Bedau, Taylor, MODES), novelty detection, recorder design: 07, 49.
- Niche construction (as an idea and a model result): 15, 49.
- Predator-prey persistence, food chains, pack hunting, kleptoparasitism: 04, 50.
- Cumulative culture models, signals, other minds: 05, 06, 49.
- Pattern-oriented modelling, ODD and TRACE, calibration: 14.
- Artificial life prior art (Creatures, Polyworld, Avida, Tierra, EcoSim, Geb): 01, 49, 52.
- Deep-learning and meta-learning agents: 13.

### List B. Mentioned only in passing

- Kauffman: only random Boolean networks, not autocatalytic sets or constraint closure (51, 54, 55).
- Individuality and units of selection: named as outcomes of transitions (49, 56); no definition of the individual for the simulation.
- Protocells: named in the transitions list and as particle structures (52, 56); the origin of the first cell is not a topic.
- Hendry: cited for rate measurement only (58); eco-evolutionary feedback not treated.
- Multilevel selection versus kin selection: one-line disputes (56, 58).
- Epigenetic and transgenerational inheritance: a few hits (51, 53), no treatment of ecological or cultural inheritance as inclusive inheritance.
- Mutation rate: per-kind rates (51) and a clock (58); no theory of its evolution.
- Mutational meltdown and Muller's ratchet: one mention and a few mentions.
- Key innovation, mass extinction: one line each (58, 49).
- Quantitative genetics: breeder's equation and heritability in passing (58, 46).
- Criticality, phase transition: one mention (55).
- Carrying capacity, Lotka-Volterra: a few lines (04, 50).
- Dispersal, island, bottleneck, founder: scattered (58, 08).
- Seasons, terrain, weather, light: present as world content (04, 08, 12); the planet as a coupled physical system is not treated.
- Symbiosis and endosymbiosis: 56 only.
- Horizontal gene transfer: 1 hit (51 or 52).
- Optimal foraging, marginal value theorem: a line each.
- Ageing and senescence: in the body ledger (12) but not as an evolved outcome.
- Level of detail: 3 hits (04, 08).
- Consciousness: UAL as marker (47).
- Artificial chemistry: 3 hits (52).

### List C. Nowhere in the notes (keyword searches returned 0 hits)

Ordered by how likely each is to change what the project should think. Items 1 to 15 get a paragraph in Part 3A.

1. Energy and mass closure of the world as a physical-thermodynamic question (thermodynamic, second law, dissipative, Prigogine, England, stoichiometry, mass conservation: all 0).
2. What the first organisms are and how heredity arises (abiogenesis, origin of life, RNA world, autocatalytic, chemoton, quasispecies, error catastrophe: all 0).
3. Individuality as a measurable property and organisational closure (autopoiesis, Maturana, Rosen's (M,R), Krakauer: 0).
4. Evolution of the mutation rate and the error threshold (drift-barrier, error catastrophe: 0; mutation rate as a parameter appears).
5. Eco-evolutionary dynamics and feedbacks as a named programme (0).
6. Biogeochemical cycles and life-environment coupling: Gaia, Daisyworld, ecosystem engineer, nutrient cycling by decomposers (Gaia, Daisyworld, ecosystem engineer, decomposer, atmosphere: 0).
7. Community-level theory: neutral theory (ecological), coexistence theory, competitive exclusion, Hutchinson niche, metacommunity (all 0).
8. Macroevolutionary pattern and its tests: species selection, disparity versus diversity, morphospace occupation, extinction selectivity (0, 0, 0).
9. Computational irreducibility, undecidability and what a simulation can predict (0).
10. Measurement validity and equifinality: that several models can give the same pattern; null models of the instrument (equifinality 0; null model 2 hits).
11. Alternative stable states, regime shifts, tipping points and resilience (0; resilience 1).
12. Constructive neutral evolution and developmental bias as non-adaptive directional forces (0, 0).
13. Disease, parasites and host-pathogen dynamics as ecological and evolutionary forces (epidemiology 2 hits; immune system and pathogen evolution not seen).
14. Sensory ecology and sensory drive, plus biomechanics and the square-cube law (0, 0).
15. Stochastic demography at small population sizes: Allee effects, extinction vortex, minimum viable population, evolutionary rescue (0, 0, 0, 0).
16. Dual inheritance and gene-culture coevolution (the term: 0; culture is covered in the specific sense of 05 and 49).
17. Thermal performance curves and ectotherm physiology (0).
18. Moral status of simulated organisms (0).
19. Eigen's paradox and genome-length limits at the origin (0).
20. Microbiome, holobiont and hologenome (0), and horizontal gene transfer as a challenge to the tree and species (1).
21. Macroecological patterns: species-area, latitudinal gradient, extinction debt (0).
22. Heterochrony and allometric development (0).
23. Evolutionary game theory and ESS formalism, sexual conflict (partial).
24. Continual learning, catastrophic forgetting (0).
25. Genetic load as a population-level quantity (0).

### List C-A. The top fifteen, one paragraph each

**1. Energy and mass closure of the world.** The question is whether the planet's physics conserves energy and matter, and what the energy source is. A living system is an open system far from equilibrium, kept so by a flux of free energy; the Lotka-Odum line says selection favours systems that maximise useful energy conversion, though the status as a law is called moot [read: https://en.wikipedia.org/wiki/Maximum_power_principle], and England's dissipative-adaptation claim argues that driven matter tends towards configurations that dissipate work well, a claim that remains contested [memory]. Ecological stoichiometry adds that energy is not enough: consumers need elements in fixed ratios, plant composition varies while animal composition is nearly fixed, and the mismatch shapes growth, life history and nutrient cycling [read: https://en.wikipedia.org/wiki/Ecological_stoichiometry]. What is disputed is whether maximum power or entropy production is a law or a heuristic. The question the project has not asked is whether anything in the simulation is conserved, and what happens to dead matter: if food appears from a rule rather than from a cycle, the system can be an energy source with no sink, and an animal's death returns nothing. Notes on energy (04, 12, 14) do the body's ledger carefully; none treats the world's ledger.

**2. What the first organisms are, and where heredity comes from.** Origin-of-life research offers rival answers: RNA-first with unresolved prebiotic synthesis problems [read: https://en.wikipedia.org/wiki/RNA_world], metabolism-first autocatalytic sets that become likely in random reaction systems at sufficient complexity, though "no agreed-upon notion of autocatalytic sets exists today" [read: https://en.wikipedia.org/wiki/Autocatalytic_set], and the chemoton, in which metabolism, membrane and template must be coupled and the metabolic cycle alone has no hereditary variation [read: https://en.wikipedia.org/wiki/Chemoton]. Eigen's paradox (accurate copying needs enzymes, which need a long genome) limits the starting genome [memory]. The dispute is which of metabolism, membrane or template came first. The unasked question: the project begins with organisms that already have a genome, a development process and a mind. If the planet is meant to generate life rather than place it, either the first organism is placed (so "generated" means from a seed organism onward) or something must produce heredity. The notes' lists of "what the first brains showed" (28) describe brains, not a first replicator.

**3. Individuality as a measurable property.** Autopoiesis defines a living unit as one that produces its own components and is bounded and coupled to its environment [read: https://en.wikipedia.org/wiki/Autopoiesis]; Rosen's (M,R) systems require closure to efficient causation [memory]; Krakauer et al. define individuals as aggregates carrying information from their past into their future, with individuality continuous, nested and possible at several levels [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7244620]. The dispute: autopoiesis is criticised as neither defining nor explaining life; Rosen's claim that life is non-computable is contested [memory]. The unasked question: when cells or bodies stick together, die, or merge, what code decides where one individual ends and what is counted as reproduction? Note 56 describes how multicellularity arose in nature and names kin versus multilevel selection, but the instrument that labels an "organism" in a run is not discussed.

**4. Evolution of the mutation rate, and the error threshold.** The error threshold is the copying error above which a quasispecies loses coherence [read: https://en.wikipedia.org/wiki/Quasispecies_model]. Lynch's drift-barrier hypothesis says selection lowers the mutation rate until further gains are below the drift limit, so larger populations evolve lower rates [read: https://en.wikipedia.org/wiki/Drift-barrier_hypothesis]. Traverse and Ochman (2016) found transcription error rates nearly equal in E. coli and its endosymbionts despite different population sizes, which is against a pure drift account [read: same URL]. The unasked question: in the planet, is the mutation rate a fixed constant, a gene, or a physical property of the world (radiation, temperature)? Small simulated populations sit near the drift barrier by construction, so a mutation rate that is evolvable could ratchet either to zero (no more evolution) or past the threshold (collapse). The notes give per-kind mutation rates from real organisms (51, 58) but no account of what stops the rate itself from being the thing that evolves.

**5. Eco-evolutionary dynamics.** A two-way influence in which heritable change alters ecological interactions that in turn change selection; evidence includes rotifer-algae chemostats, where prey evolution drove predator-prey cycles unless the algae were a single clone, and guppy mesocosms, where predation-driven evolution altered nutrient cycling and algal biomass [read: https://en.wikipedia.org/wiki/Eco-evolutionary_dynamics]. Rapid microevolution counts if it appears within a few generations. The disputes are about how common strong feedbacks are in nature, since evidence comes mostly from models and the laboratory [read: same URL]. The unasked question: the project treats environment and organism acting on each other as a design aim; the field asks for a measured feedback strength. What would show that evolution changed the ecology and the changed ecology changed selection, as opposed to two things changing together?

**6. Life-environment coupling at planet scale.** Daisyworld shows regulation of a planetary variable arising without foresight when two kinds of organism change albedo differently; critics say the effect depends on a special case and ad hoc death rate, and Dawkins argued regulation would need planetary selection [read: https://en.wikipedia.org/wiki/Daisyworld]. Ecosystem engineers change habitat by their bodies or by transforming materials [read: https://en.wikipedia.org/wiki/Ecosystem_engineer]. The Cambrian explosion's proposed causes include rising oxygen, ozone, seawater chemistry and burrowing, with dispute over cause versus consequence [read: https://en.wikipedia.org/wiki/Cambrian_explosion]. The unasked question: does life in the simulation change the physical world (atmosphere, soil, water), or is the environment a fixed backdrop with food on it? The notes' environment is seasons and terrain; "planet", "atmosphere" and "Gaia" are almost absent.

**7. Community theory.** Neutral theory treats trophically similar species as equivalent and gives abundance distributions by random walk, serving as a null model [read: https://en.wikipedia.org/wiki/Unified_neutral_theory_of_biodiversity]. Modern coexistence theory separates stabilising mechanisms (increasing niche differences) from equalising ones (reducing fitness differences), though the two classes interact [snippet: https://www.journals.uchicago.edu/doi/10.1086/705347]. Metacommunity theory asks how dispersal and space shape local composition [read: https://en.wikipedia.org/wiki/Metacommunity]. The dispute is how much structure in communities is niche and how much is chance. The unasked question: when the owner sees an ecological pattern, how would he know it is not what a neutral random process also gives? Note 14 gives pattern-oriented modelling and null models in one line, but ecology's specific null (neutral) is not there.

**8. Macroevolutionary pattern.** Species selection requires species-level properties that cause differential speciation and extinction; such properties are hard to document [read: https://en.wikipedia.org/wiki/Species_selection]. Disparity and diversity can diverge [read: https://en.wikipedia.org/wiki/Morphological_disparity]. The Red Queen holds that arms races explain constant extinction probability, the Court Jester that abiotic factors dominate, and the record fits both [read: https://en.wikipedia.org/wiki/Red_Queen_hypothesis]. The unasked question: what does the project propose to observe at the clade level, how would it measure disparity in a morphospace it never defined in advance, and is there a way to separate organism-level from species-level selection in the logs?

**9. Computational irreducibility and what a run can say.** Some processes cannot be shortcut and must be run [read: https://en.wikipedia.org/wiki/Computational_irreducibility]. Combined with replication, a simulation of evolution is a single sample, not an experiment. Rosen made a stronger claim for life itself [memory]. The unasked question: the project's goal is to observe what was never specified; if outcomes cannot be predicted, what in a run counts as a finding rather than an anecdote, and how many replicate planets are enough? The notes record replicates in method (14) but do not ask what a single unrepeatable history can show.

**10. Measurement validity and equifinality.** Several models can fit the same pattern; pattern-oriented modelling tries to narrow this by matching several patterns at once [snippet: https://jasss.soc.surrey.ac.uk/20/2/8.html]. Assembly theory's disputed index shows that a measure meant to detect life can be fooled by abiotic structure [read: https://en.wikipedia.org/wiki/Assembly_theory]. The unasked question: for each measure used to say "new" or "adapted" (MODES, phylogenetic metrics, a novelty detector), what does it return on a world in which nothing evolves, and on a world in which only drift acts? The notes list the measures (49, 07); they do not list their false-positive rates.

**11. Alternative stable states and regime shifts.** Systems with reinforcing feedbacks can flip abruptly, with hysteresis; critical slowing down may warn of it, though data demands are heavy [read: https://en.wikipedia.org/wiki/Regime_shift]. The unasked question: when the population collapses, is it a loss of persistence or a flip to another stable state, and could the run recover to the first if the cause were removed? Without this, collapse and recovery are ambiguous in a long log.

**12. Constructive neutral evolution and developmental bias.** Complexity can accumulate through drift with no benefit, as a ratchet [read: https://en.wikipedia.org/wiki/Constructive_neutral_evolution]; development biases variation so that some phenotypes are produced more often than others [read: https://en.wikipedia.org/wiki/Developmental_bias]. The dispute is whether such effects change outcomes or only constrain them, the core of the Laland-Wray exchange [snippet: https://www.doi.org/10.1038/514161A]. The unasked question: when the run shows an elaborate organ or a repeated form, how would one tell adaptation from entrenchment or bias, and does the genome-to-body map in the planet already bias variation, so that "unspecified" outcomes are biased by the map the project chose?

**13. Disease and parasitism.** Parasites and pathogens impose frequency-dependent selection and are the standard account of why sex and diversity persist [memory]. The notes cover cancer as a parasite lineage and kleptoparasitism [notes 56, 50], not infectious disease, immunity, or host-pathogen coevolution. The unasked question: are there pathogens, or can a lineage of replicators evolve to live on other organisms, and if either arises will the project recognise it, or treat it as noise?

**14. Sensory ecology and biomechanics.** Sensory drive holds that signals and senses evolve jointly with the transmission environment [memory; page returned 404]. The square-cube law and metabolic scaling limit how bodies can scale, and the exponent is disputed [read: https://en.wikipedia.org/wiki/Metabolic_theory_of_ecology]. The unasked question: do the physics of the world (light, sound, fluid, gravity) produce constraints on senses and bodies of the sort that gave real organisms their forms, or are senses and bodies free of physical cost?

**15. Small-population demography.** Evolutionary rescue depends on available variation [read: https://en.wikipedia.org/wiki/Evolutionary_rescue]; Allee effects, extinction vortices and minimum viable populations are the standard small-population concepts [memory]. The unasked question: with GPU-limited populations of thousands rather than millions, most lineages will be small; how often will extinction be demographic noise rather than selection, and will the run mistake one for the other?

---

## Part 4. Questions the notes do not answer

Each is a question with the field it comes from. None is answered here.

1. Does the simulated world conserve energy and each chemical element, and where does the energy of a dead body go? (thermodynamics, ecosystem ecology)
2. Is the energy source external and fixed, or can organisms change how much is available, as photosynthesis and chemosynthesis did? (biogeochemistry, Earth-system science)
3. What are the first organisms, and is "generated life" meant to include the origin of heredity, or begin after it? (origin-of-life research)
4. What stops the mutation rate from evolving to zero or past the error threshold? (population genetics, quasispecies theory)
5. If the mutation rate is a world parameter, what justifies its value, and how sensitive are findings to it? (evolutionary theory, modelling method)
6. How is one individual delimited when units can stick together, merge, or share parts, and who decides? (philosophy of biology, information theory of individuality)
7. What is the unit of reproduction when a body splits, buds or fuses? (theoretical biology)
8. Is there a test that an object in the simulation is alive in the autopoietic or (M,R) sense, rather than only described as such? (theoretical biology)
9. What does each "novelty" or "adaptation" measure return on a world where nothing evolves, and on a world where only drift acts? (measurement validity, artificial life)
10. How many independent replicate planets are required before a finding is more than an anecdote, given computational irreducibility? (complex systems, statistics)
11. If several structurally different rule sets reproduce the same pattern, what evidence selects between them? (pattern-oriented modelling, equifinality)
12. What would an ecological null model (neutral dynamics) predict for the abundance and diversity patterns the owner will see? (community ecology)
13. How is the feedback from organism to environment to selection measured, as opposed to correlated change? (eco-evolutionary dynamics)
14. Is a collapse followed by recovery a persistence failure or a regime shift, and how would the log distinguish them? (resilience ecology)
15. Which patterns in the run could arise from constructive neutral evolution or developmental bias rather than adaptation? (evo-devo, extended synthesis debate)
16. Does the genome-to-body map bias variation, and is that bias itself an unnoticed design choice? (evo-devo)
17. Are there pathogens or parasites, and if lineages of replicators arise that live on others, will they be recognised? (disease ecology)
18. Do light, sound, fluid, gravity and temperature impose physical limits on senses and bodies, or are they free? (sensory ecology, biomechanics, ecophysiology)
19. What are the thermal limits of each organism, and do they give climate-driven range limits and extinctions? (thermal ecology)
20. Is extinction in small populations demographic noise or selection, and how often will the run confuse them? (conservation biology, population genetics)
21. What is the effective population size in a spatially structured world with limited dispersal? (population genetics)
22. Is there inheritance beyond the genome (parental provisioning, ecological legacies, culture), and which counts as heritable for selection? (extended synthesis, dual inheritance theory)
23. What does disparity, not diversity, look like in the run, in a morphospace no one defined in advance? (palaeobiology)
24. How can selection on lineages (species selection) be separated from selection on organisms in the logs? (macroevolution)
25. How is evolved ageing explained: does death by starvation and injury alone give any selection for senescence, and what would the owner see? (life-history theory)
26. Do bodies that grow bigger encounter scaling limits (surface, strength, metabolism) that the world enforces? (allometry)
27. What does a person watching a world with unpredictable history learn that they could not learn from the logs, and what is the person for? (human-computer interaction, science communication)
28. At what point, if any, would a simulated organism have moral standing, and what was decided in advance? (philosophy of mind, ethics of artificial life)
29. How much of the "unspecified" outcome is set by the choice of physics, the genome format and the sensor set, and how would it be shown that other choices give different lineages? (artificial life, philosophy of novelty)
30. Does the same seed give the same world on a different machine, given floating point and GPU scheduling, and does a repeatable history count as the same history? (simulation engineering)
31. What distinguishes a gene lost because it is unneeded from a gene lost because another lineage supplies its product (Black Queen)? (microbial evolution)
32. Is there any process that keeps the number of distinct lineages from collapsing to a few, other than what the designer built in? (community ecology, macroevolution)

---

## Closing: the shape of what is missing

Three gaps seem larger than the others, in the sense that they sit beneath what the notes build on. First, the world is not treated as a physical system with its own budget and its own response to life. Second, the origin and the unit of life, heredity and the individual, are assumed rather than examined. Third, the instrument is not tested against worlds where nothing evolves. The rest of List C are standard topics of the fields named, each raising a question the notes do not ask.
