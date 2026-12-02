# How organisms act on one another, what an individual is, what heredity needs, and whether eco-evolutionary feedback is measured (2 Dec 2026)

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Questions.** (1) How do organisms physically act on one another, so that feeding, harm and defence could follow from physical
and chemical properties and not from a written rule of who eats whom? (2) What is an individual, and what counts as
reproduction, when units can adhere, divide, fragment or merge? (3) What do the primary sources say about the need for a
separate copyable description, the evolution of the mutation rate, and developmental bias? (4) Is eco-evolutionary feedback
measured, and how large?

**What the project already holds, not repeated here.** Note 49 (open-ended evolution, activity statistics), note 52 (artificial
bodies from building blocks), note 56 (from cells to bodies and societies), note 57 (single cell), note 58 (how evolution is
measured), note 60 (community ecology and energy flow), note 63 (sex, life history, parasites), note 65 (many organisms over
deep time), note 66 (minimal living system; it holds Eigen's error threshold, von Neumann and Pattee, Tierra, Polyworld,
Biomaker CA at the level of seeds). Where I lean on them I write "(note NN)". I do not reopen them.

**Marks.** [read: URL] I opened the page and it says so. I say each time whether it was the paper itself, only its abstract, or a
secondary page. [snippet: URL] only a search summary. [memory] recalled from training, not checked. [calc] my arithmetic.

