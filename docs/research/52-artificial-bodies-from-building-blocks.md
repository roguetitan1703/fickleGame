# Artificial bodies from building blocks: what arose, what it cost, and where "numbers of a fixed body" ends

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** In simulations and games that were actually run, how were bodies described so that new
parts, new senses and new ways of living could arise by mutation instead of being picked from a
designer's list? What arose, what did it cost to compute, and where is the line between "evolved
numbers of a fixed body" and "evolved body"?

**What the project already holds, not repeated here.** Note 48: Sims 1994 (first paper) in detail,
Bongard's artificial ontogeny, GasNet eyes, NEAT, Bibites and Polyworld gene lists, DERL, the
Amsterdam modular robots, neural cellular automata for bodies, why encodings freeze. Note 08: Cheney
2013 and 2018, Kriegman 2018, Evolution Gym in brief, selection arithmetic. Note 01: Creatures, Polyworld
genes, Bibites, EcoSim, Geb. Note 51: how real genomes build bodies and how real parts arose. Where I
lean on those I write "(note NN)" and keep their marks. I do not reopen them.

**Marks.** [read: URL] I opened the page or PDF and it says so. [snippet: URL] only a search summary or
a page stub. [memory] recalled, not checked. [calc] my arithmetic. "(note NN)" a figure taken from an
earlier note with its mark there.

**How I read PDFs.** The page fetcher cannot decode PDFs, so I saved each PDF to the session scratch
folder (outside the project) and ran pdftotext on it. Those are marked [read] with the paper's own URL.
Where the text came out in two columns I searched it by keyword and read the matching passages, not every
page; I say so where a claim rests on that. Two-column extraction also lost superscripts.

**Could not open** (full list at the end): Cell Lab and Thrive wikis (HTTP 402 or no English page), the
Bibites wiki, Framsticks' encoding papers and manual, the Misevic Avida thesis and papers, the Sapling and
Evolv.io source, the Life Engine's own notes pages, Spore's design papers, Cheney 2013 and the RoboGen and
Revolve papers.

---

## 0. A working yardstick, so the sources can be placed

The sources below all call themselves "evolved body" in some sense. They differ in what a mutation is
allowed to touch. I use six levels. They are my sorting, drawn only from what each source varied; none
of the sources states them.

1. **Numbers of a fixed body.** The parts and their layout are fixed; mutation changes sizes, strengths,
   rates, timings. (Polyworld's physiology genes; EcoSim's vision distance; Auerbach and Bongard's
   oscillator parameters; JaxLife, where only the brain evolves.)
