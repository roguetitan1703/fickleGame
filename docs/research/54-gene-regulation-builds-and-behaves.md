# One regulatory network that builds the body and runs the body: Protozoa, its ancestors, and what was shown

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** Exactly how does Dylan Cope's Protozoa (ALIFE 2023) work, in which one evolved network per
cell decides which part grows at each surface node and also carries the signals that run that part? What
has it been shown to evolve, what are its stated limits and costs, and what related work exists in which
ONE inherited regulatory network both builds the body and controls behaviour?

**What the project already holds, not repeated here.** Note 48 (genomes for body and brain; Sims, Bongard's
artificial ontogeny in brief, NEAT, GasNet), note 51 (how real genomes build bodies), note 52 (artificial
bodies from building blocks, with its six-level yardstick, and ALIEN, Biomaker CA and Cell Lab in brief),
note 53 (instinct and learning). Where I lean on them I write "(note NN)". I do not reopen them.

**Marks.** [read: URL] I opened the page or PDF and it says so. [snippet: URL] only a search summary or a
page stub. [memory] recalled, not checked. [calc] my arithmetic. "(note NN)" a figure from an earlier note.

**How I read PDFs.** The page fetcher cannot decode PDFs, so for the PDFs below I saved the file to the
session scratch folder (outside the project) and ran pdftotext on it. Those are marked [read] with the
paper's own URL. For Cope's paper I read the whole text. For Disset 2016 and Bongard 2002 I read the model
and results passages and searched the rest by keyword; I say so where a claim rests on that. Where a
small summarising model answered for me from an HTML page (Joachimczak 2015, Biomaker CA), I mark it
[read] but the wording is the summariser's, not a quote, and I flag the figures worth re-checking.

**Could not open** (full list at the end): the Cussat-Blanc, Harrington and Banzhaf review (bot
wall at HAL; only the abstract page seen), the Stanley and Miikkulainen taxonomy full text, Joachimczak and
Wrobel 2012 and 2013 papers' bodies, Joachimczak 2014 (ALIFE) itself, Lobo and Vico's full text, the
Protozoa GitHub `docs/` folder, protoevo.com, Cell Lab, Doursat's chapters, and the two YouTube videos.

---

## 0. Two facts about the question itself