**How the reading went.** I opened papers three ways. (a) PubMed Central pages through curl and a tag-stripper; these are the
real full texts (Petchey, Queller, Pichugin, Clune, Sung, Uller, Kouvaris, Parter, Allhoff, Loeuille, Ratcliff 2012 and 2015,
Bassar 2010, Wielgoss, Bull). (b) arXiv and open PDFs through curl and pdftotext (Krakauer, Sayama and Nehaniv, Cope, Biomaker CA,
Rohr et al., Schoener's review, a Polyworld slide deck); these are the real text. (c) Europe PMC abstracts, which carry the
abstract only; where I stopped at an abstract I say "abstract". The Europe PMC full-text XML endpoint returned HTTP 500 for every
paper I asked of it that day, so I used the PubMed Central web pages instead. The page fetcher summarises with a small model, so
where I used it the mark carries that risk. I used no encyclopaedia page.

**What I could not open** (full list at the end): Science, Nature and Wiley article pages (Yoshida 2003, Hairston 2005, Brose 2006
full text, Szathmary 2000 full text, Sniegowski 1997, Lynch 2016 review text, Lucas 2000 review), Godfrey-Smith's book, Clarke
2013, Folse and Roughgarden 2010, Pradeu's own book, Grosberg and Strathmann, Wagner and Altenberg 1996, Maynard Smith and
Szathmary's books, von Neumann's lectures, Pattee, Lucas's "Dental Functional Morphology", ALIEN and Cell Lab documentation.

---

## Question 1. How organisms physically act on one another

### 1.1 Mechanical breakdown: what the sources give

**Claim.** Whether an animal can break a food into pieces depends on the material properties of the food (stiffness, hardness,
toughness as work of fracture) set against the force and geometry its jaws or mouthparts can deliver. Foods that resist by
being hard (resist crack initiation, e.g. a seed coat) and foods that resist by being tough (resist crack propagation, e.g. a
fibrous leaf) call for different tooth or mandible shapes. This is the central idea of Lucas's work [memory: Lucas, "Dental
Functional Morphology" 2004, and Lucas et al. 2000; I could not open either].

**Evidence and numbers.**
- A summary of citing papers says the chief determinant of leaf fracture toughness is the development of fibres around the
  vascular bundles, that animals fracture plants at different scales depending on mouthparts and size, and that it is still
  unsettled whether punch strength or fracture toughness better predicts inhibition of invertebrate herbivory
  [snippet: search summary quoting Annals of Botany papers citing Lucas et al. 2000; the review itself did not open].
- A student overview on arXiv defines leaf toughness as the energy and time needed to cut a piece, gives the two standard tests
  (punch-and-die, shear-tear), and notes that most natural fracture in leaves is mode III (scissoring) and that fracture
  toughness changes substantially with water loss [read: https://arxiv.org/pdf/1601.00979, the paper itself, an unrefereed
  overview with no numbers I could use]. It reports leaf-cutter ants stopping a cut when the work needed is too high.
- Bite force against feeding ecology: Christiansen and Wroe (2007) predicted bite forces for 151 carnivoran species and found
  that, adjusted for body size, consumers of tough fibrous plant material and carnivores of large prey have high bite force,
  specialist insectivores low, omnivores and small-prey carnivores intermediate [read: abstract, doi 10.1890/0012-9658(2007)88[347:BFAEAT]2.0.CO;2
  via Europe PMC]. Wroe et al. (2005) found high size-adjusted bite force in living carnivores associated with greater maximal
  prey size and hypercarnivory, and that hyaenas, often assumed to need extreme forces for bone, did not stand out [read: abstract,
  PMC1564077]. Both are predictions of bite force from skull geometry and muscle size, not measured bites; the abstracts say
  "predictions".
- Silica as a hardness defence: in a feeding experiment, Spodoptera exempta larvae on high-silica diets had lower efficiency of
  converting ingested food to mass, less nitrogen absorbed, slower growth, and mandibles that wore within a single instar; the
  effects grew with duration of exposure and did not reverse, and the authors say the herbivores did not adapt or tolerate it
  with age [read: abstract, Massey and Hartley 2009, doi 10.1111/j.1365-2656.2008.01472.x via Europe PMC].

**Disputed / not shown.** Which single property (toughness, hardness, punch strength) predicts herbivory best is open in the
sources I reached [snippet above]. I did not open any measurement of tooth or mandible fracture mechanics itself (cutting-edge
radius, Hertzian contact, work of fracture in J per square metre); the numbers one would need for a simulation, such as typical
toughness of leaves, seeds, muscle, chitin and bone, are [memory] only and I give none.

### 1.2 Engulfment and what limits prey size

**Claim.** In phagocytosis the target's local shape at the contact point, not its size, decides whether engulfment starts;
size matters mainly at completion, when particle volume exceeds the cell's volume.

**Evidence.** Champion and Mitragotri (2006) used polystyrene particles of different sizes and shapes with alveolar macrophages
and report that "particle shape, not size, plays a dominant role"; every shape could start phagocytosis in at least one
orientation; the tangent angle at the point of first contact decided between internalisation and spreading, because of the
complexity of the actin structure required; size "primarily impacts the completion of phagocytosis in cases where particle
volume exceeds the cell volume" [read: abstract, PMC1458772]. A 2023 paper on macrophages given non-digestible beads and glass
needles reports that after a maximum engulfment capacity was reached, membranes backtracked (regurgitation), and the capacity
increased with the attached antigen area [read: abstract, PMC10397574].

**What it does NOT show.** These are macrophages with inert targets, not free-living protists eating live prey. The scaling of
predator to prey size in protists (optimum prey about a tenth of predator length for many ciliates, near one-to-one for some
flagellates, Hansen et al. 1994) I recall [memory]; I could not open it.

### 1.3 Digestion as chemistry; why cellulose and lignin resist; symbionts

**Claim.** Cellulose is a linear polymer of beta-1,4 linked glucose that needs cellulase (a glycoside hydrolase) to break;
most animals do not make it and rely on gut microbes or on enzymes acquired from them; lignin is a cross-linked aromatic polymer
not broken by simple hydrolysis but by oxidative enzymes, mainly of fungi and some bacteria; both are why plant tissue is hard to
digest [memory for all three clauses].

**Evidence I opened.** The only primary source on this in my reading is Warnecke et al. (2007): a metagenome of the hindgut of the
wood-feeding termite Nasutitermes found a large diverse set of bacterial genes for cellulose and xylan hydrolysis, many expressed
in vivo or with cellulase activity in vitro, with spirochete and Fibrobacter species implicated in lignocellulose degradation;
the gut also supplied hydrogen metabolism, CO2-reductive acetogenesis and nitrogen fixation [read: abstract, doi
10.1038/nature06269 via Europe PMC]. "Only recently have data supported any direct role for the symbiotic bacteria ... in
cellulose and xylan hydrolysis" is the abstract's own wording.

**Assimilation efficiency by diet, with numbers.** A summary of search results gives carnivore assimilation near 80 percent and
herbivores 20 to 50 percent, a wider herbivore range of 15 to 80 percent from an encyclopaedia, and a wide spread of published
values from about 2 to 99 percent in an agency report; a textbook attributes the lower herbivore values to structural and
chemical defences [snippet: search summary of several pages, none a primary measurement]. I found no detritivore figure. This
agrees with the pattern [memory] that carnivore diets are high in protein and lipid and nearly all digestible, plant diets are
low in nitrogen and high in fibre, and that assimilation is not the same as the roughly 10 percent between trophic levels, which
also includes consumption and respiration losses [snippet, same summary].

**Not shown.** I did not open a table of measured assimilation efficiencies by diet from a primary or review source; the numbers
above are summary-level and should be treated as order-of-magnitude.

### 1.4 Defence as physics and chemistry; costs; counter-adaptations

**Claim and evidence.**
- Physical: silica wears mandibles and lowers digestive gain (section 1.1). Fibre toughness resists cutting (section 1.1).
- Chemical cost: terpenoids are more expensive to make per gram than most primary and secondary metabolites because of extensive
  chemical reduction, their biosynthetic enzymes are apparently not shared with other pathways, and they are stored in secretory
  structures, so storage has a cost; maintenance of pools is probably cheap because turnover is low [read: abstract, Gershenzon
  1994, doi 10.1007/BF02059810 via Europe PMC].
- Counter-adaptation: insect resistance to xenobiotics has evolved mainly by raising metabolic capacity (cytochrome P450
  monooxygenases, esterases, glutathione-S-transferases) or by reducing target-site sensitivity; there are many routes to
  enhanced metabolism but a limited set of nucleotide changes for target insensitivity; P450 genes in insecticide resistance may
  share ancestry with genes for metabolising plant allelochemicals; many adaptive changes are transposon mediated [read: abstract,
  Li, Schuler and Berenbaum 2007, doi 10.1146/annurev.ento.51.110104.151104 via Europe PMC].
- Tannins bind proteins and lower digestibility; silica and tannin as induced or constitutive defences [memory]. A 2026
  meta-analysis of 513 effect sizes from 73 studies found tannin induction by damage positive but highly heterogeneous, with weak
  phylogenetic signal, and clearer in woody than non-woody plants [read: abstract, PMC13615789]. This is about induction, not about
  how tannin reduces digestion.
- Aposematism: predator avoidance of warning colours rests on learning and reinforcement, so how an initially rare conspicuous
  form becomes common is described as a paradox with several proposed resolutions, many neglected through assumptions about
  predator behaviour [read: abstract, Mappes, Marples and Endler 2005, doi 10.1016/j.tree.2005.07.011 via Europe PMC]. In a field
  aviary study in Peru, cryptic butterflies were rarely detected, aposematic Heliconius often seen but seldom attacked, and evasive
  skippers often attacked but escaped; mortality across the three types was similar overall and varied with predator age and
  family, immature birds attacking Heliconius more [read: abstract, PMC12629670]. Mimicry (Batesian, Mullerian) is a consequence of
  predators learning a signal [memory].

**What it does NOT show.** None of these abstracts quantify the net cost of a defence against its protection in a single system;
the aviary result says the three defences produced similar mortality in that study, which cuts against a simple ranking.

### 1.5 What decides who can eat whom in real food webs

**Predator-prey size ratios (Brose et al. 2006).** Using a global database of consumer and resource body sizes, the mean
consumer-to-resource size ratios of aquatic herbivores and detritivores are several orders of magnitude larger than those of
carnivorous predators; carnivore ratios vary with habitat and predator and prey type; they are on average higher in freshwater
than in marine or terrestrial habitats, higher for vertebrate than invertebrate predators, and higher for invertebrate than for
ectotherm vertebrate prey [read: abstract only, doi 10.1890/0012-9658(2006)87[2411:CBRINF]2.0.CO;2 via Europe PMC]. I could not
reach the full text, so I give no medians or sample sizes.

**The allometric diet breadth model (Petchey et al. 2008).** [read: PMC2393804, the paper itself.]
- Method: each consumer picks the set of resources that maximises its rate of energy intake (a contingency model of optimal
  foraging). The four foraging variables (energy content of a resource, handling time, attack rate, resource density) are tied to
  body size by allometries, so profitability is energy over handling time, P_ij = E_i / H_ij. Two handling-time functions were
  compared: a power function and a "ratio" function in which handling time falls to a constant for very small resources and
  becomes infinite at a critical size ratio.
- Qualitative result: allometric foraging generates, without being written in, the rules of earlier phenomenological static
  models: an ordering of species by size in which consumers eat lower in the order, diets that occupy a contiguous range of size,
  similar diets for similar-sized consumers, and diet breadth rising with consumer size. Gaps in a diet need a second trait
  (a "defence" term in handling time), which the authors discuss but did not use in any analysis.
- Quantitative result: the abstract states the model "predicts up to 65% of the links in real food webs"; predacious and
  herbivorous interactions were better predicted than pathogenic, parasitoid and parasitic ones; the ratio handling-time function
  outperformed the power function because it lets the minimum prey size rise with predator size. The authors say there is
  "insufficient information about the scaling of handling time with body size in the published literature" to choose between
  functions.
- Stated limits: the model necessarily predicts contiguous diets and predicts better the webs whose diets are contiguous;
  "accurate prediction and modeling of some food webs will require incorporating traits other than body size and diet choice
  models specific to different types of feeding interaction."

**Statistical models with body size and latent traits (Rohr et al. 2017 chapter; Eklof et al. 2013; Gravel et al. 2013).**
- Rohr et al. fitted a body-size model (a logistic regression on log predator-to-prey size ratio and its square, to capture an
  optimal ratio), a latent-traits model, a niche model and a matching-centrality model to eight food webs. More complex models fit
  more links; the matching-centrality model with two dimensions fit best, and in webs under 60 species a second matching dimension
  was superfluous. Latent traits of vulnerability and foraging were strongly related to phylogeny even after body size, and body
  size of the species as prey remained correlated with the vulnerability trait once phylogeny was accounted for; "the optimal ratio
  does not fully capture the effect of body size on network structure" [read: https://www.unifr.ch/bio/en/assets/public/Research/Rudolf-Rohr/2017_Statistical Approaches for Inferring and Predicting Food-Web Architecture_Rohr_et_al.pdf,
  the chapter itself, extracted with pdftotext]. I did not extract the percent of links correctly fitted by the body-size model
  alone; the chapter gives it only in a figure.
- Eklof et al. analysed 200 ecological networks and found the number of trait dimensions needed to explain all interactions is
  small (below 10), with model selection favouring fewer than five; trait matching such as fruit size and bill gape was the most
  successful combination [read: abstract, doi 10.1111/ele.12081 via Europe PMC].
