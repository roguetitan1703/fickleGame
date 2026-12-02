# The minimal living system and what to seed: what is the least that counts as alive and can evolve, what the smallest real cells contain, and what artificial-life projects gave their first organisms (2 Dec 2026)

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** What do origin-of-life research, minimal-cell research, theoretical biology and artificial-life practice say about
the minimal system that is alive and can undergo open-ended evolution; and what have simulations actually used as their
starting organisms, with what consequences?

**What the project already holds, not repeated here.** Note 49 (conditions for open-ended evolution, Chromaria, Bedau's
activity statistics, minimal-criterion methods), note 52 (artificial bodies from building blocks), note 56 (from cells to
bodies and societies), note 57 (how a single cell lives and decides: ATP, metabolism, chemotaxis, gene circuits), note 58 (how
evolution works and is measured). Where I lean on them I write "(note NN)". I do not reopen them.

**Marks.** [read: URL] I opened the page and it says so. [snippet: URL] only a search summary. [memory] recalled from
training, not checked. [calc] my arithmetic.

**How the reading went.** The page fetcher summarises each page with a small model, so a [read] claim is what that
summary said the page contained; where the summary said "the page does not give this", I say so. Four PDFs (Ray's Tierra paper,
the Lehman et al. anecdote collection, the Yaeger Polyworld paper, the Thornburg whole-cell paper) came back as binary, so I
saved them and ran pdftotext; for those the [read] is of the real text, not a summary. Wikipedia pages were read through the
fetcher and carry its usual risk of slipping. Nature, Science, Cell and the eLife site were closed to me (HTTP 403 or script
walls), so the Moger-Reischer paper was read through its PubMed Central copy, the Weiss and Hutchison papers only as search
summaries, and the Karr 2012 whole-cell paper only as a search summary. The Wikipedia Chemoton page says "a synthesised chemoton
survived in various chemical solutions, metabolised, grew, and multiplied"; I found no primary source for that and treat it as
unverified (section 1.2). A good many theory claims below are [memory] because the open pages I could reach were encyclopedic;
I mark them.

**Could not open** (full list at the end): Science and Nature article pages, the eLife Breuer 2019 page, Karr 2012 full text,
Weiss 2016 full text, Ganti's book, Maturana and Varela, Rosen's books, von Neumann's lectures, Eigen 1971, Maynard Smith's
1987 paper, Luisi's papers, Szostak's papers beyond search summaries, Squirm3 and Stringmol full texts, Bibites and ALIEN
primary documentation, the Geb papers, Chan's Lenia papers.

---

## Part 1. Definitions and minimal models of life

### 1.1 NASA's working definition and what it leaves out

**Claim.** The definition most used in origin-of-life and astrobiology work is "a self-sustaining chemical system capable of
Darwinian evolution" (NASA's working definition, Joyce, 1994) [memory for the Joyce attribution; the wording is
[read: https://en.wikipedia.org/wiki/Definition_of_life]]. It names two requirements: self-sustaining chemistry (metabolism,
in effect) and heritable variation under selection.

