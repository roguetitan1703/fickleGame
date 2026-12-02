# New primitives and unit-based organisms: whether a simulation can produce new senses and functions, what the physical cases show, and how organisms of tens of units have been specified (2 Dec 2026)

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** Half 1: is there a principled argument about whether a computer simulation can produce genuinely new primitives (new
senses, new observables, new kinds of function), and what do the known physical cases show? Half 2: where organisms are simulated as
tens to hundreds of units, how were the units, their functions and their control specified?

**What the project already holds, not repeated here.** Notes 49 (open-ended evolution), 52 (artificial bodies from building blocks), 56
(from cells to bodies), 57 (how a single cell lives and decides), 61 (what a world offers to sense and exploit), 62 (tissues, modules and
the origin of neurons), 65 (many organisms over deep time), 66 (the minimal living system). Cited as "(note NN)".

**Marks.** [read: URL] I opened the source and it says so. [snippet: URL] only a search summary. [memory] recalled, not checked. [calc] my
arithmetic.

**How the reading went.** For most central papers I downloaded the PDF and ran `pdftotext`, so [read] is of the real text: Bird and Layzell
2002 (the evolved radio); Bird, Layzell, Webster and Husbands 2003 (Leonardo); Bird and Di Paolo 2008 (chapter on Pask); Cariani 2009
(Dagstuhl); Taylor 2019 (arXiv); Banzhaf et al. 2016 (preprint on Stepney's York site); Thompson 1997; Sims 1994 (both papers, karlsims.com);
Cheney et al. 2013; Pigozzi, Tang, Medvet and Ha 2022; Joachimczak's 2012 thesis; Moreno and Ofria 2021; Labusch and Polani; Olsson, Nehaniv and
Polani; Braccini 2024. The Framsticks pages and Pattee's "The physics of symbols" were read as HTML text from the authors' own sites. Goldsby et
al. 2012 and the ALIEN home page were read only through a fetcher's summary and are marked so. The built-in browser was not needed. Europe PMC's
full-text route returned HTTP 500 for the one paper tried (Goldsby). The Hertfordshire link I wanted for Liese, Polani and Uthmann returned a
different paper (Labusch and Polani), which I used for what it is.

**Could not open:** see the full list at the end (chiefly Cariani's 1989-1998 papers, Pask's originals, Rosen, Kampis, the Dittrich review, Medvet
2020, Joachimczak 2013-2016).

---

## Part 1. Can a simulation produce new primitives?

### 1.1 Cariani: the argument

**Definitions.** In the 2009 Dagstuhl paper Cariani separates "combinatoric" novelty (new combinations of existing primitives, Lloyd Morgan's
"resultants") from "creative" novelty (new primitives, "emergents") [read: https://drops.dagstuhl.de/storage/16dagstuhl-seminar-proceedings/dsp-vol09291/DagSemProc.09291.29/DagSemProc.09291.29.pdf,
the paper itself]. A primitive is "an indivisible, unitary entity, atom, or element in a system that has no internal parts of structure from
the perspective of that system"; examples: symbols in string rewrite systems, binary distinctions in flip-flop computers, whole machine states in
finite state automata. More widely a primitive can be a formal state, a functionality or operation, a perceptual primitive, or a basic part of an
observer's model; it "cannot be constructed from combinations of the other entities" [read: same]. "Although combinatoric systems may differ in
numbers of possible combinations, their set of possibilities is closed. Creative systems ... have open-sets of possibilities because of the
partial- or ill-defined nature of the space of possible primitives" [read: same, abstract].

**The closure claim.** "One does not create new alphabetical letter types by stringing together more and more existing letters"; "in our computer
simulations, we set up a space of variables and their possible states, but the simulation cannot add new variables and states simply by traversing
the simulation-states that we have given it" [read: same]. A second limit is separate: computation cannot "make measurements and act on the world
directly", so it is "completely disjoint from and complementary to sensing (measurements) and physical action". Footnote 7 says Goedel and Turing
results are not the source of closure: physical machines have finite state sets, equivalent to finite state automata; the limit is the fixed state
set. "One cannot bring new internal machine states into being by computing on the old state set. All growing automata require some material growth
process that lies outside the symbolic description of digital states" [read: same].

**The qualifier.** The abstract says pure computation "absent states or processes that are hidden from the observer ... cannot autonomously generate
new primitives". Creative emergence "comes naturally to those who adopt the epistemic perspective of a limited, but expandable observer": primitive
objects "almost always contain properties that are not ... fully known to the observer", and "these hidden aspects can come into play as primitives
interact through the underlying material processes". Footnote 5 says that for a "God's-eye view" "all novelty is necessarily of the combinatoric sort"
[read: same]. As written, the claim is relative to an observer without the full state.

**Test: emergence relative to a model.** An observer models the system. If behaviour changes but is still tracked with the model's categories, that
is combinatoric; if the observer must add "new categories/observables/states" to regain predictability, it is creative [read: same]. He credits Rosen's
definition (deviation of a material system from its model's prediction) and operationalises it: fixed, combinatoric and creative systems differ in
whether the observer must add states, transition rules, observables, actions or goals [read: same].

**Three kinds of emergence.** "Computational, thermodynamic, and relative to a model" is how secondary literature reports Cariani 1991 [snippet: search
summary of papers quoting it]. The Dagstuhl paper lists thermodynamic, computational, evolutionary, reductive and modelling-relation discourses and builds
on combinatoric versus creative [read: same]. I did not open the 1989 or 1991 texts, so I cannot give his own three-way split in his words.

**New sensors as the paradigm.** "We cannot combine information from our evolution-given senses ... to detect gamma radiation. Creation of the ability to
sense gamma rays ... adds a new primitive". Observables are "the perceptual primitives of scientific models"; each independent observable (mass, voltage,
current, temperature, velocity, humidity) "must be given a separate unit-dimension in a model" [read: same].

**Taxonomy and semiotic dimensions.** Devices have computation, measurement (sensors), action (effectors) and evaluation (performance measurement steering
behaviour or self-construction). Following Morris, function has syntactic (states), semantic (observables, actions) and pragmatic (goals) aspects. His
Table I: stable, combinatoric (search existing possibilities, e.g. trainable machines), creative ("add possibilities"; semantic row "evolve new observables,
actions (epistemic autonomy)") [read: same]. Bird et al. 2003 give the robot ladder: non-adaptive; "adaptive computational" (combinatorially emergent);
structurally adaptive, "creatively emergent in that they can generate new primitives" [read: https://users.sussex.ac.uk/~philh/pubs/36.2bird.pdf, the paper
itself]. Their example: a Khepera has 8 infrared sensors, 8 ambient-light sensors, 2 wheels; each light or infrared sensor records 1,024 values and each motor
81 integer values (-40 to +40), so the maximum number of primitives is fixed by design [read: same].

**What adaptive construction of a sensor requires.** "If sensors are adaptively constructed contingent on how well they perform a particular function, then
the external semantics of the internal states ... are now under the device's adaptive control", a "partial degree of 'epistemic autonomy'". A new independent
sensor raises "the dimensionality of the internal percept feature space ... by one"; internal states must be reallocated, so "while the state set remains the
same size, its effective dimensionality has increased". It "requires the ability to modify material structures or organizations"; "new states, sensors,
effectors, and goal structures must arise out of rate-dependent processes that create new attractor basins that were not part of the original high-level
digital description" [read: Dagstuhl PDF]. Three ways to open a computation: human-machine interaction; sensors and effectors on an external world; internal
analog dynamics [read: same]. He believes brains are mixed analog-digital, and notes that with analog states "it becomes more difficult and tedious to
recognize clearly when a new sensor or effector has been created" (footnote 9) [read: same].

**What it does not show.** The paper argues and reports no experiment. It calls the Pask ear "an existence proof that creative emergence is possible in
adaptive devices", "very rudimentary", "perhaps the only one" [read: same]. It does not discuss a simulation whose agent-side variables are hidden from the
experimenter beyond the "hidden states" qualifier.

### 1.2 Pask's electrochemical ear

**The device.** Small platinum electrodes in a dish of ferrous sulphate solution, connected to a current-limited source. "Metallic iron threads tend to form
between electrodes where maximum lines of current are flowing"; threads conduct, so current favours them; unused threads dissolve; threads compete for the
limited current and "a network of threads literally grows" [read: Bird and Di Paolo 2008, https://users.sussex.ac.uk/~ezequiel/Husbands_08_Ch08_185-212.pdf,
the chapter itself]. An elementary memory: a grown network, after the current distribution is changed and restored, regrows faster the longer it had been stable [read: same].

**Reported results.** Electrodes were tied to output devices; the reward was more current, "a form of positive reinforcement ... there is no specification of
what form the growth should take". Thread formation also responds to "vibrations, temperature, chemical environment, and magnetic fields", so any of them can act
as a stimulus [read: same]. Pask "was able to train an assemblage to act as an 'ear' that could discriminate between a 50 Hz and 100 Hz tone in about half a day";
he also grew a detector of magnetism and one sensitive to pH [read: Bird and Layzell 2002, https://people.duke.edu/~ng46/topics/evolved-radio.pdf, the paper itself].
Bird and Di Paolo: Pask (1959) describes a network that "initially responded to 50 Hz and then ... could discriminate between this tone and 100 Hz"; "in each case ... a
sensor that he had not specified in advance" [read: Bird and Di Paolo]. The origin account is Stafford Beer's memoir: a night in 1956 or 1957, a microphone trailed out
of a window into Baker Street, Pask saying "It's growing an ear" [read: same, quoting Beer 2001]. Others date the demonstration to 1958 [read: Bird and Layzell reference 12].

**Documentation.** "We lack clear information about the experimental details, even though Pask continued in-depth investigations ... There has not, to our knowledge,
ever been an independent replication of these experiments." Beer "cannot remember the exact details of how they rewarded the system" [read: Bird and Di Paolo, footnote 10].
Braccini 2024 calls Pask's attempts "remarkable but unique" [read: https://www.arxiv.org/pdf/2406.08005]. I did not open Pask's own papers; the quantitative claims are second-hand in
every source I saw.

**Pask's framing** (Pask 1959 p. 262, quoted): "a machine which consists of a possibly unlimited number of components such that the function of these components is not
defined beforehand ... the designer need not specify the set of possible entities"; such systems "alter their own relevance criteria, and ... by the expedient of building
sense organs" [read: Bird and Di Paolo].

### 1.3 Thompson's evolved FPGA circuits (1996-1997)

**Set-up.** A 10 by 10 corner (100 cells) of a Xilinx XC6216 (64 by 64 cells); 1,800-bit genome; population 50; one elite, linear rank selection, single point crossover 0.7;
every individual instantiated on the real chip and scored from its real output [read: https://cse-robotics.engr.tamu.edu/dshell/cs625/Thompson96Evolved.pdf, the paper itself].
Task: tell a 1 kHz from a 10 kHz square wave with no clock and no off-chip parts, using the chip's propagation delays of a few nanoseconds per cell [read: same].

**What arose.** No individual of the initial 50 showed ability. Best copied the input by generation 220; definite progress near 650; "perfect desired behaviour" at 3,500; spikes
removed near 4,100. The circuit is non-modular with many feedback paths. After pruning cells with no path to the output, 32 cells were functional, yet some further cells with no
connected path degraded performance when clamped: they act "by some means other than the normal cell-to-cell wires", probably "very localised interaction with immediately
neighbouring components", through power-supply wiring or electromagnetic coupling. It worked over the roughly 10 C range met during evolution and failed outside it (tested near 23.5,
31.2 and 43.0 C) [read: same].

**What did not arise.** A new sensor: the input and output pins were supplied. Thompson's point: let "the genuine inherent physical behaviour of the silicon" be used "rather than just
using hardware as a fast implementation of an idealised simulation" [read: same]. Bird and Layzell treat the radio, not this circuit, as the second sensor-construction case after Pask
[read: Bird and Layzell 2002].

### 1.4 Layzell's evolvable motherboard and the evolved radio

**Testbed.** A triangular matrix of analogue switches (2003 paper: 48 by 48, about 1,500 switches, configured in under 1 ms) into which circuit elements are plugged. The switches "behave
like low value resistors, but also exhibit a small degree of capacitance and inductance, and may therefore play an active part" [read: Bird and Layzell 2002; Bird et al. 2003].

**Oscillator.** 10 bipolar transistors; generational GA with single point crossover, rank selection, elitism; target 25 kHz; a floor at 60 Hz so mains hum did not count. Layzell had to reward
amplitude "even if the signal was just noise, in order to kick-start" evolution. Of 20 runs, 10 reached the target within 1% with at least 100 mV: "the first intrinsically evolved oscillators
to reach their target frequencies". Swapping in nominally identical transistors changed the frequency by up to 30%; "a simulation ... that incorporated all the parasitic capacitance expected to exist
... failed to oscillate" [read: Bird and Layzell 2002].

**Radio.** Some high-scoring circuits showed 10-50 mV signals with rapidly fluctuating frequency: they had "amplified radio signals present in the air that were stable enough over the 2 ms sampling
period", generated by nearby PCs. The antenna was board tracks connected to an open programmable switch (at least 100 megaohm input impedance): in non-oscillating circuits a hand brought near raised
the output, which stayed high and fell if the person was earthed. "The evolutionary process had utilised not only the EM's transistors, but also the analogue switches and the printed circuit" [read: same].

**Other exploited channels.** The oscilloscope as a path to 0 V through 10 megaohm (unplug it and the circuit stopped; a SPICE model with it as a resistor worked); oscillation that stopped when a soldering iron
on a nearby bench was unplugged; a circuit that failed if switches were set in a different order (a dependence on initial charge) [read: same].

**Conditions and limits stated.** Three properties: situated in the physical world; primitives with no fixed functional roles; primitives sensitive to a wide range of environmental stimuli. It is "only the second
device ever whose sensors were constructed in a way that in key aspects is analogous to that found in nature". Circuits "do not always generalise well"; constraining evolution makes them robust "but we also lose
any of the possible advantages of unconventional design" [read: same]. What it does not show: the radio was a by-product of a fitness that rewarded amplitude whatever its source, found by inspection after the fact, with
no task that depended on it; one board, one lab; the number of runs showing radio behaviour is not in the text [read: same].

### 1.5 The argument that simulation cannot do it (Bird and Layzell)

Thesis: "it is practically impossible to implement a similar process in simulation". Reasoning: "the experimenter sets a bound on the possible interactions between the agent and the environment", because "the
experimenter has to model explicitly how different environmental stimuli change the state of the sensors" and only simulates what he thinks relevant "otherwise the simulation would become computationally
intractable"; so the interactions "are prespecified and cannot vary: an external observer can model the system deterministically (Conrad)". The reply that a simulation could model novelty "from an agent's
perspective" is answered with Lewontin: the world can be partitioned into infinite niches but "we can only know which of these partitions are niches by the presence of an organism"; so for stimuli, "novel sensors are
constructed when a device, rather than an experimenter, determines which of the infinite number of environmental perturbations act as useful stimuli" [read: Bird and Layzell 2002]. The argument concerns who selects stimulus
channels and the completeness of the simulated world, not computability.

### 1.6 Pattee, Rosen, Kampis

**Pattee 2001**, "The Physics of Symbols: Bridging the Epistemic Cut": evolution needs "a primeval epistemic cut that separates energy-degenerate, rate-independent genetic symbols from the rate-dependent dynamics of
construction"; "the converse of control is measurement in which a rate-dependent dynamical state is coded into quiescent symbols" [read: http://casci.binghamton.edu/publications/pattee/pattee.html, the paper itself].
His section on "Physics-free models - Artificial life" lists Langton, Ray's Tierra, Holland's Echo, Kauffman, Fontana and says such models "do not address Pearson's question"; the physics-free modeller "would answer that
the essential properties of life are distinguished by abstract relations that do not depend on any particular physical realization"; von Neumann "did not believe" they would answer why the molecules are as they are.
Section 9: a bridge across an epistemic cut "by a single dynamical description is not possible even in principle" (von Neumann's regress of measuring devices M, M') [read: same]. The page does not discuss new sensors as
such. Cariani did his doctorate with Pattee [read: https://pangaro.com/CCS/CCS-History/CCS-Cariani-Ear.html, a 1995 talk announcement, fetcher summary].

**Rosen and Kampis.** Rosen (life as closure to efficient causation; not simulable by a Turing machine) and Kampis (component-systems whose states cannot be listed in advance) are the usual non-computable positions
cited beside Cariani [memory]. Cariani credits Rosen for the model-deviation definition [read: Dagstuhl PDF]. Neither opened.

### 1.7 Tim Taylor 2019

**Source.** "Evolutionary Innovations and Where to Find Them", Artificial Life 25(2) [read: https://arxiv.org/pdf/1806.01883, the paper itself].

**Kinds of novelty**, relative to a model and meta-model: exploratory (new instance within the model), expansive (new type within the meta-model), transformational ("a novelty that introduces a new concept, necessitating
a change in the meta-model"). Transformational examples: "a major transition in individuality, the appearance of winged flight, and the appearance of visual sensory systems"; in virtual creatures, "flight where only
terrestrial locomotion had existed previously". He fixes the model at the system's inception, so later instances of a kind stay transformational [read: same].

**Where the extra space comes from.** "In the biological world ... the extra space was always there in the complexity of the laws of physics and chemistry". "Engineered physical evolutionary systems can also make use of
this existing complexity - indeed, the most impressive instances of transformational novelties arising in artificial systems are found in physical systems, e.g. [Cariani 1993, Thompson]". The actual state space does not
expand; a transformational novelty "reveals a deficiency in the model" [read: same, section 4.3.1].

**What he says a computational system could do.** (i) A world "with rich possibilities for complexity in its laws of dynamics and interactions"; "most existing ALife work with computational evolution takes place in very
impoverished virtual environments". (ii) Dynamically enlarge phenotype space while running, e.g. by letting agents reach new internet resources. (iii) Multi-property components (mechanical, chemical, electrical) acting
as "transdomain bridges" by exaptation: "Most computational evolutionary systems lack significantly multi-property components ... The examples that currently benefit the most ... are those in which the evolving agents are
embedded within a simulated physical environment". (iv) Non-additive composition, as a photoreceptor protein arises from an amino-acid sequence [read: same, section 4.3].

**Function reformulated.** Parameter Space (informational specifications), Organisation Space (configurations of material), Action Space; behaviour is "the change in state of one organisation brought about by the action
of another"; new behaviour arises "if the organisation is able to utilise a new feature of the laws of physics that was not previously exploited, or if the organisation represents a new boundary condition" (after Pattee).
Example: a cam and follower rod added to a cogwheel system make a sound, "a transformational novelty ... (assuming our model did not already include the concept of discrete sound generation)" [read: same].

**Limit.** The formalism helps directly only with exploratory open-endedness; expansive and transformational cases involve "concepts not explicitly covered by the formalism" [read: same]. He does not claim a simulation
has produced a transformational novelty.

### 1.8 Banzhaf et al. 2016

**Source.** "Defining and simulating open-ended novelty", Theory in Biosciences 135(3) [read: https://www-users.york.ac.uk/~ss44/bib/ss/nonstd/tbs16.pdf, the preprint, the paper itself].

**Types.** Type-0 variation, "novelty within the model" (changing a gene to another allele; a bit flipped in a fixed-length GA). Type-1 innovation: new types conforming to existing meta-model concepts. Type-2 emergence:
"novelty that changes the meta-model", e.g. "the addition of the concept of energy to a meta-model based on movements", "new mechanisms for variation, such as sexual recombination". The meta-model has entities, systems,
environments, interactions and levels; a new level is type-2 the first time and type-1 afterwards [read: same].

**What simulator code needs for type-2.** Five options: (1) recognised outside the simulation (the flock in boids); (2) pre-coded recognisers; (3) pre-coded structural rules that make it a component; (4) the simulator recognises
it and generates new code (self-modifying code); (5) the simulator captures it by generating shortcut code. Options 1-3 depend on the designer's anticipation. Automata chemistries (Tierra, Avida, Stringmol) build entities as
instruction strings, "hence new code" [read: same].

**Limits.** Entities needed grow exponentially with levels (a level-k system holds m^k level-0 entities if each system has m components [calc, their formula]); "one can still simulate effectively open-ended systems if the total number of
levels ... is low enough ... though effectively open-ended, the system will eventually exhaust its possibilities". Theoretically open-ended (mathematical universe) versus effectively open-ended (physical). A lowest "generative layer"
(artificial chemistry, level 0) provides "the 'physics' ... and 'chemistry' (combinatorics)" and "should be able to subsume all the diversity created by putative lower levels"; examples: bit strings, Hutton's artificial molecules,
Koza's code. Hard-coded shortcuts can hard-code the novelty sought [read: same].

### 1.9 The counter-argument: rich simulated physics

Stated in four places, none an experiment producing a new sensor. (1) Taylor's options (i) and (iii): richer laws, multi-property components, agents in a simulated physical environment [read: Taylor]. (2) Banzhaf et al.'s generative layer
and "effectively open-ended" simulations of a few levels [read: Banzhaf]. (3) Artificial chemistry as a class: Fontana, Hutton, Dittrich, Ziegler and Banzhaf 2001 (its table of contents lists "Constructive Dynamical Systems",
section 2.3.5) [snippet: typeset.io copy; substance memory]. (4) Pattee's description of "physics-free" models: they assume life's essentials "do not depend on any particular physical realization"; he argues such models do not address his
question, not that rich simulated physics cannot [read: Pattee]. Against these, Bird and Layzell's and Cariani's answer is that every such world is a designer's list of interaction channels, hence bounded for a holder of the specification
(1.1, 1.5). Banzhaf et al. footnote 10 says their entity-count argument "applies to any physical simulation, not just to computational ones" [read: Banzhaf]. No opened author argued that rich simulated physics suffices without
qualification. Stanley, Lehman and Soros (2017) present open-endedness as long studied in artificial life yet "obscure" [snippet: O'Reilly Radar]; not read for a position on primitives.

### 1.10 Evolving sensors in simulation: what could vary

**Sims 1994.** Three sensor kinds: joint angle; contact (+1 or -1); photosensors (three signals, light direction). "Other types of sensors, such as accelerometers ... or even other types of effectors such as sound or scent emitters
... might also be interesting"; sensors "can be enabled or disabled as appropriate" (contact on land, photosensors for following); competition paper adds "cube sensors" and "opponent sensors" [read: https://www.karlsims.com/papers/siggraph94.pdf
and https://www.karlsims.com/papers/alife94.pdf, the papers themselves]. Evolution decides where sensors sit (they belong to parts) and how they are wired, not what is sensed.

**Liese, Polani and Uthmann 2001** (Artificial Life 7(2)): a GA evolves the spectral sensitivity of visual receptors in a continuous virtual environment; it "balances sensor cost against agent performance" and sensitivity comes to match the emission
spectrum of target objects [snippet: https://uhra.herts.ac.uk/handle/2299/3074]. The sensed kind (light) is fixed; a response curve varies.

**Labusch and Polani** (Hertfordshire report): agents evolve "not the sensor itself ... but ... the way the information flow coming through a predefined sensoric interface can be interpreted", a "metasensorics"; genome of real-valued controller
entries; steady-state replacement of an agent that dies of energy loss [read: https://uhra.herts.ac.uk/id/eprint/274/1/903522.pdf]. **Olsson, Nehaniv and Polani**: evolve the layout of visual sensors under weighted redundancy and novelty terms
(mutual information; Crutchfield's metric) [read: https://uhra.herts.ac.uk/id/eprint/396/1/101984.pdf, abstract and first page].

**Braccini 2024** (arXiv 2406.08005): "sensors appear as designer-imposed properties of the robot ... and not degrees of freedom"; sensor evolution "often boils down to a particular morphological composition of predetermined sensor building
blocks, a specific choice among the combinatorial possibilities of sensors offered by the designer's sensor library". Since Pask 1958 and Thompson "little has been done"; "the primary reason ... is the impossibility of having real changes in
the physical substrate". Examples: a GA changing "the positions and ranges of the sensors, all of the same type"; works choosing "the range, placement, and type of sensors". His "metasensor" layer searches for the best interpretation of input
signals [read: https://www.arxiv.org/pdf/2406.08005].

**Not opened:** Balakrishnan and Honavar 1996, Mark, Polani and Uthmann 1998, Jung et al., the Dautenhahn et al. 2001 editorial. As described by Braccini and by the later papers, they vary position, range, number or response curve within a fixed list of kinds [snippet].

**Summary.** In the work opened, what varies is placement, number, range, response-curve parameters, layout, interpretation of a fixed channel, or choice from a designer's library. In none could evolution newly select a physical quantity outside the
designer's list.

---

## Part 2. Organisms simulated as tens to hundreds of units

### 2.1 Karl Sims 1994

**Papers.** "Evolving Virtual Creatures" (SIGGRAPH) and "Evolving 3D Morphology and Behavior by Competition" (Artificial Life IV) [read: karlsims.com PDFs, the papers themselves].

**Genotype.** A directed graph of nodes and connections, cycles allowed. A node holds the dimensions of a rigid box, a joint type (rigid, revolute, twist, universal, bend-twist, twist-bend, spherical), joint limits, a recursive-limit, and a set of local
neurons. A connection holds position, orientation, scale and reflection of the child relative to the parent and a terminal-only flag. A creature is grown from a root node; recursion gives repeated segments; a node can be instantiated many times [read: Sims 1994a].

**Brain.** A nested directed graph: each morphological node contains a graph of sensors, neurons and effectors, so "blocks of neural control circuitry [are] replicated along with each instanced part", each a "similar but independent local control system".
Local neurons connect only to sensors and neurons in the parent or child part. A separate set of neurons not attached to any part gives "global synchronization or centralized control" and can read from sensors or neurons in any specific part instance [read: same].

**Neuron functions (all 23):** sum, product, divide, sum-threshold, greater-than, sign-of, min, max, abs, if, interpolate, sin, cos, atan, log, expt, sigmoid, integrate, differentiate, smooth, memory, oscillate-wave, oscillate-saw [read: same; count mine, calc]. At most
three inputs, weighted. Sims: less biologically realistic than sum and threshold "but it is hoped that it makes the evolution of interesting behaviors more likely" [read: same].

**Sensors:** joint angle, contact (one per face of each part, no distinction between self and environment), photosensors (three signals); competition paper adds cube and opponent sensors. **Effector:** one kind, joint force at each degree of freedom, strength proportional to the
cross-sectional area of the parts joined; "sound or scent emitters ... might also be interesting, but only effectors that exert simulated muscle forces are used here" [read: Sims 1994a, b].

**Population.** Typically 300; survival ratio 1/5; offspring 40% asexual, 30% crossover, 30% grafting; 50 to 100 generations per evolution; 100 generations at population 300 "might take around three hours ... on a 32 processor CM-5"; no hand-designed seeds in the shown examples. Fitness
is an explicit score: swimming or land speed, jump height, light following; in the second paper, relative scores in one-on-one contests for a cube, with one- or two-species populations [read: same].

**What arose.** Swimming, walking, jumping, following, and in contests varied strategies; separate runs gave "completely different locomotion strategies" and a population "often converges toward homogeneity" [read: same]. **What it does not show:** metabolism, death, continuous reproduction or ecology;
generational replacement from scored trials; sensor, effector and neuron kinds are the closed lists above. Sims himself describes "unbounded genetic languages" that "allow new parameters and new dimensions to be added to the genetic space" [read: Sims 1994a].

### 2.2 Framsticks

**Model.** Komosinski and Ulatowski's simulator: physical simulation of sticks (finite elements, rigid-body dynamics), a neural module, an energy module, a creation module. "A group of connected sticks makes up an independent organism" [read: https://www.framsticks.com/a/al_model.html, official page].

**Encodings** [read: https://www.framsticks.com/a/al_genotype.html]: f0/f0s (low-level, "any creatures"), f1 (recursive), f4 (developmental), fH, fB ("biological" genes with codons), f5, f6 (chemical and metabolic rules of growing), f7 ("messy" genome), fL (L-system "rules of body and brain development"),
f9 (3D turtle, cannot encode the network), fF (Foraminifera, 10 parameters), fS, fG ("gene regulatory network"), f0Fuzzy, fn: 15 in all [calc]. Higher encodings translate to f0 before a body is built. Descriptions specify "parts, joints, neurons, and neuron items (connections, sensors, effectors)"
[read: http://www.framsticks.com/files/common/ComparisonGeneticEncodings3DAgents.pdf, keyword reading], so receptors and effectors are in the genotype.

**Neurons, receptors, effectors** [read: https://www.framsticks.com/neurons_summary, /brain_simulation, /muscles_and_receptors]. At least 34 types are listed (the application holds the current set; users can add "sophisticated sensors and effectors" in FramScript `.neuro` files):
generic N (inertia default 0.8, force 0.04, sigmoid 2), Nu, Nn, D, Delay, Thr, Rnd, Sin, Fuzzy, Constant, Ch, ChMux, ChSel; sensors G, Gpart, T (touch and proximity, range 0..1), Tcontact, Tproximity, S (smell: energy over distance squared, summed), S0, S1, Light, SeeLight, SeeLight2,
Water, Energy, VEye, VMotor; effectors | (bend muscle, angle = range x signal x 180 degrees), @ (rotation), M (solids), LMu, PIDP. Sets are designer-written, with a few continuous parameters each, extended by humans.

**Selection.** The experiment script decides. A user fitness formula, or an energy model: creatures gain energy by assimilation or food and "use it for the work of muscles and neurons"; "after using up all its energy an organism may 'die'"; a "Death" switch removes objects at zero energy [read:
al_params.html, al_model.html]. The page states the aim that organisms "without a purpose ... discover new ways of living" [read: al_model.html]. Units per organism are not stated on the pages read. **Does not show:** receptors or effectors arising from couplings not scripted.

### 2.3 Joachimczak, Suzuki, Arita; Joachimczak and Wrobel

**2012 thesis** [read: https://pbc.gda.pl//Content/23975/joachimczak_michal_dr.pdf, the thesis itself]. Development "starts from a single, undifferentiated cell"; "each cell contains a copy of the" genome; behaviour results from gene products, signals including those of other cells, and physics.

**Genome.** Promoters (additive, multiplicative), products (transcription factors; morphogens that "diffuse outside the cell ... and can bind to regulatory elements of other cells"), special elements (external factors as inputs, effectors as outputs). Binding is abstracted to weights.

**Cell functions.** Inputs: a constant "1" and up to four maternal morphogen gradients from four fixed points, from which a cell "can determine its approximate location". Outputs (Table 6.2): divide (threshold 0.8 in the open-ended runs), die (0.5), change radius, three rotations of the daughter's orientation.
Cells are spheres with repulsion and adhesion; the diffusion method is O(n^2) in cell number. Differentiation: the GRN state of each cell (cells coloured by state) [read: same].

**Sizes.** Cell limit 150, later 400 ("non viable" at 400); damage tests at 12, 64, 96, 128 cells; shape targets of 50, 128 and 74 cells reported from related work [read: same].

**Open-ended chapter.** "An open ended system for the evolution of morphologies without an objective fitness function": novelty search, an archive of novel phenotypes, voxel-overlap distance with PCA alignment; population 300, no elitism, no crossover (to trace ancestry), 5,000 generations [read: same, chapter 7].
Cells sense only position (through the gradients) and morphogens; no energy economy or starvation; reproduction by a GA with an explicit novelty score.

**Animats.** The thesis tests the GRN as controller (chapter 5, food problems); I read only the table of contents and figure list. The 2013 paper "Evolutionary design of soft-bodied animats with decentralized control" is described as cells sharing one genome encoding a GRN with morphogen signalling, locomotion emerging from coordinated GRN activity
[snippet: https://e-space.mmu.ac.uk/617696]; the PDF fetch was redirected and then returned 403. The 2016 "Artificial Metamorphosis" paper: listing only [snippet]. **Does not show:** more than six effectors and five inputs per cell; cap of 150-400 cells; organism reproduction by a GA.

### 2.4 Voxel and modular robots

**Cheney et al. 2013** (GECCO) [read: https://www.uvm.edu/neurobotics/pubs/pdf/2013_CheneyMacCurdyCluneLipson_UnshacklingEvolution_GECCO.pdf, the paper itself]. Voxels in a 10 x 10 x 10 box (1,000 positions). Up to four materials: green, periodic volumetric actuation of 20%; light blue soft passive;
red, counter-phase actuation; dark blue stiff passive. No sensors, no controller: actuation is a global open-loop oscillation. Encoding CPPN-NEAT (inputs x, y, z and distance from centre; outputs presence and material; functions sine, sigmoid, Gaussian, linear); the direct encoding needs 1,000 x 5 = 5,000 values.
35 runs per treatment, population 30, 1,000 generations, fitness = displacement over 10 cycles with a size penalty. CPPN outperformed direct encoding. Units neither reproduce nor die; a unit's function is one of four materials.

**Medvet et al.** GECCO 2020 not opened; a search summary says each voxel has an embedded neural network using local sensors plus information from adjacent voxels [snippet: https://medvet.inginf.units.it/publications/2020-c-mbdf-evolution/]. I read Pigozzi, Tang, Medvet and Ha 2022 (arXiv 2204.06481) [read: https://arxiv.org/pdf/2204.06481v1.pdf, the paper itself]:
a voxel is a spring-damper-mass square joined to four neighbours; its controller takes four sensors (area ratio, touch, x and y velocity; normalised, Gaussian noise) and outputs one actuation value. All voxels share parameters; a one-hot position encoding lets voxels distinguish themselves. Shapes: "biped" 4 x 3 with a gap (10 voxels), "comb" 7 x 2 with gaps (11 voxels);
the self-attention controller has 73 parameters for the biped (41 MLP, 32 attention). Variants: communication-less MLP, and MLP-Comm passing four values to neighbours. GA population 100, tournament 5, mutation probability 0.35, 20,000 evaluations; fitness = locomotion speed. The plain communication-less MLP "fails"; attention and MLP-Comm succeed.

**Kriegman et al. 2020** (PNAS 117(4)): two voxel types, passive and contractile; evolved in simulation, six built from Xenopus skin and cardiac cells, a quadruped 650-750 microns [snippet: search summary of PMC6994979]; voxel counts and set-up not read.

### 2.5 Shared genome, differentiation, sensing/acting/signalling, population with reproduction and death

The closest I found:

**Goldsby, Dornhaus, Kerr and Ofria 2012** (PNAS 109(34); Avida) [read: summary of the paper from https://pmc.ncbi.nlm.nih.gov/articles/PMC3427090/, by a fetcher]. 400 competing colonies per world, each a 5 x 5 toroidal grid of up to 25 clonal digital organisms. Instruction set: standard Avida plus
messaging (two numbers) and sensing of own x and y, absent from the ancestor; nine resource types tied to Boolean functions (NOT to EQU); fixed 100-instruction genomes; ancestor exports only NOT. A colony replicates after collecting a set amount of resource (500 units in the main treatment), replacing a random colony. "Mutations occur only
when a colony divides", so members are identical; division of labour must come from stochasticity, plasticity or messaging. Task-switching cost 0, 25 or 50 CPU cycles; 50 trials per treatment, 201,000 updates. Higher costs gave more division of labour at 250 and 500 units (Kruskal-Wallis P = 0.005); in one colony an isolated organism did only OR while the
colony did seven tasks and removing messaging made it sterile. Fitness is implicit in resource-gathering rate; no external score. Unit functions: compute, message, sense location.

**Moreno and Ofria 2021** (arXiv 2104.10081) [read: https://arxiv.org/pdf/2104.10081, the paper itself]. Digital cells on a toroidal grid, each run by a heritable SignalGP program (four hardware copies per cell, one per direction, coordinating by internal signals). Cells collect resource and pay one unit to place a daughter on an adjoining tile,
replacing any occupant; resource decays. Daughters may join or leave a kin group; cells recognise kin and message or share resource with them. Selection is "implicit"; eight case studies showed reproductive division of labour, resource sharing, investment in offspring groups, messaging-mediated asymmetry, morphological patterning and adaptive
apoptosis (knockout competitions, p < 0.001). Group sizes not extracted. The cell is the genome-bearing, reproducing unit; the kin group has no genome.

**ALIEN** [read: fetcher summary of https://alien-project.org/]. Particle-and-bond soft bodies, "millions of particles in real time"; "bodies grow cell by cell from genes"; constructor cells read a genome; "replication from stored information, instead of copying the body itself, is what makes open-ended evolution possible"; mutations change neural networks, cell properties, genome
structure and mutation rates; energy circulates among cells, free particles and an optional pool; selection "arises from limited energy, predation and competition for space"; "no external fitness function decides what survives". Fourteen cell types are listed: sensor, muscle, attacker, injector, digestor, defender, depot, generator, memory, communicator, reconnector,
detonator, base, void (constructors appear in the text). Whether all cells share one genome is not stated. Hardware requirement: NVIDIA RTX 20 or newer with Vulkan 1.3. The page gives no limit on cells per creature.

**Considered, weaker:** Joachimczak's open-ended chapter (explicit novelty score, no energy or death); Framsticks' energy-and-death mode (closed neuron lists). A 2025 "Guideless Artificial Life Model" paper and ProtoEvo (ALIFE 2023) surfaced in search; not opened [snippet].

**Plain answer.** The combination asked for (one genome, differentiation by position or neighbours, sensing, acting and signalling, a reproducing and dying population, no applied fitness score) is met in part by Moreno and Ofria and by ALIEN and nearly met by Goldsby et al. None has a unit whose sensing is a quantity outside the designer's list. I found no system in which a unit is a
continuous inherited bundle of coupling target, strength, response and timescale.

---

## Part 3. The closing sections

### (a) The argument for and against

**Against (simulation cannot, as such).**
- Cariani: a computation is a fixed set of states and variables; new states cannot come from computing on the old; sensors and effectors on a world, internal analog dynamics or humans are needed; the condition is "absent states or processes that are hidden from the observer" [read: Dagstuhl PDF].
- Bird and Layzell; Bird et al.: a simulation's designer models how stimuli change sensor state and simulates only what he thinks relevant, so interactions are prespecified; a new sensor arises when a device, not an experimenter, determines which perturbation counts as a stimulus [read].
- Pattee: symbols and dynamics are complementary; measurement is not describable by the laws from within; physics-free models do not address his question [read].
- Rosen, Kampis: non-computable life; component-systems with unlistable states [memory].
- Banzhaf et al., in part: type-2 novelty needs anticipation or generated code; shortcuts can hard-code the result; entity counts bound the levels [read].

**For (simulation can, or can effectively).**
- Banzhaf et al.: with a generative layer (artificial chemistry) a simulation can be effectively open-ended over a few levels, as any physical system is only effectively so [read].
- Taylor: the extra state space was "always there" in physics; a computational world can have "rich possibilities ... in its laws of dynamics and interactions"; multi-property components and non-additive composition are routes; simulated physical environments benefit most so far; novelty is relative to a model [read].
- Artificial chemistries: new objects and reactions come from computed interaction of structures [memory; table of contents snippet].
- Cariani himself lists coupling to sensors and effectors or analog dynamics as ways a computation is opened, and states the claim for an observer without the full state [read].

**Who holds what.** Strict closure: Cariani, Bird and Layzell, Pattee (with caveats), Rosen, Kampis. Conditional "effectively": Banzhaf et al. Through richer simulated physics: Taylor. Not found: a simulation that newly selected a physical coupling the author had not listed.

### (b) The physical cases

| Case | What arose | Evidence | Why it could arise | What it does not establish |
|---|---|---|---|---|
| Pask's ear (1956-60) | Iron-thread network responding to sound; 50 Hz versus 100 Hz "in about half a day"; also magnetism, pH | Pask 1958-61 not opened; Beer memoir; Bird and Di Paolo: no independent replication, details unclear | Growth medium with no assigned function; reward only more current; threads respond to vibration, chemistry, magnetism | Quantities; replication; generality |
| Thompson FPGA (1996-97) | 100-cell corner, 1,800-bit genome, population 50; about 4,100 generations to a clean 1 kHz versus 10 kHz discriminator on 32 cells, no clock | Thompson 1997 [read] | Real silicon dynamics; unconnected cells coupled in ways outside the design model | No new sensor; works only over the temperatures seen |
| Layzell oscillator | 10 of 20 runs at 25 kHz within 1%; swapping nominally identical transistors shifted frequency up to 30%; a model with expected parasitics failed to oscillate | Bird and Layzell 2002 [read] | Switches and board behave as active components | Mechanism unexplained |
| Evolved radio | Circuits amplifying PC emissions through board tracks and an open switch (at least 100 megaohm) as antenna; hand effect confirmed | Bird and Layzell 2002 [read] | Fitness rewarded amplitude even from noise; board formed an antenna | Not selected for radio; one board and lab; no task depended on it |

What they establish: a system selected only on a real-world output can become coupled to a physical quantity the experimenter did not list (radio in the lab; thread growth responsive to sound); models with the expected parasitics did not reproduce the oscillator; the coupled quantity was set by the surrounding environment (radio, a soldering iron on the mains,
temperature, charge). What they do not: that this happens only in hardware; that a simulation with many propagating quantities could not do it; that it repeats or generalises; that the sensing served a reproducing organism-like system [read: Bird and Layzell 2002; Thompson 1997; Bird and Di Paolo 2008].

### (c) Unit-based organism simulations

| System | Units per organism | What a unit can do | Closed sets | How units differ | Reproduces without an externally set fitness function? |
|---|---|---|---|---|---|
| Sims 1994 | variable grown hierarchy of boxes (maximum not read) | joint force; sense joint angle, contact, light; local neurons | 3 sensors, 1 effector, 7 joint types, 23 neuron functions | graph node identity, recursion, parent/child wiring | No: explicit score; population 300, survival 1/5 [read] |
| Framsticks | sticks (count not stated) | muscles; receptors G, T, S, Light, Energy and others; neurons | at least 34 neuron types, scriptable; 15 encodings | by encoding (f4, fL, fG); neurons placed on parts | Either: user fitness formula or energy model with death [read] |
| Joachimczak 2012 thesis | up to 150 (later 400) spheres | divide, die, change radius, rotate daughter; sense constant and 4 gradients; morphogens | 6 effectors, 5 inputs | GRN state; position via gradients | Shapes: explicit fitness. Chapter 7: novelty search, 5,000 generations, population 300, no energy [read] |
| Joachimczak et al. animats 2013-16 | not read | not read | not read | shared genome and GRN [snippet] | not read |
| Cheney et al. 2013 | up to 1,000 voxel positions | one of 4 materials (two actuated phases at 20%) | 4 materials; 4 CPPN functions | by location (CPPN) | No: speed; population 30, 1,000 generations [read] |
| Pigozzi, Tang, Medvet, Ha 2022 | 10 and 11 voxels | sense area, touch, velocity x and y; output one actuation value; (variant) 4 values to neighbours | 4 sensors, 1 actuator; shared parameters | one-hot position input | No: speed; population 100, 20,000 evaluations [read] |
| Kriegman et al. 2020 | not read | passive or contractile voxel | 2 kinds | by position | No [snippet] |
| Goldsby et al. 2012 | up to 25 clonal organisms per colony | 9 logic tasks, message, sense x and y | Avida instructions plus messaging and location; 100-instruction genome | stochasticity, plasticity, messaging | In form yes: colony replicates at 500 resource units; 400 colonies [read: summary] |
| Moreno and Ofria 2021 | kin groups of cells (size not extracted) | collect resource, reproduce, recognise kin, message, share, apoptosis | SignalGP instructions; four directions | evolved regulation and local messages | Yes: implicit selection [read] |
| ALIEN | not stated | 14 cell types (sensor, muscle, attacker, injector, digestor, defender, depot, generator, memory, communicator, reconnector, detonator, base, void) | the 14 types | by type and genome; shared genome not stated | Yes: "no external fitness function" [read: summary] |

### (d) What remains unshown

- That any simulation has produced a sensor kind that was not a listed entry, or a continuous variation of one. None found; Braccini 2024 calls the literature "limited ... in number and relevance" [read].
- That the closure argument holds against a simulation whose units couple, through continuous inherited coefficients, to many propagating quantities with no enumeration of which couplings matter. Cariani's "hidden from the observer" qualifier and Taylor's "rich laws" option point to it; no opened source reports the test [read].
- That Pask's results are reliable: no independent replication, unclear details [read: Bird and Di Paolo].
- That the evolved radio was an adaptive sensor and not a by-product of an amplitude-rewarding fitness [read: Bird and Layzell].
- Cariani's own three-way account of emergence from his 1989-1991 texts; only secondary summaries seen [snippet].
- Any simulated multi-unit organism whose unit function is a continuous bundle of coupling target, strength, response and timescale. In the sets opened, unit function is chosen from lists of kinds (Sims 3 sensors and 23 functions; Framsticks at least 34 neuron types; ALIEN 14 cell types;
  2 to 4 voxel materials; Avida's instructions; Joachimczak's 6 effectors), with continuous parameters scaling the kinds [read].
- Units per organism for Sims, typical Framsticks creatures, Moreno and Ofria's groups, ALIEN and Kriegman. The range read: 10 and 11 voxels (Pigozzi), up to 25 (Goldsby), up to 150-400 cells (Joachimczak), 1,000 voxel positions (Cheney).
- The prior belief that nobody has simulated organisms as tens of units is not supported: many exist (above). What was not shown is such organisms in an ecology with sensing functions not listed in advance.

---

## Could not open

- Cariani 1989 thesis; 1991 "Emergence and artificial life"; 1992; 1993 "To evolve an ear"; 1997 Intellectica; 1998 IEEE paper (scan on gwern.net, no text layer, no OCR available); cariani.com was down. A 1995 talk announcement read via a fetcher summary only.
- Pask 1958, 1959, 1960, 1961; Beer 1994 and 2001 (read only as quoted by Bird and Di Paolo).
- Layzell's 2001 DPhil thesis; Thompson and Layzell 1999.
- Rosen "Life Itself"; Kampis; Pattee's other writings; Conrad 1983; Lewontin 1982 (read only as cited).
- Dittrich, Ziegler and Banzhaf 2001 full text; Hutton 2002; Fontana 1992; Banzhaf and Yamamoto 2015.
- Dautenhahn, Polani and Uthmann 2001 editorial; Mark, Polani and Uthmann 1998; Balakrishnan and Honavar 1996; Jung et al.; Liese, Polani and Uthmann 2001 (abstract by search summary; the GECCO 2000 precursor PDF returned garbled text).
- Medvet et al. 2020; Joachimczak, Suzuki and Arita 2013 (403 after redirect), 2014-2016; Joachimczak and Wrobel other than the thesis; Kriegman et al. full text; Komosinski and Rotaru-Varga 2001 beyond keyword reading; per-neuron Framsticks formulas.
- Stanley, Lehman and Soros 2017 (search summary only); the 2025 "Guideless Artificial Life Model" and ProtoEvo papers.
- Goldsby et al. 2012 full text (summary of the PMC page only); ALIEN documentation pages (gitbook page-not-found; home page by summary).