- Gravel et al. (2013) infer links from the statistical predator-prey size relation and report predictions improve as the strength
  of the body-size relation increases [snippet: search summary of the abstract; no percentage found].

**Gape limitation and the size ratio.** The Petchey model produces a size-ratio ceiling through the handling-time function rather
than a gape rule. The empirical gape-limitation literature (Hambright; fish gape against prey depth) I recall as showing a hard
upper limit on prey size set by mouth width for swallowing predators [memory; not opened].

**How much body size alone predicts.** The best statement I could open: the allometric optimal-foraging model reaches "up to 65%"
of links [read: PMC2393804]; the body-size-ratio statistical model improves with the strength of the size relation and is
beaten by models with latent traits that carry a phylogenetic signal [read: Rohr chapter; snippet: Gravel]. Eklof et al. support a
small number of non-size traits adding most of what size leaves out [read: abstract]. A single "percent explained by size
alone" across webs is not something I found in the pages I opened.

### 1.6 Simulations in which feeding followed from properties, and what each fixed

**Protozoa (Cope 2023, arXiv 2305.12249).** [read: the preprint itself, pdftotext.] A real-time 2D simulation of protozoan-like
cells under Newtonian physics. Feeding has two forms. Phagocytosis: the predator "kills" the victim, removes it from collision
detection, pulls it toward its centre, shrinks it slowly and extracts material; several cells may be engulfed at once but the total
prey area may not exceed 80 percent of the protozoan's; it works only for cells that have paid to develop phagocytosis receptor
nodes. Osmotrophy: every cell deposits some mass as colour into a 1024 by 1024 texture that is blurred as diffusion, and
protozoa pick up "plant" or "meat" food according to the colour-space region of the pixel beneath them (green above 0.5 and well
above blue and red counts as plant, red as meat). Dead protozoa spawn meat cells carrying energy, construction mass and complex
molecules. Reproduction is division when the regulatory network's chosen size is reached and health exceeds 0.15, producing two to
six children, larger parents tending to produce more. Adhesion needs an adhesion receptor on both cells. Mutation operates on
the node list (add, delete, change angle), on colour, and on a NEAT-style network. In a three-day run phagocytosis nodes rose
quickly, which the author attributes to feeding by engulfing paying far more mass and energy than osmotrophy and to phagocytosis
cutting off the nutrient supply to others; adhesion and photoreceptor nodes appeared later in two-cell organisms.
What was fixed in advance: a plant category and a meat category of cell; the 80 percent area cap; the rule that phagocytosis
kills the victim; the number of offspring per division (2 to 6); the lists of receptor types; the colour thresholds. Who eats
whom is not written, but what counts as plant and meat is.

**Polyworld (Yaeger).** [read: a slide deck of the Yaeger 1994 material at https://cis.temple.edu/tagit/presentations/PolyWorld.pdf,
text garbled by extraction in places; and snippet: search summary of Yaeger and Levy descriptions. Note 66 holds the original
paper.] Each organism carries two energies: health energy (fighting strength; only this is reduced by attack; zero kills) and
food-value energy (what a predator gains). Fighting, eating, mating, moving, turning, focusing and lighting are the seven
primitive behaviours the brain can drive; strength is a gene that scales both energy cost and the victim's loss in a fight;
energy cost of the brain is linear in neurons and synapses; on death the body becomes a food item holding the remaining food-value
energy [read: slide deck]. Recurring emergent behaviours reported: fighting back or fleeing, grazing, flocking, chasing, and
"indolent cannibal" groups [snippet]. What was fixed: food as a separate resource that grows at a set rate, fighting as an
explicit action, and the existence of the two energy stocks; the eat-an-organism rule is a corpse becoming food, not an
interaction derived from tissue properties.

**Biomaker CA (Randazzo and Mordvintsev 2023).** [read: arXiv 2307.09320 by pdftotext.] Materials are fixed (void, air, earth,
immovable, sun); agent cells specialise as unspecialised, root, leaf and flower; roots absorb earth nutrients, leaves air nutrients,
flowers reproduce; nutrients diffuse; cells perceive a 3 by 3 neighbourhood; energy cannot be created and an agent can only give
nutrients; structural integrity keeps branches from falling. In what I read I found no feeding on other agents; the interaction
is competition for diffusing nutrients and space and modification of the soil.

**Evolutionary food-web models in which the feeding relation comes from continuous traits.**
- Loeuille and Loreau (2005) [read: PMC556288, the paper itself]: a single heritable trait, body size; the feeding interaction
  is set by the size ratio through a fixed consumption niche width; competition between similar sizes is interference competition;
  the model starts from a single ancestor, mutation rate 1e-6 per unit mass per step, a mutant starts at biomass 1e-20 which is
  also the extinction threshold. Two parameters (width of the consumption niche, competition intensity) change the result: small
  values pack species into distinct trophic levels, large values blur them, and species at trophic level i evolve to a size near
  i times a constant. The authors state the qualitative results do not hinge on interference competition among similar sizes.
- Allhoff et al. (2015) [read: PMC4455292, the paper itself]: three heritable traits, mean body mass, preferred prey mass and
  width of the prey mass spectrum; Gaussian feeding kernel (so in principle every species can eat every other, and weak links are
  cut for analysis, a cut-off the authors say is somewhat arbitrary); mutation draws traits from fixed intervals "to keep the
  evolving traits in reasonable ranges"; one ancestor of mass 100 on an external resource; competition parameters varied over four
  combinations. Results: about 60 species on 3 to 4 trophic levels above the resource, size clusters, continuous species
  turnover, and no extinction wave removing more than half the network; compared with 51 of the 65 empirical webs of Riede et al.
  and with the Loeuille-Loreau model. The authors call the model "less abstract" because all three traits have biological meaning.
- Rossberg's models (food webs as a feeding hierarchy with "experts consuming families of experts") and Rossberg's book:
  [memory; not opened].

**Not opened / not found.** Artificial chemistries with digestion; ALIEN; Cell Lab; Avida food. For ALIEN the project holds a note
(66) at the level of what its seed contains.

### 1.7 What Question 1 leaves

Established in the open pages: size ratio structures diets; an optimal-foraging model with size allometries reproduces the
qualitative regularities of food webs and predicts up to 65 percent of links in some webs, less for parasites and pathogens;
non-size traits and phylogeny add information; silica, fibre and terpenoids carry costs and effects on the consumer; enzyme
routes to resistance exist. In simulation, feeding relations have been made to follow from size or from receptor-and-contact
rules, always with the resource classes, the kill rule or the kernel width fixed.

---

## Question 2. What is an individual; what is reproduction

### 2.1 Queller and Strassmann 2009

**Claim.** "The evolution of organismality is a social process." Near-unanimous cooperation among the parts, with conflict
nearly absent, is the defining trait; traits commonly used to define organisms (physical contiguity, indivisibility, clonality or
high relatedness, development from a single cell, genetic cotransmission, germ-soma separation, membership in one species) are
"not essential" [read: PMC2781869, the paper itself, abstract and text].

