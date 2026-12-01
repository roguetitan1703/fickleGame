# Genomes that describe a body and its brain together: what kept producing new forms and what froze

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** How have genomes been built that describe a body and its nervous system together and
stay viable and evolvable under mutation, in nature and in simulation, and what do we know about why
some encodings keep producing new forms and others freeze?

**What the project already holds, not repeated here.** Note 08 (Question 2): selection arithmetic,
Cheney 2013 and 2018, Kriegman 2018, Strgar 2024, Evolution Gym, Sims's graphs in brief, L-systems,
NEAT species, duplication rates. Note 01: the Creatures genome and chemistry, Polyworld genes, Bibites,
EcoSim, Geb. Note 03 section 5: Zador's bottleneck, the genomic network, HyperNEAT. Where I lean on
those I say so and give their marks as recorded there.

**Marks.** [read: URL] I opened the page or PDF and it says so. [snippet: URL] only a search summary.
[memory] recalled, not checked. [calc] my arithmetic. Where a number comes from an earlier note I write
"(note NN)".

**How I read PDFs.** The page fetcher cannot decode PDFs, so for several papers I saved the PDF to a
scratch folder and ran pdftotext on it; those are marked [read] with the paper's own URL. The scratch
folder is under the session scratchpad, not in the project.

**Could not open** (details at the end): Kirschner and Gerhart 1998 (PNAS) and the book; Pigliucci 2008;
Sharma, Angelucci and Sur 2000; the Hornby and Pollack 2002 full text; the GasNet journal version
(I read the Sussex report of the same work); Jelisavcic et al. 2019; Lipson and Pollack 2000.

---

## 1. In nature: how a body and its nervous system get built so that a change stays workable

### 1.1 Facilitated variation (Kirschner and Gerhart)

I could not open the 1998 paper or the book, so this rests on a Wikipedia page I read, a search
summary, and a 2019 commentary I read in full.