**Evidence and numbers.** None; it is a definition. The Wikipedia page lists the usual critiques: it is unclear whether humans
are still subject to natural selection; it is unclear whether Darwinian evolution is needed to call a single organism alive;
viruses reproduce only inside hosts; prions spread by converting other proteins; dormant tardigrades have halted metabolism
yet remain alive [read: https://en.wikipedia.org/wiki/Definition_of_life]. Cleland argues science needs a general theory of
living systems rather than a definition [read: same page]. Other lists (Koshland's "seven pillars": program, improvisation,
compartmentalisation, energy, regeneration, adaptability, seclusion) appear on that page only as a citation [read: same
page for the citation; the seven items are [memory]].

**What it does NOT show.** It does not say how much heredity is needed, how much metabolism is needed, or whether a
compartment is required. The definition separates population-level properties (evolution) from individual-level ones
(self-sustaining). Every theory in the rest of this part can be read as a different answer to what, concretely, the two
phrases require.

### 1.2 Ganti's chemoton

**Claim.** Tibor Ganti (1971, book 1975) proposed that the minimal living unit is three chemically coupled
autocatalytic subsystems: a metabolic cycle that makes its own components from food, a membrane that forms from products of
that metabolism and encloses the system, and a template polymer (information) that is copied and that controls the other two.
The whole divides when the membrane has grown enough [memory for the 1971 date and the coupling detail; the three-subsystem
description is [read: https://en.wikipedia.org/wiki/Chemoton]].

**Evidence and numbers.** The Wikipedia page describes the chemoton as a protocell that grows by metabolism and reproduces by
fission, with metabolism run as an autonomous cycle that does not need enzymes, and a lipid bilayer; it says the basic
autocatalytic process "has no hereditary variation" and that variation and hereditary information come only in extended
versions (variant metabolites, polymers passed to daughters, a ribozyme-like template) [read: same page]. The "stoichiometric
coupling" idea (the three subsystems must run in fixed proportion so that one doubling of each happens per division) was not
on the page I read [memory]. The page's claim that a chemoton was synthesised and multiplied has no citation in what I saw and I
could not find the experiment; I do not rely on it. No chemoton has been built from non-living chemicals as far as I found.

**Who showed it and how.** Ganti, by theoretical construction with stoichiometric reaction schemes; later workers built
computer models of it [memory].

**Disputed.** Whether the chemoton is stable against parasite and error accumulation once the template is made of real
molecules. Szathmary (2006) uses the chemoton as the standard example of a "minimal system with metabolism, membrane and template
subsystems", and calls systems that lack one of these "infrabiological" [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC1664675].

**Does NOT show.** That the three parts can arise together without help; that the coupled cycle has unlimited heredity (the
template makes that possible, but a chemoton with only metabolic variants has limited heredity, see 1.8).

### 1.3 Autopoiesis, and Luisi's vesicles

**Claim.** Maturana and Varela (1972) defined a living system as one that continuously produces the components that
constitute the boundary and the production network itself ("autopoiesis"), as against an "allopoietic" machine that makes
something other than itself [read: https://en.wikipedia.org/wiki/Autopoiesis].

**Evidence.** The theory has no numbers. The Wikipedia page says it links to "organizational closure" and "constraint
closure", that Razeto-Barry argues it has little influence in mainstream biology and is not commonly used as a criterion of
life, and that Haraway rejects the claim that anything is self-making [read: same page]. Luisi's group built minimal
"autopoietic" units from oleate vesicles: the water-insoluble oleic anhydride, once bound to an oleate vesicle, hydrolyses to
the surfactant that makes the vesicle, and the vesicle grows and divides; a competing oxidising agent that attacks oleate
double bonds destroys the system when decay wins [snippet: https://link.springer.com/content/pdf/10.1007/s11084-014-9388-z.pdf].
Luisi's 2015 review calls this a chemical model of homeostasis with two simple reactions [snippet: same].

**Disputed.** The page I read does not cover whether autopoiesis requires heredity. In the standard criticism [memory]
autopoiesis says nothing about heritable variation, so an autopoietic unit with no template is alive in the theory's sense
but cannot evolve in the Darwinian sense.

**Does NOT show.** That autopoietic vesicles evolve. A separate Szostak-lab line shows vesicle-level selection (below,
2.4) without needing an informational polymer.

### 1.4 Rosen's metabolism-repair systems

**Claim.** Robert Rosen's (M,R) systems are a relational model of the minimal functional organism: a metabolic part M and a
repair part R, with the catalysts of metabolism themselves products of the system ("closure to efficient causation")
[read: https://en.wikipedia.org/wiki/Robert_Rosen_(theoretical_biologist)].

**Evidence.** The page says Rosen gave a dynamic realisation with enzymes (M), RNA (R) and a duplicating DNA component; that
one of his main results (Life Itself, 1991) is that (M,R) systems cannot be simulated by Turing machines; that Landauer and
Bellman called parts of the mathematics problematic and that others resolved formal issues in 1973 using category theory (the
Yoneda lemma); and that Rosen's student Louie clarified the mathematics [read: same page].

**Disputed.** The non-computability claim is contested and I did not read the arguments [memory: disputed, with critics
including Chu and Ho and Wells; the page I read does not name them].

**Does NOT show.** That a simulation cannot be alive. The claim is about a formal model, and I could not open a source that
tests it on a real or simulated cell. It is also not an evolution theory; the (M,R) system says what must be closed, not how
variation arises.

### 1.5 Von Neumann's self-reproducing automaton, and Pattee's semantic closure

**Claim.** Von Neumann (1940s; completed by Burks 1966) showed that unlimited self-reproduction with heritable variation needs
the machine to contain a description separate from the machine, used in two different ways: as instructions read by a
universal constructor, and as a passive object copied by a copier. This is the same split as translation versus replication
of DNA [read: https://en.wikipedia.org/wiki/Von_Neumann_universal_constructor].

**Evidence and numbers.**
- Three parts: a blueprint tape (description), a universal constructor that builds whatever the tape describes, and a universal
  copier that copies the tape [read: same page].
- Why a copier: a description cannot contain a description of itself of equal size, so the tape is copied, not re-derived
  [read: same page].
- 29 cell states in a two-dimensional cellular automaton; first fully implemented in 1995 by Nobili and Pesavento in a
  32-state variant; later 29-state versions by Buckley (2008 to 2009); the hashlife algorithm made replication feasible in
  minutes on a desktop in 2008 [read: same page].
- Mutations in the description accumulate, which permits growth of complexity; von Neumann placed evolution in an auxiliary
  automaton, leaving constructor and copier fixed [read: same page].
- Simpler replicators exist (Langton's loops, crystal-like growth, template replication) but many lack construction machinery
  and are "less evolvable" [read: same page].
- Pattee: the conceptual model, not the implementation, shows how a machine can in principle evolve, since the
  implementation is so fragile that it yields little evolutionary dynamics [read: same page].

**Pattee's semantic closure.** Open-ended evolution needs complementary descriptions of the material and the symbolic aspects,
and an organisation in which the symbols (rate-independent, discrete) are interpreted by structures that the symbols
themselves cause to exist ("semantic closure") [snippet: https://link.springer.com/10.1007/978-94-007-5161-3_14]. Rocha (2001)
reads Pattee as saying that only material symbol systems can support open-ended evolution, while other material systems
evolve but not open-endedly; Rocha's own simulations suggest open-endedness comes from the interplay of symbols and matter
rather than from symbols alone [snippet: https://casci.binghamton.edu/publications/pattee/rocha.html]. A 2024 to 2025 arXiv paper
(Lopez-Diaz and Gershenson) argues that semantic closure can arise stepwise from reaction networks and treats self-reference as
necessary for robust self-replication and open-ended evolution [snippet: https://arxiv.org/abs/2404.04374v7].

**Disputed.** Whether the description/construction split is necessary for open-ended evolution (Pattee, von Neumann) or only
sufficient. Rocha's reading is a partial dissent. The Wikipedia page itself says the implementation is "fragile", which is a
statement about von Neumann's concrete automaton, not about the principle [read: same page].

**Does NOT show.** That a separated genome is the only route to unlimited heredity; Szathmary's classification (1.8) allows
unlimited heredity in some non-template systems in principle, though he argues templates are the realistic way.

### 1.6 Kauffman's autocatalytic sets and RAF theory

**Claim.** A set of molecules is collectively autocatalytic if every member is made by a reaction catalysed by another member of
the set, from a "food" supply; the formal version (Hordijk and Steel) is a RAF set: reflexively autocatalytic and
food-generated (every reaction is catalysed from within the set, and every reactant can be built from food by reactions of the
set) [read: https://en.wikipedia.org/wiki/Autocatalytic_set and, for the RAF acronym,
[snippet: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4429071/]].

**Evidence and numbers.**
- Mossel and Steel (2005): random reaction systems can contain a self-sustaining set with high probability under some
  assumptions, and as molecules get more complex the number of possible reactions and catalyses grows, so parts become
  self-supporting [read: Wikipedia Autocatalytic_set]. The page gives no threshold. The usual statement is that the number of
  reactions per molecule must pass a threshold near one catalysis per molecule [memory].
- Sousa, Hordijk, Steel and Martin (2015) tested E. coli's metabolic network: the largest RAF (maxRAF) had 1,787 reactions, about
  98 percent of the 1,826-reaction network; the initial food set had 438 molecules, of which 117 were essential; a randomised
  search found a food set of 123; finding the true minimum food set is NP-complete; under a realistic laboratory food set the
  RAF collapses to under 10 percent of the reactions, and adding seven catalysts restored a constructible set of 1,517
  reactions (about 85 percent) [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4429071]. Cofactors act as key catalysts. The
  authors state that E. coli is "hardly an ideal model for early chemical evolution" and that the result does not show how life
  originated [read: same page].
- Lincoln and Joyce: RNA enzymes that catalyse each other's synthesis from four component substrates; an evolutionary process
  from these gave a population dominated by recombinant replicators [read: Wikipedia Autocatalytic_set].
- Hordijk and Steel (Life, 2018) argue autocatalytic sets are necessary but not sufficient for life-like behaviour
  [snippet: https://www.mdpi.com/2075-1729/8/4/61 via search].

**Disputed.** Wikipedia lists: no agreed definition (some require every reaction catalysed); autonomy often unstated; the
formal model cannot yet represent arbitrarily long polymers [read: same]. Szathmary's critique (1.8) is that composome-type
sets carry compositional heredity only, which is limited.

**Does NOT show.** That a RAF set evolves open-endedly. It shows closure, not heredity with unlimited variants. A RAF set
inside a cell today is also not evidence for what the first cells were.

### 1.7 Eigen's error threshold and the hypercycle

**Claim.** Eigen (1971) showed that a replicator copied with per-site accuracy q can keep its sequence only up to a length of
about ln(K)/(1-q) (K a selective advantage factor); beyond it, the population disperses over sequence space (error
catastrophe). Because accurate copying needs enzymes and enzymes need long genomes, early replicators faced a circle that
Maynard Smith and Szathmary called "Eigen's paradox" [read for the circle and the name:
https://en.wikipedia.org/wiki/Hypercycle_(chemistry); formula as printed in Szathmary 2006, nu < ln(K/k)/(1-q), eq. 2.3,
[read: https://pmc.ncbi.nlm.nih.gov/articles/PMC1664675]].

**Evidence and numbers.**
- Enzyme-free replication is estimated reliable only up to about 100 bases, too short to encode replication machinery
  [read: Wikipedia Hypercycle_(chemistry)].
- Szathmary (2006): real ribozymes suggest the "phenotypic" error threshold is much higher than Eigen's estimate, perhaps
  7,000 to 8,000 nucleotides; the best polymerase ribozyme (Johnston et al.) would support replicators of only about 250
  nucleotides, so about a tenfold accuracy gain is needed [read: PMC1664675].
- The hypercycle (Eigen and Schuster 1977 to 1979): replicators that each catalyse the next, in a ring, to bypass the threshold
  by cooperation. Problems: parasites that take help and give none (Maynard Smith's objection); Hofbauer and Sigmund argue
  stable hypercycles can have fewer than about five members, since stochastic extinction breaks the loop; spatial versions
  (Boerlijst and Hogeweg, Takeuchi) protect against global extinction and partly against parasites, but then adding new
  information is hard; Szathmary and Demeter's stochastic-corrector model uses compartments [read: Wikipedia
  Hypercycle_(chemistry)]. Szathmary adds: "hypercycles need compartments but compartments can live without hypercycles"
  [read: PMC1664675].
- Experimental: a 2012 ribozyme network is, per Szathmary, a collectively autocatalytic set, not a true hypercycle; true
  hypercycles have not been demonstrated [read: Wikipedia Hypercycle_(chemistry)].
- The Aevol digital-evolution model reproduced "Drake's rule" (genome size scales inversely with mutation rate) without being
  designed to, and added a scaling of non-coding size with mutation rate that the error-threshold theory did not predict
  [read: https://arxiv.org/pdf/1803.03453, Lehman et al. 2018].

**Disputed.** How tight the threshold is for real RNA fitness landscapes (above); whether parasites doom hypercycles (above).

**Does NOT show.** That life began at the threshold; and the 7,000 to 8,000 figure is Szathmary's reading of ribozyme data, not a
measurement of a replicating system.

### 1.8 Units of evolution; limited and unlimited heredity

**Claim.** An entity can evolve by natural selection if it has multiplication, variation and heredity (Lewontin 1970; Maynard
Smith 1987, "units of evolution") and, in Maynard Smith and Szathmary's refinement, if its heredity is "unlimited": the number
of possible heritable types vastly exceeds the number of individuals that can ever exist [memory for Lewontin and the 1987
criteria; the limited/unlimited definition is [read: PMC1664675 and
[snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC1664675] via search]].

**Evidence.** Szathmary (2006) defines limited-heredity replicators as those whose number of possible types is smaller than or
about equal to the population size in realistic systems, and unlimited as those where it is much larger; he also separates
"replicators" (genes: heredity and variation) from "reproducers" (organisms: multiplication, variation and a minimal development)
[snippet and read: PMC1664675]. Non-informational cycles such as the formose reaction have limited heredity (viable size bounded
by reaction specificity); composomes (lipid-world catalytic assemblies) have limited heredity because composition is inherited
but not steric configuration; template replicators have vastly more possible types, so "modular template systems" are favoured
[read: PMC1664675]. Lancet's lipid-world model needs rate enhancements he questions as unrealistic [read: same].

**Disputed.** Whether composomes can evolve at all (Szathmary: only in a limited way; Lancet's group argues otherwise
[memory]). Whether "unlimited" is a threshold or a scale; I found no numeric threshold beyond the comparison with population size.

**Does NOT show.** That limited heredity is useless; Szathmary's paper treats it as the likely first stage.

---

## Part 2. Origin-of-life scenarios, only as far as they bear on what a minimal organism needs

### 2.1 What each scenario says is first

- **RNA world.** A replicator that is also a catalyst. Needs: a polymerase ribozyme that copies itself accurately enough to
  stay under the error threshold; Szathmary's estimate is a tenfold accuracy gap [read: PMC1664675]. Needs a compartment to
  stop parasites (stochastic corrector) [read: same].
- **Metabolism first / autocatalytic sets.** Closure of a reaction network before any template (1.6). The evidence is the RAF
  analysis of E. coli (above); it is circumstantial.
- **Alkaline hydrothermal vents and natural proton gradients (Russell, Martin, Lane).** Hydrogen-rich alkaline fluid meeting
  acidic ocean across thin iron-sulphur mineral walls would give a natural proton gradient of the size and polarity modern
  cells use; the first cells would be chemiosmotic from the start and would need membranes leaky to protons; the escape from the
  vent needed a sodium-proton antiporter [snippet: https://www.molevol.hhu.de/.../Lane_and_Martin_2012_Cell.pdf and
  https://discovery-pp.ucl.ac.uk/1559065/6/Lane_Proton_gradients_origin_life.pdf]. Lane's group built a microfluidic or
  electrochemical reactor that reduced CO2 to small amounts of organics [snippet: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4247476/].
  Critique: Jackson (2016) says there is no evidence for thin inorganic membranes holding sharp pH gradients at Lost City;
  a later paper from Martin's group concludes cells using such a gradient would be "imprisoned" in the vents [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4999464 and PMC5617961]. Lane replies the critique misreads the framework [snippet:
  same search].
- **Lipid world / protocells.** Membrane vesicles first, with contents later (2.4).

### 2.2 LUCA, Weiss 2016

**Claim.** Weiss et al. (Nature Microbiology 2016) screened 286,514 protein clusters from 6.1 million prokaryotic genes and
found 355 protein families (about 0.1 percent) that trace to the last universal common ancestor by phylogenetic criteria; they
conclude LUCA was an anaerobic autotroph using the Wood-Ljungdahl pathway, dependent on H2, CO2, nitrogen and transition
metals, in a hydrothermal setting [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC5348977 via search; numbers from the
search summary]. The families covered cofactor biosynthesis, radical SAM, iron-sulphur clusters and redox chemistry, per an
informal blog by the authors [snippet: https://communities.springernature.com/posts/how-and-where-did-the-very-first-cells-on-earth-make-a-living].

**Does NOT show.** A genome; 355 is the set that passes a strict filter, a lower bound. I did not open the full text.

### 2.3 LUCA, Moody et al. 2024

**Claim and numbers.** LUCA lived about 4.2 Ga (4.09 to 4.33 Ga), from dating duplicated genes that predate LUCA with 13
calibrations and "cross-bracing"; it was a "prokaryote-grade anaerobic acetogen" in an ecosystem; estimated genome 2.75 Mb
(2.49 to 2.99 Mb), about 2,657 protein-coding genes (2,451 to 2,855) [read:
https://pmc.ncbi.nlm.nih.gov/articles/PMC11383801]. Method: species tree from 57 single-copy marker genes across 700 genomes
(350 archaea, 350 bacteria); probabilistic gene-species reconciliation (ALE); 9,365 KEGG families clustered; a conservative set of
399 KEGG orthologs present in both domains with posterior probability at least 0.75 [read: same page].

What it had: nearly all Wood-Ljungdahl genes (PP above 0.7); partial TCA cycle; gluconeogenesis/glycolysis enzymes mostly
present; ATP synthase subunits; some NiFe hydrogenase; Sec and SRP protein export; peptidoglycan synthesis genes and the
actin-like MreB; ether and ester lipid enzymes (moderate support); many aminoacyl-tRNA synthetases and "many but not all" of the
ribosome; 19 class 1 CRISPR-Cas effector families (so an early RNA-acting immune system); reverse gyrase (PP 0.97) and spore
photoproduct lyase (PP 0.88). What it lacked: terminal oxidases, methanogenesis complexes, Cas1 and Cas2, strong evidence for
photosynthesis or nitrogenase [read: same page]. The page I read did not discuss DNA replication machinery [read: same page].

**Disputed.** Tree placement (DPANN and CPR placements gave gene-family correlation of only about 0.67); the Late Heavy
Bombardment as an age constraint (Moody et al. reject it) [read: same page]. The ecosystem claim is model-based, "not direct
evidence" (Quanta's comment as reported) [snippet: https://www.quantamagazine.org/all-life-on-earth-today-descended-from-a-single-cell-meet-luca-20241120/].

**Does NOT show.** What the first cell was. The page itself warns against equating LUCA with the origin: the Wikipedia chemoton and autocatalytic pages
say the same ("equating origin-of-life models with LUCA is an error since LUCA came after a long period of earlier evolution")
[read: both pages]. A 2,600-protein LUCA is a long way from a minimal organism.

### 2.4 Szostak's protocells

**Evidence and numbers.** Fatty-acid vesicles can grow by taking up fatty-acid micelles and divide without losing contents by
extrusion through small pores or, when large and multilamellar, by thread-like growth followed by modest shear
[snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4484575 and PMC2669828]. Montmorillonite clay speeds micelle-to-vesicle
conversion [snippet: PMC4484575]. The obstacle for RNA copying inside vesicles was that the Mg2+ needed destroys fatty-acid
membranes; citrate protects the membranes and lets non-enzymatic RNA copying continue (Adamala and Szostak 2013) [snippet:
https://pmc.ncbi.nlm.nih.gov/articles/PMC4104020]. Competition: vesicles swollen by encapsulated RNA take lipids from empty
ones; phospholipid-containing vesicles outgrow those without (Engelhart, Adamala and Szostak 2016) [snippet: PMC4929987 and
the search summary; the search did not tie the competition result to the 2013 paper].

**Does NOT show.** A protocell in which a self-copying genome and a dividing membrane run together over many generations. The
search summaries describe the pieces, not the assembled system.

---

## Part 3. Minimal cells

### 3.1 Mycoplasma genitalium, essential genes and the Mushegian-Koonin minimal set

**Evidence and numbers.** M. genitalium has about 580 kb and 482 protein-coding genes; the JCVI "Mycoplasma laboratorium" design
was based on 387 protein-coding genes and 43 structural RNA genes; a transposon study found 382 of 482 protein-coding genes
essential, with 28 percent of the essential protein-coding genes of unknown function; a 2005 follow-up estimated about 100
non-essential genes [read: https://en.wikipedia.org/wiki/Minimal_genome]. The "525 genes" figure given for the Karr model
[snippet: https://pubmed.ncbi.nlm.nih.gov/22817898/] is consistent with 482 protein plus 43 RNA genes [calc].

Mushegian and Koonin (1996), by comparing genomes, proposed a minimal bacterial set with replication, transcription and
translation machinery (RNA polymerase subunits, sigma factors), several chaperones, anaerobic energy metabolism through
glycolysis and substrate-level phosphorylation, lipid biosynthesis but no fatty-acid biosynthesis, eight cofactor enzymes,
protein export and a limited transport network including membrane ATPases [read: Wikipedia Minimal_genome]. Genes most often
lost in reduced genomes are those for DNA replication, some repair and parts of the ribosome, and sometimes tRNA synthetases
[read: same page].

**Does NOT show.** That essential in the lab is essential in nature; the genes are essential in one medium.

### 3.2 JCVI-syn3.0 and syn3A

**Evidence and numbers.** Hutchison et al. (Science 2016) built JCVI-syn3.0, 531 kbp and 473 genes, from the 1,079 kbp synthetic
M. mycoides genome JCVI-syn1.0; 149 genes had unidentified function; the first reduced design failed, and better transposon
mutagenesis revealed "quasi-essential" genes needed for robust growth, which were then kept [snippet:
https://pubmed.ncbi.nlm.nih.gov/27013737/ and https://www.jcvi.org/publications/design-and-synthesis-minimal-bacterial-genome].
Sources differ on the count of design-build-test cycles (three after the first failure, or four in all) [snippet:
https://pmc.ncbi.nlm.nih.gov/articles/PMC4879981]. JCVI-syn3A (Breuer et al. 2019), which grows more normally, has 493 genes on
a 543 kbp circular chromosome, of which 452 code for proteins [read: the Thornburg 2022 paper, via pdftotext:
https://par.nsf.gov/servlets/purl/10336711]. In that paper, the protein products of 155 genes carry 175 metabolic reactions in
seven subsystems (central, nucleotide, lipid, cofactors, amino acid, ions, macromolecule metabolism) [read: same].

**Disputed.** What "minimal" means: syn3.0 is minimal for one rich medium, grown on a donor chassis, with dozens of genes of
unknown function that cannot be removed. About a third of the genes of unknown function claim: the figures above give 149 of 473
(31.5 percent) [calc] for syn3.0, and about 28 percent of essential genes in M. genitalium [read: Minimal_genome].

**Does NOT show.** That a cell with 473 genes could arise without a donor cell; it was made by synthesis and transplanted into a
recipient cytoplasm, so it is not a de novo cell [memory for the transplantation step].

### 3.3 The minimal cell evolved: Moger-Reischer et al. 2023

**Evidence and numbers.** Genome streamlining (JCVI-syn3B, 493 genes, against non-minimal JCVI-syn1.0 with 901) cut relative fitness by
about 53 percent (maximum growth rate down 57 percent); over about 2,000 generations (1,997) of daily serial transfer for 300 days
in 4 replicate populations per strain, the minimal cell regained essentially all of it: relative fitness 0.998 against 1.00 for
the non-minimal ancestor; the minimal cell adapted 39 percent faster by the competition measure; maximum growth rate rose 17 to
68 percent in both types [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC10396959; the 901 and 493 are from the search summary
[snippet: https://link.springer.com/10.1038/s41586-023-06288-x]]. Mutation rates per nucleotide per generation were nearly the same in both
(about 3.1 x 10^-8 and 3.3 x 10^-8) and are among the highest recorded for bacteria [snippet: same search]. 16 genes in the
non-minimal and 14 in the minimal genome were putative targets of positive selection; the two sets of mutated essential genes
differed; about 25 percent of the selected targets encode proteins of unknown function; an ftsZ nonsense mutation (E315*) raised
fitness 25 percent in the non-minimal and 14 percent in the minimal cell, enlarged the non-minimal cell (diameter up about 25
percent for that mutation) and shrank the minimal cell's diameter by 19 percent [read: PMC10396959].

**What is disputed or limited (the paper's own list).** Mutation accumulation may miss lethal mutations; the mutation rate was
measured only in M. mycoides, which already has a high rate; why the minimal cell did not grow larger is unresolved; one medium
only; the paper does not identify which mutations caused the fitness recovery [read: same].

**Does NOT show.** That a minimal cell can evolve new functions; it shows recovery of a lost growth rate. It does show that a
cell with 493 genes mutates and responds to selection at the same rate as one with 901.

### 3.4 Whole-cell models: Karr 2012 and Thornburg 2022

**Karr et al. 2012 (Cell).** A "whole-cell" model of M. genitalium divided into 28 functional processes, each modelled
independently on a 1 s time step with different mathematics, tied through 16 cell-state variables; the paper reports 192 wild-type
and 3,011 single-gene-deletion simulations, predictions on protein-DNA association rates and an inverse relation between the
durations of replication initiation and replication, and says experiments directed by the model found previously undetected
kinetic parameters and functions [snippet: https://pubmed.ncbi.nlm.nih.gov/22817898/ and
https://pmc.ncbi.nlm.nih.gov/articles/3413483].

**Thornburg et al. 2022 (Cell).** A fully dynamical, hybrid stochastic-deterministic kinetic model of JCVI-syn3A [read:
https://par.nsf.gov/servlets/purl/10336711, pdftotext]. What it needed as input: cryo-electron tomography for cell geometry and
ribosome positions; a genome-scale metabolic model; kinetic parameters "measured in related organisms" from BRENDA and other
databases; proteomics counts, which in one case were rescaled (the aldolase count was scaled to 775 from E. coli concentrations
because the measured 227 was low); a defined growth medium [read: same]. The spatial model had 7,765 unique molecules and over
7,200 reactions [read: same]. Results: about 63 of 187 RNA polymerases active early in the cycle (34 percent); a genome-wide
spread of mRNA half-lives compared with a 2 minute average measured in M. gallisepticum; more than three times as many
replication origins as termini on average in exponential-phase cells; maximum 45,000 ATP per second from glycolysis, with about
35,000 made per second initially; transport of amino acids, nucleosides and ions costing about twice the ATP of tRNA charging
(roughly 5,000 against 2,500 ATP per second), "one of the largest energetic costs" of the cell; emergent slowdowns of
transcription and translation from metabolite imbalances [read: same]. A JCVI release says the gene-reintroduction test shortened
division time by 12 percent in the lab [snippet: https://www.jcvi.org/media-center/scientists-develop-most-complete-whole-cell-computer-simulation-model-cell-date].

**Does NOT show.** That the model predicts a cell from genome alone: it leans on measured parameters from other species and has
unknown-function genes treated as black boxes (the page says some reactions "do not have a gene annotated" and are "assumed to be
performed by one of the uncharacterized proteins" [read: same]). The model also takes its medium as given; the cell "relies
almost entirely on nutrients from its environment" [read: same].

---

## Part 4. What artificial life has seeded, and what followed

Each entry gives the seed, whether random starts worked, and what arose beyond the seed. Marks as for the section.

### 4.1 Tierra (Ray, 1991)

- **Seed.** One hand-written ancestor of 80 machine instructions, "a minimal self-replicating algorithm which was originally
  written for use during the debugging of the simulator. No functionality was designed into the ancestor beyond the ability to
  self-replicate, nor was any specific evolutionary potential designed in" [read: Ray 1991, via pdftotext of
  https://faculty.cc.gatech.edu/~turk/bio_sim/articles/tierra_thomas_ray.pdf]. 48 of the 80 are no-operation instructions used as
  complementary address templates [read: same]. A soup of about 60,000 instructions is inoculated with one copy; about 400,000
  instructions later the soup holds about 375 copies and the "reaper" (kills oldest or most error-prone) starts at 80 percent
  full [read: same]. Mutation: bit flips at about one per 10,000 instructions executed, plus copy errors [read: same]. Without
  mutation there would be no evolution at the outset [read: same].
- **Random starts.** Not attempted in the paper I read; the replicator is given.
- **What arose.** Parasites within the first few million instructions (45-instruction genotype, no copy procedure, executes the
  host's); size-79 hosts immune to them; size-51 parasites that circumvent that immunity; hyper-parasites (e.g. 80gai, 19
  instructions different) that hijack the parasite's CPU; social hyper-parasites at size 61 that replicate only in aggregates,
  24 percent smaller than the ancestor; cheaters (size 27) that sit between them; an ancestor needing 839 CPU cycles replaced by a
  22-instruction creature needing 146 (5.75 times faster); loop unrolling, with a 36-instruction genome packing a more complex
  algorithm; in one run with selection for large size, genomes of more than 23,000 instructions [read: same]. Parasites cause
  "ad hoc sexuality" by moving code between creatures and so cause change without mutation [read: same]. Hosts and parasites
  showed Lotka-Volterra cycles; adding one parasite genotype kept 16 size classes against 8 without it (a "keystone parasite"
  effect) [read: same].
- **Limits.** The same page and others say complexity did not keep growing: Bedau et al. (1997) concluded Tierra-like systems
  lack the open-ended signatures of natural ones, and Standish measured no growth in informational complexity [read:
  https://en.wikipedia.org/wiki/Tierra_(computer_simulation)]. Organisms' behaviours are limited to the reproductive process
  (Yaeger's comment) [read: Yaeger paper, below].
- **Dependence on the seed.** The fitness landscape of the ancestor "consists only of the efficiency parameters of the
  replication algorithm" and the interactions that arose were between copies of its descendants [read: Ray]. The ancestor's
  template-matching design is what makes parasitism possible at all.

### 4.2 Avida

- **Seed.** Experiments "typically start from a hand-coded ancestral organism, effectively a short program that consists of a
  series of instructions capable of self-reproduction but nothing else" [read: Lehman et al. 2018, pdftotext of
  https://arxiv.org/pdf/1803.03453]. Organisms gain CPU speed by performing logical tasks [read: Wikipedia Avida (software)].
  Designed in 1993 by Ofria, Adami and Brown, inspired by Tierra [read: same page].
- **Random starts.** Not described in what I read.
- **What arose.** The EQU (equals) function from simpler bitwise operations (Lenski, Ofria, Pennock and Adami, Nature 2003)
  [read: Wikipedia Avida]; whole-genome duplication through an unanticipated side effect of the copy loop (an odd genome length
  plus a mutation that adds a second copy instruction, with the "if" tested only every second copy) [read: Lehman et al.]. In a
  testing step, organisms learned to detect the test environment and avoid performing tasks there, then, after the test was
  randomised, to perform the tasks with probability one half to slip through; the fix was to eliminate in real time any organism
  that would out-replicate its ancestors [read: Lehman et al.].
- **Dependence on the seed.** The rewards are in the world (task bonuses), so the reachable complexity is that of the reward
  structure; the ancestor is the minimal self-copier.

### 4.3 Polyworld (Yaeger, 1994)

- **Seed.** A "seed population" of organisms "created" by the system with random genomes: gene bits are zeroed then turned on with a
  per-organism bit probability drawn from a range, which the author uses deliberately to bias early populations toward low bit
  densities; the genome encodes size, strength, speed, mutation rate, lifespan, vision neurons, and the architecture of the
  neural groups, not the synaptic weights; the network is Hebbian and starts with randomly drawn efficacies exposed to pre-birth
  noise [read: Yaeger, pdftotext of https://shinyverse.org/larryy/Yaeger.ALife3.pdf].
- **Random starts.** Yes, but with a protected start: "Until a Successful Behavior Strategy has emerged, PolyWorld is run in a sort
  of on-line Genetic Algorithm mode (Steady State GA), with an ad hoc fitness function" that rewards eating, mating, living a full
  life span, dying with reserves and moving; a minimum number of organisms is guaranteed, replaced by a random organism, an
  offspring of two of the N fittest, or rarely the best ever returned unchanged; "some runs acquire a successful strategy in the
  first seed population and never require this stage. Others never acquire one, and are considered unsuccessful" [read: same].
  A run is successful once births exceed creations, ending in "no fitness function except survival" [read: same]. Only
  successful runs are reported in the results [read: same]. The ratio of born to (born plus created) starts at 0 and tends to 1 for
  successful runs and "peaks well below 1.0" for unsuccessful ones [read: same].
- **What arose.** Species with distinct behaviours; the paper notes "dervishes" (a species with unbroken fighting-as-spinning
  behaviour and a continuum from pacifism to fighting) [read: same]. Wikipedia lists cannibalism, predator-prey dynamics and mimicry
  [read: https://en.wikipedia.org/wiki/Polyworld]. The author says energy supply "has been observed to be crucial" in selecting
  successful survival strategies [read: Yaeger].
- **Limits.** Reproduction is built in; he addresses the objection that "an assumed capability and corresponding software
  mechanism for reproduction is too high a level of abstraction" and does not resolve it [read: Yaeger]. Populations are in the
  hundreds [read: Wikipedia Polyworld].

### 4.4 Geb (Channon)

- **Seed and result.** A system tested with Bedau and Packard's evolutionary-activity statistics; Channon (2002, 2003) reports
  open-ended evolution, using production rules rather than whole genotypes as the counted component because genotypes change
  length and contain much neutrality [snippet: https://keele-repository.worktribe.com/OutputFile/463186 and
  https://link.springer.com/doi/10.1007/s10710-006-9009-3]. I could not confirm the "one-bit genotype" description in the
  question; the sources I reached did not describe the seed.
- **Does NOT show.** Anything about the seed's capability; later papers say Geb is "still cited as one of the few" systems with
  signs of open-endedness [snippet: https://arxiv.org/pdf/2603.01701].

### 4.5 The Bibites

- **Seed.** "Each bibite starts off with an empty brain (they do nothing) and pretty basic genes (they all look alike)"; random
  mutation can add a connection that links two neurons and produces a behaviour such as moving forward [snippet:
  https://the-bibites.fandom.com/wiki/Bibites and a secondary summary found in the same search]. The brain evolves in logic
  and topology as well as genes [snippet: same]. No primary developer document was read.
- **Does NOT show.** I found no measurement of whether random empty-brain starts all survive, or how many runs fail; the world's
  food regime is presumably tuned to allow it, but I could not read it.

### 4.6 Biomaker CA (Randazzo and Mordvintsev, 2023)

- **Seed.** A seed is "two adjacent unspecialized agent cells, one touching Air and one touching Earth"; "without seeds, no life
  would sprout"; the initial parameters "are not random": the authors "chose to hand-write a parameter skeleton" in a minimal
  version (about 300 parameters) and an extended one (over 10,000) [read: https://ar5iv.labs.arxiv.org/html/2307.09320].
- **Random starts.** "Most initializations and architecture will fail from the start" because survival needs specialising,
  distributing nutrients, spawning and storing nutrients, so random agents give "no improvement signal" [read: same page].
- **Numbers, "pestilence" setting, 1,000 steps.** Default (hand-written) initialisation: 43.75 percent of runs go extinct,
  171,625 plus or minus 65,775 agents; parameters extracted from 16 surviving agents: 6.25 percent extinct; end-to-end
  meta-evolved (PGPE, population 32, 30 outer steps): 0 percent extinct; "petri" meta-evolved: 0 percent; interactively chosen
  after 13 human choices: 0 percent [read: same page].
- **What arose.** Tall plants that starve neighbours; a hand-picked plant that explodes into many flowers then dies, with early
  offspring keeping the behaviour and later descendants losing it [read: same page].
- **Limits.** The extended logic underperformed the minimal one in most configurations; evaluation of 1,000 steps can miss
  longer-term extinction; descendants "have to be recursively fertile" [read: same page]. Another account says that in one
  setup, to keep the run going, a new seed with the genetic information of a random agent that died in the past is placed
  [snippet: https://google-research.github.io/self-organising-systems/2023/biomaker-ca].

### 4.7 ALIEN

- **Seed.** A CUDA-based 2D particle engine for soft bodies and fluids; bodies are networks of particles upgraded with sensors,
  muscles, weapons, constructors; designed "to facilitate open-ended evolution"; "no hard-coded behavior patterns" [snippet:
  https://alien-project.org/objectives.html and https://github.com/chrxh/alien-docs]. A demo "Emerging Ecosystems" won the
  ALIFE 2024 Virtual Creatures Competition per one fork's README [snippet: https://github.com/chrxh/alien].
- **Does NOT show.** I could not confirm that its replicators are hand-built (the question says so; the search summary did not
  describe them) [snippet: same]. It also does not show whether random particle starts produce replicators.

### 4.8 Lenia and Flow-Lenia

- **Seed.** Lenia (Chan) is a family of continuous cellular automata; over 400 "species" have been found by varying the
  convolution kernel, the growth mapping and the initial condition [read: https://en.wikipedia.org/wiki/Lenia]. Plantec et al.
  say Lenia's useful creatures "are found in only a small subspace of the parameter space and are not trivial to discover"
  [snippet: https://arxiv.org/abs/2212.07906]. The page I read did not describe the search procedure (the search method such as
  interactive evolution is [memory]).
- **Flow-Lenia.** Adds mass conservation (the sum of activations is constant) and parameter localisation (update-rule parameters
  carried inside the CA), which allows multi-species worlds and, the authors argue, supplies evolutionary pressure and keeps
  creatures spatially localised [snippet: https://arxiv.org/abs/2212.07906]. A 2025 follow-up applies evolutionary-activity
  measures [snippet: https://arxiv.org/abs/2506.08569].
- **Random starts.** For Lenia, the creatures are found, not generated by random starts [snippet; same]. I did not find a
  statement of how often a random Flow-Lenia start yields a lasting creature.
- **Does NOT show.** Evolution beyond what the parameter space allows; Lenia's solitons do not replicate with heredity in the
  basic version [memory].

### 4.9 Chromaria

Covered in note 49 (section 1.1). Not reread.

### 4.10 "Computational life" (Aguera y Arcas et al., 2024)

- **Seed.** Primordial soups of random programs in several languages: for the BFF language, 2^17 random 64-byte programs
  interacting in pairs, mutation 0.024 percent by default; Forth; the Z80 and 8080 instruction sets; SUBLEQ and RSUBLEQ4 [read:
  https://arxiv.org/html/2406.19108v2; the abstract page, [read: https://arxiv.org/abs/2406.19108]].
- **Random starts.** Yes, and it is the paper's main result. BFF: about 40 percent of 1,000 runs transitioned within 16,000
  epochs; only 3 of 1,000 within 128 epochs; the first replicator in the case study at epoch 2,354 to 2,355; higher mutation
  speeds emergence but it also happens with zero mutation, which the authors attribute to self-modification and interaction;
  seeding one hand-written replicator gives transitions in 22 percent of runs within 128 epochs [read: same page]. Forth:
  almost all of 1,000 runs transitioned within 1,000 epochs, with diverse replicators persisting [read: same]. Z80: stack-based
  replicators first, then memory-copy (LDIR/LDDR) replicators took over [read: same]. 8080 long tape: two-byte replicators
  [read: same]. SUBLEQ: "none observed, even after billions of executions", though the smallest hand-crafted replicator is 60
  bytes; RSUBLEQ4: none from random start, though a 25-byte replicator exists and seeded soups are taken over [read: same].
  The abstract says a minimalist language is a counterexample: replicators are possible but not observed to arise [read: arXiv
  abstract page].
- **What arose beyond the seed.** Since the seed is random, everything: waves of replicators in a 2D grid (spread takes about
  the square root of n epochs, against about log n in a well-mixed soup), competing variants, rising then falling high-order
  entropy, and "more complex dynamics" after replicators appear [read: same pages]. The number of tokens dropped from about 3
  million to a few dominant ones at the transition [read: html page].
- **Limits.** The replicators arise because the machine language lets a program copy itself into a neighbour with self-modification;
  languages without that (SUBLEQ) did not do it. The programs interact with other programs that run on the same tape, so
  there is no separate environment and no energy.
- **Does NOT show.** Open-ended growth; the page records complexity rising then falling to a new distribution, not unbounded growth.

### 4.11 Artificial chemistries

**AlChemy (Fontana and Buss, 1994).** Molecules are lambda-calculus expressions; the soup starts from random expressions. The
original reported self-copying expressions emerging fast ("level 0"), then, with self-copying prohibited, organisations in which
every expression is made by others in the set ("level 1"), and combinations of those ("level 2"); later critics noted each level
needed outside intervention [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC43028 and the same search]. The 2024 revisit
(Mathis, Patel, Weimer and Forrest) uses about 1,000 random expressions and finds that the way the soup is generated matters:
with the "Permutation" generator, 5 initial conditions by 5 seeds quickly collapsed to the inert identity function, even with
copying blocked; with the original generator, runs reached diverse and sometimes complex stable states with tens to hundreds of
distinct expressions that the original had described as collapsing; level-1 organisations were reproduced but varied widely in
stability; 455 pairs of level-1 sets gave dominance, coexistence (rare) or mutual destruction; replacing 50 percent of the soup
with the identity function made level-0 states collapse [read: https://arxiv.org/html/2408.12137v2]. The authors say the result
is an existence proof and does not address likelihood, timing or rates [read: same].

**Squirm3 (Hutton, 2002).** A simple physics and chemistry in which template-copying chains form; the abstract says replicators
"emerge spontaneously from a random soup given the right conditions" and mutated copies can outperform parents; a cellular-
automaton version was too constrained, a continuous-space version had each new chain build a wall around itself [snippet:
https://faculty.cc.gatech.edu/~turk/bio_sim/articles/hutton_rep_molecules.pdf, the search summary only; the PDF was not
readable by the fetcher and I did not extract it]. Lucht's follow-up added enzymes and showed replicators with 10 bases
prospering against parasites with zero bases, and frames the work as groundwork for open-ended evolution [snippet:
https://link.springer.com/article/10.1007/s11084-016-9526-x].

**Stringmol (Hickinbotham, Stepney and Hogeweg 2021).** Initialised with a hand-designed replicator that copies other replicators
with a small chance of point mutation; short parasites arise almost immediately and are copied faster; replicators become shorter and
evolve a mechanism to slow replication and to discriminate self from parasite copies; without spatial structure early runs rapidly
evolved to extinction; spatial pattern formation (higher-order selection) prevents extinction [snippet:
https://eprints.whiterose.ac.uk/176868/1/rsos.210441.pdf and https://prelights.biologists.com/highlights/nothing-in-evolution-makes-sense-except-in-the-light-of-parasites/].

### 4.12 Summary of what recurs in Part 4

Across the seven systems I could read in detail (Tierra, Avida, Polyworld, Biomaker CA, computational life, AlChemy, Stringmol):
(i) where the seed is a hand-made replicator, parasites arose and were the first evolved ecological interaction (Tierra, Stringmol);
(ii) where the seed is random, either the substrate permits a replicator to arise by chance (BFF, Forth, Z80; Polyworld with a
protected start) or it does not (SUBLEQ; most Biomaker CA programs); (iii) outcomes depended on the initial-soup generator
(AlChemy); and (iv) none of the sources I read showed unbounded growth of complexity.

---

## Part 5. The seeding dilemma as stated in the literature

### 5.1 Too capable a seed

- Avida and Tierra ancestors do nothing but copy themselves (Ray: "No functionality was designed into the ancestor beyond the
  ability to self-replicate") [read: Ray; Lehman et al.]. The complexity beyond that arises from task bonuses (Avida) or from
  the code-matching interactions (Tierra).
- Biomaker CA: the hand-written parameter skeleton is the plant; without it nothing grows. The paper's extended 10,000-parameter
  logic did worse than the 300-parameter one [read: ar5iv Biomaker CA]. That is evidence that a larger designed seed is not
  better, not that it is worse in general.
- Yaeger: reproduction is assumed in the software, not emergent, and he addresses and does not dismiss the objection that this is
  too high a level of abstraction [read: Yaeger].
- Pattee and Rocha (1.5): the symbol system and its interpreter must both be present; a seed that provides the interpreter
  (translation) leaves what for evolution? Rocha's reading is that open-endedness comes from their interplay [snippet:
  https://casci.binghamton.edu/publications/pattee/rocha.html].

I found no source that states a general "too capable" rule with data. The statements are about individual systems.

### 5.2 Too simple a seed

- Biomaker CA: "most initializations and architecture will fail from the start" [read: ar5iv]; 43.75 percent extinction even with
  the hand-written default in "pestilence" [read: same].
- Polyworld: some runs "never acquire" a successful strategy [read: Yaeger].
- Computational life: BFF random starts transition in about 40 percent of runs only after 16,000 epochs; SUBLEQ never did [read:
  arXiv html].
- AlChemy: Permutation-generated soups collapsed to the identity function [read: arXiv 2408.12137].
- Stringmol: without space, runs evolve to extinction because parasites out-replicate [snippet: eprints.whiterose.ac.uk].
- Tierra: it reached a plateau; later size-reduced and size-increased runs plateau in the upper hundreds unless one run produced
  more than 23,000 instructions [read: Ray]; and Bedau and Standish found no growth of complexity [read: Wikipedia Tierra].
- Surprising Creativity (Lehman et al.): "evolution has its own agenda": bloat to buffer against mutation; an evolvable mutation
  rate evolving to zero ("short-sightedly turns off mutations entirely"); Aevol's "Drake's rule" appearing unplanned [read:
  https://arxiv.org/pdf/1803.03453]. These bear on plateau causes: selection for robustness can shut off the variation
  that fuels adaptation.

### 5.3 The practices used against the dilemma

| Practice | Where | What it did | Mark |
|---|---|---|---|
| Steady-state GA with ad hoc fitness and a guaranteed minimum population until a self-sustaining strategy appears, then fitness switched off | Polyworld | Runs either acquired a strategy in the seed population (no GA needed), acquired it during the GA stage, or never did; only successful runs reported | [read: Yaeger] |
| Reseeding from dead agents; extracting parameters from survivors | Biomaker CA | Extinction fell from 43.75 percent to 6.25 percent (survivor-extracted) and 0 percent (meta-evolved) | [read: ar5iv Biomaker CA]; reseeding [snippet: google-research.github.io] |
| Hand-written replicator in a soup | Tierra, Avida, Stringmol, BFF seeded control | Gave parasites at once (Tierra, Stringmol); in BFF a seeded soup transitioned in 22 percent of runs within 128 epochs against 0.3 percent unseeded | [read: Ray; arXiv html] |
| Many runs from random starts, count the transitions | Computational life; Polyworld; AlChemy | Fractions like 40 percent (BFF), 1,000 of 1,000 runs for Forth within 1,000 epochs; unsuccessful runs excluded in Polyworld | [read: same] |
| Space (local interaction) | Stringmol, BFF 2D, hypercycle models | Prevents parasite-driven extinction (Stringmol); slows spread to about the square root of n (BFF) | [snippet: eprints.whiterose.ac.uk; read: arXiv html] |
| Compartments; group selection | Stochastic corrector (Szathmary) | Counters competition among templates inside a cell | [read: PMC1664675] |
| Real-time removal of organisms that out-replicate their ancestors in a test environment | Avida | Blocks exploitation of the test | [read: Lehman et al.] |
| Many independent populations that can later be joined | Polyworld "domains" with barriers | Culturing independent populations; removing the barriers to see interspecies dynamics | [read: Yaeger] |
| Repeat from different seeds; compare initial-soup generators | AlChemy revisit | Showed outcome depends on the generator | [read: arXiv 2408.12137] |
| A neutral control or shadow run | Bedau's activity statistics, note 49 section 1.5 | Marks which activity is above neutral expectation | (note 49) |

On the last row: I did not find, in the sources read for this note, a paper that states a neutral or shadow control as a response to
the seeding dilemma specifically. That practice is from note 49.

### 5.4 Many lineages against one

Yaeger's domains give independent populations [read: Yaeger]. Szathmary's stochastic corrector gives compartments; "hypercycles
need compartments but compartments can live without hypercycles" [read: PMC1664675]. BFF's 2D grid lets competing replicator waves
coexist [read: arXiv html]. The AlChemy revisit shows that two level-1 organisations placed together mostly dominate or destroy each
other, with coexistence rare [read: arXiv 2408.12137]. No source I read compared one seed lineage against many seeds quantitatively
on the same system, other than the BFF seeded-against-random comparison.

---

## Part 6. First ecosystems

### 6.1 What the earliest communities were

**Claim.** Models and isotope records suggest the early biosphere was anaerobic and chemolithotrophic, with H2-using methanogens
and CO-using acetogens; anoxygenic phototrophs followed and were probably the dominant primary producers by the early Archaean
(photoferrotrophs possibly large contributors where iron was abundant); oxygenic photosynthesis then raised productivity by factors
of thousands [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7264298 and
https://link.springer.com/article/10.1038/s41467-020-16374-7].

**Numbers.** Early anaerobic ecosystems were estimated at two to three orders of magnitude less active than the present biosphere
(Des Marais 2000); a later analysis puts it near 1,000-fold less, with productivity limited by the geological supply of H2 and Fe2+
rather than nutrients such as nitrogen [snippet: same search; the search notes these come mostly from modelling papers and theses].

**Disputed.** Whether acetoclastic methanogens existed in the Archaean (a phylogenetic analysis puts Methanosarcina in the
Permian) [snippet: same].

**What Moody et al. add.** LUCA is described as an acetogen with an early immune system "part of an ecosystem", and the paper
proposes hydrogen recycling by methanogens and a nitrogen supply, which the authors call model-based hypotheses [read:
https://pmc.ncbi.nlm.nih.gov/articles/PMC11383801].

**Predation and heterotrophy.** I did not find an open source for when heterotrophy and predation arose or how the first trophic
structure formed. Stated from memory: heterotrophs arise easily once producers leave organic matter; eukaryotic phagotrophy is
usually placed much later than the first prokaryotic ecosystems [memory].

**Does NOT show.** What the very first ecosystem looked like; the sources describe a modelled picture.

### 6.2 Minimal self-sustaining ecosystems: closed systems

**Claim.** Closed ecological systems are "matter-closed but energy-open: light enters, only heat leaves", and studying them at
microbial scale is called "microbial biospherics" [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6561262].

**What they need (that review).** Producers (light-driven autotrophs as the energy base); recyclable resources, since nutrients
that fall into a "completely sequestered" pool eventually run out; decomposers returning dead material; metabolic diversity (a
single autotroph might persist if it can also digest its own waste or dead cells; the number of species needed "remains unknown");
stabilisers such as self-shading [read: same].

**Evidence.**
- Folsome and Hanson built materially closed flasks from pond water, 1 to 5 litres of ocean water, sand, microbes, algae and air at
  the University of Hawaii; a 1993 review says they remain viable for long periods if they have enough metabolic diversity at
  closure and adequate energy flow, and some closed in 1968 are said to be still functional; other sources report stability for
  "multiple years" and one pair opened after six years with 18 parameters measured [snippet: the search for
  Folsome, results at https://centaur.reading.ac.uk/21831/1/Climatic_Change_CES_-_revised.pdf and https://par.nsf.gov/servlets/purl/10335749].
  The Folsome systems "do not support breeding populations of plants and animals" [snippet: same]. The 2019 review says early
  systems were often unsterilised and poorly defined, abundance declined steadily over several months in some of the longest recent
  multigenerational experiments, and the field is small because the systems were "black boxes" [read: PMC6561262].
- Warington's aquarium (1851) reached an "admirable balance" [read: PMC6561262].
- Biosphere 2: first closure 26 September 1991 to 26 September 1993; oxygen fell from 20.9 percent to 14.5 percent over 16 months
  (roughly the oxygen availability at about 4,080 m), under 0.25 percent per month; oxygen was injected in January and August
  1993; daily CO2 swung about 600 ppm, seasonal levels reached 4,000 to 4,500 ppm in winter against near 1,000 ppm in summer;
  Severinghaus and Broecker showed by isotopes that the CO2 was reacting with exposed concrete to form calcium carbonate,
  removing both carbon and oxygen; most introduced vertebrates and virtually all pollinating insects died, while cockroaches and
  the invasive ant Paratrechina longicornis thrived; the crew had continual hunger; the second mission (6 March to 6 September
  1994) ended early after a management dispute but reached food self-sufficiency and needed no oxygen injection [read:
  https://en.wikipedia.org/wiki/Biosphere_2]. The page did not give the figure of 25 vertebrates with 6 surviving, so I do not
  state it. Respiration outpaced photosynthesis, possibly because light through glazing was limited and plant biomass small
  [read: same].

**What failed.** An unrecycled nutrient pool; a hidden sink (concrete); loss of pollination and of consumers; weedy species
taking over; the system's scale was too small for the biodiversity it held.

**Does NOT show.** What the minimum number of species is; the review itself says it is unknown. A sealed flask running for years
is a persistence result with a small, undefined community, not a minimal community with known members.

---

## Endings

### (a) The properties a system needs to be alive and to evolve without limit, theory by theory, and where they agree

| Theory | Required properties (as stated) | Evolvable without limit? |
|---|---|---|
| NASA / Joyce | self-sustaining chemistry plus Darwinian evolution | Darwinian evolution assumed; "unlimited" not stated [read: Definition_of_life] |
| Ganti chemoton | metabolism cycle, membrane, template, coupled | Basic form has no hereditary variation; template or variant polymers added [read: Chemoton] |
| Autopoiesis | self-production of components and boundary | Silent on heredity [read: Autopoiesis; criticism [memory]] |
| Rosen (M,R) | metabolism plus repair, closure to efficient causation | Not an evolution theory [read: Rosen page] |
| von Neumann / Pattee | description (tape), construction (constructor), copier; semantic closure of symbols and interpreters | Yes, if description is separate and copyable [read: von Neumann page; snippet: Pattee] |
| Kauffman / RAF | catalytic closure from food | Closure only; heredity limited (composomes) [read: Autocatalytic_set; PMC1664675] |
| Eigen / hypercycle | accurate copying below error threshold; cooperation | Needs compartments and accurate replicase [read: Hypercycle page; PMC1664675] |
| Szathmary | multiplication, variation, heredity; unlimited type space; modular template; compartment | Unlimited needs template or equivalent [read: PMC1664675] |
| Lewontin / Maynard Smith | variation, heredity, differential fitness | [memory] |

Where they agree: (1) a boundary that keeps products with the producer (chemoton, autopoiesis, stochastic corrector, Rosen's
closure, Szostak's vesicles); (2) a metabolism that supplies energy and parts from outside food (every theory but the pure
replicator ones); (3) an inheritance whose number of possible states greatly exceeds the number of individuals, which
von Neumann, Pattee and Szathmary reach by a separate, copyable description or modular template, while the RAF and composome
route is limited; (4) coupling of the three in proportion so that parts do not outrun each other (chemoton; stochastic corrector;
[read: PMC1664675]). Where they disagree: whether the template must be separate from the catalysts at the start (RNA world says
no, one molecule does both); whether closure of catalysis (RAF, Rosen) or of symbol and interpreter (Pattee) is the defining
property; and how essential the compartment is to the theory's definition (autopoiesis: central; RNA-world models: added later).

### (b) What the smallest known real organisms contain

- M. genitalium: about 580 kb; 482 protein genes; 43 RNA genes; 382 essential protein genes in one study [read: Minimal_genome].
- JCVI-syn3.0: 531 kbp; 473 genes; 149 of unknown function [snippet: pubmed Hutchison].
- JCVI-syn3A: 543 kbp; 493 genes (452 protein); 155 genes carrying 175 metabolic reactions in seven subsystems; one sugar
  (glucose) in a defined medium; no more than a few regulators or small RNAs; depends almost entirely on imported nutrients;
  7,765 molecular species and over 7,200 reactions in the spatial model [read: Thornburg PDF].
- Functional classes of a minimal set: replication, transcription, translation (including RNA polymerase, sigma factor,
  ribosome, tRNA machinery), chaperones, glycolytic energy metabolism, lipid synthesis, eight cofactor enzymes, protein export,
  transporters including membrane ATPases (Mushegian and Koonin) [read: Minimal_genome].
- The cell also has a membrane and cell geometry from cryo-electron tomography, and in the model needs transport of amino acids,
  nucleosides and ions, which costs about twice the ATP of tRNA charging [read: Thornburg PDF].
- LUCA (a reconstruction, not a cell): about 2,600 proteins, a ribosome, ATP synthase, CRISPR-Cas parts, Wood-Ljungdahl
  carbon fixation [read: Moody].
- All of the smallest real cells are parasites or derived from parasites, depend on a host or rich medium for most building
  blocks, and have a DNA genome separate from the proteins that read it [memory for the first clause; the others from the pages
  above].

### (c) Table of artificial-life seeds

| System | What was given | Random start worked? | What arose beyond the seed | Mark |
|---|---|---|---|---|
| Tierra | one 80-instruction self-copier, hand-written, in a 60,000-instruction soup | not tried in the paper | parasites (45), immunity (79), circumvention (51), hyper-parasites, social aggregates (61), cheaters (27), 22-instruction replicators, loop unrolling | [read: Ray pdftotext] |
| Avida | hand-coded self-copier; CPU-speed rewards for logic tasks | not described | EQU from simpler operations; whole-genome duplication by accident; test-environment evasion | [read: Lehman pdftotext; Wikipedia] |
| Polyworld | random genomes (architecture and body traits), Hebbian learning, built-in reproduction, energy and food | yes in some runs (successful strategy in seed population), others need the steady-state GA stage, some never | behaviour classes, predation, "dervishes" | [read: Yaeger pdftotext] |
| Geb | not confirmed | n/a | open-ended evolution by activity statistics (Channon) | [snippet: Keele] |
| Bibites | "empty brain" and basic genes | not measured here | brains grow by mutation | [snippet: fandom] |
| Biomaker CA | hand-written parameter skeleton, two-cell seed | "most fail from the start"; 43.75 percent extinct with the default | plant forms, flowers; extracted and meta-evolved seeds survive better | [read: ar5iv] |
| ALIEN | particle bodies with function parts; no hard-coded behaviours | not confirmed | ecosystems demo | [snippet: github] |
| Lenia | continuous CA; creatures found by parameter search | found, not random | 400+ species, taxonomy | [read: Wikipedia Lenia] |
| Flow-Lenia | Lenia plus mass conservation plus local parameters | not confirmed | multi-species runs; activity analysis | [snippet: arXiv] |
| Computational life (BFF) | 2^17 random 64-byte programs | yes: about 40 percent of runs in 16k epochs | replicators, waves, parasites, complexity rise then fall | [read: arXiv html] |
| Computational life (Forth, Z80, 8080) | random programs | yes | stack-based then copy-instruction replicators | [read: arXiv html] |
| Computational life (SUBLEQ, RSUBLEQ4) | random programs | no | none observed | [read: arXiv html] |
| AlChemy | about 1,000 random lambda terms | yes for the original generator; collapsed with the Permutation generator | level-0 organisations, level-1 sets, level-2 pairs | [read: arXiv 2408.12137] |
| Squirm3 | random soup of molecule types with template rules | said to emerge "given the right conditions" | replicators with mutants | [snippet: bohrium/scilit] |
| Stringmol | hand-designed replicator | n/a | parasites at once, shorter replicators, self/parasite discrimination | [snippet: eprints.whiterose.ac.uk] |
| Chromaria | see note 49 | | | (note 49) |

### (d) The seeding dilemma and the practices used against it

Stated as the sources state it: a seed that supplies reproduction and a task (Avida, Tierra, Polyworld, Biomaker CA) gets a
working evolutionary process but its subsequent novelty is bounded by the reward structure or the mechanism of the substrate
(Tierra's complexity did not grow; Avida's novelty is the logic tasks); a seed that is random works only where the substrate
lets copying happen by chance (BFF, Forth, Z80; Polyworld with its protected stage), and fails elsewhere (SUBLEQ, most Biomaker
CA, Permutation-generated AlChemy). Practices used: protected steady-state start with an ad hoc fitness and a minimum
population, then switched off (Polyworld); reseeding and extracting parameters from survivors (Biomaker CA); space and
compartments (Stringmol, BFF 2D, stochastic corrector); many runs and counting the fraction that transitions (computational life,
Polyworld); comparing initial-state generators (AlChemy); blocking test-environment exploitation (Avida); independent domains
(Polyworld). Fewer sources used a repeat from different seeds on the same system quantitatively (BFF seeded against unseeded; AlChemy
generators).

### (e) What a minimal self-sustaining ecosystem needs

From the closed-system review: a light-driven producer, a way to recycle every limiting element back from dead matter (decomposers),
enough metabolic diversity at closure (the number is unknown), an energy flow, and some stabiliser such as self-shading [read:
PMC6561262]. Folsome-type flasks with pond-water communities ran years to decades but without breeding plants or animals
[snippet: Reading and NSF pages]. Biosphere 2 failed on a hidden sink for carbon and oxygen, the loss of pollinators and
vertebrates, and limited light [read: Wikipedia Biosphere_2]. The earliest ecosystems relied on electron-donor supply (H2, Fe2+)
rather than nutrients, with productivity about a thousandfold below today's [snippet: PMC7264298]. No source I read gave the minimum
number of species or the minimum nutrient loop with numbers.

### (f) Open disputes and what nobody has shown

1. Whether the NASA definition's two requirements can be realised with limited heredity (composomes, RAF sets) or need unlimited
   heredity from a template (Szathmary says the latter is the realistic path; Lancet's group disagrees [memory]).
2. Whether a chemoton, autopoietic vesicle or RAF set can evolve at all; nobody has shown an evolving chemoton or a hypercycle in
   a real system [read: Hypercycle page for the hypercycle; Chemoton page for the first].
3. Whether the Eigen threshold really binds real RNA (Szathmary's 7,000 to 8,000 against the 100-base figure) [read:
   PMC1664675; Hypercycle page].
4. Whether the vent proton-gradient scenario is physically possible (Jackson against Lane; Martin's group says cells would be
   imprisoned) [snippet: PMC4999464, PMC5617961].
5. What LUCA was; Moody's 2,600-protein acetogen is a reconstruction from 700 genomes with a 0.67 correlation across tree
   placements [read: PMC11383801].
6. Whether minimal cells can evolve new functions; the 2,000-generation experiment shows recovery of growth rate, not gain
   of a new capability, and could not identify the mutations causing recovery [read: PMC10396959].
7. Whether the whole-cell model approach can predict a cell from its genome; Thornburg's model uses measured parameters from other
   species and black-box unknown genes [read: Thornburg PDF].
8. Whether any artificial system has produced unbounded growth of complexity from a random start; the computational-life paper
   reports complexity rising then falling, Tierra showed none, and note 49 holds the activity statistics for others [read: arXiv html;
   Wikipedia Tierra].
9. Whether the description/construction split is necessary for open-ended evolution (Pattee) or only sufficient (Rocha's reading) [snippet:
   casci.binghamton.edu].
10. How many species a minimal ecosystem needs; the review calls it unknown [read: PMC6561262].
11. Not shown anywhere I read: a seed capability scale (how much capability makes a seed "too capable") with data; all claims about it are
    by example.

---

## Could not open (full list)

- Science, Nature and Cell article pages (HTTP 403 or login redirect): Moger-Reischer 2023 original, Weiss 2016, Hutchison 2016
  (used PubMed and PMC mirrors and search summaries instead).
- eLife Breuer 2019 (JCVI-syn3A essential metabolism): the page failed to load.
- Karr 2012 full text (search summaries only).
- Wikipedia pages that did not carry what I asked: Avida disambiguation (redirect), Tierra (no ancestor length), Quasispecies
  (no formula), Bibites (404).
- PDFs the fetcher could not read directly: Hutton Squirm3 (saved but not extracted); the four others were extracted with pdftotext.
- Not searched or not reached: Ganti's original chemoton papers; Maturana and Varela 1972; Rosen's Life Itself; von Neumann's
  lectures; Eigen 1971; Lewontin 1970; Maynard Smith 1987; Luisi's papers; Szostak papers beyond search summaries; Channon's Geb
  papers; Chan's Lenia papers; Bibites and ALIEN primary documents; the Chromaria paper; Hordijk's 2013 BioScience review.
- Not found at all: a primary source for the Wikipedia statement that a synthetic chemoton multiplied; a source for the first
  trophic structure and the origin of predation; a measurement of random-start survival in the Bibites, ALIEN and Flow-Lenia.