**Evidence.** The argument is by survey. The paper accepts "some social insect colonies, some microbial groups and viruses, a
few sexual partnerships and a number of mutualistic associations" as organisms by its criterion. Germline sequestration may have
evolved to control selfish mutations, though the single-cell bottleneck may be sufficient alone; cancer is the main remaining
conflict in clonal organisms and is eliminated at the bottleneck; conflict is serious only where the single-cell bottleneck is
violated; but the bottleneck "is not a sufficient explanation for organismal cooperation in animals; one also needs the ability to
exclude foreign conspecific cells". Dictyostelium: about 25 percent of cells give up their lives to form the stalk; wild fruiting
bodies are mostly but not exclusively clonal. Lichens are an ancient symbiosis seen in a 600-million-year-old fossil.

**What it does NOT show.** It supplies two axes (cooperation, conflict) and a verdict by classification; I found no measurement
protocol that can be run on a simulation's units, and the cooperation axis needs a notion of fitness of parts to be scored. It is
a conceptual survey.

### 2.2 Krakauer et al. on the information theory of individuality

[read: arXiv 1412.2447 v1, a preprint, extracted with pdftotext. It was later published, I recall as Theory in Biosciences 2020
[memory]; I did not open that version.]

**Claim.** Individuals can be inferred, not assumed: given time series of measurements, coarse-grain them into partitions
(possibly nested) and keep those that carry information from past to future, "ongoing, bounded information processing units".

**The measures** (stated in the text). For a system S and environment E at step n:
- autonomy A = I(S_{n+1}; S_n), the mutual information between successive system states;
- non-closure nC = I(S_{n+1}; E_n | S_n), the information the environment adds about the system's future beyond the system's own
  state; informational closure means nC = 0;
- non-sufficiency nS = I(S_{n+1}; S_{n-1} | S_n); closure implies sufficiency, which is weaker;
- non-trivial informational closure, interpreted as I(S_{n+1}; E_n) minus nC: high where the system has information about its
  environment yet is closed.
Boundary finding: add variables to the system one at a time and keep adding while autonomy increases; stop when an extra variable
does not raise the ability to predict the system's future. Individuality is graded, not binary, and nested. The authors say that
colonies score high on the non-trivial closure measure while organisms score high on autonomy.

**Caveats the authors state.** The paper takes "a fair amount for granted, including the ability to make accurate measurements
at arbitrary scales of granularity and over scales of time that are biologically meaningful"; it neglects "those mechanisms that
make heredity possible"; the choice of time scale is "instrumentally critical"; the theory "forfeits mechanism"; it needs a
specification of the machine generating the series, with some robustness or error correction. I opened no empirical application
of the measures in the pages I read.

**What it does NOT show.** That the measures pick out biological organisms on real data (I found no test in the preprint); that
the partition search is tractable at the scale of a simulated planet.

### 2.3 Godfrey-Smith, Clarke, Folse and Roughgarden, Pradeu

- Godfrey-Smith 2009: Darwinian populations come in degrees; the dimensions I recall are fidelity of heredity, a bottleneck,
  germ-soma separation and integration, with "paradigm" and "marginal" cases; the book is the source and I did not open it
  [memory]. Not read.
- Clarke 2013: biological individuals are multiply realised, so no single criterion (physiological, evolutionary, genetic)
  picks them all out [memory; the paper did not open].
- Folse and Roughgarden 2010: the relevant paper is "What is an individual organism? A multilevel selection perspective"
  [memory; not opened]. The abstract I did open is a different paper of theirs (2012), modelling a long-lived tree and a
  short-lived herbivore: it found genetic mosaicism did not reduce selection on the herbivore for resistance to benefit the tree,
  but module-level selection helps individual trees when somatic mutation introduces new defences, and the authors argue
  intraorganismal heterogeneity "need not threaten the integrity of the individual" [read: abstract, doi
  10.1111/j.1558-5646.2011.01500.x via Europe PMC]. It is not the 2010 paper.
- Pradeu (2019) "Immunology and individuality" discusses two aspects of the dialogue between immunology and philosophy:
  biological individuality and immunogenicity [read: abstract only, PMC6450664]. His immunological criterion of individuality
  (continuity of immune interactions) I recall from the book [memory]. Not read.

### 2.4 Life cycles and propagule size

**Pichugin, Pena, Rainey and Traulsen 2017.** [read: PMC5718564, the paper itself.] Model: one cell type; a group of size i
divides at rate b_i per cell (group growth rate i times b_i) and dies at rate d_i; a fragmentation mode is a partition of the group
at its maximum size l (e.g. 2+1+1) and mixed modes are probability distributions over pure ones; the dynamics are linear and a
mode's fitness is the leading eigenvalue of the projection matrix; fecundity and survival landscapes were studied.
- Mixed modes are dominated by some pure mode.
- Without cost, binary splits dominate non-binary ones; binary modes are a small share of all pure modes, about 0.20 for n = 10
  (25 of 128) and 0.00048 for n = 50.
- Two strategies dominate for monotonic landscapes: equal binary fission under diminishing returns of group size (exponent below
  one) and a single-cell propagule plus one large group under increasing returns (above one).
- With costs proportional to the number of fragments, binary stays optimal and the propagule region shrinks; with a fixed cost of
  one cell per fragmentation event, multiple fission (1+1+...+1) can become optimal. The authors say the unicellular propagule
  "maximises growth over a wide range of conditions" and offers an alternative to purging mutations or reducing conflict as the
  explanation of the bottleneck.
- Assumptions stated: constant environment; no density limitation; fitness is growth rate only; no mutation or genotype-phenotype
  map, so the optimal phenotype is assumed reachable; benefit function of one fixed form; n of 4 and 20 to 21 for the numerics; the
  comparisons to Neisseria, Staphylococcus, Volvox and yeast are illustrative, not tests.

**Staps, van Gestel and Tarnita 2019.** A mechanistic model of the origin of multicellularity in which an ancestral gene is
co-opted for cell adhesion; diverse life cycles arise depending on ecological conditions, the group-forming mechanism and ancestral
constraints; long-lived groups that propagate continuously and short-lived groups that propagate once by releasing many solitary
cells both emerge, the second favoured when groups form by aggregation [read: abstract only, doi 10.1038/s41559-019-0940-0 via
Europe PMC]. I did not open the model's details.

**Ratcliff et al. snowflake yeast.** [read: PMC3277146 (2012) and PMC4309424 (2015), the papers themselves.]
- 2012: yeast was subjected to selection for rapid settling for 60 transfers; all 10 replicate populations evolved clustering
  genotypes. The cluster phenotype had a 34 percent fitness advantage over single cells under the selection regime and about a 10
  percent cost without settling selection. Clusters are uniclonal (daughters stay attached), reproduce by multicellular propagules
  released sequentially and always less than half the parent's size, no propagules from clusters under a minimum size (a juvenile
  phase), determinate growth, and later higher rates of apoptosis that increased propagule production; a simple division of labour
  appeared.
- 2015: a single mutation (disruption of the transcription factor ACE2, which blocks mother-daughter separation) creates
  snowflake clusters that develop by deterministic rules; broad-sense heritability of cluster size at reproduction was 0.84,
  which the authors call extraordinarily high even for clonal multicellular organisms (the colonial ascidian they cite has
  values from 0.2); once volumetric limits are met, further growth causes cell-cell scission producing a propagule, with the
  oldest cell the genetic bottleneck.
- The 2024 fission-yeast work reports a similar emergent life cycle driven by physical fracture and ace2 mutations in 2 of 5
  lineages [read: abstract, PMC11827335].

**Grosberg and Strathmann 1998, 2007.** The single-cell bottleneck and the evolution of multicellularity; I recall the arguments
that a unicellular stage makes the group clonal, resets mutation, and allows selection among individuals [memory]. Not opened.