2. **Number of copies of a fixed kind of part.** Mutation changes how many. (Polyworld's neuron groups;
   Sims's recursive limit.)
3. **Choice of kind from a designer's list, laid out freely.** Mutation picks which kind sits where; the
   list is closed. (Evolution Gym: five voxel kinds; The Life Engine: six cell kinds; Cell Lab and ALIEN:
   14 to 16 cell kinds; Sims's two dozen node functions.)
4. **Free shape from a generic unit.** The unit has no function name, only material properties; the
   shape is free. (Auerbach and Bongard's mesh bodies; Kriegman's voxels; Cheney 2013 in note 08.)
5. **Free shape plus a free internal rule per unit.** Each unit carries its own small program or
   network, and a unit's role comes from that program. (ALIEN's per-cell networks; Biomaker CA's
   per-cell network; Flow Lenia's per-cell parameter vector.)
6. **Unit, rule and unit-kinds all open.** The list of kinds itself can grow. I found no source that
   does this; see section 7(d).

The sections that follow take the sources in the order of the question. Section 7 returns to the six
levels with what each allowed and what it cost.

---

## 1. Bodies of generic units with properties

### 1.1 Sims 1994, the second paper (competition)

Note 48 holds the first Sims paper. I opened the second one.

- **Built.** Creatures evolved to win a one-on-one contest for control of a free cube, in a 3D physics
  world; body and nervous system are both genetic [read: https://www.karlsims.com/papers/alife94.pdf].
- **Encoding.** As in the first paper (note 48): a directed graph of rigid parts; each node has
  dimensions and a joint type; each connection places a child by position, orientation, scale and
  reflection, so each can be mutated alone; a recursive limit repeats segments [read: same PDF].
- **Numbers.** Populations were typically 300 with a survival ratio of 1/5; viability checks removed
  creatures with too many parts or interpenetrating parts (given zero fitness). Run in parallel on a
  Connection Machine CM-5, one fitness test per processor; the plots show 100 generations [read: same
  PDF].
- **What arose.** A "variety of methods for reaching the cube": arms out, falling forward onto it,
  inch-worm crawling, rolling, and "a few even developed leg-like appendages". Counter-strategies:
  pushing the opponent away, moving the cube and following it, covering it up. One arm-like creature used
  photosensors to follow the cube, so a sensor was taken into use. Two-armed batters (bat aside with one arm,
  catch with the other) were the most successful group [read: same PDF].
- **Stated limits.** Progress "varied widely": some species needed many generations to reach the cube
  at all, some found a strategy in 10 to 20 generations, and in one run one species won and the other
  "never evolved an effective strategy". Sims says it was "difficult to quantify" the effect of
  different competition patterns because "a simple overall measure of success is absent". Most creatures
  behaved the same whatever the opponent did; only a few were adaptive [read: same PDF].
- **The physics bug, in Sims's own words.** "Any bugs that allow energy leaks from non-conservation, or
  even round-off errors, will inevitably be discovered and exploited by the evolving creatures" [read:
  same PDF]. A later collection (section 6.2) records the cases.
- **What it does NOT show.** No count of how often a body change survived; no run beyond about 100
  generations in the plots; the parts are boxes and the sensor kinds were a short designer list.

### 1.2 Lehman and Stanley 2011: one blob, then many

- **Built.** A modern re-implementation of Sims's encoding (called ERO, nested graphs of outer body nodes
  and inner neural nodes, with NEAT-style speciation added), extended with novelty search and local
  competition [read: https://groups.csail.mit.edu/EVO-DesignOpt/gecco2011Proceedings/proceedings/p211.pdf].
- **The problem as stated.** "Evolving creatures in virtual worlds tend to converge to a single
  morphology"; "a particular run will usually converge to a single morphology" [read: same PDF].
- **Setup.** Four treatments: fitness alone, novelty alone, novelty plus global competition, novelty
  plus local competition. Population 1,000, 500 generations, 15 runs each, 15 nearest neighbours. The
  "niche space" in which novelty and local competition were measured had three axes the authors picked:
  height, mass and number of active joints [read: same PDF].
- **What arose.** Fitness alone and novelty with global competition "generally converge to a single body
  plan". Novelty alone gave diverse bodies "none of [which] are functional". Local competition kept
  many bodies, each competing only against bodies near it in that three-axis space, and had the best niche
  exploitation (p < 0.001), but a lower top speed than global competition [read: same PDF].
- **Stated limits.** The authors state the trade-off: "the most fit individuals found by local
  competition are less fit than those found by global competition". They also say rewarding raw novelty
  does not guarantee any body works [read: same PDF].
- **What it does NOT show.** The diversity measure is designer-chosen (height, mass, joints), so "many
  kinds" means "many points in a space the designers drew". Nothing about new senses; the sensor and
  effector kinds are Sims's.

### 1.3 Lessin, Fussell and Miikkulainen: a syllabus of skills

- **Built.** Sims-style creatures (segments, joints, muscles as springs, photoreceptors) taken through a
  human-written syllabus of ten learning tasks, with "encapsulation" to freeze each learned skill and
  "pandemonium" to choose between skills [read: http://nn.cs.utexas.edu/downloads/papers/lessin.gecco13.pdf].
- **Body and sensor handling.** After the first skill, segments and joints are frozen; muscles and
  photoreceptors can still be added. Photoreceptors are only allowed to appear at the stage that tests
  orientation toward a light. The authors list this freezing as a limit for uses such as combat
  [read: same PDF].
- **What arose.** The final creature performed a "fight or flight" task: orient to a light, turn toward
  or away depending on whether the target was vulnerable or dangerous, using skills that had been learned
  and locked earlier. The text says new muscle and eye placements "evolved each time the process is
  restarted" [read: same PDF].
- **Stated limits.** The syllabus is human-designed; the authors treat that as a feature ("a usefully
  abstract level"). In one stage, without extra motivation, evolution chose "a single hard-coded reaction"
  for all targets instead of telling targets apart [read: same PDF]. I found no run counts, populations or
  compute figures in the passages I read.
- **What it does NOT show.** A body that rewrote its frozen frame; a sense that arose without a stage built
  for it.

### 1.4 Auerbach and Bongard 2014: environment and body complexity

- **Built.** Bodies grown from a CPPN (a small network queried at each point of a grid, here 11 grid lines
  at 0.2 spacing in each of three dimensions); marching cubes turn the result into a triangle mesh; only
  the largest component is kept, mirrored, and two copies are joined by a capsule with two hinge joints.
  Each joint is driven by a coupled oscillator. The genome is the CPPN plus about six numbers for the
  oscillators. Evolved with CPPN-NEAT, and with NSGA-II when a cost of complexity was added [read:
  https://meclab.w3.uvm.edu/papers/2014_CompBio_Auerbach.pdf].
- **Numbers.** 50 environments (one flat control, 49 icy), 100 trials per environment and 100 matching
  control trials, about 9,800 trials in all; physics by the Open Dynamics Engine [read: same PDF].
- **What arose.** Body complexity (an information measure of the mesh) rose over time beyond what neutral
  "shadow" runs gave, so the rise was "driven". When a cost of complexity was added, complex (icy)
  environments gave more complex bodies than the flat control, though without a cost the environments
  did not differ [read: same PDF].
- **Stated limits.** The authors fixed the number of joints and the neural design "to bracket the
  question of neural complexity". They say it is "not likely that increased environmental complexity will
  select for increased morphological complexity in every case" and that mechanical complexity went down in
  the same environments where morphological complexity went up [read: same PDF].
- **What it does NOT show.** Two hinge joints in every body: the shape is evolved, the degrees of freedom
  are not. A fixed mirror symmetry. This is a clear example of level 4 with level 1 behaviour.

### 1.5 Evolution Gym (Bhatia et al. 2021)

- **Built.** A 2D soft-body benchmark. Each robot is a grid of voxels of five kinds: rigid, soft,
  horizontal actuator, vertical actuator, empty. The environment and objects use the same voxel
  scheme with passive kinds only [read: https://arxiv.org/pdf/2201.09863].
- **Encoding and search.** A material matrix on a 5 by 5 grid (5 by 7 for one task). Three outer-loop
  design methods: a plain genetic algorithm (10% chance per voxel to change, no crossover, "mutating a
  voxel type from/to empty voxel" changes the topology), Bayesian optimisation, and CPPN-NEAT. Control is
  learned by PPO, so every body is trained from scratch. Population 25; no more than 750 robot
  evaluations per algorithm; 1,000 training iterations per robot [read: same PDF].
- **Cost.** One robot "can be simulated with hundreds of steps per second" on one core of a 2.8 GHz Xeon,
  and trained "in parallel on a 4-core machine in a matter of minutes"; the authors contrast 3D finite-element
  soft-body work at "several seconds to minutes" per step [read: same PDF]. They say the simulator is
  slower than rigid-body engines such as MuJoCo.
- **What arose.** Designs that nobody drew: on a carrying task, robots with a "block-holding mechanism and
  with legs" were selected from generation 1 on, and in the lifting task a "parallel gripper-like shape
  underneath" evolved [read: same PDF]. Hand-designed bio-inspired robots lost to an algorithm's best on
  every task.
- **Stated limits.** The plain GA beat CPPN-NEAT overall, and CPPN-NEAT did poorly on manipulation; the
  authors' guess is that NEAT favours regular patterns while manipulation needs irregular substructures.
  The design space is a 5 by 5 grid, and tasks are only locomotion and manipulation [read: same PDF].
- **What it does NOT show.** Nothing about senses: the observation vector is fixed by the tool. The five
  voxel kinds are a closed list, so this is level 3.

### 1.6 Kriegman et al. 2020 and 2021: bodies that were then grown from living cells

- **2020 built.** Bodies evolved in a physics engine as aggregates of two voxel kinds, passive and
  contractile. A genome "simulates a developmental process" and is scale-free, so the resolution of a
  design can be raised. 100 independent evolutionary trials; selection on displacement in 10 s with
  randomised actuation, plus pressure for diversity between lineages. Designs passed a robustness
  filter and a build filter and were built from frog (Xenopus) stem cells; the build filter removes
  designs that are more than 50% muscle to leave room for other cell kinds [read:
  https://meclab.w3.uvm.edu/papers/2020_PNAS_Kriegman.pdf].
- **2020 what arose.** Evolution "derandomised" the global movement by changing overall shape and the
  placement of the two cell kinds. Some designs evolved a hole through the body to cut drag, and that
  topology was realised in living cells [read: same PDF].
- **2020 stated limits.** The first-pass in-silico gaits (bounding, with no part touching the ground for
  on average 47% of the cycle) could not be built, so the simulator had to be changed in two passes. Some
  pipeline steps still needed manual intervention [read: same PDF; manual-steps statement from
  snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC6994979].
- **2021 built.** The same cells, now as 3,000-cell spheroids that pile loose cells and so produce the
  next generation. This replication was found in the living cells and was not evolved: "arises
  spontaneously rather than evolving by specific selection" [read:
  https://par.nsf.gov/servlets/purl/10357814]. A computer search then evolved the progenitor shape (a CPPN
  placing voxels in a fixed volume) to get more rounds of replication. Each trial starts with 16 random
  encodings; each is copied eight times to a nine-progenitor swarm; the simulator is a GPU voxel engine;
  one evaluation is 3.5 s of simulated time, 16,366 steps of 2.14 x 10^-4 s [read: same PDF].
- **2021 results.** In four of five trials of unmodified spheroids, replication lasted one generation, in
  the fifth two; each generation's offspring were smaller and fewer until it stopped. The evolved
  semitorus ("C" shape) raised the rounds [read: same PDF]. The search summary adds up to four rounds against two for spheroids
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC8670470]; the Pac-Man comparison is from a press
  account [snippet: https://www.uvm.edu/news/story/team-builds-first-living-robots-can-reproduce].
- **What it does NOT show.** The reproduction mode did not come from mutation in the computer: the
  cells already had it. The computer only tuned the shape of the starting body. Bodies had no nervous
  system.

### 1.7 Modular robots: RoboGen, Revolve and the Amsterdam line

I could not open the RoboGen or Revolve papers. From search summaries: RoboGen (EPFL) co-evolves bodies and
brains of robots that can be printed from a small set of body components; Revolve builds robots as a
tree of building blocks attached through slots [snippet: https://github.com/lis-epfl/robogen,
https://github.com/fudavd/revolve]. The Amsterdam body encoding (CPPN to ten modules from a core, brain
indexed by body grid position) is in note 48 section 2.4. These are level 3: a designer's short list of module
kinds, and a capped count.

### 1.8 Framsticks

- **What I could read.** A stub page: bodies are assembled from building blocks named rotator, hinge,
  muscle, structure and receptor, according to a "genetic script"; brains are neural networks; users
  choose the fitness goal, mutation and crossover rates [read: https://en.wikipedia.org/wiki/Framsticks, a
  page that calls itself a stub]. A summary of the 2001 encoding comparison (Komosinski and Rotaru-Varga):
  on three simple tasks the low-level encoding gave lower fitness than two higher-level ones; the recurrent
  and developmental encodings reached similar fitness with "qualitative differences" [snippet:
  https://www.cs.put.poznan.pl/mkomosinski/site/?q=node/15].
- **Not found.** Creature counts, steps per second, how receptor kinds are chosen in the genotype. The
  Framsticks text I could reach does not give them.
- **What it does NOT show here.** Whether receptors can appear that were not in the list; I could not
  confirm either way.

---

## 2. Grown, not specified: cells, particles and chemistry

### 2.1 Biomaker CA (Randazzo and Mordvintsev 2023)

- **Built.** A 2D grid world in the style of falling-sand games, written in JAX to run on GPU or TPU. Each
  cell has a type, a state and an age; each cell sees only its 3 by 3 neighbourhood. Agent cells run
  small learned functions (the "agent logic") that choose operations: specialise into a root, leaf or
  flower, pass nutrients, spawn a neighbour cell, or trigger reproduction. A "mutator" changes the logic's
  parameters when a flower makes a seed [read: https://arxiv.org/pdf/2307.09320].
- **Encoding.** The genome is the parameter list of the shared per-cell function. Two starting logics
  are supplied: one with 300 parameters, one with more than 10,000. Basic mutator: draw new values from a
  fixed-width Gaussian, 20% chance per parameter. Adaptive mutator: doubles the parameters so each carries
  its own mutation width [read: same PDF].
- **Cost and scale.** Everything runs vectorised on accelerators. Figure tables report agent-cell counts
  of 100,000 to 1,000,000 per world, and 16 runs of 1,000 steps in parallel per candidate. Metaevolution
  used populations of 32 and 64 and 30 or 50 outer steps. The text I searched gives no wall-clock time,
  no hardware model and no grid size, so I cannot state steps per second [read: same PDF].
- **What arose.** Plant-like bodies that grow from a two-cell seed, branch, form flowers and make seeds,
  in several configurations. Different mutator and logic pairs gave different outcomes; in a
  "persistence" setting big persisting plants "often appear". Biomes of identical-rule agents formed
  stable and unstable populations [read: same PDF].
- **Stated limits.** Most important: "it is crucial to understand how unlikely it is for a random agent
  logic with random initial parameters to actually generate a fertile organism". They hand-wrote a starting
  skeleton because "most initializations and architecture will fail from the start". Every logic and
  mutator pair could go extinct if run to 10,000 steps; one run reached 38,000 steps as "a gigantic
  heap of earth" and was about to die out. The first offspring of a meta-evolved plant "create flowers in an
  explosive behavior" and "this property very quickly disappears down the descendant line"; they note that real biology fixes
  early developmental choices and their models do not. Agents cannot move well (a moving cell leaves
  the organism behind), space and time are discrete, and "compositionality of organoids is not well
  supported" [read: same PDF].
- **What it does NOT show.** A new cell kind arising: the cell kinds (root, leaf, flower, unspecialised)
  are the designers' list, and the operations (spawn, reproduce, share nutrients) are fixed. New body
  structure arises from a fixed cell menu. The reproduction mode (flower to seed) is designed. Level 3 or 5
  at best, as the cell rule is learned but the menu of cell states is not.

### 2.2 Lenia and Flow Lenia (Plantec et al. 2022)

- **Built.** A continuous cellular automaton. Flow Lenia keeps total mass constant and moves mass as a
  flow instead of adding and removing it; the update-rule parameters are put into the grid itself
  ("parameter localization") so different regions can hold different rules [read:
  https://arxiv.org/pdf/2212.07906].
- **What arose.** Creatures were found by random search and by evolution strategies for chosen
  tasks: directed motion, angular motion, motion through obstacles, chemotaxis, with 2 channels and 20 to
  25 kernels. In a multi-species run (1,024 by 1,024 grid, 144 creatures with distinct parameters, 200,000
  steps, mutation every 500 steps) "some species can take over large parts of the world by contaminating other
  species". The authors describe a creature with a "membrane" of one parameter set around a "nuclei" of
  another as "a form of symbiosis", and with a food map, division events [read: same PDF].
- **Stated limits.** Many patterns are "static or slowly moving". The intrinsic evolutionary process
  (parameters competing for matter) is proposed, not shown to make open-ended evolution. Mass
  conservation "acts as a regularizer": localised patterns are much more common than in Lenia, where most
  of the search space explodes or vanishes [read: same PDF]. I searched the text for speed and found none.
- **What it does NOT show.** Open-ended evolution (the title says "towards"). The creatures that
  sense food do so because a food channel was connected by the authors; creatures that "go towards nearby
  food sources" without training for it are reported as an observation [read: same PDF], not a counted
  result. No reproduction mode was selected: division events are shown in a figure caption.

### 2.3 Particle life, Clusters and primordial particles

- **Clusters (Ventrella, 2005), Particle Life.** Each particle type attracts or repels each other type by a
  matrix entry; different matrices give membranes, orbiting systems, swarms and lattices. No
  collision detection is needed [snippet: https://ventrella.com/Clusters, particle-life pages found by
  search]. I found no source in this family that evolves the matrix inside a running world with selection.
- **Primordial Particle Systems (Schmickl, Stefanec, Crailsheim 2016).** A single motion rule for
  self-propelled particles gives "self-structuring, self-reproducing" structures treated as protocells with
  a life cycle [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC5346932]. I read only the abstract
  summary.
- **What this family does NOT show.** A heritable description. The "body" is a pattern; what is passed to a
  copy is the physics, not a genome, so mutation changes nothing unless the matrix is itself put on a
  creature.

### 2.4 ALIEN (Christian Heinemann)

- **Built (website and README, which describe the current version 4).** Creatures are soft bodies of
  particles joined by elastic bonds. The README says 15 cell types; the project site says 14. Named
  kinds include sensor, muscle, attacker, injector, digestor, memory and communicator. Each cell runs its
  own small neural network. Offspring are built cell by cell by constructor cells reading the parent's
  genome, a blueprint of genes [read: https://alien-project.org/ and https://github.com/chrxh/alien].
- **Mutations.** They affect "neural networks, cell properties, and the genome structure", and mutation
  rates can themselves evolve ("meta-mutations") [read: README]. No fitness function: selection comes from
  limited energy, predation and competition for space [read: README].
- **Cost.** GPU physics (CUDA) with Vulkan rendering, "worlds with millions of particles in real time".
  Needs NVIDIA compute capability 7.5 or newer (RTX 20 series) or AMD RDNA2 with Vulkan 1.3. No benchmark
  figures and no stated maximum creature count [read: README and site].
- **What arose (claims).** A grazer "evolved over 38 million time steps" with no fitness function; 20
  self-copying seeds gave many lineages after four hours; the ALIFE 2024 Virtual Creatures Competition
  winner shows identical simple creatures splitting into competing clades [read: site]. The README gives
  "no quantitative experimental results".
- **Older model (version 3 docs, marked outdated by the authors).** Loop and hexagon replicators were
  hand-built, then mutated: byte-level mutation rates of 0.0000016 per step for loop replicators and 0.000001
  for hexagons; the world 1000 by 500 with about 80,000 food particles; beneficial mutations in hexagon
  replicators appeared only after "more than 10 million time steps". Larger replicators are "more sensitive
  to mutations, so their mutation rates must start very low" and small populations can fail to adapt
  [read: https://alien-project.gitbook.io/docs/dive-a-little-deeper/evolution-simulations].
- **What it does NOT show.** The sites say explaining how complexity grows from simple building blocks is a
  "long-term goal, not a result". No count of new cell kinds arising: the cell kinds are a 14 to 15 item
  list. Where cell kinds are fixed, new bodies come from rearranging and re-wiring.

### 2.5 The Life Engine

- **Built.** A grid cellular automaton. Cell kinds: mouth, producer, mover, killer, armor, eye (plus empty,
  food, wall). An organism that has eaten as many food items as it has cells tries to reproduce; the child is a
  mutated clone placed away from the parent, and if the target is blocked, reproduction fails and the food is lost.
  Mutation: change a random cell's type, lose a cell, or grow a new cell next to an old one. An organism with
  both eyes and movers gets a brain whose responses to what the eye sees (ignore, chase, retreat) are
  mappings that can mutate. Mutability itself mutates [read: https://github.com/MaxRobinsonTheGreat/LifeEngine].
- **What arose.** The author's own notes (which I could not open) are the source for eyes evolving; the
  search summary says any organism can evolve eyes [snippet: search result pointing to the Emergent Garden
  notes]. The README says nothing on grid size, performance or evolved behaviours [read: README]; the
  settings page only shows a 60 FPS target [read: https://bboettcher3.github.io/LifeEngine].
- **What it does NOT show.** Anything beyond a six-kind menu. The eye is a ray of fixed type; the brain
  appears by rule when two kinds co-occur. This is level 3, with a rule that unlocks a function when
  parts co-occur.

### 2.6 Cell Lab, Evolv.io, Species ALRE, Thrive, The Sapling, Ecosystem, Spore

I could open little here, and I keep the marks low.

- **Cell Lab: Evolution Sandbox.** A store listing says 16 cell types, 20 cell modes per genome, 22 or
  more parameters per mode, up to 1,000 cells; challenge unlocks give the player new cell kinds (the Korean
  wiki lists phagocyte, flagellocyte and neurocyte, and "programmable genome parameters") [snippet:
  https://www.taptap.io/br/app/16414 and https://namu.moe/w/%EC%85%80%EB%9E%A9]. The genome is a set of
  modes, each with its own parameters, a cell kind and split rules, per the listing; I did not find
  its mutation mechanics or whether cell kinds mutate. Evolution is described as "the realistic part".
  Note: the player unlocks kinds by passing challenges, so the menu itself grows by a designer's rule.
- **Evolv.io (Cary Huang).** Search summaries describe node-and-muscle creatures whose genome holds
  which nodes are joined by muscles, preferred angles and timings, selected on speed [snippet:
  https://thingonitsown.blogspot.com/2018/10/evolving-node-creatures.html, a related simulator; not
  confirmed as Evolv.io's code].
- **Species: Artificial Life, Real Evolution.** "Every creature is uniquely defined by its genes";
  children are mutated copies; the devs plan "new genes and body parts"; the last update was over four years
  ago [read: https://store.steampowered.com/app/774541]. A Thrive developer post says Species spawns
  creatures as fully grown juveniles; stats come from formulas, body measurements and some physics; organs
  are not modelled [read: https://revolutionarygamesstudio.com/devblog-5-thrive-vs-species].
- **Thrive.** Player evolves in an editor with a mutation-point budget; other species evolve by an abstract
  "auto-evo" algorithm; "isn't completely Darwinian" [read: the same devblog; snippet:
  https://store.steampowered.com/app/1779200/Thrive/]. Auto-evo's internals were not found.
- **The Sapling (Wessel Stoop).** Players design plants and animals or turn on random mutations; the
  developer says he simplified parts of biology; it does not appear to model organs or cells [snippet:
  https://kinesismagazine.com/2025/06/06/simulating-evolution-from-one-humble-sapling/ and the Steam page].
- **Ecosystem (Slug Disco).** Creatures "grow from synthetic DNA that encodes their skeletal structure,
  skin, joint types, and mental processes"; brains are encoded in DNA and evolve with bodies; the page says
  trailer creatures "evolved on their own and none were hand-edited"; no population counts or limits given
  [read: https://slugdisco.itch.io/ecosystem]. A blog says the animals are connected rectangular boxes and the
  maker told the blogger the creatures were not stopped from making continuous circular motions [snippet:
  https://planetfuraha.blogspot.com/2020/01]. The attribution to Tom Johnson comes from that blog; I did
  not link the two further.
- **Spore.** Critics wrote that the creature editor is a player-designed process, not selection; the player
  is the selector; Wright reportedly said random mutation was realistic but "less fun" for testers
  [snippet: https://www.scientificamerican.com/article/the-science-of-spore/ and others in the same search].
- **What this block does NOT show.** Any number on cost or any measured result. Its use here is only to
  mark where a designer's list or a player's hand sits inside the loop.

---

## 3. Sensors and effectors as evolvable parts

| System | What in the genome says what is sensed or acted with | New sense in use? | Mark |
|---|---|---|---|
| Sims 1994 | Node attributes: sensor kinds (joint angle, contact, photosensors) sit in parts; effectors are joints | One arm-like creature followed the cube with photosensors | read (1.1), note 48 |
| Lessin et al. | Muscles and photoreceptors can still be added after skills are frozen; photoreceptors allowed only at the light stage | Eyes were placed by evolution at a stage built for them | read (1.3) |
| Framsticks | Receptors are a body building block | Not found | snippet (1.8) |
| Polyworld | Counts of neurons for the red, green and blue vision channels are genes; a lighting neuron controls a brightness cap on the body; focus controls field of view | Vision use appeared in later runs (see 4.1) | read |
| Life Engine | Eye is a cell kind; the brain forms when eyes and movers are both present | Reported as evolving; not opened | read (README), snippet |
| ALIEN | Sensor, attacker, digestor, communicator are cell kinds; each cell has its own network | A sensor cell finds food in the larger replicator (old docs) | read |
| Biomaker CA | Each cell perceives its 3 by 3 neighbourhood; no sense kinds | Not applicable | read |
| Flow Lenia | A food or wall channel is added to the creature's channels by kernels chosen by the authors | Untrained creatures sometimes go to food; observation only | read |
| EcoSim | Vision distance is a gene (value); the concepts the FCM can sense are a fixed list | No | read |
| JaxLife | Fixed observation and action vector | No | read |

Details that carry weight:

- **Polyworld** [read: https://shinyverse.org/larryy/Yaeger.ALife3.pdf]: all genes are 8 bits; the genome sets
  the neuron counts for each colour channel, the number of internal groups (1 to 5), group sizes, connection
  densities. Input group count is fixed (red, green, blue vision, energy, random). Yaeger writes that
  adding a fourth group in the contiguous layout "would leave the old connections intact", and "it is
  even possible for a useful sub-component of the architecture to ride along dormant in the genes". Whether
  the vision inputs are used is left to evolution (section 4.1).
- **EcoSim** [read: https://strathprints.strath.ac.uk/90261/1/Gras-etal-AL-2009-An-individual-based-evolving-predator-prey-ecosystem-simulation.pdf]:
  each agent's genome is its fuzzy cognitive map, a weighted graph over a fixed list of named
  concepts (more than 20 are numbered in the text I read) (sensitive concepts such as distance to foes, internal ones such as fear, hunger,
  sexualNeeds, curiosity, and motor ones such as evade, eat, breed). Evolution changes the weights and the
  number of edges; the concept list does not change.
- **JaxLife** [read: https://arxiv.org/pdf/2409.00853]: the body is fixed; the agent's network (self-attention
  over entity embeddings) evolves; actions include move, eat, push, hit, reproduce.
- **Nobody shows a sense appearing that was not in a list.** In every row the sense kind is a designer's
  object, and evolution chooses whether and where to use it. The nearest to "put to use" is Sims's
  photosensor creature and Polyworld's vision strategies.

---

## 4. Different eyes and different reproduction: what was made evolvable and what won

### 4.1 Polyworld (Yaeger 1994)

- **What reproduction is.** An organism mates when it overlaps another organism and both express mating
  above a threshold; child genes come from two parents by crossover and mutation; the child's energy is the
  sum of what each parent donates [read: https://shinyverse.org/larryy/Yaeger.ALife3.pdf].
- **Evolvable reproduction genes.** Mutation rate, number of crossover points, life span and "the fraction
  of energy to offspring" are genes, placed there "to permit a kind of meta-level genetics". Yaeger notes it
  is "entirely possible for two interbreeding sub-species to be almost identical genetically, differing only
  in the amount of personal energy devoted to the reproductive process", and that Polyworld "has not yet
  been instrumented to observe for this" [read: same PDF]. So the parental-investment gene exists and
  no result on it is reported there.
- **Cost.** More than 300 organisms of up to about 200 neurons each, about 13 seconds per time step on a
  Silicon Graphics Iris 4D/240-GTX; 500 generations in about a week; 100 organisms about 4 seconds per
  step; the smallest worlds near real time at a few frames per second [read: same PDF].
- **What arose.** Recurrent strategies given names: "frenetic joggers" (run straight at full speed),
  "indolent cannibals" (stay near parents and offspring and eat the dead), "edge runners" (run the world's edge,
  reducing the world to a line) and "dervishes" (spin to avoid deadly edges). In a later simulation the
  vision system was used for the first time: grazing (stop moving when energy stops rising), and "following"
  small swarms [read: same PDF]. Yaeger writes that "all four of the earlier, simpler species' behaviors would
  be appropriate even if these vision systems did not exist".
- **Stated limits.** The code "has undergone almost continuous development" so results are "snapshots of a
  moving target"; mimicry via the colour gene was "not yet observed"; a single nutrient type is listed as a
  simplification [read: same PDF].
- **What it does NOT show.** Which reproductive mode wins. In the text I read, reproduction goes by mating
  only. There is no asexual option in the paper's behaviour list, so there was no choice to evolve.

### 4.2 EcoSim

- Agents reproduce by "interbreeding": one offspring from two parents, with an FCM that combines parental
  matrices and mutates; reproduction needs the agent's sexual-needs concept above zero; speciation
  is measured by clustering the genomes, with species not predefined [read: EcoSim PDF above]. The world is
  a 1000 by 1000 torus. Complexity cost: the more edges in the FCM, the more energy per step.
- **What it does NOT show here.** Different modes of reproduction; population and speed numbers are not in
  the text I searched. A search summary that links EcoSim to "1 million agents" was not confirmed.

### 4.3 Avida and sex

- A summary says 200 populations of digital organisms evolved for more than 10,000 generations either asexually or
  sexually, and that reproductive mode "profoundly influences" genetic architecture [snippet:
  search result for Misevic, Ofria and Lenski; Proc R Soc B 2005]. The dissertation summary says sex "can
  evolve de novo and outcompete asexual reproduction under changing environmental conditions", with up to 65%
  of populations evolving sex when the environment changed fastest [snippet: https://d.lib.msu.edu/etd/34067;
  the thesis page refused access, so this is unverified]. The same search lists a result that when
  reproductive mode and epistasis coevolve, asexuals win; I did not open it.
- **What it does NOT show here.** I could not read how mode was made evolvable or what the digital
  organisms' "bodies" were (they are programs, so the question of limbs does not arise).

### 4.4 Anisogamy models

- Johnson, White, Kangabire and Abrams (2021): a dynamical-systems model in which competition tied to the
  mean gamete size "will almost inevitably result in a stable anisogamous equilibrium", so isogamy "may
  naturally lead to anisogamy". They assume gametes fuse at random and no mating types [read:
  https://arxiv.org/pdf/2112.09244]. Their literature list shows the older line: disruptive selection (Parker,
  Baker and Smith 1972), and Bulmer and Parker's survival functions [read: same PDF intro].
- A search found no agent-based creature world in which gamete or offspring size evolved and sexes
  followed [snippet: search "evolution of anisogamy simulation"; the results were all equation models].
- **What it does NOT show.** Anything about a body.

### 4.5 Reproduction modes that were fixed by the builders

- **Asexual by design.** The Life Engine (clone with mutation); JaxLife ("since crossover for fixed-topology
  neural networks is challenging... our agents reproduce asexually", with a minimum energy to reproduce)
  [read: JaxLife PDF]; Biomaker CA (flower to seed, with mutation) [read]; ALIEN (constructor cells reading
  the genome) [read].
- **Sexual by design.** Polyworld and EcoSim, as above.
- **Evolved or chosen by selection.** I found none in the creature worlds; only Avida's reported sex result,
  and the anisogamy equations.
- **Kriegman 2021 (section 1.6)** is the one case where a reproductive mode was seen at all in a body made of
  units, and it came from the cells, not from a mutation in the computer.

---

## 5. Cost and scale, one line each

| System | Creatures | Speed or time | Hardware | Given up |
|---|---|---|---|---|
| Sims 1994 | about 300 per generation | about 100 generations in the plots | CM-5 supercomputer | one fitness test per processor; parts are boxes |
| Lehman 2011 | 1,000 | 500 generations, 15 runs per treatment | not stated in text read | niche axes chosen by designers |
| Auerbach 2014 | not listed | about 9,800 trials | university HPC | joints fixed at two; symmetry fixed |
| Evolution Gym | 25 per generation | up to 750 evaluations; hundreds of steps/s per robot | one Xeon core per sim; 4 cores in parallel | 5 by 5 grid; 2D; five kinds |
| Kriegman 2021 | swarm of 9 progenitors | 16,366 steps per trial | GPU voxel engine | no nervous system |
| Biomaker CA | 10^5 to 10^6 agent cells | not stated | GPU/TPU (JAX) | no movement; 2D; hand-written seed logic |
| Flow Lenia | 144 starting creatures | 200,000 steps, 1,024 by 1,024 grid | not stated | continuous fields, no discrete bodies |
| ALIEN | "millions of particles" | real time | RTX 20 series or newer | needs a modern GPU; no benchmark |
| Polyworld | 300+ (about 200 neurons each) | 13 s per step | SGI Iris 4D/240 (1994) | 8-bit genes; one nutrient |
| Life Engine | not stated | 60 FPS target | browser | six cell kinds |
| JaxLife | 128 agents (reported run) | not stated | single NVIDIA A100 | fixed body |
| Cell Lab | up to 1,000 cells | not stated | phone | closed cell-kind list (unlocked by challenges) |

[calc] Notes on the table: the Polyworld figure of 500 generations in a week is the paper's own; its 13 s per
step and about 500 steps of average life give about 6,500 s, or about 1.8 hours, for the whole population to
live one average life at 300 organisms [calc from the paper's figures]. JaxLife's run length reads "216 timesteps" in the
extracted text (superscript lost, probably 2^16) [read, uncertain].

What each cost buys, as the sources state it:

- **The cheapest bodies to compute are the ones with the fewest degrees of freedom.** Evolution Gym says its
  2D mass-spring voxels run in "hundreds of steps per second" while 3D soft-body finite elements need
  "several seconds to minutes" per step [read]. Kriegman's soft voxel work needed a GPU rewrite for a 3.5 s trial
  of 16,366 steps [read].
- **A shared per-cell rule keeps the genome small** (Biomaker CA: 300 to 10,000+ parameters; Flow Lenia: a
  parameter vector per cell) but pushes the cost into the world: every cell, every step, on an accelerator.
- **Many-small-bodies worlds** (Polyworld, Biomaker CA, ALIEN) pay once per creature per step; Polyworld's 1994
  cost includes rendering each organism's view at 22 by 22 pixels as well as neural updates [read: Yaeger
  PDF; the paper gives no split of the 13 s per step]. ALIEN and JaxLife moved their work to GPUs.
- **Learning each body from scratch** (Evolution Gym with PPO) is the dominating cost of that route; note 48
  holds DERL's 1,152 CPUs for about 4,000 bodies.

---

## 6. Stated failures

### 6.1 One blob, one worm, creatures all alike

- Lehman and Stanley: single-morphology convergence is "common"; fitness alone "converges to a single body
  plan"; local competition kept many bodies at a cost of top speed [read, 1.2].
- Biomaker CA: a hand-written skeleton was needed or "most trivial models or initialization will undoubtedly fail";
  runs go extinct or end as heaps of earth; flower explosions fade down the line [read, 2.1].
- Flow Lenia: many creatures are static or slow [read, 2.2]. ALIEN: larger replicators more sensitive to
  mutation; small populations fail to adapt [read, 2.4].
- Polyworld: the earliest stable species were degenerate lifestyles that shrank the world (running in lines,
  staying in place and eating the dead) [read, 4.1].
- Note 48's freeze of body change after generation 50 (Cheney 2018) is the counted case; I do not repeat
  it.

### 6.2 "Evolution found the physics bug"

From the collection by Lehman, Clune, Misevic and many co-authors, 32 anecdotes from over 50 researchers
[read: https://arxiv.org/pdf/1803.03453]:

- **Sims, falling for free.** In Sims's land creatures, fitness was average ground velocity, and instead of
  walking some evolved to be tall and fall over; later work by others on jumping gave tall static towers and
  creatures that kicked off and somersaulted [read: same PDF].
- **Sims, integration.** With a simple Euler integrator "some creatures learned to exploit that bug by quickly
  twitching small body parts" and got "free energy" to swim at unrealistic speeds; in jumping, touching two
  body corners triggered a collision error that "popped them airborne" [read: same PDF].
- **Cheney's soft robots.** The simulator reduced its time step as the cell count rose; creatures cut their
  body to a few cells to get a large step, so the bottom cells sank into the ground undetected and the
  correcting force pushed them forward as free energy. The fix was more damping, a higher minimum size and a
  changed step rule [read: same PDF].
- The collection also lists non-creature cases (a program-repair system, a flight simulator, Q*bert). The
  authors group the cases into misspecified goals, "unintended debugging" (bugs in the simulator),
  unintended regularities in data, and legitimate surprises such as a robot told not to touch the ground
  with its feet that walked on its elbows [read: same PDF].
- **What this says for generic-unit bodies.** The more freedom a body has, the more of the simulator's
  numerical cheats are reachable. Fixed bodies cannot reach most of them. No source I read counts how many
  runs ended in a cheat.

### 6.3 Fixed menus being used up, or never extended

- Evolution Gym: five voxel kinds, closed [read]. The Life Engine: six cell kinds [read]. ALIEN: 14 or 15
  [read]. Cell Lab: 16, unlocked by challenge [snippet]. Lessin: photoreceptors allowed only at a
  designed stage [read].
- Biomaker CA's authors write that their logics are "just a starting point" and that the most evolvable
  architectures are an open question [read].
- ALIEN's site calls explaining growth of complexity from simple blocks "a long-term goal" [read].
- Flow Lenia's title says "towards open-ended evolution"; the text offers it as a possibility [read].

### 6.4 Evolution tuning the test instead of the body

- Auerbach and Bongard: the cost of complexity was the lever; without it, environments did not separate
  [read, 1.4].
- Lehman: the niche axes are designer-picked, so diversity in the picked axes can rise while other
  features stay alike [read, 1.2].

---

## 7. Closing three lists, and one more

### (a) The kinds of body description, from numbers of a fixed body to grown from cells

Each entry gives what it allowed to arise and what it cost, from the sources above.

1. **Numbers of a fixed body** (Polyworld physiology genes; EcoSim vision distance; JaxLife's brain only;
   Auerbach's oscillators). Allowed: different speeds, sizes, strengths, mixes of lifestyle (Polyworld's
   named strategies); a few thousand to a few hundred thousand creatures on 1994 to 2024 hardware. Cost:
   least. A mutation almost never produces an unviable body. What never arose: a body part nobody put
   there.
2. **Counts of a fixed kind of part** (Polyworld's neuron groups, Sims's repetition limit). Allowed: bigger or
   smaller brains and visual systems; Yaeger notes unused groups can "ride along dormant". Cost: low;
   energy cost per neuron in Polyworld, per edge in EcoSim, is what stops unlimited growth.
3. **Free layout of designer-named kinds** (Evolution Gym, Life Engine, ALIEN cell kinds, Cell Lab modes,
   Sims node functions). Allowed: bodies and gripping or walking designs not drawn by hand (Evolution Gym's
   carrier with legs and holder; Sims's arm-batters; ALIEN's grazer). Cost: moderate to high depending
   on the physics (2D springs at hundreds of steps per second; ALIEN needing an RTX card). The kinds are a
   closed menu; senses only come from the menu.
4. **Free shape of generic units, with properties instead of names** (Auerbach and Bongard's meshes;
   Kriegman's voxels; Cheney 2013 in note 08). Allowed: bodies with holes, symmetries, hollow shapes,
   different gaits when costs differ. Cost: high; a body per physics run. Typical hazard: the physics
   exploit (6.2) and loss of the controller when the body changes (note 48). Limits: all of these still
   fix the number of joints or cell kinds (two hinges; two voxel kinds).
5. **Grown from cells with a rule in each cell** (Biomaker CA, Flow Lenia, ALIEN with per-cell networks).
   Allowed: branching plants with roots, leaves and flowers; membranes and nuclei; clades splitting. Cost:
   world update every cell and step on an accelerator; the genome is small. Hazard: most random rules die;
   a hand-written seed logic is needed (Biomaker); extinction (Biomaker); static bodies (Flow Lenia);
   10 million steps to the first useful mutation of a larger replicator (ALIEN's old docs).
6. **Open list of cell kinds.** None found.

**Where the line sits in what I read.** In every source an evolved body is "evolved" up to a boundary the
builders drew, and the boundary moves in this order: (i) values; (ii) counts; (iii) positions of named kinds;
(iv) shape from properties; (v) per-cell rules. Between (iv) and (v) the sources differ in a way that
matters here: in (iv), a unit's role is its material properties and its place; in (v), a unit's role is the
rule it runs. The sources that make the biggest claims for evolved bodies (Biomaker CA, ALIEN, Flow
Lenia) are at (v), and they all rely on a designer's list one level up: Biomaker's cell states, ALIEN's
14 to 15 cell kinds, Flow Lenia's channels and kernel counts. So the practical line between "evolved
numbers of a fixed body" and "evolved body" in these sources falls at **whether a mutation can change what a
unit is able to do**, and the answer in the sources is: only between members of a closed list, or by
changing a rule inside a closed set of operations.

### (b) What arose unlisted

Things the builders did not write down as targets, as the sources report them:

- Sims's arms that bat and catch, the walkers and inch-worm crawlers (1.1, read).
- A hole through the body that cut drag (Kriegman 2020, read).
- Hollow "semitorus" progenitors that sped up replication; the replication itself came from the cells (1.6, read).
- Carrier robots with legs and a block-holding mechanism, and a gripper under the body (Evolution Gym, read).
- A "membrane" of one parameter set around a "nucleus" of another, as a creature in Flow Lenia, which the
  authors call symbiosis (read).
- Untrained Flow Lenia creatures that move to food (read; observation).
- Polyworld's four degenerate lifestyles and the later grazing and following strategies (read).
- Many lineages from 20 identical self-copying ALIEN seeds in four hours; a grazer in 38 million steps (read,
  as the site's own claim).
- Roots, leaves and flowers in the right arrangement for a seed to make seeds (Biomaker CA, read), though
  those cell states were named by the designers.
- Cheats: twitching for free swimming, kicking off a corner to fly, shrinking the body to cheat the time step,
  falling over for distance, walking on elbows (6.2, read).

Not found among these: a new kind of sense, a new kind of effector, or a new way of reproducing arising by
mutation in a run of a body-and-sense world. The nearest "arose" cases for senses are uses of sensor kinds
that existed from the start.

### (c) Recurring failures

1. **Single-body convergence** unless a force against it is added (Lehman: novelty plus local competition;
   note 48: protection of new bodies).
2. **Random rules die**: needing a hand-written seed (Biomaker), hand-built replicators (ALIEN's
   older docs), manual steps in the build (Kriegman 2020).
3. **Cheating**: the more freedom, the more of the simulator's mistakes are reachable (Sims, Cheney 2013,
   Lehman et al.'s 32 cases).
4. **Menus used as the ceiling**: five, six, 14 to 16 kinds; the authors name extension as future work
   (Evolution Gym, ALIEN, Biomaker CA).
5. **Costs make runs short or the world small**: Sims's 100 generations on a supercomputer; Evolution Gym's
   750 evaluations; Biomaker's 32 to 64 populations for meta-evolution; ALIEN's need for a modern GPU.
6. **Diversity that is a property of the measure**: Lehman's three picked axes; Auerbach's information
   measure of complexity.
7. **Success that rests on a designer's staging**: Lessin's syllabus; Kriegman's build filter and
   hand-sculpted shapes; Cell Lab's unlock path; Biomaker's starting skeleton.
8. **Early developmental choices not fixed**: Biomaker's flower-explosion trait lost down the line, which the authors contrast with real biology.
9. **Slow or no payoff for large bodies**: ALIEN's larger replicators more mutation-sensitive and needing more than 10 million steps for a useful mutation.

### (d) What nobody has shown, in what I read

1. A run in which **a new kind of sense or effector arose by mutation** (not one from a list), was used, and
   was selected for. Every sense I found was a designer's object.
2. **A cell or unit kind list that itself grows** under mutation and selection. I found the opposite:
   Cell Lab's list grows by the player's progress; the others are fixed.
3. **Reproductive mode or offspring number and size evolving in a world of bodies**, with a winner reported
   and the cause traced. Avida and the equation models of anisogamy come closest, and neither has a body with
   parts. Polyworld has the investment gene and reports no measurement.
4. **A count of how often a mutation to a body made of generic units leaves a working creature**, by
   encoding. None of the papers I read prints it.
5. **Cost per creature per step** for the same body description on one stated PC: the numbers I found come from
   a 1994 workstation, a supercomputer, a Xeon core, an A100, an unnamed accelerator, and "RTX 20 or newer".
   No two are comparable.
6. **Long runs of generic-unit bodies with a nervous system** reporting new forms still appearing. The
   longest I read were ALIEN's 38 million steps (a claim with no data), Polyworld's 500 generations in a week,
   and Cheney's 5,000 generations (note 08) for single-body-type controllers.
7. **A body description in which "sense" and "limb" are not different kinds of unit.** In every source the
   two are separate cell kinds or separate parts of the genome (sensor vs muscle in ALIEN, receptor vs
   rotator in Framsticks, photosensor vs joint in Sims). Flow Lenia creatures use one kind of matter for both,
   but with channels the authors added.
8. **Evolution of reproduction mode inside a generic-unit world.** The nearest, Kriegman 2021, is a
   discovery in living cells followed by a computer search over the starting shape.

---

## Could not open or not read, and what I used instead

- **Cell Lab and Thrive wikis:** the Thrive fandom page returned HTTP 402; Cell Lab has no English source I
  could reach; used a store listing and a Korean wiki found by search, both snippets.
- **The Bibites wiki:** HTTP 402. Note 01 holds the Bibites facts I could read earlier; this reading adds
  nothing to them.
- **Framsticks:** the 2001 encoding paper, the manual and the f0 to f9 format pages: one URL returned 404;
  used a stub page and a summary.
- **Avida sex:** the MSU thesis (access limited) and the journal papers; used search summaries only, so the
  65% figure is unverified.
- **The Life Engine author's notes:** both pages returned 404; used the README and the settings page.
- **Cheney 2013:** the first URL returned a web page and not the PDF; figures are from note 08 (read there).
- **RoboGen, Revolve:** summaries only (1.7).
- **Evolv.io source, The Sapling devlogs, Spore design papers:** search summaries only.
- **Primordial Particle Systems, Clusters:** search summaries only; one arXiv number I tried first was the
  wrong paper (a Newton-method paper), which I discarded.
- **Thrive auto-evo internals, Species ALRE gene format:** not found.
- **Biomaker CA, Flow Lenia, ALIEN:** no wall-clock speed figures were in the text or pages I read; the
  absence is itself the finding.
- **EcoSim:** the 2009 paper is long; I searched by keyword and read matching passages, not the whole.