- **Four parts of the theory** as the Wikipedia page lists them: (1) conserved core components such as
  DNA replication, transcription and cell-to-cell signalling; novel structures are new combinations of
  these; (2) weak regulatory linkage, where core processes are tied together by regulation that is
  easy to make and change, and a signal usually does not make the output itself but releases a process
  that was holding itself back; (3) exploratory processes, where vessels grow toward oxygen-starved
  tissue and unneeded ones shrink, and axons leave in large numbers, those that reach a target are
  kept and the rest withdraw; (4) compartments, for example ribs form on chest vertebrae and not neck
  vertebrae because the two arise in compartments that express different Hox genes
  [read: https://en.wikipedia.org/wiki/Facilitated_variation].
- **The wing example** as given there: if a mutation changes bone length or thickness, the muscles,
  nerves and blood vessels adjust without separate regulatory changes; muscle precursors position
  themselves relative to bone and skin, axons stabilise where they meet muscle, vessels grow toward
  starved limb cells [read: same page].
- **The book's chapter list** names "Weak regulatory linkage", "Exploratory behavior" and "Invisible
  anatomy"; a review describes mid-stage animal embryos as a few dozen compartments with weak links
  between them [snippet: https://harvardmagazine.com/node/2548 and the Times Higher Education review
  found by search].
- **Stated criticism.** Some evolutionary biologists doubt that it adds much to the theory
  (Charlesworth 2005 is named) [read: Wikipedia page above]; one review says the book omits inherited
  epigenetic variation [snippet: search result for the book].
- **What it does NOT show.** It is a verbal argument assembled from known developmental biology. The
  pages I read give no measurement of how much of the variation seen in a population is facilitated,
  and nothing about how often a facilitated change turns out fit.

### 1.2 The nervous system: overproduce, then keep what works

- **Hoke, Adkins-Regan, Bass, McCune and Wolfner (J. Exp. Biol. 2019)**, a commentary that applies
  the facilitated-variation properties to neural circuits. It says the nervous system "was little
  addressed" by earlier syntheses. Neural development in most animals overproduces neurons and
  synapses, then prunes them by experience; only neurons with fitting connections and activity
  survive; surviving neurons make exuberant synapses that are pruned by activity-dependent
  stabilisation. The authors argue this sampling buffers behaviour against genetic variation and
  lets cryptic variation build up. Named cases: human colour-vision pathways can partly or fully
  compensate for opsin mutations; zebrafish with extra Mauthner cells still escape effectively
  [read: https://par.nsf.gov/servlets/purl/10274977, saved and read as text].
- **A new sensor wired into old circuits.** When fruit-fly olfactory neurons came to express a new
  receptor (IR84a, which responds to fruit smells), the commentary argues weak linkage in the cell's
  signalling let those neurons use it, and because the neurons already connect to courtship circuits
  the new input reached an existing behaviour [read: same commentary]. The authors present this as a
  posited mechanism ("we posit"), not a tested one.
- **Extra eye, extra projection.** In frogs given a third eye primordium, two retinal projections
  converge on one tectal lobe and sort into eye-specific bands about 200 micrometres wide; blocking
  impulse activity with TTX or the NMDA receptor blocked the sorting; tectal guidance-molecule
  expression looked normal, suggesting the bands come from activity-driven competition
  [snippet: search summary of Law and Constantine-Paton 1981, Reh and Constantine-Paton 1985 and
  later papers; I did not open them; the pmc.ncbi.nlm.nih.gov pages returned were not read].
- **Rerouted input.** In ferrets whose retinal fibres were sent to the auditory thalamus, the
  auditory cortex got visually responsive cells arranged in orientation modules with tuning
  comparable to V1 but a less orderly map, and the pathway was functional though less sensitive; the
  same issue of Nature reports it can mediate visual behaviour
  [snippet: search summary of Sharma, Angelucci and Sur, Nature 2000 and von Melchner, Pallas and
  Sur 2000; not opened].
- **What this does NOT show.** None of these is a mutation that added a limb or an eye in a
  lineage and then watched it get wired. They are experiments that force new input onto old tissue,
  or arguments by analogy. The frog result concerns the sorting of two inputs, not whether the frog
  could use the third eye.

### 1.3 Hox genes, compartments and duplication

- Mice and humans have 39 Hox genes in four clusters on four chromosomes; the ancestral vertebrate had
  one cluster, two rounds of whole-genome duplication gave four, most teleost fish have seven or eight
  (salmon at least 13, one butterflyfish five) [read: https://en.wikipedia.org/wiki/Hox_gene].
- Hox proteins give positional identity along the head-to-tail axis rather than building segments.
  In flies one mutation can turn a haltere into a wing or an antenna into a leg; in mice two to four
  genes must be removed together for a similar change, so homeotic changes are rarely seen in
  vertebrates (the page's reading: duplicates cover for each other). In mice HOX10 genes switch off
  rib formation in the lower back; in snakes they have lost this ability [read: same page]. The
  page says Hox genes act in the nervous system and limbs but I read nothing on how neural wiring
  follows a Hox-specified region.
- **Duplication as the source of new parts.** Wagner and Altenberg summarise a proposal of
  "constructional selection": many new genes are made by chance and show a variety of effects, but
  only those that fit stay in the genome, so the pool of kept genes is itself selected [read:
  Wagner and Altenberg 1996, see 1.4]. Rates are in note 08 (Lynch and Conery; Ohno). In simulation:
  Calabretta, Nolfi, Parisi and Wagner (2000) compared three controllers for a simulated robot: a
  non-modular feed-forward net, a hardwired modular net, and a net that started with one module per
  motor and could duplicate it. Both modular forms beat the non-modular one in speed and level of
  adaptation; duplicated modules specialised much more than hardwired ones; the sequence reported was
  first a change in how the module is regulated, then adaptation of the module to the new role, after
  which the system was "locked into a functionally specialized state", which they suggest may be an
  absorption state. A copy starts identical to its original, then differentiates
  [read: https://tbb.bio.uu.nl/BINF/binflitt2007/littlinks/Clabretta.pdf, abstract and design
  sections; I did not read the result tables, so no counts].
  What this does NOT show: that duplication of a module of body plus nerves works; it concerns the
  motor part of a controller only.

### 1.4 Evolvability: what the theory papers say

- **Wagner and Altenberg 1996.** Their opening example: Friedberg (1959) tried to evolve programs by
  mutating the code and found mutation randomised behaviour so that adaptation was impossible; Koza
  succeeded by recombining branches of parse trees; the difference was the representation. They state
  the "representation problem": how to code a problem so that random variation and selection can reach
  a solution. They define modularity by few pleiotropic effects between characters serving different
  functions, with pleiotropy falling mainly within one functional complex. The map can change by
  epistatic mutations or by the creation of new genes. They say the evidence is not enough to judge
  whether the proposed population-genetic models for the origin of modularity are plausible
  [read: Wagner and Altenberg 1996, PDF at
  https://www.sccs.swarthmore.edu/users/08/bblonder/phys120/docs/wagner.pdf, read as text; summary also
  at https://dynamics.org/Altenberg/PAPERS/CAEE/]. One more point they make: selection for a better
  genotype-phenotype map is hard to maintain under recombination, because recombination mixes the
  genotypes carrying the better map apart [read: same PDF].
- **Draghi and Wagner 2008 (a model).** A simple developmental model where the pleiotropic effects of
  genes can evolve; population 600. Selection in a changing environment favoured a specific pattern
  of variability that maximised evolvability; higher-evolvability mutants were more likely to fix and
  populations of them were much harder to invade by lower ones; a nonrandom environment could select
  a modular pattern of variability; the result held with and without recombination [read: abstract and
  methods of https://draghi.biol.vt.edu/wp-content/uploads/2019/10/draghi_wagner_2008.pdf]. It is a
  model of points in a two-dimensional trait space, not an animal.
- **Parter, Kashtan and Alon 2008 (facilitated variation in silico).** Two systems: logic circuits of
  up to twelve NAND gates (population 5,000) and RNA structures of 76 bases (population 500), each 10^5
  generations. Goals switched every 20 generations among goals made of the same subgoals ("modularly
  varying goals"). After a switch, populations evolved under fixed goals took about 12 times as many
  generations and 5 times as many mutations to reach the new goal; varying-goal populations often
  adapted in one generation with 1 or 2 mutations. They beat fixed-goal populations in about 68% of
  RNA and 75% of circuit competitions on new combinations of old subgoals. What emerged: single
  positions that flip a pre-built module (weak linkage), mutations with large effect inside their
  module and small outside, lower genetic variance. Limits stated: switching too rare behaves like
  fixed goals and too fast leaves no time to store information; the high-facilitation circuits used
  more gates than optimal; under constant goals the facilitation decayed within tens of generations;
  with random (non-modular) goal switching there was "confusion" and no benefit; the advantage did not
  extend to non-modular goals [read: https://journals.plos.org/ploscompbiol/article?id=10.1371/journal.pcbi.1000206].
- **Pigliucci 2008 (Is evolvability evolvable?).** The abstract says biologists increasingly ask
  whether evolvability itself evolves, and whether by selection or as a by-product; a review of the
  term's uses. I could not open the text, so I have none of its arguments or numbers
  [snippet: https://doi.org/10.1038/nrg2278].
- **What the three do NOT show.** None has a body and a nervous system. They show that variation which
  stays inside one functional part, and that has been offered the same sub-tasks before, is what is
  preserved; the cost (extra gates, decay under constant goals) is also in the record.

### 1.5 Compact rules

Zador's argument and the genomic-network results are in note 03 section 5 (read there): about 1 GB of
genome against about 3.7 x 10^15 bits of human wiring; compression of 322x to about 3,500x with working
networks at birth; the genome decoder was trained with trained weights, which the authors call
biologically unrealistic. I add nothing to it.

---

## 2. In simulation: genomes that carry body and brain together

### 2.1 Sims 1994 (the original)

- **Built.** One genotype is a directed graph of morphological nodes; each node holds the part's size,
  joint type and limits, and a graph of neurons, sensors and effectors. Phenotype: a hierarchy of 3D
  parts. When a creature is built, each part's local circuit is copied with the part, so a repeated
  segment has "a similar but independent" local control system. Neurons and effectors may take inputs
  from sensors or neurons in the parent part or child parts. A separate set of neurons belongs to no
  part and is copied once, for global control, and can read from specific part instances. The two dozen or so
  node functions (sum, product, sin, memory, oscillate, integrate...) make the brain "a dataflow
  computer program" more than a standard net. Sensors sit in parts: joint angle, contact, photosensors
  (three) [read: https://www.cs.swarthmore.edu/~meeden/DevelopmentalRobotics/sims.pdf, saved as PDF
  and read as text].
- **How mutation keeps it viable.** The outer (body) graph is mutated first and the inner (neural)
  graphs after, "because legal values for some of their parameters (inter-node neural input sources)
  can depend on the topology of the outer graph." Steps: change parameters; add a random node (it has
  no effect until a connection points to it, and is garbage collected if none does); move connection
  pointers; add or remove connections, which is done for body nodes only, "because the number of
  inputs for each element is fixed" in the neural graphs; delete anything not reachable from the root
  body node or from an effector. In crossover, a connection that now points out of range is reassigned
  at random; grafting joins a node of one parent to a node of another. Reproduction mix: 40% mutation
  only, 30% crossover, 30% grafting. Mutation frequency is scaled inversely with graph size so that
  about one change falls on each graph [read: same PDF].
- **Population and cost** (note 08): about 300, one fifth surviving; 100 generations about 4 hours on a
  CM-5.
- **What emerged:** the swimming, walking and following creatures, and (note 08) runs that found a
  strategy in 10 to 20 generations and others that never did.
- **Limits in the record.** In the text I read, the number of neural inputs per element is fixed, so
  the body can grow without limit but a neuron's inputs cannot be added by mutation. I did not read
  the future-work section for further limits. Note 08 holds Sims's own remark that adaptation outran
  individual adaptiveness.
- **What it does NOT show.** The paper reports no test of how often a body mutation leaves the
  inherited local circuit still working; there is no number for that in what I read.

### 2.2 Bongard: gene regulatory networks that grow body and brain (Artificial Ontogeny)

- **Built.** A genome is a gene regulatory network; each cell-like unit expresses genes that may
  diffuse factors to neighbours, shape the unit, add or remove neurons and synapses, and embed touch
  or proprioceptive sensors. Neuron kinds: sensor, motor, central pattern generator, internal, bias.
  Sixty independent runs of 300 generations, population 300. The fitness function adds a shaping
  reward for creatures with at least one sensor and one motor neuron [read:
  https://meclab.w3.uvm.edu/papers/2002_CEC_Bongard.pdf, saved and read as text].
- **What emerged.** In a lesion test (suppress or force on the regulatory genes that co-regulate the
  most neural-growth genes) on the best agent of each of the 60 runs, the two runs that produced large
  locomoting agents with many parts had networks with high co-regulation among neural-growth genes and
  low co-regulation between neural-growth and shape-growth genes. In three agents, tracing back to the
  generation where the target gene first appeared, it had no effect on shape at all. One agent had
  66 active genes. Bongard's reading: "evolution can experiment with different body plans and not
  disrupt neurogenesis, and can experiment with different neural components on the same body plan",
  and he suggests early modular networks explain part of those runs' success [read: same PDF].
- **Limits.** Only 60 lesion experiments; the strong separation was in the two successful runs and he
  says future work will test how phenotypic and genotypic modularity relate; why a regulatory gene
  becomes a "master control" gene is listed as open [read: same PDF]. The success link is a
  correlation across runs, not an intervention.
- **What it does NOT show.** It does not show the separation can be made to happen; nothing about
  adding a new sensor type to a grown net; the creatures are very small in sensor variety (two kinds).

### 2.3 Generative encodings (Hornby and Pollack; Lipson and Pollack)

- **Hornby and Pollack 2002, GENRE.** A generative encoding (L-system style, reusing named components)
  for evolving body and neural controller together; against a direct encoding on locomotion it
  "rapidly produces robots with significantly greater fitness"; the authors credit useful bias and
  "viable large scale mutations" [snippet: https://api.crossref.org/works/10.1162%2F106454602320991837
  and search summaries]. The 2003 follow-up built physical modular robots with "many more components
  than previous work on body-brain evolution" [read: https://gpbib.cs.ucl.ac.uk/gp-html/hornby_2003_tRA.html,
  abstract only; no component counts]. I could not open the 2002 text, so I have no numbers
  (note 08 holds a snippet that grammar creatures had hundreds of parts).
- **Lipson and Pollack 2000** evolved bodies and neural controllers of simple robots and printed them
  [memory; not opened]. It used a direct encoding of the body.
- **What these do NOT show** in what I could read: how a controller survives a body change; the
  abstracts give no measure of how often a mutation produced a working child.

### 2.4 CPPN encodings of bodies and, in the Amsterdam work, brains tied to bodies

- Cheney 2013 (note 08): a CPPN body encoding far outperformed a direct encoding; the direct one
  "barely improves".
- **The Vrije Universiteit Amsterdam modular-robot line.** Body: a CPPN with four inputs (x, y, z and
  distance to the core) and five outputs (probability of brick, joint, empty; rotated 0 or 90 degrees)
  queried outward from a core until ten modules; the module count is capped. Brain: one three-neuron
  central pattern generator per joint, plus links between neighbouring joints; **the brain's topology
  follows the body's topology**. Brain genotype: "a fixed size array-based structure", indexed by the
  grid coordinates of joints; not every cell is used by every robot, "so their brain's genotype can
  carry additional information that could be exploited by their children with different
  morphologies" [read: https://arxiv.org/pdf/2309.13099, saved and read as text].
  This is a position-keyed lookup: a joint at a given grid place finds its weights wherever the body
  puts it.

### 2.5 Body change versus a tuned controller: Bongard 2011, Cheney 2018, Kriegman 2018

- **Bongard 2011 (PNAS).** Simulated quadruped and hexapod robots, a fixed-size recurrent neural net
  (10 and 16 motor neurons; 270 and 624 free parameters). Five regimes of body change. 5,000 trials in
  all (2 robots x 5 variants x 5 tasks x 100); each began with 400 random controllers and ran to
  success or 30 hours of CPU time. Results: when the body was changed in steps between evolutionary
  phases (legged body replacing snake-like one over generations, no change within a life), the task
  became **harder** than evolving the final body only, because the evolved nets "experience a sudden
  change in motor-sensor relationships" and fitness falls and takes many generations to recover. When
  the robot grew legs within a life (from snake-like to upright over the first two thirds, then the
  growth period shortened over phases), phototaxis was found significantly faster than with no
  change in the hardest task for the quadruped and in all five tasks for the hexapod, and the gaits
  were more robust to being pushed. His reasons: no new sensor-motor relationships are met at a phase
  switch, and ancestors with many body forms had to keep behaviour working across a wider range
  [read: https://faculty.washington.edu/minster/bio_inspired_robotics_2018/papers/bongard_morphological_change_accelerates_evolution_robust_behavior_pnas2011.pdf,
  saved and read as text].
  Limits: simulation (a physical robot was built to show the final gait transfers, with extra motors
  removed); one task, light-following; the fixed net had the same number of motor neurons for infant and
  adult bodies. What it does NOT show: that body change by mutation (as opposed to a designed schedule
  of change) behaves the same way.
- **Cheney et al. 2018 and Kriegman et al. 2018** (note 08, both read there): body shape stagnated
  after about generation 50 in 5,000 generations; protecting a new body until its controller re-adapted
  raised distance by about 47% and 86% and more than doubled the number of distinct best bodies (24
  against 10); development made robots reach the fast rolling design in 25 of 30 runs against 6 of 30,
  and body traits became fixed while control stayed plastic.

### 2.6 DERL (Gupta, Savarese, Ganguli, Fei-Fei 2021)

- **Built.** Asexual evolution of a body (a kinematic tree: one sphere head, cylinder limbs on hinge
  joints) with three kinds of mutation (grow up to 2 limbs, delete leaf limbs, change limb and joint
  properties; symmetry enforced). Each child gets a **randomly initialised controller** and learns by
  reinforcement for 5 million steps; "only morphological information is inherited". Population 576
  (kept by dropping the oldest), tournaments of 4, 288 workers of 4 CPUs (1,152 CPUs), about 4,000
  morphologies and about 10 generations on average per run, under 16 hours
  [read: https://arxiv.org/pdf/2102.02202, saved and read as text].
- **What emerged.** Fraction of stable bodies rose; energy use fell; learning time to a set fitness
  halved within 10 generations (the authors call it a morphological Baldwin effect); bodies evolved in
  harder terrain learned new tasks faster ("morphological intelligence").
- **Limits.** The text I read does not describe a limits section. The authors list as prior-work
  weaknesses: tiny search spaces, hand-built small controllers, fitness prediction, and copying
  learned information to children. What it does NOT show: any inheritance of controller form; any
  mutation of the sensors or action set (the body's sensors and joints are generated by the body
  rules and the learning net is retrained each time).

### 2.7 The Triangle of Life and lifetime learning (Eiben group; Luo and others)

- **The idea.** Newborn robots, whose inherited body and brain may not match after mutation or
  crossover, get a learning period before being judged; the mismatch problem is attributed to Eiben
  et al. 2013 [read: https://arxiv.org/pdf/2203.03967, https://arxiv.org/pdf/2111.09851].
- **Luo, Stuurman, Tomczak, Ellers, Eiben 2021/22.** With a learning infancy, speeds reached after
  eight generations needed 21 generations without; with the same 30,000 evaluations, best fitness 31.90
  against 1.92 (one run shown); the evolved bodies differed even though learning acted only on the
  brain; the "learning delta" (learned minus inherited fitness) rose steadily over 30 generations with no
  plateau. Limits: thirty generations only; Lamarckian inheritance left as future work
  [read: https://arxiv.org/pdf/2111.09851, saved and read as text].
- **Luo, Miras, Tomczak, Eiben 2023 (Lamarck's Revenge).** The learned brain values are written back
  to the genotype (Lamarckian) or not (Darwinian). Final fitness about 25% higher with Lamarckian
  inheritance; halfway through, it equalled the Darwinian end value, a saving of 2,240,000
  evaluations over 20 runs of 16 generations [calc as the paper states it]; newborns score higher
  *before* learning because their inherited brains fit their bodies better. Stated limits: small populations because of cost, simulated
  robots only, static environment; Lamarckism may hurt in a rapidly changing one
  [read: https://arxiv.org/pdf/2309.13099]. The reversible mapping is possible because the brain
  genotype is indexed by body grid coordinates (see 2.4).
- **Luo, Longhi, Eiben 2023 (brain reproduction).** Sexual brain reproduction was better under
  Darwinian inheritance, asexual better under Lamarckian; best overall was asexual plus Lamarckian;
  body shape was determined by the task, not by how brains were bred [read:
  https://arxiv.org/pdf/2303.12594, abstract].
- **What these do NOT show.** The comparison of Lamarckian and Darwinian is on one task family with a
  capped module count (ten modules), and no sensor or actuator types are added by mutation. The
  Amsterdam work I read has not tested environments that change (the 2024 paper on that was not
  read; search listing only: https://arxiv.org/pdf/2403.19545).

### 2.8 Growing networks and growing bodies

- **Neural developmental programs (Najarro, Sudhakaran, Risi 2023).** A single network updates every
  node's embedding by local message passing, and a replication network decides which nodes grow; a new
  node attaches to its parent and the parent's neighbours and starts with the mean of its parents'
  embeddings; edge weights come from another small network reading pairs of embeddings; inputs and
  outputs are fixed by position; parameter count does not grow with graph size. Evolution with
  CMA-ES (population 512): XOR solved with 4 nodes and 7 edges (14 parameters); CartPole 500 with 10
  nodes, 33 edges (162 parameters); LunarLander 116 against a 200 threshold with 16 nodes, 78 edges
  (868 parameters). By gradient: CartPole 500, MNIST 93% on 8x8 images with 98 to 106 nodes.
  Authors' limits: performance often dropped with more growth steps and the program cannot decide
  when to stop; networks can be bigger than needed and the program sometimes bigger than the network;
  no activity-dependent growth; feed-forward only in the gradient version
  [read: https://ar5iv.labs.arxiv.org/html/2307.08197]. What it does NOT show: robustness (the
  motivating claim, untested), comparison with NEAT or HyperNEAT, any body.
- **Growing neural cellular automata (Mordvintsev et al. 2020).** A 64x64 grid, 16 channels per cell
  (RGB, an alive channel, hidden ones), one shared update net of about 8,000 parameters, random
  update masks, sample pool of 1,024; training with damage made regeneration strong; growth-only
  training gave unstable results (some die out, some grow without stopping) and regeneration depended on
  the pool, the damage schedule and the chosen checkpoint. It is one target per model
  [read: https://distill.pub/2020/growing-ca/]. For a robot body: Horibe, Walker and Risi 2021 grew
  and regrew simulated soft robots with such a rule, partly regaining locomotion; a follow-up reports
  over 80% of function regained after severe damage [snippet: https://arxiv.org/abs/2102.02579v1,
  https://ar5iv.labs.arxiv.org/html/2206.06674; not opened]. What these do NOT show: a body that
  grows its own wiring.
- **Cell-based gene networks for robots.** Cussat-Blanc and Pollack: cells with gene regulatory
  networks divide, move and specialise to make robot bodies of tens of cells, built by hand afterwards
  [snippet: https://publications.ut-capitole.fr/id/eprint/26562/; not opened].

### 2.9 The artificial-life worlds (from note 01)

(All marks as in note 01.) **Creatures:** one chromosome of byte strings; gene types for brain lobes,
tracts, receptors, emitters, reactions, organs and instincts; each gene header says whether it may be
omitted, duplicated or mutated and when in life it switches on; crossover errors cause omissions and
duplications; brain and body read and write the same 256 chemicals without knowing about each other.
**Polyworld:** about 8-bit genes, group counts and connection densities, with space reserved for the
maximum number of groups "so adding a group leaves old connections intact", no weights inherited, and
Hebbian learning rates inherited per pathway; 12NG^2 + 232NG + 1,026 genes for up to 185 neurons.
**Bibites:** inputs and outputs fixed, hidden nodes and synapses evolve; organs with genetic weight
allocation. **Geb:** node labels so inputs and outputs can be added or removed without breaking
older adaptations; classed as unbounded in cumulative activity but bounded in diversity.
What these do NOT give: any measure of the share of body mutations that a brain survives.

---

## 3. Sensors and effectors that mutation can add

### 3.1 What each system does when a new input or output appears

| System | What happens to the controller | Mark |
|---|---|---|
| Sims 1994 | A sensor or effector is a node attribute inside a part; a new part brings its own local circuit; a neuron's number of inputs is fixed so connections point at existing nodes; dangling pointers in crossover are reassigned at random | read (2.1) |
| Bongard AO | Genes embed sensors, neurons and synapses in units as they grow; one body plan can take different neural parts when neural and shape genes are separate | read (2.2) |
| GasNet robot (Husbands et al.) | The camera's sampled pixels (number and position) are on the genome; the net gets one input node per specified pixel; "extremely minimal vision systems, just a few single pixel values"; population seeded with small nets and size left free; mean generations to consistent success over 10 runs: 970 to 1,305 with gas modulation, 3,305 to 5,340 without; earlier binary and veto nets about 6,000 | read (3.2) |
| NEAT | Innovation numbers line up equal structure in crossover; new structure is protected by speciation (note 08) | read, note 08 |
| Geb | Labels on nodes; inputs read outputs of matching labels, so adding or dropping senders does not break old wiring (note 01) | read, note 01 |
| Polyworld | Space reserved for maximum groups; colour-neuron counts and group counts are genes (note 01) | read, note 01 |
| Bibites | Inputs and outputs fixed and cannot mutate (note 01) | snippet, note 01 |
| Amsterdam modular robots | Brain topology made from body topology; brain genes indexed by grid coordinates | read (2.4) |
| Shared modular policies, Huang 2020 | One small module reused at each limb, seeing only that limb's sensors; 32-number messages along the body's tree; trained on 12 walker, 8 humanoid, 15 cheetah and 3 hopper variants with 20% held out; "generalizes without troubles" to unseen variants, shown in a figure only | read |
| MetaMorph, Gupta et al. 2022 | A Transformer where each limb is a token of body and sensor features; 100 training bodies and 100 held out; about 5x more sample-efficient than per-robot MLPs; 2 to 3x better when fine-tuned to new bodies; a drop in zero-shot to new bodies; removing body information fails | read |

The two modular-policy papers: **SMP** (Huang et al. 2020) agents are planar and static in shape, the
authors say; the paper has no dedicated limitations section [read:
https://ar5iv.labs.arxiv.org/html/2007.04976]. **MetaMorph** states "there is indeed a performance drop
on zero-shot generalization to new morphologies", needs a set of already-trained robots first, and
focuses on locomotion [read: https://ar5iv.labs.arxiv.org/html/2203.11931]. Neither mutates a
body; the bodies are given or are generated by a design space, and the controller is learned by
reinforcement, not evolved.

### 3.2 GasNets and an evolved eye (Husbands, Smith, Jakobi, O'Shea 1998)

I read the Sussex report of the same work. The task: a gantry robot with a camera told a triangle from
a square in noisy light and steered to the triangle. The camera sampling (how many pixels, where) was
on the genome with the network, whose size and topology were also evolved. Mean generations to
consistent success, ten runs per condition (Table 1): connection-segments scheme 1,305 with gas against
3,305 without; connection-points scheme 970 with gas against 5,340 without (four of those ten runs
were stopped at 10,000 generations without success). Earlier binary and veto networks on the same task
took about 6,000 generations. The with-gas against no-gas difference was significant in both schemes
(Mann-Whitney P 0.0089 and 0.0029). Authors' reading: gas modulation makes the search space "rich
with useful network dynamics offering many relatively short paths"; networks were seeded small and the
route found was "easy" with very low-bandwidth vision; the results depend on the task, robot, sensor
and encoding together [read: https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp498.pdf,
saved and read as text; Table 1's columns read cleanly]. What it does NOT show: a sense added during a
lineage that the controller then learns to use; the visual morphology was evolved from the start.

### 3.3 Other evolved-sense work (search summaries only)

Sensor number and placement evolved with control in a robot-team study, a hexapod, genetic programming
for corridor following, and voxel soft robots (Ferigo et al.), where sensor placement was said to
change the controller's loss landscape; a 2024 "Metasensor" proposal says most such work uses
predetermined sensor building blocks [snippet: search results; the pages listed (Nitschke group 2015,
iris.unitn.it, arxiv 2406.08005) were not read as results].

---

## 4. Bodies with internal chemistry that evolves

- **Creatures** (note 01): 256 chemicals as bare numbers; emitters, receptors and reactions are genes
  that attach to any organ, tissue or locus; half-lives are a gene; organ genes exist. Chemistry runs
  every 2 to 5 engine ticks in the three games' code. Brain and body are tied together only by shared
  chemicals. What note 01 records as going wrong in long worlds is not repeated here.
- **Hamann et al. 2010, artificial homeostatic hormone systems.** A robot of five hinged modules; the
  genome is a list of hormone rules, with up to 5 hormones; two designs, AHHS1 (four
  rule types, each with its own parameters) and AHHS2 (one rule with a floating-point index). 200
  generations, mutation rate 0.15 per gene, one run about 28 hours of CPU. Results: runs reached
  fitness 0.7 (reach the wall), 0.8 (half the modules over) and above 1 (over); 55% of AHHS2 runs with
  50 rules and 38% of AHHS1 runs with 80 rules got within 80% of the maximum; AHHS2 with 20 rules did
  badly; typically only 2 or 3 of 5 hormones and fewer than ten rules were used, and about a third of rules
  never fired. **Mutation test:** one mutation applied to each of 35 copies of an evolved controller:
  for AHHS1 most children had fitness below 0.2; for AHHS2 most stayed near the original, the stated
  design goal being "small changes in genome result in small changes in the behavior". They say whether
  AHHS2 is better in general is open [read: https://arxiv.org/pdf/1011.3912, saved and read as text].
  What it does NOT show: bodies with evolving internal chemistry that are not modules of a fixed robot;
  the number of modules was five throughout.
- **Moioli, Vargas, Von Zuben, Husbands 2008.** Two non-spatial GasNets (obstacle avoidance and
  light-seeking) are switched by an artificial endocrine system of coupled difference equations: a
  battery-linked hormone rises, crosses a threshold and replaces exploration by light-seeking, falling
  again after recharge. Evolution gave the two nets (up to 50 generations); the endocrine parameters
  were set by hand ("empirically") and the authors list evolving them as future work; the controller
  crossed to a real robot without adjustment [read: https://users.sussex.ac.uk/~philh/pubs/Moiolietal_WCCI2008.pdf,
  saved and read as text]. What it does NOT show: a hormone system that evolves with the body.
- **Bibites** (note 01): organs with genetically weighted allocation; digestion is an output neuron.
  I found nothing primary on how gene changes alter organ chemistry.
- **Nature side.** Hoke et al. give the hormone example of a novel late sensitivity to juvenile
  hormone that switched on an old plasticity module and made a new ant caste, and androgen receptor
  levels raised only in wing motor neurons and muscle in manakins [read: Hoke et al. as in 1.2]. These
  are cases where one shared chemical couples several tissues.

---

## 5. Closing three lists

### (a) Properties shared by the encodings that kept producing new viable forms

Each item names the sources that show it.

1. **A change stays inside a part, and the part carries its own wiring.** Sims's part-with-circuit;
   Bongard's separation of neural-growth genes from shape-growth genes in the two successful runs; the
   SMP and MetaMorph per-limb modules; the Amsterdam brain keyed to body coordinates; Wagner and
   Altenberg's and Parter et al.'s modules with little effect outside themselves.
2. **Repetition from a short rule, with variation.** Sims's looping nodes; L-systems (Hornby and
   Pollack); CPPNs (Cheney 2013; Amsterdam); NDP and neural cellular automata (one small rule applied
   everywhere); Zador's compression (note 03).
3. **The connection target is found by position, label or role, not by index.** Geb labels, NEAT
   innovation numbers, Amsterdam grid-coordinate brain, SMP root-and-tree messages, Polyworld
   reserved slots. Sims is the case that uses pointers and repairs them by random reassignment or
   garbage collection.
4. **A new part starts as a copy.** Duplication (Calabretta et al.; Hox clusters; Lenski's citrate
   duplication in note 08); NDP new node starts with its parent's embedding; Sims's copied local
   circuit per segment.
5. **Something after the genome fixes the fit.** Neural pruning and activity-dependent stabilisation in
   animals (Hoke et al.); learning in infancy (Luo et al.); reinforcement learning from scratch in
   every child (DERL); Hebbian rules in Polyworld; development within a life (Bongard 2011; Kriegman).
   In Luo et al. 2022 the evolved morphology also differed because the brain was treated differently.
6. **Protection or time before judgement.** Cheney 2018's protection; Triangle-of-Life infancy;
   NEAT species; Bongard's growth within a life that removed the sudden sensor-motor change.
7. **Small steps in behaviour from small steps in the genome**, measured only in Hamann et al. (35
   mutants of one evolved controller: most stayed near the parent for AHHS2, most fell below 0.2 for
   AHHS1), and implied in Wagner and Altenberg (Friedberg's programs).
8. **A shared signal that touches several tissues** (hormone, or Creatures' chemicals), shown to give
   coupling without direct gene links; the one example of failing it is Hamann's AHHS1.
9. **A changing but structured environment.** Parter et al.: gains only where goals share subgoals;
   confusion otherwise.

### (b) Recurring failures

1. **Bodies freeze when a body change breaks the tuned controller** (Cheney 2018: gross body change
   absent after generation 50; Bongard 2011: a step change between phases made the task harder).
2. **A genome change that is not local to a part scrambles behaviour** (Friedberg 1959 programs in
   Wagner and Altenberg; Hamann's AHHS1; direct encodings in Cheney 2013, which "barely improves").
3. **Growth that does not stop or collapses**: NDP performance dropped with more growth steps;
   neural cellular automata without damage training die out or never stop growing; Lenski-type
   innovations are rare (note 08).
4. **Early lock-in**: Calabretta et al.'s specialised state as an absorption state; Polyworld
   complexity plateauing at "good enough" (note 01); Parter's facilitation decaying within tens of
   generations under constant goals, and costing extra gates.
5. **Facilitation that is wasted on a non-structured world**: Parter's random switching; Luo et al.
   say Lamarckism might hurt where conditions change quickly (untested in the paper I read).
6. **Fixed interfaces**: Bibites inputs and outputs cannot mutate; Sims's neurons have a fixed number
   of inputs; DERL's learner restarts from nothing each child; Moioli's endocrine settings were hand
   set.
7. **Cost of the test**: DERL needed 1,152 CPUs for about 4,000 bodies; Hamann's 200-generation run took
   28 hours; Luo et al. say populations were small for cost.
8. **Success that rests on a designer-chosen schedule**: Bongard's growth schedule, MetaMorph's
   pre-trained robot set, Luo et al.'s ten-module cap.

### (c) What nobody has shown, in what I read

1. A single genome in which a **mutation adds a new kind of sense or limb, and a nervous system that
   was never selected for that change then wires it up by exploration** and gains from it, the
   animal case Kirschner and Gerhart argue. The nearest are the forced experiments in frogs and ferrets
   (1.2), and these are not mutations in a lineage.
2. A **count of how often a body mutation leaves the brain viable**, by encoding. Hamann's 35-mutant
   test is the only such measure I found and it concerns a controller, not a body.
3. **Controllers that gain a new input or output type by mutation while old ones keep working**,
   measured. Labels and innovation numbers are described but I found no number for their effect on
   the share of viable offspring.
4. **Hormone or internal chemistry evolving together with a changing body**; every system I read has
   fixed modules, a fixed hormone count or hand-set parameters.
5. **Duplication of a unit of body plus wiring** (a limb with its circuit) evolving in simulation;
   Calabretta et al. is motor control only.
6. **Long runs.** The learning-based work runs 10 to 30 generations (DERL about 10, Luo 30); the
   comparisons of freezing run to 5,000 generations only for single-body-type controllers (Cheney).
   I found no run that reports forms still arising after thousands of generations for a body-and-brain
   genome with lifetime learning.
7. **Activity-dependent growth in an artificial genome**: the NDP authors list its absence.
8. Whether the benefits of facilitated variation hold **without a repeating, structured set of goals**;
   Parter et al. show they do not in their models.

---

## Could not open or not read (and what I used instead)

- Kirschner and Gerhart 1998, "Evolvability" (PNAS 95:8420): pnas.org refused, PMC returned a browser
  check page; used the Wikipedia article and search summaries.
- Kirschner and Gerhart, *The Plausibility of Life* (2005): book; used reviews.
- Pigliucci 2008: Nature and philarchive returned 403; abstract in a search summary only.
- Sharma, Angelucci and Sur 2000 and von Melchner et al. 2000: Nature login page; search summary only.
- Law and Constantine-Paton 1981 and related frog papers: PMC pages listed by search, not opened.
- Hornby and Pollack 2002 full text and Lipson and Pollack 2000: not fetched; abstracts and indexes.
- Husbands et al. 1998 journal version: read the Sussex report CSRP 498 of the same work instead.
- Jelisavcic et al. 2019 (Lamarckian modular robots), Luo et al. 2024 (changing environments),
  Ferigo et al., Cussat-Blanc and Pollack, Horibe et al. (both), Bongard and Pfeifer 2003 chapter:
  search summaries only.
- Calabretta et al. 2000: abstract and design sections only; no result counts.
- Cheney 2018, Kriegman 2018, Cheney 2013, Strgar 2024, Zador 2019, Shuvaev 2024, NEAT, Clune
  modularity: not re-opened; numbers are from notes 08 and 03 with their marks.
- ar5iv and arXiv abstract pages for DERL, MetaMorph, SMP and NDP returned abstracts or wrong papers
  on first try (two wrong arXiv numbers on my side); the numbers above come from the full-text
  versions I read afterwards.