**What it does NOT show.** No source opened shows a population in which the life cycle (fragmentation mode, propagule size) was
selected from a genome without the cell-adhesion and division rules being given. Pichugin et al. optimise a mode given a landscape;
Staps et al. model emergence in a gene-regulation model; Ratcliff et al. selected one mutation under a laboratory regime.

### 2.5 How artificial-life systems decided what counts as one organism and as reproduction

- Protozoa [read: Cope preprint]: a cell is the unit of reproduction; division produces 2 to 6 children when a network-set size
  is reached; adhesion between two cells needs a receptor on each; a bound pair can reproduce "when both cells split", giving four
  children that pair again, and in one observed case one of two new pairs failed to bind in time and its nodes developed into
  different functions; the author takes this as evolution building on the morphology. Individuality is the cell; the group is
  not scored.
- Evoloops and von Neumann style automata [read: Sayama and Nehaniv 2024, arXiv 2402.03961, the review itself]: reproduction is
  production of an offspring from a genome that is blindly copied and executed (Langton's criterion) plus capacity for inheritable
  mutation (von Neumann's criterion). In evoloops, collisions between loops cause irregular replication and so variation; "the
  system includes no concept of 'individual' or 'selection' in its implementation". The individual is a pattern the observer
  recognises.
- Polyworld [read: slide deck]: an organism is a body with a brain and two energy stocks; mating combines genomes; no multi-unit
  organism.
- Biomaker CA [read: arXiv]: an agent is a connected group of cells grown from a two-cell seed; flower cells perform a reproduce
  operation that creates a new seed; an agent has an identifier and dies when its cells run out of nutrients. The group is the
  unit by construction.
- Sims (1994 creatures with morphology graphs), Joachimczak and colleagues (soft-bodied development), ALIEN, Cell Lab: Cope cites
  Joachimczak, Suzuki and Arita (2014) as fine-grained artificial development of soft-bodied animats [read: reference list
  only]. I did not open these systems; for Sims I recall that creatures were evaluated one at a time against a fitness function
  [memory; Randazzo and Mordvintsev make the same statement for Sims, 1994, and for others in their related-work section
  (read: arXiv 2307.09320)].
- A system in which the life cycle itself evolved: none that I opened. The nearest are the yeast experiments (a real-organism
  case) and the Staps and Pichugin models.

### 2.6 What Question 2 leaves

The literature offers criteria (cooperation and conflict; bottleneck, heredity and integration; information flow) and
optimisation results for life cycles, but I found no single operational measure that is validated on real data and no artificial
system in which the unit and its life cycle both came from genomes and physics without a rule defining them.

---

## Question 3. Separate description; mutation rate; developmental bias

### 3.1 Limited and unlimited heredity; the constructor, tape and copier

**Szathmary 2000.** The abstract (the paper's full text I did not read) states: "Systems with limited heredity have only a limited
evolutionary potential because the number of available types is too low"; chemical cycles such as the formose reaction are
holistic replicators; replicator networks are hypothetical ensemble replicators that "suffer from the paradox of specificity" (the
abstract's phrase: feasibility seems to need many molecular types, while side reactions call for small size) and "no satisfactory
solution to this problem is known"; phenotypic replicators pass on only aspects of the phenotype; memes are unlimited hereditary
phenotypic replicators; "The typical path of evolution goes from limited to unlimited heredity, and from attractor-based to modular
(digital) replicators" [read: abstract only, PMC1692888]. That is a classification and an argument by survey. Maynard Smith and
Szathmary's formal counting of limited and unlimited hereditary replicators (a number of types far below the number of possible
combinations) [memory; not opened].

**Von Neumann, through Sayama and Nehaniv 2024** [read: arXiv 2402.03961].
- Von Neumann's problem has two parts: (vN-I) whether self-reproduction needs a "life force" or can be mechanical; (vN-II)
  how complexity can grow. vN-I was solved in two ways: Mech. 1, self-examination, building a copy by inspecting oneself, "at no
  time does there exist a separate complete description"; Mech. 2, build according to a description and copy the description to the
  offspring. The authors note Mech. 2 anticipated the role of DNA.
- vN-II is "answered in principle by von Neumann's 'Fifth Lecture' ... but with no implementation solving (vN-II) being given or
  described in detail". The authors credit Sayama's evoloops and Ray's Tierra in the 1990s as the first realisations of
  Darwinian evolution of self-reproducers.
- Von Neumann's own criterion required "capacity for inheritable mutation"; Langton's loop is self-replicating but satisfies only
  Langton's criterion. Langton's criterion "is neither necessary nor sufficient" for the second part (growth of complexity).
- Evoloops: a 9-state two-dimensional cellular automaton derived from Langton's loops; differing reproductive success arose "without
  any global fitness function"; deterministic. Yinusa and Nehaniv 2011 showed explicitly that mutations to the tape of von
  Neumann's 29-state automaton can give non-viable offspring, heritable neutral change, and complexity increase in a lineage, but the
  tape changes were "genetically engineered", not produced by an intrinsic variability process. The review lists as open: extending
  the automaton so that multiple descendants are active at once, and robustness to collisions and noise.
- Open-ended complexity growth with such a design: in the parts I read the review reports a revival of interest in open-ended
  evolution in cellular automata since the late 2010s and lists concrete open problems for von Neumann's constructor; I did not
  find in those parts a system credited with sustained growth of complexity from a von Neumann-type design. Note 66 reports none
  for Tierra.

**McMullin 2000.** The abstract says von Neumann's results have been called trivial or achievable by simpler means; McMullin
reviews the debate and claims that analysing von Neumann's "problem situation" shows the depth of his achievement and "generates
a whole family of new consequent problems" [read: abstract only, doi 10.1162/106454600300103674 via Europe PMC]. I could not open the
body, so the specific argument (that open-ended growth of complexity needs a description that can vary independently of a
constructor which reads it) is [memory].

**Pattee on semantic closure.** [memory; not opened.] Note 66 holds a search-summary view that whether the description-construction
split is necessary or only sufficient for open-ended evolution is disputed.

**What is proved, argued, shown.** Proved: von Neumann constructed a self-reproducing automaton with a description, in the sense
of an explicit design and, in the 29-state automaton, a partial implementation (the review says the full automaton has been
simulated, with extensions open) [read: Sayama and Nehaniv; I did not open the claim about completeness of simulation, only that
open problems remain]. Argued: that this arrangement is what unlimited heredity needs (Szathmary; McMullin). Shown in simulation:
inheritable variation with differing success in evoloops and Tierra; none of growth of complexity without bound.

### 3.2 Evolution of the mutation rate

**Drift-barrier hypothesis (Lynch).** [read: Sung et al. 2012, PMC3494944, the paper itself; Lynch et al. 2016 abstract only.]
- Claim: selection reduces mutation rate; "natural selection appears to reduce the mutation rate of a species to a level that
  scales negatively with both the effective population size (Ne), which imposes a drift barrier to the evolution of molecular
  refinements, and the genomic content of coding DNA, which is proportional to the target size for deleterious mutations."
- Data: whole-genome sequencing of mutation-accumulation lines. Chlamydomonas reinhardtii (4 lines, about 1,730 divisions): 6.76
  (SE 1.08) times 10 to the minus 11 per site per cell division, lower than any other eukaryote except Paramecium (0.64 times
  10 to the minus 11). Mesoplasma florum (genome 0.79 Mb; 30 lines, 2,000 divisions): 9.78 (0.71) times 10 to the minus 9, the
  highest known for a unicellular organism. A regression across species of log10 u on log10 genome size G (Mb): log10 u =
  -8.663 - 1.096 log10 G, r squared 0.872, 21 degrees of freedom, for unicellular species and viruses (points from reporter
  constructs excluded). Drake's rule (total genome-wide rate about 0.003 per division) holds for some microbes only; the total
  coding substitutions per division range from about 1e-4 to 1e-1 among unicells and approach 1 per generation in vertebrates.
- Ne against u: a "strong negative relationship"; the prokaryote line sits above the eukaryote line (the probabilities of that
  by chance 0.0039 and 0.0078), explained by prokaryotic genomes offering a smaller target of deleterious mutations.
  The authors tested the statistical artefact that dividing a diversity estimate by u induces a negative correlation, and found u and
  silent-site diversity essentially unrelated in microbes, and the sampling variance far too small to explain the pattern.
- Caveats the paper states: rates are almost always measured in optimal laboratory conditions; estimates of species-wide Ne
  are "fraught with difficulties" and sampling error flattens, while underestimation at high Ne may steepen, the slopes;
  "an explanation for the magnitude of u remains to be developed". Causality is argued against reversal (background selection
  would give a linear decline of log Ne with the deleterious rate, not the observed log-log pattern).
- The 2016 review's abstract adds that the hypothesis "provides a simple explanation for the existence of error-prone
  polymerases and yields a formal counter-argument to the view that selection fine-tunes gene-specific mutation rates" [read:
  abstract, doi 10.1038/nrg.2016.104 via Europe PMC].
- Disputed: whether Ne is the cause, how to estimate it, and whether costs of fidelity (a cost-of-fidelity hypothesis) matter more;
  the first two are in the paper's own caveats [read: PMC3494944]; the cost-of-fidelity alternative [memory].

**Eigen's error threshold.** In plain words: if mutations per genome per copy are too many, the best sequence cannot be maintained
because copies of it keep turning into worse ones faster than it outgrows them; a population then spreads across many sequences.
Formula as I recall it: with L letters, per-letter copy error rate u, the fidelity of copying a sequence entirely is Q = (1 - u)^L,
which is about exp(-uL); the master sequence persists only if its superiority sigma (its growth rate over the mean of the rest)
exceeds 1/Q, giving a maximum length L_max about ln(sigma)/u [memory; Eigen 1971]. Bull, Meyers and Lachmann 2005 [read: abstract
and text, PMC1289388]: the error threshold is a mutation rate below which populations are in mutation-selection balance and above
which they lose the favoured genotype; a fitness landscape can contain multiple, hierarchically organised thresholds; it is
affected by back mutation, redundancy in the genotype-phenotype map, finite population size and recombination (recombination can
lower the threshold); and it is distinct from an extinction threshold, so that lethal mutagenesis of viruses is an extinction
catastrophe rather than a true error catastrophe. Beyond the threshold, "the error catastrophe" replaces a mutation-sensitive
genotype with a mutation-robust one. The abstract says the threshold is "the loss of the favored genotype through frequent
deleterious mutations".

**Mutators in asexual populations.** Sniegowski, Gerrish and Lenski 1997: in the long-term E. coli lines, mutators with about
100-fold higher genome-wide mutation rate arose spontaneously; 3 of 12 populations had a repair defect by 10,000 generations,
a fourth by 20,000 (Cooper and Lenski 2000) [snippet: a search summary quoting Lenski et al. 2003, itself citing the 1997 paper; I
did not open the 1997 paper]. Mechanism [memory]: a mutator allele hitchhikes with the beneficial mutations it generates in an
asexual population. Wielgoss et al. 2013 followed one such line [read: PMC3538217, the paper itself]: a mutT hypermutator
established between 20,000 and 30,000 generations raised the point-mutation rate by about 150-fold, and later two independent
lineages carrying mutY mutations reduced the rate by about 40 to 60 percent with a decrease in genetic load; "the long-term fate of
the hypermutators was governed by the selective advantage arising from a reduced mutation rate as the potential for further
adaptation declined".

**Digital evolution (Clune et al. 2008, Avida).** [read: PMC2527516, the paper itself.] Populations of 3,600 digital organisms with
100-instruction genomes, genomic rate U = 100 times the per-instruction rate; runs 150,000 updates (about 15,000 generations). The
mutation rate could evolve: each replication it changes with probability 0.5 by a dispersion of 0.1 by default. Fifteen fixed rates
from 1e-5 to 10 per genome identified an optimum near U = 4.641 for final fitness. Evolved populations started from 10 or 0.001
ended orders of magnitude below it, with final log fitness 4.61 and 1.23 against 14.45 at the optimum (Mann-Whitney P below 0.001).
Mechanism: in the short term, lower rates reduce the load of deleterious mutations (a zero-mutation lineage drove an optimum-rate
lineage extinct in all 50 competitions within 40 generations); in the long term adaptation needs beneficial mutations, which are
rare once a population sits on a peak; lower rates make valley crossing less likely, widening the effective valley and favouring
even lower rates. In an explicit 10-locus two-allele landscape tuned from smooth to valley-containing, smooth and narrow-valley
landscapes gave near-optimal evolved rates, wide valleys did not. Caveats stated: asexual populations (which favour elevated
rates); population size not varied; the claim that rugged landscapes are common rests on evidence of epistasis rather than
measured landscapes; some robustness results are marked "data not shown". Tierra's mutation (random bit flips in memory and
copying, as an environmental setting rather than a heritable trait): [memory; note 66].

**What it does NOT show.** That real mutation rates are set by the same mechanism as in Avida; that in a rugged, developmental
genotype-phenotype map the drift barrier would give the observed scaling; the Lenski mutator data are for a single environment
and one species.

### 3.3 Developmental bias and evolvability

**Uller, Moczek, Watson, Brakefield and Laland 2018.** [read: PMC6063245, the paper itself, a review.]
- Claim: phenotypic variants arise unequally because of development ("developmental bias"); bias and selection are not alternatives;
  bias can itself evolve under selection and may be "biased toward adaptive phenotypic variation"; regulatory-network models are
  needed.
- Evidence they cite: cichlid pharyngeal jaws, where rearing on a food source gives forms like species adapted to it; Drosophila
  wing shape, where divergence between species is aligned with the covariation produced by random mutation; artificial selection
  on butterfly eyespot size and colour, effective when aligned and not when misaligned with bias; stickleback body shape
  concordant with diversification; nematode vulva. They say an absence of forms in nature cannot by itself show bias, because it
  is also predicted by too little time or by selection.
- Theory: with trait correlations evolving more slowly than traits, new mutations are biased toward combinations favoured in the
  past; regulatory networks evolving under selection retain bias toward past phenotypes and can be biased toward fit
  phenotypes even in unseen environments by exploiting modularity; learning is a source of bias; the consensus on the effect of
  individual learning is that it typically slows evolution on static unimodal landscapes and usually accelerates it on
  dynamic or multimodal ones, though "more contentious" in stationary environments.
- Limits: the authors say bias should not be accommodated merely as a constraint and that mechanistic models of development must be
  incorporated; the empirical studies are of a few systems.

**Kirschner and Gerhart 1998 "Evolvability".** [read: abstract only, PMC33871.] Evolvability is the capacity to generate heritable
phenotypic variation; versatile protein elements, weak linkage, compartmentation, redundancy and exploratory behaviour reduce
interdependence of components and allow accumulation of non-lethal variation; evolvability "may have been generally selected" in
selection for robust, flexible processes "and specifically selected in lineages undergoing repeated radiations". The abstract itself
uses "may".

**Parter, Kashtan and Alon 2008.** [read: PMC2563028, the paper itself.] Computer evolution of NAND-gate logic circuits and RNA
secondary structures. Under "modularly varying goals" the goal switched every E = 20 generations among variants built from the same
subgoals (for circuits XOR and EQ, the two hardest two-input functions with NAND gates), over runs of 100,000 generations.
Result: organisms remembered their history and adapted rapidly to new combinations of the same subgoals and to goals containing a
subgoal never seen; weak regulatory linkage, modularity and reduced pleiotropy evolved spontaneously. Similar conclusions for six
Boolean goals and five other RNA structures. The mechanisms of generalisation are analysed in the paper.

**Kouvaris, Clune, Kounios, Brede and Watson 2017.** [read: PMC5383015, the paper itself.] Argues that discovering structural
regularities and avoiding "quick fixes" is formally analogous to learning and generalisation versus over-fitting, with
developmental networks as the learner; conditions that reduce over-fitting in learning (noise, regularisation) predict conditions
that increase evolvability: extrinsic noise in selective environments and direct selection pressure on the cost of developmental
interactions (favouring weak and sparse connectivity). L1-regularisation (fewer connections) gave better generalisation than L2
(smaller values) for problems with simple modular structure; the benefit depends on the right level of noise and cost strength;
canalisation can oppose evolvability when learning rates are too high or too low. Gene regulation networks as the developmental
model. The result is from simulation of evolving regulatory networks, not from data on organisms.

**Watson and Szathmary 2016 "How can evolution learn?"** [read: abstract only, doi 10.1016/j.tree.2015.11.009 via Europe PMC.] The
opinion piece links evolutionary processes to learning theory and says this "might provide solutions" to the evolution of
evolvability, of ecological organisation, and of transitions in individuality. Criticism: Livnat and Papadimitriou, "Evolution and
Learning: Used Together, Fused Together. A Response", TREE 2016, with keywords Hebbian learning, deep learning, gene fusion,
innateness, mutational mechanisms and parsimony [snippet: search listing; I did not read it, so I do not report its arguments].
No other responses were found.

**Wagner and Altenberg 1996.** "Complex adaptations and the evolution of evolvability": evolvability is argued to require
variational modularity, with the genotype-phenotype map's structure open to selection [memory; not opened]. The 2023 Biomaker CA
paper cites Wagner and Altenberg and Kirschner and Gerhart for the claim that modular models are more evolvable [read: arXiv
2307.09320], which is a citation, not a test.

**Evidence that the genotype-phenotype map evolves to produce useful variation, and the criticisms.** The simulation evidence
is Parter et al. and Kouvaris et al., both under imposed, modularly structured environmental change or noise; the empirical
support in Uller et al. is concordance between mutational or plastic covariation and divergence in a few lineages. Two
criticisms found in the pages: (a) an absence of forms in nature cannot demonstrate bias [read: Uller]; (b) in the simulation
the benefit depends on the environment having regularity, noise and a connection cost [read: Kouvaris, Parter]. Direct tests of
whether selection acted on the bias itself, as against bias being a by-product, were not in the pages I opened.

### 3.3b What Question 3 leaves

Established: mutation rates scale negatively with effective population size and with coding genome size across measured
species; hypermutators arise and rise in asexual E. coli, and in one line were later reduced; in Avida, evolved mutation rates
settled far below the optimum on rugged landscapes. Argued: that a separate copied description is what permits unlimited
heredity, and that evolvability is selected. Unknown: whether the drift barrier explains the observed mutation-rate scaling
quantitatively; how much of developmental bias is selected rather than incidental. Not shown by any simulation I opened: sustained
growth of complexity from a von Neumann-type design.

---

## Question 4. Eco-evolutionary feedback measured

### 4.1 Yoshida et al. 2003

[read: abstract only, doi 10.1038/nature01767 via Europe PMC.] Rotifer-algae chemostats. The model predicted an evolutionary
trade-off between algal competitive ability and defence against consumption, and the experiment verified it. Single-clone algal
cultures (no genetic variation) produced short cycle periods with typical quarter-period phase lags between prey and predator
densities; multi-clonal cultures produced long cycles with prey and predator nearly out of phase, "exactly as predicted". The
authors conclude prey evolution can substantially alter predator-prey dynamics. The period numbers (roughly 9 against 30 days) and
the figure of cycle length are [memory]. What it does NOT show: the feedback onto evolution in a natural community; the setting
is a chemostat with two species; the manipulation is of genetic variability (clonal against multiclonal), which shows that variation
matters, not how often this occurs.

### 4.2 Hairston et al. 2005 and the Geber method

I could not open the paper. From Schoener's review, which reproduces its figures [read: Schoener 2011, a PDF mirror of the Science
review at kevintshoemaker.github.io, extracted with pdftotext]: the Geber method partitions year-to-year variation in population growth
rate into evolutionary and ecological components using an analysis-of-variance technique, and results:
- Darwin's finch Geospiza fortis: evolutionary contributions (through beak shape and body size) exceeded ecological contributions
  (through seed density and the fraction of large seeds) by a factor of 2.2.
