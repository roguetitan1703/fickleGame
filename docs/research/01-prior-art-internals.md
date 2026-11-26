# Prior art, internals: how long-lived artificial-animal systems store instincts and learn

Scope: depth on internals (data structures, numbers, per-tick cost, what is fixed, inherited or learned,
how the user inspects a mind, what broke in long runs, what the authors changed). Not a broad survey.

Tags: [read: URL] = I opened that page or file and it says this. [memory] = I believe it but could not
confirm in this session. [snippet: URL] = seen only in a search-engine summary; the page itself would not
open. Numbers are quoted from the source named.

Sources I could not open: the Bibites fandom wiki (HTTP 402 on every page), the Internet Archive
(blocked for this tool), the CCDevNet "C2e Brains" archive, a hello-robotto C3 lobe guide (403), the Keele
repository copies of Channon's papers (403; I used his own site instead), and a summary of Grand's book
"Growing up with Lucy" (fetch failed). I did not read "Creation" or "Growing up with Lucy" themselves.

---

## 1. Creatures 1, 2 and 3 (Steve Grand, Millennium / CyberLife)

### 1.1 Creatures 1 brain: data structures and numbers

- Primary description: Grand, Cliff and Malhotra, Sussex tech report CSRP434 (1996). "The initial model
  contains approximately 1,000 neurons, grouped into 9 lobes, and interconnected through roughly 5,000
  synapses", all "genetically controlled". Design target: "a world with ten creatures requires the
  processing of some 20,000 neurons and 100,000 synaptic connections every second". Up to ten creatures
  ran on a Windows 95 486/66 before response time degraded.
  [read: https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp434.pdf]