1. **"Haldanes" is not in Cope's paper or in the ProtoEvo README.** I read the paper's full text and the
   README: neither contains "haldane", "Gingerich" or any rate of evolution. [read: https://arxiv.org/pdf/2305.12249]
   [read: https://github.com/DylanCope/ProtoEvo] So the measure the owner heard about came from the video
   or from somewhere I could not open. Section 2 explains the measure on its own terms and nothing more.
2. **There are three things called Protozoa by this author.** The older Java repository "Evolving-Protozoa"
   (last push June 2023, Swing user interface), the newer "ProtoEvo" (Java with libGDX, OpenGL and CUDA
   kernels, 222 commits, 109 stars), and the ALIFE paper that "accompanies" ProtoEvo. [snippet:
   https://awesome.ecosyste.ms/projects/github.com%2FDylanCope%2FEvolving-Protozoa] [read:
   https://github.com/DylanCope/ProtoEvo] The README says "many mechanics have changed since" the earlier
   YouTube video. [read: https://github.com/DylanCope/ProtoEvo] The paper does not say which code version
   made its figures. I could not tell whether the video and the paper describe the same mechanics.

---

## 1. Protozoa, step by step

### 1.1 What it is

A real-time 2D simulation of "protozoan-like" cells. Cells are rigid discs under Newtonian mechanics (the
Box2D library), with joints that hold bound cells at fixed anchor distances and linear damping to mimic a
viscous fluid. Selection is not a fitness function: cells survive by collecting mass and energy and
reproduce by division. [read: https://arxiv.org/pdf/2305.12249]

The paper names two contributions: emergent cell specialisation in multicellular groups, and "a method for
representing evolvable traits as modular components developed from a gene regulatory network via a fuzzy
lock-and-key algorithm". [read: https://arxiv.org/pdf/2305.12249]

### 1.2 The world

- **Space.** A central circular region of procedurally generated rock formations (groups of rigid
  triangles). Outside it is "the void", where a cell loses health in proportion to how far it goes in.
  [read: https://arxiv.org/pdf/2305.12249]
- **Plants.** The main source of mass and energy. Plant cells "photosynthesize" (spontaneously create mass
  and energy) and also grow and divide. [read: https://arxiv.org/pdf/2305.12249]
- **Meat.** When a protozoan dies it leaves meat cells holding fractions of its energy, construction mass
  and complex molecules. Meat is denser in energy than plants and can "skip producing any stored complex
  molecules". [read: https://arxiv.org/pdf/2305.12249]
- **Chemical field.** A 1024 by 1024 RGB texture over the arena (not the void). Plant and meat cells
  deposit their colour onto it as they lose mass; a 3 by 3 box blur each tick stands in for diffusion.
  Protozoa sample the colour under them: green above 0.5 and 1.5 above both red and blue is read as plant
  food, red the same way as meat. [read: https://arxiv.org/pdf/2305.12249] This is how osmotrophy works.
- **Feeding.** Two ways. Osmotrophy is free for every protozoan and gives "a very low extraction".
  Phagocytosis needs a phagocytosis receptor to be built, pulls the prey to the cell centre, removes the
  prey from collision, and digests it slowly; total prey area may not exceed 80% of the eater's area.
  The paper says phagocytosis is "much more lucrative". [read: https://arxiv.org/pdf/2305.12249]
- **Sight.** The photoreceptor senses the RGB colour of "neighbouring obstacles" with rays cast out from the
  node, weights falling off quadratically with distance. [read: https://arxiv.org/pdf/2305.12249] It sees
  objects by colour; I found no light-and-dark field.

### 1.3 Energy and mass accounting

What the paper states, and no more: health starts at 1, decays steadily, the cell dies below 0.05; repair
uses spare mass and energy and growth has priority by default ("although mechanisms can evolve to reverse
this priority"). A cell holds separate stores for construction mass, each food type waiting to be digested,
complex molecules and energy. Digested food becomes mass and energy at a rate the GRN controls ("digestion
rate"). Growth turns mass and energy into radius, at a GRN-set growth rate. Movement and thrust cost
energy; if there is not enough, whatever energy exists is used and the flagellum reports a "propulsion
success" ratio. Complex molecules are made from mass and energy at a cost "in terms of energy expended
per unit mass produced". On death the stores are handed to meat. [read: https://arxiv.org/pdf/2305.12249]
Resources can also pass between bound cells; the paper mentions "the maximum resource transfer rate across
cells in multicellular structures" as a tunable, with no value given. [read: https://arxiv.org/pdf/2305.12249]
It gives no table of constants, no totals, no conservation check.

### 1.4 Surface nodes: the places where parts grow

Each protozoan holds an **ordered list of surface nodes**. A node sits at an angle on the cell surface. "A
node is an input/output channel between the internal control/gene regulatory system of the cell and the
attachment." [read: https://arxiv.org/pdf/2305.12249]

At birth the nodes exist but are empty ("the set of nodes is defined, but the attachments are not"). An
attachment is then built, by the lock-and-key rule in 1.6, over time, from mass, energy and complex
molecules. [read: https://arxiv.org/pdf/2305.12249]

Five attachment types in the paper's runs:

| Type | What it does | Signals in (from GRN) | Signals out (to GRN) |
|---|---|---|---|
| Flagellum | thrust and torque along node-to-centre vector; 5 times default movement | thrust, torque, one unused | "propulsion success", two unused |
| Spike | rigid; damage proportional to penetration depth; can be retracted | (retract control) | damage-per-second information, 3 numbers |
| Phagocytosis receptor | engulfs plant or meat that touches it, if capacity allows | engulf plant? engulf meat? | type of last engulfed cell, its health, one more |
| Photoreceptor | rays cast out, weighted-average RGB of what they hit | none used | colour signals |
| Adhesion receptor | binds to another cell's adhesion receptor with a joint | (control) | binding information (signals from the partner) |

Rows are from the text and figure legend; the paper says several channels are "not used" for some types.
[read: https://arxiv.org/pdf/2305.12249] The exact meaning of every adhesion channel is in the paper's Figure
2, which I could not read as text.

**Per node, four numbers go in:** three "control parameters" that modulate the attachment, and one
"construction signature" that decides what gets built. **Three "sensor parameters" come back.**
[read: https://arxiv.org/pdf/2305.12249]

Two cells bind only if both have adhesion receptors and touch; "two cells can only be bound by one adhesion
receptor", with ties broken "by order in the surface nodes list", stable across generations unless mutated.
[read: https://arxiv.org/pdf/2305.12249] The signals of a bound partner arrive on the adhesion node's
sensor channels. That is the only inter-cell channel the paper describes. I found no "channel junction"
(a pore that passes molecules) in the paper; the README says cells "send signals to coordinate feeding and
function". [read: https://github.com/DylanCope/ProtoEvo] The earlier question in the brief about "channel
junctions" is not answered by anything I could open.

### 1.5 Complex molecules

A finite set; the runs used **128** kinds. Molecule number i carries signature i/128, so signatures are
evenly spaced in the unit interval. They are made from mass and energy at an energy-per-mass cost, and
"the choice of which complex molecules are produced is made by the gene regulatory network". The paper
likens them to proteins: they "implement functions", act as keys in "lock-and-key mechanisms that act as
conditional switches". [read: https://arxiv.org/pdf/2305.12249] They are stored per cell, inherited
(parents pass reserves to offspring), and left in meat.

So molecules gate construction: a node cannot build any attachment without a stock of molecules whose
signature is close enough to the node's own signature.

### 1.6 The fuzzy lock-and-key rule in full

As printed in the paper [read: https://arxiv.org/pdf/2305.12249]:

1. **Distance on a circle.** `D_cycle(s1, s2) = min(s_max - s_min, 1 - s_max + s_min)`. The interval 0 to 1
   is treated as a ring, so signature 0.98 and 0.02 are 0.04 apart.
2. **Match.** For each molecule in the cell's store compute `d_matching = D_cycle(s_c, s_m)` where `s_c`
   is the node's construction signature (the lock) and `s_m` the molecule's (the key). With a critical
   distance `d_critical`, `k_matching` is 0 if `d_matching >= d_critical`, else it falls linearly. The
   text says: "when the matching distance is zero, the matching coefficient is one, when it is greater
   than or equal to the critical distance, it is zero, and the values in between are given by a linear
   interpolation." The printed formula in the text I extracted has `d_matching` in the denominator, which
   would blow up at zero. I cannot tell if that is a typo in the paper or a loss in text extraction. The
   ar5iv reading also flagged it. [read: https://ar5iv.labs.arxiv.org/html/2305.12249]
3. **What is unlocked.** The attachment types are "placed on the unit interval at function points": for T
   types, type i sits at `f_i = i/T`, in this order: 1 flagellum, 2 spike, 3 phagoreceptor, 4
   photoreceptor, 5 adhesion receptor. The **molecule's** signature picks the type: take the nearest
   function point `f_closest`, and `k_func = 2T |s_m - f_closest|`, "the distance to the closest function
   point divided by 1/2T", which "can also serve as our critical matching distance".
4. **Progress.** "The product k_func times k_matching dictates how much the cell will attempt to progress
   the construction project for the attachment type at the closest function point."

Things I noticed and could not resolve from the text [read: https://arxiv.org/pdf/2305.12249]:

- As printed, `k_func` is 0 when a molecule sits exactly on a function point and 1 at the farthest
  point, the reverse of what "potency" suggests. The author may have meant one minus that.
- The index ranges disagree: types are numbered 1 to T in the list but Eq. 5 runs "0 <= i < T".
- The value of `d_critical` is not stated as a number anywhere I read. The text points to 1/2T, which
  for T = 5 is 0.1. With 128 molecules, [calc] about 25 molecules lie within each function band.
- Because the **molecule** chooses the type and the **node signature** only selects which molecule is
  close enough to work as a key, a node's signature indirectly names a type through whichever molecules the
  cell holds. A cell that holds only molecules near one function point can only build that type, whatever
  its signatures say. [calc, from the rule as read]
- **Is the set closed?** The paper "does not formally discuss" this, and the rule's own form decides it:
  the function points are a fixed list of T equally spaced slots. Adding a sixth type would move all the
  others. So in the runs the set of five types is closed and designer-chosen; the continuous signature
  only selects among them and has no value that builds something outside them. [calc, from the rule]
  The same holds for molecules: 128 fixed kinds.

**Construction projects** "require four ingredients: mass, energy, complex molecules, and time." If less
than required is available, progress continues at a slower rate in proportion; an inexact molecule match
"can still be used to make progress, but this also incurs a penalty to the amount of progress made".
[read: https://arxiv.org/pdf/2305.12249] There is no figure for project costs or build times; the paper
lists them as a parameter group not yet explored.

### 1.7 The network

- **What it is.** "Each protozoan cell has a gene expression function" connecting a recurrent neural network
  to the cell's attributes, sensors and control parameters. Each neuron keeps a state; the whole network is
  "ticked" synchronously at a regular interval, each neuron's next state a linear combination of its inputs
  through an activation function. [read: https://arxiv.org/pdf/2305.12249]
- **Extra inputs.** A bias fixed at 1, and a random source resampled each tick in -1 to 1.
- **Outputs.** All inputs are in -1 to 1. Outputs are mapped to their range by a **cyclic (modulo) linear
  remap**, so out-of-range values wrap. The paper's reason: clamping or sigmoids pile probability at the
  ends, and for signatures that would make flagella and adhesion receptors (the two end types) too likely
  from random weights. [read: https://arxiv.org/pdf/2305.12249]
- **One pool of nodes.** "The GRN" treats control variables, traits (such as construction signatures),
  sensors and "gene regulators" as "just input and output nodes". The only difference is at the start.
- **Seeding.** In the first population, control variables connect to inputs with 50% random connectivity.
  Trait variables connect only to the bias, "to provide reproductive stability", so that offspring get the
  parent's traits and "Darwinian selection" can act. [read: https://arxiv.org/pdf/2305.12249]
- **What the same network sets.** Size at division, digestion rate, growth rate, which molecules to make,
  node construction signatures, and the control parameters of each built part. (The paper lists these
  across several sections; it gives no single table.)

### 1.8 What is outside the network

Only three traits are not network outputs: **the number of nodes, their angles, and the cell colour**.
The node list mutates by adding a node, deleting nodes, or changing one node's angle. Colour drifts a
little in red, green or blue. [read: https://arxiv.org/pdf/2305.12249] So the *count of building sites* and
*where they sit* are inherited as plain genes beside the network, not built by it. The network decides what
grows at each site; the genome outside it decides how many sites.

### 1.9 How the network mutates

The GRN follows NEAT (Stanley and Miikkulainen 2002), so its structure can grow and shrink, not only its
weights. [read: https://arxiv.org/pdf/2305.12249] The paper gives no rates, no speciation setting, no
statement on whether NEAT's crossover is used (it is not, as reproduction is asexual).

### 1.10 Reproduction

Asexual division only. It happens when the cell reaches a size the GRN sets and health exceeds 0.15.
**Two to six** children replace the parent, larger cells more likely to make more. Mutation happens at the
moment of division. [read: https://arxiv.org/pdf/2305.12249] There is no sex. When a multicellular group
divides, each cell divides on its own; the case study (below) shows the children re-pairing by chance.

### 1.11 What the paper reports

All from one run: "a long run of the simulation over 3 days". No population size, hardware, generation
time, seed count or repeat is given. [read: https://arxiv.org/pdf/2305.12249] (README: a GPU is required,
no CPU-only build; CUDA recommended; headless mode is faster. [read: https://github.com/DylanCope/ProtoEvo])

- **Generations.** The x axis is the maximum generation number alive at the moment. Figures show about 330
  to 400 generations at most. [read: https://arxiv.org/pdf/2305.12249] Roughly generation 330 is the last
  event named.
- **Group size.** For the first 250 generations the only multicellular structures were pairs. After that
  mean and maximum size rose steadily; the largest group had **12 cells**.
- **Node counts.** Phagocytosis nodes rose sharply at the start, reaching about 2.5 per protozoan near
  generation 200 and then holding. The author attributes it to the large payoff of engulfing and to
  cutting nutrients off from neighbours, and notes that after about two such nodes "adding more serves no
  additional benefit". Adhesion receptors and spikes rose together near generation 260 (the author
  guesses one lineage with both), then near 330 the curves split: adhesion kept rising, spikes vanished.
- **Molecules.** After about 200 generations, "reserves of complex molecules passed from parents to
  offspring resulted in most cells having an abundance of this resource". So the molecule gate, for most
  cells, stopped constraining anything. This is stated as an observation, not as a problem.
- **Where groups arose.** First in the tight spaces between rocks, which the author thinks is because bound
  cells pulling opposite ways do badly in the open, while in tunnels a colony can block others from food.

### 1.12 The one differentiation example

A two-cell organism seen in one run. Each cell's network wires the incoming "binding" signal to the
construction signature of node 1. For one cell the signature lands on phagocytosis, for the other on
photoreceptor. The author traced the circuit: the adhesion receptors form and bind; the incoming and
outgoing binding signals are "connected together, forming a feedback loop"; with other inputs constant at
birth, the circuit "quickly reaches a fixed-point attractor" where the signals "take stable but different
values for each cell". One cell's incoming binding signal then drives node 1's signature. In the
photoreceptor cell, an incoming green-light signal also feeds node 2's signature, "causing the second
replacement of a phagocytosis receptor with another photoreceptor". [read: https://arxiv.org/pdf/2305.12249]

The same structure later divided, producing four children that paired into two new two-cell groups. One
pair recreated the parent's arrangement; the other failed to bind in time and its nodes became
phagocytosis nodes. "A few generations later" the photoreceptor arrangement "could still be seen copied
across several two-cell organisms in the vicinity". [read: https://arxiv.org/pdf/2305.12249]

### 1.13 Limits the author states

- "It is not clear that these are cases of adaptive evolution instead of simply neutral evolution, or
  certain traits being taken along for the ride" as to the node-frequency curves; and the same for the case
  study, where "this seems unlikely given that the photoreceptors were not seen to be playing an obvious
  role in increasing fitness". The organism was "relatively stable" and the photoreceptors "not actively
  harmful". [read: https://arxiv.org/pdf/2305.12249]
- "Many tunable parameters" (resource transfer rate between bound cells, food energy densities, project
  costs) not varied; results will "certainly" differ with them.
- Longer runs and "harsher survival conditions" are future work; so is the effect of more varied terrain.
- No comparison against a control (for example the same run with the lock-and-key off, or with fixed node
  types), no repeats, no statistics. I read no sentence offering any.

### 1.14 What it does NOT show

- **No organism with differentiated cells that persisted across lineage and was shown to be useful.** One
  two-cell pair showed a regulated difference (phagocyte versus photoreceptor); the author says it was
  probably not adaptive. [read: https://arxiv.org/pdf/2305.12249] The README claims "cell differentiation,
  such as feeding cells and light-sensitive cells in the same colony" as a feature, which is the same
  example. [read: https://github.com/DylanCope/ProtoEvo]
- No division of labour with measured benefit, no repeated emergence over several runs.
- No new part type: all five attachments and the 128 molecules were put in by hand.
- No test of whether the cyclic signature remapping or the molecule gate helps.
- No data on how many cells in the 3-day run were multicellular, how long groups lasted, or how many
  generations the largest groups persisted.

---

## 2. The rate measure: darwins and haldanes

- **Darwin** (Haldane 1949): one darwin is a change by a factor of e (about 2.718) in a trait over one
  million years. [read: https://en.wikipedia.org/wiki/Rate_of_evolution] [snippet:
  https://public.websites.umich.edu/~gingeric/PDGrates/Rates.htm] Written as `(ln x2 - ln x1) / t` with t in
  millions of years [memory; the Wikipedia page I read gives no equation].
- **Haldane** (named by Gingerich 1993, to credit Haldane and contrast with the darwin): change in
  **standard deviations of the trait per generation**; the subscript gives the time span in generations, and
  the standard rate H0 uses one generation. Computed as the difference of the log means divided by the
  **pooled** standard deviation, scaled by elapsed generations. [snippet:
  https://deepblue.lib.umich.edu/bitstream/2027.42/42794/1/10709_2004_Article_382347.pdf] A 2023
  correction to a house-mouse study changed one value from 0.499 to 0.062 haldanes by switching from each
  sample's own standard deviation to the pooled one. [snippet:
  https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10716642/]
- **Typical values.** Gingerich argues rates look tiny per million years but per generation fall at about
  0.1 to 1 standard deviation; a 2009 review puts typical phenotypic change at 0.1 to 0.3. [snippet:
  https://www.annualreviews.org/content/journals/10.1146/annurev.ecolsys.39.110707.173457]
- **Caveat.** Measured rates fall with the length of the interval measured, so rates over different time
  spans cannot be compared without rescaling. [read: https://en.wikipedia.org/wiki/Rate_of_evolution]
- **Use here.** I found no use of it in Cope's paper or README. [read: both] What it would take to apply:
  a trait measured in a sample at two times, a generation count between them, and a pooled spread.

---

## 3. Related work: one inherited regulatory network, body and behaviour

I place each source by the mechanism that matters here: what the network outputs, whether the same
network runs after growth, and what list of functions is fixed.

### 3.1 Eggenberger 1997: differential gene expression builds 3D shapes

- **Built.** A model in which cells hold the same genome, and genes switch on or off by concentration of
  transcription factors from other cells and from morphogen sources. It evolves 3D shapes of multicellular
  organisms. [read: https://faculty.cc.gatech.edu/~turk/bio_sim/articles/eggenberger_evolving_morphology.pdf]
- **Genome and development.** Genes have cis-regulatory units and structural genes (usually 8 units with 2
  regulatory units for 2 structural genes). Cell division, cell death and differentiation are modulated by
  expression. Cell types "are not pre-specified, but a result of intercellular communication". One seed cell
  in the middle of a grid of about 30 by 30 by 30 sites; three morphogen sources on three axes.
- **Numbers.** Population of 120 genomes; one-point crossover and mutation. Fitness is about reaching a
  target cell count and left-right symmetry about an axis; over a cell limit fitness is 0.
- **Stated limits.** None in a section I read, beyond "a step towards" the goals. **Shape only**: no neural
  controller and no behaviour. Bongard and Pfeifer say so. [snippet: the Bongard search above]
- **Does NOT show.** Any behaviour; a function chosen from a list per cell; any long-run result.
- **Closed set.** The cell-level actions (divide, die, make a transcription factor) are fixed.

### 3.2 Bongard 2002 and Bongard and Pfeifer 2003: artificial ontogeny (body AND brain, GRN removed after)

- **Built.** A genetic algorithm that adds a growth phase: a genome acts as a genetic regulatory network,
  grows a robot of cylindrical units, joints, sensors, motors and neurons in a 3D physics engine, and then
  the robot is evaluated for speed on a plane. [read: https://meclab.w3.uvm.edu/papers/2002_CEC_Bongard.pdf]
- **Genome and development.** Genes begin at promoter sites found by a parser, so gene count is under
  evolution (about 10 genes on average in a random genome). Each gene has six values: which of 20
  regulatory factors switches it, which of 23 factors it makes, from which of 6 diffusion sites, how much,
  and a response range. **43 transcription factors** in all: 23 act directly on the body (lengthen a unit,
  split a unit in two, add, delete or alter neurons and synapses) and 20 only regulate. Two maternal
  factors are injected at the front and back of the first unit. Factors diffuse inside and between units.
- **Numbers.** 60 independent runs of 300 generations, population 300, genomes of 200 floats.
- **What arose.** Locomoting agents; lesion experiments showed the evolved networks of successful runs were
  **more modular** than those of unsuccessful runs (body-forming genes versus nerve-forming genes).
- **The point for this question.** After growth the agent is "fully grown ... from which all genetic
  material has been removed", and its behaviour is carried by the neural net it grew. So the regulatory
  network **builds** both body and brain but **does not itself run** the body. [read:
  https://meclab.w3.uvm.edu/papers/2002_CEC_Bongard.pdf]
- **Closed set.** The 23 body actions and 20 regulator slots are a fixed list; unit types are generic
  cylinders; neuron types fixed (touch, proprioceptive, oscillator, internal, bias, motor). [read, same]
- **Does NOT show.** Differentiated cell types with their own sense or feeding; behaviour from the
  regulatory network at run time; any ecology.

### 3.3 Joachimczak and Wrobel (GReaNs), Joachimczak, Suzuki and Arita 2014 and 2015: one network builds a soft body and then moves it

- **Built.** 2D soft-bodied animats grown from one cell by division. "Each cell runs a copy of one
  regulatory network" encoded in the genome. The network is a neural network whose nodes are genes, with
  tanh updates, using MultiNEAT. [read: https://www.frontiersin.org/articles/10.3389/frobt.2015.00033/full]
  (summariser's wording)
- **Inputs and outputs.** In: the cell's X and Y coordinates, four virtual maternal morphogens, a
  morphogen signal averaged from neighbours, a bias, and a time signal rising 0 to 1 over development.
  Out: division (an inhibitor, plus a division angle), death (apoptosis if output is above zero), and, in
  locomotion, actuation. [same]
- **One network, two roles.** "The same network drives growth and then movement": each cell becomes a
  muscle that contracts or expands. Two variants: **oscillator-driven** (network sets each cell's period
  and phase at the end of development, then stops; a feed-forward network) and **GRN-driven** (one output
  sets contraction or expansion, and the recurrent network keeps updating during locomotion). The
  GRN-driven version "is harder to search", and some runs stuck on single-pulse, non-cyclic solutions.
- **Numbers.** Population 300; 2,000 generations; 20 runs per setting, four settings (aquatic or terrestrial
  by oscillator or GRN). 600 development steps, network updated every 30 steps. Cell limits: reaching 256
  cells gives fitness 0; more than 1,024 cells created in total multiplies fitness by 0.1. Actuation range
  plus or minus 40% (aquatic) and 30% (terrestrial). Compute time not stated in what I read. Final cell
  counts "hundreds".
- **What arose.** Walkers, runners and swimmers with hundreds of cells. Novelty search beat plain NEAT in
  some settings (for example aquatic oscillator, p = 0.01) but the gap shrank by generation 2,000 in
  others. Body size diversity (Shannon entropy) was higher with novelty search.
- **Stated limits.** 2D; the novelty measure for land mostly varies on one axis; a tuned NEAT baseline
  may bias the comparison; body size is a crude diversity proxy; pure novelty search is "unlikely to
  suffice for more complex tasks". [read: same]
- **Does NOT show.** Cells with different sensors or feeding; I read nothing saying that cells
  specialise in kind beyond differing in position-dependent actuation. Food, ecology or reproduction
  within the run: none (fitness is the speed of the whole animat).
- **Closed set.** Three actions (divide, die, actuate); one cell type of physical material; the sensor set
  is coordinates plus morphogens, not a kind of eye. [read: same]
- **Cope's own reading.** The paper names this as "the most similar" model to its own and cites it for 2D
  soft or rigid bodies in continuous space. [read: https://arxiv.org/pdf/2305.12249]

### 3.4 Disset, Cussat-Blanc and Duthen (2014 to 2016): evolved aGRN per cell, in 3D, survival only

- **Built.** A 3D cell model (MecaCell, C++, LGPL; code on GitHub as "seacells") where a seed cell sits in
  mud under a layer of sea. Cells collide, adhere, and approximately conserve volume. The only objective is
  survival time of the genome, with a novelty term. [read:
  https://publications.ut-capitole.fr/id/eprint/28827/1/disset_17069.pdf]
- **The cell's network.** An artificial gene regulatory network of the Banzhaf-style protein kind: proteins
  carry tags, enhancer and inhibitor tags, and the regulation is a differential equation. Evolved with
  GRNEAT (a NEAT-like scheme for these networks). Inputs include sensed light and nutrients, current
  levels, age. Outputs choose **grow, rest, or die**, the **division axis** (along a morphogen gradient or
  another direction), morphogen emission, and a **"solidify" output** that stops new adhesion. [read, same]
- **Numbers.** 10 independent runs of 300 generations; 200 nutrient sources; mutation probability 75%;
  crossover 30% of offspring; survival time of an unmoving seed cell is 41. Statistics are paired t-tests
  of survival and three novelty measures on 10 runs.
- **What arose.** Several growth strategies: trunk-and-root growth when nutrient was deeper, and under
  uniform nutrient "a form of parthenogenesis": the colony spread laterally under the surface, cells
  between two clusters died, and the clusters separated. Plain survival-only fitness got stuck in local
  optima such as "not dividing and surviving on the initial resources of the seed".
- **Stated limits.** The authors say the search space is "hard to explore" and the world was hard to
  balance; novelty parameters need a broader study. [read, same] (I searched the text by keyword and read
  the model, results and conclusion; I did not read every line.)
- **Does NOT show.** Locomotion; the same network running the body after growth beyond its life-cycle
  outputs; sensory attachments chosen by the network; reproduction between organisms.
- **Closed set.** Outputs: grow, rest, die, division axis, morphogen, solidify. Two energy types (light,
  nutrient). [read, same]
- Earlier Disset papers: "Toward Organogenesis of Artificial Creatures" (GECCO 2014; cell physics, cell
  cycle through an evolved aGRN, a cell specialisation process; "four main actions") and "Self-organization
  of Symbiotic Multicellular Structures". [snippet: https://hal.archives-ouvertes.fr/hal-01136097] I did
  not open them.

### 3.5 Lobo and Vico 2010: form and function from regulation alone

[snippet: https://riuma.uma.es/entities/publication/167d4024-6160-4db3-89b5-a8d774815df9] A simple
regulatory model drives development of locomotive multicellular organisms (2D spring networks) from "a
fixed set of simple structural genes"; organisms assessed on path-following. Evolved regulation produced
varied body plans (symmetries, segments, modularity) and varied path-following. The authors argue
variation in regulation alone can be enough for novelty to appear. The page I read gave no sizes,
generation counts or number of structural genes.

- **Closed set.** By their own phrase, the structural genes are a fixed list. This is the cleanest
  statement of the closed-set design.

### 3.6 Biomaker CA (Randazzo and Mordvintsev 2023): per-cell small networks, discrete grid, no motion

- **Built.** A falling-sand cellular automaton on a 2D grid, in JAX on GPU or TPU; each cell has a type, a
  float state vector, and an agent id. Cells perceive their 3 by 3 neighbourhood. [read:
  https://ar5iv.labs.arxiv.org/html/2307.09320] (summariser's wording; re-check figures)
- **Logic.** All agents share one logic and differ only in parameters. "Minimal" about 300 parameters;
  "extended" over 10,000. A seed is two cells; cells can specialise into root, leaf or flower (the three
  specialisations are a designer's list). Flowers reproduce; mutation is Gaussian at a 20% chance per
  parameter, with an adaptive version doubling the parameters.
- **Numbers.** Evaluation 16 runs of 1,000 steps. End-to-end meta-evolution (PGPE through EvoJAX)
  population 32, 30 outer steps; Petri meta-evolution population 64, 50 outer steps of about 300 steps.
  Pestilence setting at 1,000 steps with extended logic: default random start 43.75% extinction;
  meta-evolved 0%. Hardware not specified beyond GPU or TPU.
- **Stated limits.** Agents cannot move; 2D discrete space and time; compositionality "poorly supported";
  agents must be "recursively fertile", so the mutator loop is unsolved; asexual only.
- **Does NOT show.** Free function types; behaviour in a world with other organisms hunting.
- **Closed set.** Operations (spawn, specialise, reproduce) and three cell roles. (Also note 52.)

### 3.7 Review and taxonomy sources I could not read

- **Cussat-Blanc, Harrington and Banzhaf, "Artificial Gene Regulatory Networks: A Review", Artificial Life
  24(4):296 to 328** (the bibliographic year is 2018; some pages date it March 2019). Seen only as an
  abstract page: it covers how artificial GRNs are modelled and simulated for engineering and in
  evolutionary settings; keywords morphogenesis, control dynamics and neuromodulation. [snippet:
  https://gpbib.cs.ucl.ac.uk/gp-html/Cussat-Blanc_2018_alife.html] Cope cites it for "a full review of
  artificial GRNs". [read: https://arxiv.org/pdf/2305.12249] A chapter titled "Artificial gene regulatory
  networks for agent control" also exists. [snippet: https://www.oreilly.com/library/view/evolutionary-computation-in/9781118911518/c12.xhtml]
- **Stanley and Miikkulainen 2003**, "A Taxonomy for Artificial Embryogeny", Artificial Life 9(2):93 to
  130: defines artificial embryogeny as evolutionary computation whose phenotypes undergo development;
  reviews a grammatical branch (L-systems) and a cell-chemistry branch. [snippet:
  https://typeset.io/pdf/a-taxonomy-for-artificial-embryogeny-1uq8mnlbkf.pdf] Its dimensions and
  predictions I did not see. From memory only: the dimensions are cell fate, targeting, canalisation,
  complexification and approximation. [memory]
- **Doursat's morphogenetic engineering** (Springer 2012 volume, Doursat, Sayama, Michel) and "embryomorphic
  engineering" (from 2006): self-assembly of programmed agents into architectures, with an evo-devo
  variant. [snippet: https://www.springer.com/gp/book/9783642339011] Not opened beyond that.
- **Kitano, Dellaert and Beer** are described in Eggenberger's related-work section: Dellaert and Beer's
  Boolean-network agents "were able to evolve simple autonomous agents"; Kitano's cell-metabolism model
  gave "at least two different types of cells" and neural nets "to which no function could be assigned".
  [read: https://faculty.cc.gatech.edu/~turk/bio_sim/articles/eggenberger_evolving_morphology.pdf]
- **Cell Lab, Schramm's virtual cells** and Cope's other cited lineage: not opened (see list).

---

## 4. Random Boolean networks, attractors as cell types, and Waddington

- **What Kauffman proposed** (1969): a network of N genes, each switching on or off by a rule of K
  inputs chosen at random; the pattern of gene activity the network settles into is an **attractor**, read
  as a cell type, since every cell has the same genes and differs only in activity. [snippet:
  https://ar5iv.labs.arxiv.org/html/0706.3351] Cope names it as the earliest approach to simulated GRNs.
  [read: https://arxiv.org/pdf/2305.12249]
- **Established.** Random Boolean networks change from ordered to chaotic with K; K = 2 is critical.
  [snippet: https://ar5iv.labs.arxiv.org/html/0706.3351] The idea that cell types are attractors, and that
  one network can hold several, is the shared logic with Cope's two-cell example (two different fixed-point
  attractors, one per cell). [read: https://arxiv.org/pdf/2305.12249]
- **Disputed.** Kauffman's simulation finding that attractors grow as the square root of N (matching a
  claimed square-root law of cell types) was challenged: Bilke and Sjunnesson argued undersampling and
  found linear growth, and Socolar and Kauffman 2002 revised to faster-than-linear for N up to 1200.
  [snippet: https://ar5iv.labs.arxiv.org/html/0706.3351] A 2019 review argues cell-type scaling compares
  well with attractor scaling; I could not check that. [snippet: https://arxiv.org/pdf/1902.00483]
- **Waddington's landscape** (1957 metaphor of a ball rolling down branching valleys): widely used as a
  picture of gene activity to cell fate; GRNs as nonlinear dynamical systems reach stable states read as
  fates, and network structure limits the likely transitions. [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC9184965] **Disputed:** a landscape written as a potential is
  incomplete (full dynamics needed); the idea that states simply flow downhill is "an oversimplification"
  (Rand and colleagues); smooth branching trajectories are questioned in favour of a transit view (Moris
  and colleagues). [snippet: https://wrap.warwick.ac.uk/165796/7/WRAP-Dynamical-landscapes-cell-fate-decisions-Rand-2022.pdf]
  [snippet: https://www.repository.cam.ac.uk/bitstream/1810/260715/1/Moris_et_al-2016-Nature_Reviews_Genetics-AM.pdf]
- **What it does not show.** That evolution can find, from nothing, networks whose attractors are useful
  cell types. Kauffman's networks are not selected for any task.

---

## Summary sections

### (a) How one network has been made to do both building and behaving, mechanism by mechanism

1. **Network outputs include structural actions** (divide, die, divide at an angle). Used by Joachimczak,
   Disset and Eggenberger; the same outputs, read later, can drive actuation (Joachimczak) or
   solidification and adhesion (Disset). [read, as cited above]
2. **Network outputs choose which of a few fixed parts to make** by a number, per site. Cope: node
   construction signature through lock and key to five types. Bongard: 43 factors, 23 acting on the body,
   chosen by regulatory region matches. [read]
3. **Network is built by a growth stage, then discarded** (Bongard): it builds body and brain, the brain
   runs. [read: https://meclab.w3.uvm.edu/papers/2002_CEC_Bongard.pdf]
4. **The network runs the same loop forever** (Cope; Joachimczak GRN-driven variant): the same state vector
   carries inputs, regulators, traits and control outputs; no separation. [read]
5. **Differences between cells come from different inputs to identical networks**: position and morphogens
   (Joachimczak, Eggenberger, Disset) or signals from a bound partner (Cope). [read]
6. **Same network, different part grows** therefore the control signals attached to that part (control
   parameters) get new meaning when the part changes. Cope states this as the design reason for "reuse of
   pre-evolved systems" and cites Shubin's repurposing. [read: https://arxiv.org/pdf/2305.12249]

### (b) What such systems have and have not been shown to evolve

Shown, in primary sources I read:
- Walking, swimming, chemotactic soft animats of hundreds of cells from one network (Joachimczak, 2,000
  generations, 20 runs per setting). [read: Frontiers page]
- Body-forming and nerve-forming genes becoming separate modules in successful runs (Bongard, 60 runs).
  [read]
- Several survival growth strategies without any shape in the fitness function (Disset, 10 runs). [read]
- In Protozoa: groups up to 12 cells after about 250 generations of pairs; node counts that move; one
  two-cell regulated difference of node type that spread to several local pairs. [read]

Not shown:
- A multicellular organism in which different cells do different jobs, persist, and give a measured gain.
  Cope: "not clear" it was adaptive. [read]
- Any repeat or control for the Protozoa result.
- Any case of a new function type arising.
- Cells with different **senses** that are also useful, and then used by the same network to decide
  actions, in an ecosystem with predators. (Joachimczak's animats move; Cope's cells feed; neither
  combines a food chain with differentiation.)

### (c) Where the list of possible functions is closed

| System | Closed list |
|---|---|
| Protozoa | 5 attachment types at fixed equal slots on the unit interval; 128 molecule kinds; node count and angle outside the network; three physical needs (mass, energy, molecules). Signature is continuous but only selects. |
| Bongard 2002 | 23 body actions, 20 regulators, fixed neuron kinds, one unit shape. |
| Joachimczak | divide, die, actuate; one cell material. |
| Disset | grow, rest, die, division axis, morphogen, solidify. |
| Eggenberger | divide, die, make transcription factor; morphogens fixed. |
| Lobo and Vico | "fixed set of simple structural genes". |
| Biomaker CA | 3 cell roles; the operations list. |

I found no source among those I could open where a cell's function is **built from continuous inherited
quantities** rather than picked from a list. In Protozoa, continuity sits in the signature and the control
parameters; the function itself is a slot index. That is my reading of the rule as printed; the paper does
not use the words "open" or "closed". [calc, from the rule] Note 52 lists ALIEN and Cell Lab as other
systems with per-cell programs or large lists; I did not reopen them.

### (d) Costs and scale

| System | Scale | Cost stated |
|---|---|---|
| Protozoa paper | one run, "3 days", about 330 to 400 generations; groups up to 12 cells | hardware, population, speed: not stated. Repository: GPU required; CUDA recommended. |
| Bongard 2002 | 60 runs, 300 generations, population 300 | not stated in what I read |
| Joachimczak 2015 | 20 runs per setting by 4 settings, 2,000 generations, population 300, up to 1,024 cells created | compute time not stated in the part I read |
| Disset 2016 | 10 runs, 300 generations | adding 3D realism raises compute and search difficulty (their stated trade-off) |
| Biomaker CA | evaluations of 16 runs of 1,000 steps; meta-evolution population 32 or 64 | the adaptive mutator was too costly in some meta-evolution runs (summariser's wording) |
| Eggenberger | population 120, grid 30 by 30 by 30 | genome length independent of cell number (his claimed benefit) |

Costs of the mechanism itself: Cope's cell carries a full recurrent network plus up to a handful of
nodes and a molecule store, per cell, ticked at intervals; in Joachimczak and Disset, a full network per
cell too (hundreds of cells). The papers give no per-cell cost. In Protozoa every part costs mass,
energy and molecules to build, with no numbers given.

### (e) What nobody has shown, as far as I could open

- Evolved differentiation that is **repeatedly** found, **useful**, and **inherited as a body plan**
  across many generations in an ecosystem with food chains.
- Differentiated cells whose **sensors** are different and that **use** them through the same network to
  fight, hunt, flee or cooperate, with measured benefit.
- A part whose function comes from continuous inherited quantities with no named list.
- A control run that isolates what the lock-and-key and the molecule gate add.
- A measure like haldanes applied to the network's outputs (Cope's paper has none).
- An effect on lineage of the node-count genes outside the network versus the network itself.

---

## Not opened, in full

- Cussat-Blanc, Harrington and Banzhaf review text (HAL bot wall); the Zendy PDF was empty.
- Stanley and Miikkulainen 2003 full text.
- Joachimczak and Wrobel 2012 (GECCO) and Joachimczak et al. 2013 (Artificial Life and Robotics) full text
  (a redirect to a repository handle; empty PDF), and the ALIFE 2014 paper.
- Joachimczak 2015's discussion section (page text cut off at 100,000 characters; second chunk gave only
  references).
- Lobo and Vico full text; Disset 2014 organogenesis and symbiotic structures papers.
- Protozoa GitHub `docs/` folder, protoevo.com (DNS failure), the project's itch.io page, Discord.
- Cell Lab, Schramm's virtual cells, Doursat chapters in full.
- The two YouTube videos (so I cannot say where "haldanes" appears).
- Waddington's own 1957 text; Huang's and Ferrell's papers (only citations seen).