- Copepod Onychodiaptomus sanguineus: evolutionary contribution (whether diapausing or immediately hatching eggs are produced) was
  one quarter of the ecological contribution (fish predation).
- A related method applied to a model of predator-prey dynamics by Abrams and Matsuda: evolutionary effects 63 percent of
  ecological effects.
- Ezard et al. applied it to five ungulate populations (Soay sheep, bighorn sheep at Ram Mountain and Sheep River, roe deer,
  mountain goats) and found evolutionary contributions substantial in each.
- Hairston et al. also added per-generation data for the finch and copepod to Hendry and Kinnison's compilation and found that
  short intervals could give very low as well as high rates of evolution, so the bias is that the variance of rates falls as the
  observation period lengthens.
A blog search result says the Daphnia analysis gave a small or negative estimated evolutionary effect [snippet, a personal blog
and unverified]; I do not use it.

### 4.3 Bassar et al. 2010 and 2012; Travis et al. 2014

**Bassar et al. 2010.** [read: PMC2840427, the paper itself, results; abstract.] A replicated common-garden mesocosm experiment with
guppies from high-predation (HP) and low-predation (LP) origins, from two independent rivers. Guppy presence reduced algal standing
stock and area-specific gross primary productivity and community respiration, raised biomass-specific production, and reduced
invertebrate biomass (chironomids mostly). Phenotype had effects independent of density: HP mesocosms had higher algal standing stock
but lower biomass-specific GPP, marginally lower invertebrate biomass, and a significant decrease in leaf decomposition rate;
there were phenotype-by-density interactions for some variables. Of 13 ecosystem measures, presence of guppies had the largest
effect on 6; the text says guppy phenotype had a larger impact than density for some measures (the sentence was cut off in my
extraction). No significant interaction of treatment with river of origin, so the differences were repeatable. Abstract: "evolution
can significantly affect both ecosystem structure and function".
**Bassar et al. 2012.** [read: abstract only, doi 10.1086/666611 via Europe PMC.] Mesocosms plus an ecosystem model: adapted guppies
alter ecosystems directly through diet; the total indirect effect observed was small but likely the sum of several large indirect
effects acting in opposite directions; the model suggests indirect effects can reverse the direction of selection that direct effects
alone would exert back on the phenotype.
**Travis et al. 2014.** A review of eco-evolutionary feedbacks in the guppy system [memory; not opened].