- Lobe table (C1 norn): Perception 7x16=112, Drive 8x2=16, Source 8x5=40, Verb 8x2=16, Noun 20x2=40,
  General sense 8x4=32, Decision 1x16=16, Attention 5x8=40, Concept 40x16=640; total 952. Max lobe size
  1024 neurons. [read: https://creatures.wiki/Brain]
- Neuron: all neurons in a lobe share parameters: threshold, relaxation rate, rest state, input gain, and
  a "State-Variable Rule" (SVRule) that computes the new state; output = state if state > threshold, else
  0. Each cell has 0, 1 or 2 dendrite classes, each from a different source lobe (so at most two source
  lobes per lobe; the Perception lobe exists to copy several lobes into one place).
  [read: csrp434.pdf above] [read: http://zenzoa.com/creatures/c1-brains.html]
- Dendrite fields: STW (short-term weight), LTW (long-term weight), STW and LTW relaxation rates,
  susceptibility and its relaxation rate, strength (controls migration), plus four SVRules: reinforcement,
  susceptibility, strength gain, strength loss. [read: csrp434.pdf]
- SVRule format in C1: 8 codons plus 2 zero terminators; 28 operators (constants, 4 chemoreceptor values
  per lobe, state/output/threshold, summed type-0/type-1 inputs, "anded" inputs, dendrite values,
  PLUS/MINUS/TIMES/INCR/DECR). Every byte sequence is legal, so mutation cannot cause syntax errors.
  Values are kept in 0-255; decay uses 32 rate codes applied as multiply-and-shift-by-16.
  [read: http://zenzoa.com/creatures/c1-brains.html] [read: https://creatures.wiki/Brain]
- Tick order (C1): update input lobes (output = state minus threshold if positive, relax, optional
  winner-takes-all), copy perceptible lobes into Perception, update Perception, then the output lobes
  (Decision, Attention, Concept): sum source outputs times STW, clamp 0-255, run SVRule, relax, reinforce,
  winner-takes-all, migrate. [read: zenzoa.com page above]

### 1.2 How C1 decides and learns

- Concept lobe (640 cells): each cell has one to four dendrites and ANDs them, so it fires only when all its
  inputs fire; cells are wired randomly at birth and "seek out new patterns"; a biochemical loop plus two
  SVRules keep a pool of uncommitted cells while repeatedly reinforced cells stay. Perception has about
  128 inputs, so representing every combination of up to four is "unfeasibly large"; the reinforcement,
  atrophy and migration scheme records only the part of input space that turns out to matter.
  [read: csrp434.pdf]
- Decision lobe: 16 cells, one per action applied to the attended object; cells sum excitatory (type 0)
  minus inhibitory (type 1) inputs from Concept; the strongest cell wins and its action script runs when the
  winner changes. Attention is a separate winner-take-all over object classes, so the model is "verb
  object" only. [read: csrp434.pdf] Each Decision neuron has about 256 Concept connections (128 positive,
  128 negative) and Grand estimated the full connection space at about one million, of which C1 could
  afford about 5,000. [read: https://www.alanzucconi.com/2020/07/27/the-ai-of-creatures/]
- Learning signal: drives are chemicals; stimuli release "drive raisers" and "drive reducers"; genetic
  reactions turn DriveRaiser into Drive + Punishment and DriveReducer + Drive into Reward. Reward raises
  excitatory STW, Punishment raises inhibitory STW. Reducing an absent drive yields nothing, so "creatures
  learn to eat when hungry but not when full". Susceptibility rises when a dendrite carries signal into the
  firing (chosen) cell and then decays, giving a window for delayed reward. STW reacts to single episodes;
  LTW is a slow moving average that STW relaxes back to. [read: csrp434.pdf]
- Migration: dendrites whose strength falls to zero disconnect and reconnect by fixed rules. The authors:
  a more general scheme "was not possible in the time available", and an extra competitive migration
  function "has caused problems and so is currently left disconnected". [read: csrp434.pdf] Detailed
  migration styles (decision-style, concept-style with a checksum to avoid duplicate wirings) are written up
  from reverse engineering at [read: http://zenzoa.com/creatures/c1-brains.html].
- The authors' own verdict: the brain model "is not an ambitious one", "primitively Behaviorist", but
  "surprisingly free from limit cycles or irretrievable collapse into an attractor". [read: csrp434.pdf]

### 1.3 Biochemistry

- 256 chemicals, each just a number 0-255 with no built-in properties; emitters and receptors attach to any
  byte of the creature (organ, tissue, locus) so that brain and body read and write chemistry without
  knowing about each other; reactions of the form iA + jB -> kC + lD with a concentration-dependent rate.
  [read: csrp434.pdf]
- Gene byte layouts: receptor 8 bytes (organ, tissue, locus, chemical, threshold, nominal, gain, flags);
  emitter 8 bytes; reaction 9 bytes; half-lives 256 bytes (one per chemical); initial concentration 2
  bytes; C3 neuro-emitter 15 bytes. [read: https://creatures.wiki/GEN_file]
- Cost in the open-source engine: in openc2e the C3-era biochemistry runs every 4 engine ticks and applies a
  half-life decay to all 256 chemicals each time (rate = 1 - 0.5^(1/2.2^(h*32/255))); C2 biochemistry
  runs every 2 ticks ("0.2s" per the code comment, so 10 ticks/s in C2); C1 every 5.
  [read: https://raw.githubusercontent.com/openc2e/openc2e/main/src/openc2e/creatures/Biochemistry.cpp]

### 1.4 Genome

- One haploid chromosome, a byte string split by markers; parents' genes are crossed at gene boundaries;
  crossover errors cause omissions and duplications; a few point mutations; linkage is proportional to
  distance. Each gene header says which operations (omit, duplicate, mutate) are allowed, carries a
  switch-on time (the genome is "re-scanned at intervals" so genes can switch on at, e.g., puberty), and
  each gene carries both sexes' instructions with only the matching sex expressed. C1 needed about 320
  interacting genes. [read: csrp434.pdf]
- File format: marker "gene", type, subtype, ID, generation, switch-on life stage, flags (0x01 mutable,
  0x02 dupable, 0x04 deletable, 0x08 male only, 0x10 female only, 0x20 not expressed), mutability weight
  (v2/v3), variant (v3). Types: brain lobe, brain organ, brain tract; receptor, emitter, reaction,
  half-lives, initial concentration, neuro-emitter; stimulus, genus, appearance, pose, gait, instinct,
  pigment, pigment bleed, facial expression; organ. [read: https://creatures.wiki/GEN_file]
- Stimulus gene (13 bytes): stimulus, significance, input neuron, intensity, features, and four
  (chemical, amount) pairs. This is how "what an event does to the body" is inherited data.
  [read: https://creatures.wiki/GEN_file]

### 1.5 Instincts as genes

- Instinct gene (9 bytes): (lobe, cell) x3 as the situation, an action, a reinforcement chemical, an amount.
  [read: https://creatures.wiki/GEN_file] C1 norns have 19 instincts (11 reward obeying the player's
  spoken verb; the rest cover eating when hungry, resting when tired, crowding, mating push/pull, boredom);
  C2 has 44. [read: https://www.alanzucconi.com/2020/07/27/the-ai-of-creatures/]
- Installation in C1/C2, as reimplemented in openc2e (oldBrain.cpp): find the Concept neuron whose type-0
  dendrites are weakest, rewire it onto the instinct's perception neurons with LTW = STW = strength =
  instinct level; then take the weakest dendrite on the target Decision neuron (type 1 if the chemical is
  53, punishment; else type 0) and wire it from that Concept neuron at the same level. So an instinct is a
  pre-made memory written straight into the learned substrate.
  [read: https://raw.githubusercontent.com/openc2e/openc2e/main/src/openc2e/creatures/oldBrain.cpp]
- Installation in C3/DS (c2e engine), openc2e's reconstruction, which its author calls "mostly guesswork":
  while the creature is asleep and dreaming, one instinct per brain update is replayed: wipe all lobes; set
  chemical 212 (pre-REM) to 1 and tick; set 213 (REM) to 1; set the instinct's input neurons and the verb
  neuron to 1 and tick; then set the response-lobe neuron for the named drive to (amount-128)/128 and tick;
  wipe again. The ordinary learning rules then do the storing.
  [read: https://raw.githubusercontent.com/openc2e/openc2e/main/src/openc2e/creatures/CreatureAI.cpp]
  The wiki confirms instincts are learned while asleep or in the last stage of hatching ("dreaming").
  [read: https://creatures.wiki/Instinct]
- Without instincts: engineered "instinctless" C3/DS creatures "struggle to use lift buttons or vendors"
  and do not rest properly; the breed's maker later switched navigation instincts back on.
  [read: https://creatures.wiki/Instinctless]

### 1.6 Creatures 3 / Docking Station brain (c2e) and its per-tick cost

- Lobes and tracts replace C1's two-source-lobe limit; each tract maps a range of source neurons to a range
  of destination neurons and runs its own SVRules. C3/DS SVRules are small register machines: opcodes 0-68,
  16 operand types (accumulator, input neuron, dendrite, neuron, spare neuron, random, chemicals, constants).
  The C3 base genomes do not mutate their brains. [read: https://creatures.wiki/Brain]
- openc2e data structures (c2eBrain.h): neuron = 8 floats + 1 input float; dendrite = 8 floats + source and
  destination pointers; an SVRule = 16 instructions of 3 bytes (opcode, operand type, operand) from a
  48-byte gene field; each lobe and each tract has an init rule and an update rule. Lobe gene 121 bytes,
  tract gene 132 bytes.
  [read: https://raw.githubusercontent.com/openc2e/openc2e/main/src/openc2e/creatures/c2eBrain.h]
  [read: https://creatures.wiki/GEN_file]
- Tick: the brain updates every 4 engine ticks. For each lobe, the update rule (and the init rule if
  "init rule always" is set) runs on every neuron; for each tract the same runs on every dendrite; then the
  engine reads the attention and decision lobes' winning ("spare") neuron. So the cost per brain update is
  about (neurons + dendrites) x (up to 2 rules x 16 interpreted instructions), each touching about 32-36
  bytes. A code comment on the tract tick reads "TODO: reward/punishment? anything else? scary brains!",
  i.e. the reimplementation is incomplete. [read: c2eBrain.cpp and CreatureAI.cpp at the openc2e URLs above]
  I could not find a primary count of total neurons and dendrites in the standard C3 norn.
- What C3 actually learns: the combination lobe has rows = actions and columns = object classes; its only
  learnable input in all known base genomes is the drive lobe; weights record "doing action to object
  changed drive by amount", not conditions such as "I am carrying something". Vision, verb/noun, smell
  and friend-or-foe inputs are fixed reflexes. [read: https://creatures.wiki/Combination_lobe]
- Inspection by users: the Genetics Kit shows and edits genes and instincts; brain viewers exist for C1 and
  later games; CAOS script can read lobes. [read: https://creatures.wiki/Instinct]
  [read: https://creatures.wiki/Brain]

### 1.7 What went wrong in long-running worlds, and the community's fixes

- OHSS ("One Hour Stupidity Syndrome", original Creatures 2): after about an hour norns would wallbonk and
  forget how to eat and sleep. Lis Morris traced it to too much reward and punishment chemical building
  up, so decisions were rewarded "more or less randomly". She tested it with a norn given no reward or
  punishment from tickles, slaps or drive changes. Chris Double found norns also could not let need
  outrank distractions. Because norns could not sleep properly they also missed their instinct training.
  Fixes: Canny Norns (Morris and Double), Nova Subterra (LummoxJR argued the concept lobe was too small
  relative to perception and reused decision learning to drive attention), Washu.
  [read: https://creatures.wiki/OHSS] [read: https://creatures.wiki/Instinct]
- Canny Norns: "79 alterations" to the C2 genome; three new lobes (Echo, Search, Choice) so a norn can
  identify a need, learn which object affects which drive, and search for it; the Akamai variant has a
  larger concept lobe and lives ten hours instead of five. [read: https://creatures.wiki/Canny_Norns]
- Incompatibility: custom C2 genomes "generally fail when interbred" with each other or the standard
  genome because brain structures differ. [read: https://creatures.wiki/OHSS] openc2e still carries a
  workaround for Canny Norn instincts that pointed at non-perceptible lobes and crashed.
  [read: oldBrain.cpp URL above]
- Wallbonking (all games): mainly wrong values in the turning response to hitting a wall (one chemical
  released too long, so the norn turns full circle). In C3/DS the wall stimulus is never sent at all;
  patches restored it, and later experiments found adding it "could be described as norn torture".
  [read: https://creatures.wiki/Wallbonking]
- CFE ("Creatures Full of Edits", C3/DS base genome by Vampess; CFF by evolnemesis, 2015, built on it):
  combination-lobe SVRule changed to add reinforcement to the weight instead of moving the weight toward
  the reinforcement ("better memory and faster learning"); a "swearing lets off steam" feedback loop
  removed; a typo making pain cause protein hunger fixed; a working friend-or-foe lobe; digestion,
  timeline, pose and navigation genes made immutable to prevent "immortality, energy-from-nothing
  loopholes, and navigation issues". [read: https://creatures.wiki/Creatures_Full_of_Edits]
  [read: https://creatures.wiki/Combination_lobe]
- Mutation in vital genes: "Highlander" in C1 was a change to the glucose-to-glycogen gene giving
  permanent full life force and, in early norns, immortality. [read: https://creatures.wiki/Highlander]
- Inbreeding: haploid creatures suffer no inbreeding depression; community genomes added kin recognition.
  [read: https://creatures.wiki/Inbreeding]

## 2. Steve Grand's later conclusions

- 2011 FAQ for Grandroids: learning "tunes" a fixed memory rather than adding to it, so memories blur
  instead of running out; both dendrites and axons can migrate; synapse rules depend on neuron class;
  structures could evolve but he designs them from first principles and does not use evolution to build
  minds; "evolution is not the point", he expects variation within a fixed genus; family groups of about
  six; about "40,000" neurons; bigger Norn brains "would not have made them much less stupid".
  [read: https://stevegrand.wordpress.com/2011/03/02/grandroids-faq/]
- Maps: neurons compete (a winner suppresses neighbours and tunes toward the stimulus), plus a "Mexican hat"
  interaction so neighbours become "similar but not the same"; he describes this through Lucy's visual
  cortex. [read: https://stevegrand.wordpress.com/2011/03/13/of-camels-and-committees/]
- 2011, on Norns: they could "learn, generalise from past experiences to novel experiences" but could not
  think; the psychology was "inspired by rats".
  [read: https://en.wikipedia.org/wiki/Creatures_(video_game_series)]
- Grandroids/Phantasia press: dozens of virtual muscles wired to the brain with physics; mental map of
  territory; sleep when the urge to rest beats the urge to hunt, dreaming to consolidate; Lucy judged
  about as intelligent as a frog. [read: https://www.howwegettonext.com/the-brain-in-the-machine/]
  [read: https://www.technologyreview.com/2014/09/18/171315/a-grand-quest-to-create-virtual-life/]
- Phantasia forum, Grand's own replies (2025): no adjustable synaptic weights in the usual sense; cells send
  "feelers" across maps; one-shot learning ("we only ever get one winner for each pattern"); maps are
  self-organized "or are organized by instincts"; an affect layer learns the average drive change seen in
  each map state and the map pursues the state predicted most comfortable; drives are signed -1..+1
  around a set point; about 100 maps in a hierarchy, sensory state up and preferred state down; "No
  episodic memory". [read: https://phantasia.life/community/psychology-lab/self-organizing-maps/]
  [read: https://phantasia.life/community/biology-lab/a-brief-primer-on-the-difference-between-albians-and-phantasians/]
- Lucy book: a reader summary says each cortical map acts as a servo (sensory input, desired set point,
  motor output), with downward flow meaning attention/anticipation in sensory chains and intention in motor
  chains. [snippet: https://vkessels.home.xs4all.nl/articles/summary_lucy.html] A reviewer noted no code or
  technical papers were published to check the claims. [snippet: https://news.slashdot.org/story/04/01/12/1534254/growing-up-with-lucy/funny-comments]

## 3. The Bibites (Leo Caussan)

- Bibites start with an "empty brain" and near-identical genes; random mutations add a connection between
  two neurons that may trigger a behaviour; neural network brains, organs with genetically weighted
  allocation, speciation and lineage trees; a planned "DOTS based parallel computing structure" for
  performance. [read: https://thebibites.itch.io/the-bibites]
- Input and output neurons are fixed and cannot mutate; only hidden neurons and synapses evolve.
  [snippet: https://the-bibites.fandom.com/wiki/Input_and_Output_Neurons] One guide claims 23 fixed inputs;
  unconfirmed. [snippet: https://www.scribd.com/document/851932039/Bibites-guide]
- A hand-wiring guide names inputs (plant/meat closeness and angle, bibite angle, energy ratio, fullness,
  attacked damage, life ratio, minute, maturity), outputs (accelerate, rotate, want-to-eat, want-to-attack,
  digestion, egg production, want-to-lay) and hidden node types (ReLU, multiply, absolute, latch,
  differential, linear, plus clock-like nodes), each node with a settable default activation; the brain is
  shown and edited as a node-and-wire diagram; the guide mentions no lifetime learning.
  [read: https://steamcommunity.com/sharedfiles/filedetails/?id=3441916076] A devlog removed the constant
  node in favour of per-node default activation and added Integrator and Inhibitor functions.
  [snippet: https://x.com/TheBibites/status/1842379375011836101]
- Selection is "evaluation-less"; the developer said he long wanted predation to emerge and had not seen it.
  [read: https://alife-newsletter.github.io/Newsletter/edition_004.html]
- Not confirmed: any developer statement on adding learning or memory, any population or per-tick cost
  figures. My recollection is populations of a few hundred to low thousands on a desktop. [memory]

## 4. Polyworld (Larry Yaeger)

- Genes: all 8 bits, scaled between world-file min and max: size, strength, max speed, ID colour,
  mutation rate (0.01-0.1), crossover points (2-8), life span (a few hundred to a few thousand steps),
  energy to offspring, neurons per colour of vision (1-16 each), number of internal groups (1-5), excitatory
  and inhibitory neurons per group (1-16 each), initial bias and bias learning rate per group, and, for every
  pair of groups and each of e-e, e-i, i-i, i-e: connection density, topological distortion and learning
  rate. [read: https://shinyverse.org/larryy/Yaeger.ALife3.pdf]
- Genome size: an earlier fully recurrent design stored all weights: 200 neurons needed 40,000 genes. The
  group scheme needs 12NG^2 + 232NG + 1026 genes: up to 185 neurons in 2,146 genes. Space is reserved for the
  maximum number of groups so adding a group leaves old connections intact; dormant parts can ride along.
  [read: Yaeger.ALife3.pdf]
- No weights are inherited: synapses start random within bounds, then the brain is exposed to random-noise
  "visual" input before birth (after Linsker). Per step: a_i = 1/(1+e^(-alpha*sum_j a_j s_ij)); Hebbian
  update s_ij += c_kl (a_i - 0.5)(a_j - 0.5), c_kl the inherited learning rate for that pathway type and
  group pair, optional decay. "This permits natural selection to favor hardwired, 'instinctive'
  connections for some neural pathways, while supporting learning in other pathways." Evolution is "purely
  Darwinian, not Lamarckian". [read: Yaeger.ALife3.pdf]
- Inputs: a one-pixel-high strip of a 22x22 rendered view, anti-aliased into the red/green/blue neurons;
  energy; a random value. Seven outputs: eat, mate, fight, move, turn, focus, light. Neural energy cost is
  linear in neuron and synapse counts. [read: Yaeger.ALife3.pdf]
- Cost: "over 300 organisms, with up to approximately 200 neurons each, and require about 13 seconds per
  time-step" on an SGI Iris 4D/240-GTX; 500 generations in about a week. [read: Yaeger.ALife3.pdf]
- Inspection: brain internals (activations and synapses, with the vision strip) for the top five "fittest";
  later, every neuron of every agent was recorded at every step. [read: Yaeger.ALife3.pdf]
  [read: https://arxiv.org/pdf/1112.4906]
- Long-run behaviour: until a viable strategy arises, the world runs as a steady-state GA with an ad hoc
  fitness and minimum population. [read: Yaeger.ALife3.pdf] In 10 paired runs of 30,000 steps (about 400
  generations), neural complexity rose faster under selection than under random drift for the first
  ~4,000 steps, then plateaued at a "good enough" solution by ~7,000; drifting runs overtook it from ~8,000
  on; 3 of 10 driven runs made a later jump. Driven 0.275 vs passive 0.33; using complexity as the fitness
  pushed it to ~0.9 but "consistently produces stereotypic spinning behaviors". Authors' conclusion: the
  evolution of complexity is "entirely driven--just not in a single direction". Population control was
  changed from a "smite" at maximum to smoothly varying energy drain. [read: https://arxiv.org/pdf/1112.4906]

## 5. EcoSim (Robin Gras et al.)

- Brain: a fuzzy cognitive map (FCM): n concepts, an n x n weight matrix L (0 = no edge), activations in
  [0,1], updated by a normalised matrix product with a sigmoid (or ternary) squashing. Concepts are
  sensitive, internal or motor. The 2009 map has 30 concepts: sensitive (foe close/far, predator/prey
  close/far, food close/far, mate close/far, local food high/low, local mate high/low), internal (hunting,
  fear, hunger, sexual needs, curiosity, sedentarity, satisfaction, annoyance), motor (evasion, search for
  prey/food, socialisation, exploration, resting, eating, breeding). Activations are never reset in life,
  so self-loops give memory ("fear maintains fear"). Vision memorises at most the 5 nearest of each kind.
  [read: https://strathprints.strath.ac.uk/90261/1/Gras-etal-AL-2009-An-individual-based-evolving-predator-prey-ecosystem-simulation.pdf]
- Genome = the matrix L itself plus a few traits; offspring combine parents' maps with mutation; edges can
  appear and disappear; energy cost per step grows with nodes and edges of the map. Designer-fixed: the
  concept set and the initial matrices (tables 1-2); inherited: edge weights; learned in life: nothing
  beyond activation state. A species is a cluster around the average map, with a threshold. [read: same PDF]
- Scale and cost: "up to 400,000 individuals and up to 500 species at a given time step", over forty
  minutes per step, longest run two and a half months for 7,112 steps (C#, Athlon 64 X2 4200+, 4 GB). The
  dominant cost was species computation, not brains. Inspection: average FCM per species, action counts.
  [read: same PDF] Later description: typical runs of tens of thousands of steps, over a billion agents born,
  thousands of species. [read: https://en.wikipedia.org/wiki/EcoSim]

## 6. Geb (Alastair Channon)

- World: 20x20 toroidal grid, at most 400 agents. Controller: recurrent network of McCulloch-Pitts-style
  nodes with separate excitatory and inhibitory paths, noise and delays (after Cliff, Harvey, Husbands).
  "All links have unit weight and no lifetime learning is used." Each node carries a bit-string label;
  inputs read the outputs of other agents within a 7x7 neighbourhood whose labels match, weighted by
  inverse distance. Actions by output label prefix: reproduce, fight (kill agent in front), turn either
  way, move forward. [read: http://www.channon.net/alastair/papers/channon_ad_gpem.pdf]
- Genome: a bit string read as context-free L-system rules P -> Sr, Sn ; b1..b6 (successor labels plus
  link flags); the best-matching (longest) predecessor wins; limits of 20 nodes and 99 development steps.
  Labels let inputs and outputs be added or removed without breaking older adapted ones. Crossover offsets
  the cut by one bit so lengths vary; one bit-flip per birth; start is one-bit genotype "0". [read: same PDF]
- Results: for 10-20 thousand steps "do everything", "go forward and kill" dominate; then every run
  produced a first dominant species that circles while fighting and mating; "rebels" evolve to face them.
  The reported run lasted six million steps and over 580 million reproductions; with Bedau-Packard activity
  statistics against a random-selection "shadow", Geb was classed as unbounded (class 3b: unbounded
  cumulative activity, bounded diversity). [read: same PDF] Later work found maximum individual complexity
  is indefinitely scalable only when world size and neuron limit grow together. [snippet: search summary of
  Channon's 2019 Artificial Life paper; not opened] A 2019 workshop report lists Geb as the first system so
  classified and notes Tierra-like systems reach stasis. [read: http://www.channon.net/alastair/papers/artl_a_00210.pdf]

## 7. Inherited goals plus lifetime learning: Ackley and Littman's ERL (1991/1992)

- The closest match I found to "instincts as inherited data, modified by learning in a persistent world".
  Each agent has an evaluation network (sense -> scalar "goodness"), weights fixed by genes for life, and
  an action network (sense -> action) whose initial weights are inherited and then trained by
  reinforcement toward actions that raise the evaluation. Both single-layer. Genome 336 bits = 84 weights
  at 4 bits, redundantly coded; crossover and mutation; no Lamarckian inheritance.
  [read: https://gwern.net/doc/reinforcement-learning/meta-learning/1992-ackley.pdf]
- World: grid with plants, trees, walls, carnivores; agents see the nearest object up to 4 cells in each
  compass direction, plus energy and health. In 100 random starts to 1 million steps, only 1.8% survived;
  learning-only and ERL beat evolution-only early, ERL pulled ahead after ~0.5 million steps and produced
  seven surviving populations. [read: same PDF]
- Long run: one population ran to almost 9 million steps (about 40 agents alive, ~4,000-step lives, almost
  100,000 births, 3,216 generations) and then died out. Plant-related skill moved from learned to inherited
  by ~3 million steps (the Baldwin effect). But for over a million steps agents "actually liked the sight
  of carnivores": an inborn evasion skill "shielded" the evaluation genes from selection, which decayed
  ("goal regression"); authors think this contributed to extinction. [read: same PDF]
- Related, not opened this session: Nolfi, Elman and Parisi (1994) on evolved initial weights plus
  lifetime prediction learning; Soltoggio et al. (2018) "Born to learn" review of evolved plastic networks.
  [memory]

---

## (a) Design moves that recur in the systems that lasted

1. Genes describe structure and parameters, not individual weights. Creatures genes code lobes, tracts,
   receptors and reactions, about 320 genes in C1 [read: csrp434.pdf]; Polyworld moved from 40,000 weight
   genes to 2,146 group genes [read: Yaeger.ALife3.pdf]; Geb grows nets from L-system rules [read:
   channon_ad_gpem.pdf]. EcoSim is the exception: it inherits the whole 30x30 matrix [read: Gras 2009 PDF].
2. Every bit pattern is legal. SVRules cannot syntax-error and any genome byte may mutate [read:
   csrp434.pdf]; Polyworld genes are scaled into min-max ranges [read: Yaeger.ALife3.pdf]; Geb's matching by
   label prefix means added or lost nodes do not break old ones [read: channon_ad_gpem.pdf].
3. Gene-level protection for vital machinery: Creatures headers say whether a gene may be omitted,
   duplicated or mutated [read: csrp434.pdf]; CFE later froze digestion, timeline, pose and navigation genes
   [read: https://creatures.wiki/Creatures_Full_of_Edits].
4. The learning signal is a change in a body need. Creatures reward and punishment come from drive
   reduction and rise [read: csrp434.pdf]; C3 learns drive change per action-object pair [read:
   https://creatures.wiki/Combination_lobe]; Phantasia's affect layer learns average drive change per state
   [read: phantasia.life primer]; ERL's inherited evaluation network plays the same role [read: Ackley PDF].
5. How much a pathway learns is itself inherited. Polyworld's per-pathway learning rate lets selection
   choose "instinctive" versus learned connections [read: Yaeger.ALife3.pdf]; Creatures dendrite genes carry
   susceptibility and relaxation rates [read: https://creatures.wiki/GEN_file]; ERL splits a fixed goal net
   from a learned action net [read: Ackley PDF].
6. Instincts are written into the same substrate as learned memories. C1/C2 wires them straight into
   concept and decision dendrites; C3 replays them through the learning rules while dreaming [read: openc2e
   oldBrain.cpp and CreatureAI.cpp].
7. Sparse connections that can move, not full matrices: C1 afforded ~5,000 of ~1 million possible links and
   used strength, atrophy and migration [read: alanzucconi.com; csrp434.pdf]; Grand kept migration in
   Grandroids and Phantasia [read: Grandroids FAQ; phantasia primer].
8. Small winner-take-all output: C1 decision 16 cells, C3 action x object grid, Polyworld 7 outputs, EcoSim
   one action per step, Geb 5 actions [read: sources above].
9. Brains pay energy: Polyworld linear in neurons and synapses [read: Yaeger.ALife3.pdf]; EcoSim in nodes and
   edges [read: Gras 2009 PDF].
10. Tools to see inside: Genetics Kit and brain viewers [read: https://creatures.wiki/Instinct]; Polyworld
    brain display and full recordings [read: Yaeger.ALife3.pdf; arxiv 1112.4906]; EcoSim per-species
    average maps [read: Gras 2009 PDF]; Bibites node diagram editor [read: Steam guide].
11. Brain and biochemistry update less often than the world: openc2e ticks brain and chemistry every 4
    engine ticks [read: openc2e CreatureAI.cpp, Biochemistry.cpp].

## (b) Failure modes that recur

1. Reward saturation. When reward and punishment chemicals build up, every action is reinforced and
   learning becomes noise: OHSS in C2 [read: https://creatures.wiki/OHSS].
2. Weight rules that overwrite instead of accumulate, giving poor memory: fixed by CFE's additive
   combination-lobe rule [read: https://creatures.wiki/Creatures_Full_of_Edits].
3. Representation too narrow for what must be learned: C3 learns only action-object-drive with no context
   [read: https://creatures.wiki/Combination_lobe]; C2's concept lobe too small for its perception lobe
   (LummoxJR) [read: https://creatures.wiki/OHSS]; C1's generalising migration was disconnected because it
   "caused problems" [read: csrp434.pdf].
4. Bugs and feedback loops in shipped base genomes persist for years because creatures inherit them:
   C3's swearing/crowded loop, the pain-to-protein typo, the missing wall stimulus [read: CFE and
   Wallbonking pages]; Grand notes a missing chemoreceptor gene meant Norns never died by the designed
   mechanism [read: Grandroids FAQ].
5. Mutation of vital genes produces immortals and free energy: Highlander, CFE's frozen genes [read:
   https://creatures.wiki/Highlander; CFE page].
6. Brain mutations break breeding: custom C2 brains fail when interbred [read: OHSS page]; C3 base genomes
   do not mutate brains at all [read: https://creatures.wiki/Brain].
7. Early "good enough" plateau and stasis: Polyworld complexity stops rising by ~7,000 steps [read: arxiv
   1112.4906]; Geb's first dominant species is always a circling fighter [read: channon_ad_gpem.pdf];
   Tierra-like systems reach stasis [read: artl_a_00210.pdf].
8. Selecting on a proxy gives degenerate behaviour: Polyworld agents bred for complexity spin [read: arxiv
   1112.4906].
9. Shielding and goal regression: an inherited behaviour hides the learning genes from selection; they decay
   and the population later fails (agents liking carnivores for a million steps) [read: Ackley PDF].
10. Populations die out without support: Polyworld needs a minimum population and ad hoc fitness at first
    [read: Yaeger.ALife3.pdf]; 98.2% of ERL starts went extinct within 1 million steps [read: Ackley PDF];
    Geb had no guard against total extinction [read: channon_ad_gpem.pdf].
11. Cost lands outside the brain: EcoSim at 400,000 agents took 40 minutes per step, dominated by species
    clustering [read: Gras 2009 PDF]; Polyworld's vision used hardware rendering and still took 13 s per
    step for 300 agents [read: Yaeger.ALife3.pdf].
12. Learning depends on sleep and drives working: OHSS norns that could not sleep also missed instinct
    training [read: https://creatures.wiki/Instinct].