### 4.4 Schoener 2011 and what is disputed

[read: Schoener 2011 mirror.]
- "Despite some recent relevant studies, the importance of the evolution-to-ecology pathway across systems is still unknown."
- Fussmann et al. (2007) isolated the studies close to empirical support for eco-evolutionary community dynamics using criteria
  that include documented abundance change of several populations over several generations; six were laboratory and two field
  (the latter observational); by 2011, "no field-experimental study has yet been published" (Schoener's statement).
- Reznick et al. found genetic basis shown "reasonably" for 30 of 47 studies of rapid evolution.
- A meta-level result: effects of within-species genetic variation are strongest at the individual-trait level and weakest at
  community and ecosystem levels (Bailey et al., reported by Schoener).
- Strong feedback needs that selection change a trait that matters to the ecology and that the ecological effect in turn change
  selection; Schoener cites reasons the correspondence of ecological and evolutionary time was not recognised earlier, including
  that fitness gains might not change equilibrium population size under strong density dependence, and that explicit
  demonstrations of such changes are few (Saccheri and Hanski).
- Selection frequently changes direction: Siepielski et al.'s 89 studies with 5,519 estimates of selection.
Hendry's book summary: [memory; not opened].

### 4.5 What Question 4 leaves

Established with numbers: in a rotifer-algae chemostat, prey genetic variation changes cycle length and phase; in guppy mesocosms,
local adaptation changes algal, invertebrate, decomposition and nutrient measures; in two natural populations Geber-method
contributions of evolution to change in growth rate were of the same order as ecological ones. Disputed or unknown: how often
and how large across systems and in the field; the sign and size of indirect effects (they can cancel); whether feedback to
selection (the loop closing) has been measured as against the one-way effect; the Geber partition rests on assuming the traits
measured are the causal ones and on the data span.

---

## Endings

### Short answers

**1. Physical and chemical bases of interaction.**
- Established: consumer and resource size ratios, with different typical values for herbivores, detritivores and carnivores, are
  a major structuring factor [read: Brose abstract; Petchey; Rohr]; an optimal-foraging model with size allometries predicts up to
  65 percent of links in some webs and better for predators and herbivores than for parasites [read: Petchey]; silica wear, fibre
  toughness and terpenoid cost affect herbivore performance [read: abstracts]; cellulose digestion in a termite is done by a
  diverse set of bacterial genes in the gut [read: abstract].
- Argued: toughness against hardness as the better predictor; which handling-time function is right; that individual choices
  sum to food-web structure.
- Unknown: measured scaling of handling time with size; a primary table of assimilation efficiencies by diet and the share of
  food-web links body size alone gets right.
- No simulation shown: one in which the feeding relation, the digestion of plant polymers, the harm and the defence all came from
  tissue properties without a plant/meat class, a kill rule or a kernel width written in. Protozoa fixed plant/meat classes and
  a kill-on-engulf rule; Polyworld fixed fighting and the corpse-to-food rule; Biomaker CA has no predation in what I read;
  Loeuille-Loreau and Allhoff fixed the Gaussian size kernel.

**2. Individual and reproduction.**
- Established: with a single-cell bottleneck or clonal group formation, cluster-level heritability can be very high (0.84 in
  snowflake yeast) and a multicellular life cycle (juvenile phase, propagules under half parent size) arose in a laboratory
  within 60 transfers [read: Ratcliff]; in a model, binary fission and the unicellular propagule are the two dominant fragmentation
  strategies [read: Pichugin].
- Argued: that near-unanimous cooperation defines the organism (Queller and Strassmann); that individuals are partitions that
  predict their own future (Krakauer).
- Unknown: an operational, validated measure of individuality on data; the effect of mutation and genotype-phenotype map in
  Pichugin-type models.
- No simulation shown: one where the unit and its life cycle evolved from genomes without rules naming them.

**3. Description, mutation rate, developmental bias.**
- Established: mutation rate scales negatively with effective population size and coding genome size [read: Sung]; mutators
  rise in asexual E. coli populations [snippet for 1997, read for Wielgoss]; evolved mutation rates in Avida fell well below the
  optimum on rugged landscapes [read: Clune]; evoloops and Tierra show inheritable variation with differing success [read:
  Sayama and Nehaniv].
- Argued: that a separate copyable description is required for unlimited heredity (Szathmary's classification, von Neumann,
  McMullin); that evolvability is selected (Kirschner and Gerhart, Watson and Szathmary, Parter et al., Kouvaris et al.).
- Unknown: whether the drift-barrier scaling is quantitatively causal; whether bias itself, not just variation, was selected in
  nature.
- No simulation shown: sustained growth of complexity from a von Neumann design; von Neumann's second question has no
  implementation [read: Sayama and Nehaniv].

**4. Eco-evolutionary feedback.**
- Established: rotifer-algae cycles change with prey genetic variation; guppy phenotype changes ecosystem measures; in two
  natural populations the Geber method gave evolution contributions of 2.2 times and 0.25 of the ecological contribution.
- Argued: that rapid evolution is common and matters to ecology.
- Unknown: frequency and strength across systems, the loop closing in the field, effects at community level.
- No simulation shown (in what I opened): a measurement, on a simulated world with no designer-written feedback, of the partition
  between ecological and evolutionary contributions by the Geber method.

### Disputes and gaps in one list

1. Size ratio alone against size plus latent or phylogenetic traits in food-web links [read: Rohr].
2. Toughness against hardness against punch strength as the herbivory predictor [snippet].
3. Whether gaps in a size-ordered diet need a second trait (defences) [read: Petchey discussion].
4. Whether evolvability is selected or incidental [read: Kirschner abstract's "may"; Uller].
5. Whether the drift barrier or a cost of fidelity sets mutation rates [read: Sung caveats; memory].
6. How common strong eco-evolutionary feedback is [read: Schoener].
7. Whether a mutation-rate optimum is ever reached on rugged landscapes [read: Clune].

---

## Could not open (full list)

- Article pages blocked or paywalled: Yoshida 2003 (Nature), Hairston 2005 (Wiley 403), Brose 2006 full text (Ecology; the AWI copy refused
  connections, the JCU copy returned a page not a PDF), Szathmary 2000 full text (PMC page has the abstract only), Sniegowski 1997,
  Lynch 2016 text, Staps 2019 text, Kirschner 1998 body, McMullin 2000 body, Watson and Szathmary 2016 body, Livnat and Papadimitriou 2016,
  Gravel 2013 text, Massey and Hartley 2009 text, Mappes 2005 text, Gershenzon 1994 text.
- Europe PMC full-text XML: HTTP 500 for every request on 2 Dec 2026; replaced by PubMed Central pages.
- Books and chapters: Lucas "Dental Functional Morphology", Godfrey-Smith 2009, Clarke 2013, Folse and Roughgarden 2010, Pradeu
  (book), Grosberg and Strathmann 1998 and 2007, Wagner and Altenberg 1996, Maynard Smith and Szathmary 1995 and 1999, Eigen 1971,
  von Neumann's lectures, Pattee, Hendry's book, Travis et al. 2014, Cohen et al., Rossberg, Hansen et al. 1994, Hambright.
- Systems documentation not opened: ALIEN, Cell Lab, Sims, Joachimczak, artificial chemistries with digestion, Avida food.
- Not found at all: a primary table of assimilation efficiencies by diet; a primary fracture toughness table for plant and
  animal tissues; a primary measurement of how much of food-web structure body size alone predicts; a Geber-method analysis on a
  simulated world.
