# How genes build bodies, and how new parts and senses arose without a parts list

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** How does real biology get from a genome to a body with distinct parts? How did new parts
and senses (eyes, limbs, teeth, tails, shells, wings) arise in evolution with no parts list in the genome?
What is a genome really made of, and how does it differ from "a list of numbers passed to the child"?

**Not repeated here.** Note 48 holds facilitated variation (Kirschner and Gerhart), Hox cluster counts
(39 genes, four clusters), Wagner and Altenberg 1996, Draghi and Wagner 2008, Parter et al. 2008, the
Hoke et al. 2019 commentary on neural pruning, and the forced-input experiments in frogs and ferrets.
Note 08 holds duplication rates and selection arithmetic. I cite them as "(note NN)" and do not reopen them.

**Marks.** [read: URL] I opened the page and its text (as returned by the page fetcher) says so.
[snippet: URL] only a search summary. [memory] recalled, not checked. [calc] my arithmetic.

**A caution on "read".** The fetcher returns a summary made by a small model from the page text, not the
raw page. Several pages are long and the fetcher read only the first part (it says so each time; I note
the large ones). Most of my [read] pages are Wikipedia, which is a secondary source and carries its own
"citation needed" tags; where the page flagged itself I say so. Primary papers I could open were few
(the Ratcliff 2012 full text, the Nakamura 2016 full text); the others are search summaries.

**Could not open** (end of file): Nilsson and Pelger 1994 itself; Wagner 2008 (a browser-check page);
Jacobs et al. 2007 full text; Raspopovic 2014 and Sheth 2012 full texts; Arendt 2008 full text;
Kvon 2016 full text; Reznick papers; Andersson and Hughes 1996; Bozdag 2023 full text.

---

## 1. What a genome is made of

### 1.1 Genes, switches and networks

- **A gene regulatory network (GRN)** is a set of molecular regulators (DNA, RNA, proteins) that
  interact to control how much mRNA and protein each gene makes, which fixes what a cell does; GRNs help
  drive morphogenesis, the making of body structures. Transcription factors are proteins that bind near
  genes and switch them on or off, and they start cascades [read: https://en.wikipedia.org/wiki/Gene_regulatory_network].
- **Small wiring patterns repeat.** The feed-forward loop (three nodes) is the most common three-node
  pattern in fly, worm and human networks. Some researchers read this as an adaptation for fast response and
  noise resistance; others as a non-adaptive by-product [read: same page].
- **How networks are modelled.** Coupled differential equations (steady states may match cell types),
  Boolean on/off networks (Kauffman was an early proponent), continuous networks resembling neural nets,
  and stochastic models because gene expression is noisy. The page notes that models are simplified, that
  Boolean networks lose information, and that inferred networks are distilled from the literature, not
  complete maps [read: same page].
- **Network wiring changes in evolution** by gain or loss of nodes, or by a change in how strongly a factor
  binds a regulatory site. The page gives the vulval cell-fate differences among *Caenorhabditis* worms as
  an example of the second, and a single-letter change that made a new promoter in *E. coli* [read: same page].
- **What this does NOT show.** The page gives no numbers for how many genes a typical body-building network
  holds, and no measure of how often a wiring change gives a viable organism.

### 1.2 Switches (enhancers) are separate from recipes

- **Enhancers** are short stretches of DNA, about 50 to 1,500 base pairs, bound by activator proteins that
  raise the chance a gene is read. They act on the DNA they sit on, can lie upstream or downstream, inside
  other genes' introns, can be reversed or moved and still work; some are up to about 1 million base pairs
  from the gene they serve [read: https://en.wikipedia.org/wiki/Enhancer_(genetics); the page is long and the
  fetcher read the first 100,000 of about 113,500 characters].
- **Numbers on that page.** Hundreds of thousands in the human genome (one figure of 110,000 is marked as
  lacking a citation on the page itself); about 1,600 transcription factors in a human cell; the
  fly *eve* stripe-2 enhancer is 480 base pairs with 12 factor-binding sites [read: same page].
- **Shadow enhancers.** Backup enhancers, often kilobases away, driving nearly the same pattern. In flies a
  single enhancer sometimes failed to give the full pattern at raised temperature, while the pair held it,
  which the page reads as robustness [read: same page].
- **Changing a part by changing a switch.** Stickleback fish: a 500-base-pair enhancer drives the gene
  *Pitx1* in the back fin bud; it sits near a fragile site of the chromosome, and its repeated independent
  deletion in freshwater populations removed the pelvic spines [read: same page]. Fly *yellow* gene: two
  enhancers that respond to Wnt signalling make the pigment spots of a new wing pattern [read: same page].
- **Snake limb switch.** The limb enhancer of *Shh* (called ZRS) lies nearly 1 million base pairs from its
  gene; fish and human versions swapped into a mouse give normal limbs, snake versions give severe limb
  reduction; the loss of function is stepwise across six snake genomes, with a 17-base-pair deletion found
  only in snakes, and restoring one factor-binding site recovered the old function [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC5484524 and search summaries of Kvon et al., Cell 2016; I did not open
  the paper].
- **What this does NOT show.** These are cases of a part being lost or its pattern being changed by editing a
  switch. They are not cases of a new part being made from nothing. The separation of recipe (protein-coding
  region) from switch (enhancer) is the point; how often new parts arise by switch changes versus
  protein changes is not given on these pages.

### 1.3 One gene, many uses (pleiotropy)

- Pleiotropy is one gene or variant affecting several traits, often because the gene product is used in
  different cells. Examples on the page: phenylketonuria (one gene, effects on mental development and
  pigment), sickle-cell (one change, clotting, organ damage and, in carriers, malaria resistance), Marfan
  syndrome (one gene, bone, heart, eye, lung); in chickens a deletion in *KRT75* gives frizzled feathers and
  also changes metabolism and sexual maturity [read: https://en.wikipedia.org/wiki/Pleiotropy; first
  100,000 of about 124,000 characters].
- **How much is there.** The page gives no genome percentage and says pleiotropy is "widespread" but that
  analyses of hundreds of trait pairs found largely separate genome regions with modest overlap, so for the
  traits studied pleiotropy appears limited [read: same page]. Fisher (1930) and Wright (1968) suggested
  mutations could touch nearly all traits; modern findings do not support that for complex traits
  [read: same page].
- **Cost and limit.** Pleiotropic mutations can be harmful, especially if they touch essential traits; selection
  on one trait may favour a different allele than selection on another; antagonistic pleiotropy (Williams
  1957) explains how a gene good early and bad late can persist. One model on the page predicts younger genes
  have less pleiotropy and more potential for innovation [read: same page].
- **Regulatory pleiotropy.** One variant changing the expression of many genes, including through the
  3D folding of chromosomes [read: same page].
- **What this does NOT show.** Which kind of pleiotropy (gene-level or switch-level) dominates in body
  building; the page does not separate them with numbers.

### 1.4 Copies, crossing over, linkage

- **Gene duplication** happens by unequal crossing over (misaligned chromosomes swap segments, giving a
  duplication and a deletion, often at repeat sequences), replication slippage, retrotransposition (an
  mRNA copied back into DNA, giving an intronless copy) and whole-genome duplication [read:
  https://en.wikipedia.org/wiki/Gene_duplication].
- **What happens to a copy.** One copy may gain a new function (neofunctionalisation; the page cites icefish
  antifreeze genes and a snake venom gene), or the two copies lose complementary parts and share the job
  (subfunctionalisation), or one is lost. After whole-genome duplication regulatory genes, including Hox, are
  preferentially kept, which the page links to innovation [read: same page].
- **Rate.** In *C. elegans* a direct estimate is about 10^-7 duplications per gene per generation, about two
  orders of magnitude above the per-letter point-mutation rate; older indirect estimates for bacteria, flies and
  humans range from 10^-3 to 10^-7 per gene per generation [read: same page]. Vertebrates had two
  whole-genome duplications; yeast one about 100 million years ago [read: same page].
- **Disagreement.** The page gives no section of disputes; the models (neofunctionalisation versus
  subfunctionalisation) compete, and rates have been hard to measure [read: same page]. Ohno (1970) is cited
  as arguing duplication is the most important evolutionary force [read: same page].
- **Crossing over.** In the first meiotic division matching segments of non-sister chromatids break and
  rejoin at a visible contact (chiasma). Genes close together on a chromosome are separated less often, so are
  inherited together (linkage); recombination frequency defines map distance. The page does not give
  crossovers per human chromosome pair. Unequal crossing over between repeats is described as the main driver
  of duplication [read: https://en.wikipedia.org/wiki/Chromosomal_crossover].
- **Dominance and diploidy.** Dominance is a relation between two alleles, not a fixed property of an
  allele; incomplete dominance (pink snapdragons, 1:2:1) and codominance (blood group AB) exist. The page
  states that at most loci both alleles are expressed codominantly at the RNA level. Fisher (1928) argued
  dominance evolved by selection on modifier genes; Wright (1929) argued it is a consequence of metabolic
  pathways [read: https://en.wikipedia.org/wiki/Dominance_(genetics)]. The page says nothing about
  diploidy masking harmful mutations; I give that as [memory] only: the usual account is that most
  harmful alleles are loss-of-function and one working copy is enough.
- **What this does NOT show.** I found no source in this reading that measures how much of the
  variation in a body-building trait is carried hidden in recessive form.

### 1.5 Mutation kinds and rates

- Human germline: about 1.1 to 2.5 x 10^-8 per base per generation (estimates differ by an order of
  magnitude); about 64 new mutations per child on the page's figure; human mitochondrial DNA about 2.7 x 10^-5
  per base per 20-year generation. Bacteria and single-celled eukaryotes about 0.003 mutations per genome
  per cell generation. DNA viruses 10^-6 to 10^-8 per base, RNA viruses 10^-3 to 10^-5 [read:
  https://en.wikipedia.org/wiki/Mutation_rate]. Repeat-length changes are far faster: microsatellites about
  10^-4 per locus, satellite DNA about 10^-3 per generation [read: same page].
- Kinds listed elsewhere above: point changes, repeat-length changes, duplications, retrotransposition, whole
  genome doubling. The Mutation rate page gives no rates for insertions, deletions, duplications or
  transposon moves [read: same page]. Transposons (mobile DNA) can move between genomes, possibly by
  vectors [read: https://en.wikipedia.org/wiki/Horizontal_gene_transfer].
- **What this does NOT show.** The rates are per base; they do not say what share of changes touch a switch
  rather than a protein recipe, or how many are neutral.

### 1.6 What a genome is not

- It is not a list of parts. Reading the pages above, the stored things are: protein recipes; switches
  that say where, when and how much a recipe is read; copies and near-copies of both; and the positions of
  these along chromosomes, which set linkage and what gets duplicated together. The body is not described;
  the process that makes it is. The proof in the pages is indirect: a switch edit (Pitx1, ZRS) changes a
  whole structure; a protein from a mouse works in a fly (Pax6, section 3.1).
- The "list of numbers passed to the child" in a simulation differs on four points that the biology
  pages above show: (1) the same recipe is used in many places and times (pleiotropy); (2) the recipe
  and the switch that sets where it is used are separate edits; (3) the whole is two copies per individual
  (diploid) shuffled each generation by crossing over, with linked genes travelling together; (4) the
  copies can be duplicated, and the extra copy is free to change. I state these as findings of the pages, not
  as design.

---

## 2. Development: from one cell to a body

### 2.1 Gradients give position (Wolpert)

- **The French flag model** (Wolpert, 1960s): a signal (morphogen) acts directly on cells and gives different
  cell types by concentration; high gives a "blue" gene, lower a "white", below the threshold "red".
  Bicoid (a transcription factor forming a gradient in the fly embryo, Nüsslein-Volhard) and
  Decapentaplegic (TGF-beta family) are named as cases; Hedgehog, Wingless/Wnt, EGF, FGF and retinoic acid also
  listed [read: https://en.wikipedia.org/wiki/French_flag_model].
- **Criticisms on the page** (Gordon and Gordon, seven difficulties): a steady gradient needs a sink;
  diffusion must be confined (challenged by axolotl development in flowing water); temperature dependence; poor
  scaling across embryo sizes; superposing two gradients in two dimensions; noise at low concentration;
  cells reading exact concentrations would give ragged boundaries that are rarely seen. The page calls the
  model widely accepted as a framework but not universally accepted, and carries a neutrality notice
  [read: same page].
- **What this does NOT show.** The page gives no numbers (gradient length, thresholds). It does not show
  that gradients alone are enough for a whole body; it describes a concept.

### 2.2 Self-organised repetition (Turing)

- **Mechanism.** Two diffusing substances: one promotes itself and the other, the second inhibits the
  first; if the inhibitor spreads faster, waves of concentration form from a uniform state, amplifying some
  wavelengths and suppressing others [read: https://en.wikipedia.org/wiki/Turing_pattern]. The page says
  local self-activation with lateral inhibition models are more suitable for biology than strict
  diffusion models [read: same page].
- **Biological cases on that page.** Hair follicle and feather precursors forming by self-aggregation of
  mesenchymal cells, depending on cell mechanics; zebrafish pigment-cell interaction producing stripes;
  mouse and vole molar cusp positions relating to BMP and Shh expression (Salazar-Ciudad and Jernvall 2010);
  fingerprints "may also" be Turing-patterned (news source) [read: same page]. Several claims on the page
  are tagged "citation needed".
- **Digits.** The Raspopovic et al. 2014 paper (Science 345:566) reports a Turing network of Bmp, Sox9 and Wnt:
  Bmp activates Sox9, Sox9 suppresses Bmp2 and Wnt; the model removed Bmp, digits did not form; removed Wnt,
  Sox9 spread everywhere and the gaps between fingers vanished, and drug blocks in limb buds matched. The
  authors note that Bmp and Wnt stand for classes of several molecules and the exact members were not
  identified [snippet: https://cir.nii.ac.jp/crid/1361418519775713152 and the Cooper 2015 review link in the
  same search; I did not open the paper].
- **Digit number set by dose.** Sheth et al. 2012 (Science 338:1476): removing Hoxa13 and Hoxd11 to Hoxd13
  alleles, in a Gli3-null background, gave progressively more digits, thinner and more densely packed; the
  authors read this as Hox dose changing the wavelength of a Turing-type pattern. Commentary notes the distal
  Hox genes are not graded along the limb so an unknown graded factor must exist, and another commentary says
  the core activator and inhibitor were not identified [snippet:
  https://link.springer.com/article/10.1186/gb-2013-14-1-101 and search summaries; not opened].
- **What this does NOT show.** That Turing is the single mechanism: the Turing page itself says limb
  patterning overlaps a French-flag mechanism. Several of the cited molecular networks are models whose
  parts are not all named.

### 2.3 Repetition by a clock, identity by Hox

- **Segmentation clock and wavefront** (vertebrate somites): clock genes oscillate in cells of the unsegmented
  tissue (Hes/Her self-inhibition, synchronised by Notch signalling); a moving gradient of FGF or Wnt sets
  where a boundary forms, which ties block size to growth; Hox genes give each block its identity. The clock
  period equals the time to make one somite: about 30 minutes in zebrafish, 90 in chick, 100 in snake [read:
  https://en.wikipedia.org/wiki/Somitogenesis].
- **Numbers of repeats differ by species**: about 10 somites in frogs, 37 in humans, 50 in chick, 65 in mouse,
  more than 300 in snakes (up to about 500). The page attributes the differences largely to the clock frequency
  and the length of time somites are made [read: same page]. How the process stops is "unknown" on the page
  [read: same page].
- **Hox** (from note 48): positional identity along the head-to-tail axis; in mice HOX10 switches off ribs in the
  lower back and in snakes it has lost that ability (note 48, [read] there).
- **Why a small change gives a coordinated change.** Note 48 section 1.1 holds the facilitated-variation
  account (bone length changes and muscles, nerves and vessels follow). The snake count above is a numerical
  case: one parameter of the clock (its frequency or duration) changes the number of repeated, fully
  built units by a factor of tens.
- **What this does NOT show.** The somite page does not say how the muscles, nerves and vessels of each unit
  are matched to bones; that rests on note 48's account.

### 2.4 Cell types

- **Arendt (2008)**, as given in search summaries: ancient cell types did several jobs; with specialisation
  these jobs were split between "sister" cell types; gene duplication often drives the functional divergence;
  new functions can come from expression of new genes; the vertebrate retina is used as the example of
  sister types [snippet: https://doi.org/10.1038/nrg2416 and listings in the search; not opened].
- **Early step to cell differentiation in an experiment**: section 3.7 (yeast snowflake).
- **What this does NOT show.** I have no counts of cell types by animal group or numbers on how fast new
  types arise.

### 2.5 The map from genes to body (Alberch; Wagner)

- **Alberch (1991)** introduced the genotype-phenotype map: the relation is not one-to-one; a parameter space
  has regions where a phenotype is stable and boundaries between phenotypic states, so a population may be
  polymorphic or polyphenic depending on where it sits [read:
  https://en.wikipedia.org/wiki/Genotype%E2%80%93phenotype_map]. The page says nothing on robustness or neutral
  networks beyond naming them [read: same page].
- **Wagner (2008), "Robustness and evolvability: a paradox resolved"**, as the search summary gives it: study
  system RNA secondary structure; genotypic robustness is negatively associated with genotypic evolvability,
  while phenotypic robustness is positively associated with phenotypic evolvability; robustness gives vast
  connected sets of genotypes with the same phenotype (neutral networks), which is how robustness can help
  new phenotypes arise [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2562401; the page fetch gave a
  browser-check page, so no numbers]. Note 48 holds Wagner and Altenberg 1996.
- **What this does NOT show.** The result is for RNA folding, a map far simpler than a body.

---

## 3. Origins of parts: case studies

### 3.1 Eyes

- **Nilsson and Pelger (1994).** The Wikipedia page says a vertebrate eye "could still evolve from a patch of
  photoreceptor cells in less than 364,000 years", that generation time was set at one year, and that
  the time per step was consistently overestimated; the page does not give the number of steps or percent
  per step [read: https://en.wikipedia.org/wiki/Evolution_of_the_eye; the fetcher read the first 100,000
  of 143,821 characters]. Search summaries: 364,000 *generations* (Britannica, SICB abstract); about 1,829
  steps each of no more than 1% change (a Stanford page, secondary); pessimistic variation, heritability
  and selection intensity; 0.005% change per generation (National Geographic, an education journal
  caption); other pages say "years", and the Lund record of the paper says only "a few hundred thousand"
  [snippet: https://www.britannica.com:443/science/photoreception/Evolution-of-eyes,
  https://lup.lub.lu.se/record/1728468, https://sicb.org/?p=38818]. The units differ across sources and I could
  not open the paper to settle it. A SICB abstract notes the model covers only the geometry of an isolated
  eye, not neural circuitry [snippet: https://sicb.org/?p=38818]. I did not try to reconcile the step count with
  the per-generation figure, so I make no claim from combining them.
- **How many times.** Eyespots (clusters of light-sensitive cells) "somewhere between 40 and 65 times"
  independently; complex image-forming eyes "several times"; whether eyes arose once or many times depends
  on how an eye is defined [read: https://en.wikipedia.org/wiki/Evolution_of_the_eye].
- **Types in the page's order.** Eyespot; cup or pit (planarians); pinhole (nautilus, no lens); lens camera
  eye; compound eye [read: same page].
- **Shared toolkit.** Opsins fall into nine groups already present in the common ancestor of bilaterian animals;
  *PAX6* controls where eyes develop in animals from octopus to mouse and fly; crystallin proteins were taken
  into lenses in both cephalopods and vertebrates [read: same page]. The Pax6 page: mouse *Pax6* can trigger
  eye development in a fly, called "deep homology"; the mouse locus has 3 promoters, 16 exons and at least 6
  enhancers; insects have at least four Pax6 copies; the page says "master control" "may be inaccurate"
  because a suite of genes is needed; molecular function "remains largely unresolved"; the page says the
  last common ancestor of jawless and jawed vertebrates had a camera eye while other chordates did not,
  which it reads as vertebrates making this eye type independently of other lines [read:
  https://en.wikipedia.org/wiki/Pax6; the fetcher read the first 100,000 of 149,383 characters; several
  claims there carry "citation needed"].
- **Compound versus camera.** A 530-million-year-old *Schmidtiellus reetae* fossil has about 100 ommatidia
  and no lens; vertebrate nerves pass in front of the retina (blind spot); cephalopod nerves attach to the back
  (none) [read: Evolution of the eye page]. Trilobite calcite lenses once thought original are likely a
  fossilisation product (one claim on the page; the page itself flags the lower Cambrian record as poor)
  [read: same page].
- **Opsin changes.** All animal opsins arose by gene duplication and divergence in the large receptor family;
  vertebrates generally have four cone classes (SWS1, SWS2, RH2, LWS); mammals lost two in a nocturnal
  bottleneck; primate ancestors duplicated the LWS gene giving three cone pigments in humans; the page says
  nine human opsins in all, including non-visual; a single amino-acid change in one worm opsin shifted its
  peak absorption across roughly 377 to 502 nm [read: https://en.wikipedia.org/wiki/Opsin; first 100,000
  of 217,342 characters; the page flags one section as possibly machine-written].
- **What it does NOT show.** The 364,000 figure is about shape, with set assumptions; no estimate of how
  long it takes the brain side. The "40 to 65" and "several" come from definitions of what counts.

### 3.2 Limbs from fins

- **Tiktaalik** (about 375 million years, Late Devonian): flat skull, a neck, internal fin skeleton with
  humerus-, radius- and ulna-like bones, a mobile wrist-like joint, fish fin rays, hind fins nearly as long as
  the forelimbs, a separate fish-like pelvis [read: https://en.wikipedia.org/wiki/Tiktaalik; first 100,000
  of 141,342 characters]. The page says it is not a direct ancestor but a close relative that shows trends;
  its fin still has a straight fish-like central bone line; whether its distal radials match fingers is unclear;
  tail and caudal fin unknown [read: same page].
- **Disputed.** Trackways in Poland about 12 million years before Tiktaalik look like four-footed
  tetrapod tracks; later reanalysis (2015) read some as fish nests or feeding traces; a 2022 study said they were
  largely accepted [read: same page].
- **Genes.** On the tetrapod page: it "has been suggested" the transition links to *HOXD13* expression or loss
  of the proteins actinodin 1 and 2; Acanthostega's feet had eight digits and digit count "became standardized
  at five" [read: https://en.wikipedia.org/wiki/Evolution_of_tetrapods; first 100,000 of 174,882 characters].
- **Nakamura et al. 2016 (Nature 537:225), zebrafish.** Cells marked by a late *hoxa* enhancer (from spotted
  gar) ended almost entirely in the fin fold, including the bone-making cells of the fin rays. *hoxa13a* and
  *hoxa13b* double mutants had drastically reduced fin rays and 10 to 13 distal endochondral radials against 6 to 8
  in singles; the fin fold was about 30% shorter and the cartilage disk about 10% more cells (p = 0.041).
  The authors suggest digits arose through a shift in distal cell fates. Stated or evident limits: sample sizes
  of 3 to 5 fish; the triple mutant is mosaic; the enhancer has no sequence conservation with zebrafish;
  fin rays and digits are not homologous as structures; results differ from mice, where the same loss removes
  the hand [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC5161576/].
- **Fish-limb link to section 2.2.** Digit count responds to Hox dose in mice (Sheth 2012, snippet).
- **What it does NOT show.** No gene change is shown to have made a limb; the fossil and gene
  evidence give a plausible sequence, not a measured one.

### 3.3 Jaws, teeth, ear bones

- **Jaws from gill arches.** The jaw comes from the two most anterior pharyngeal (gill-bearing) arches;
  placoderms (about 430 million years ago, early to middle Silurian) were the most basal jawed fish and their
  jaws probably came from the first gill arch; the page says the first advantage may have been improved
  breathing through a buccal pump, not feeding; it says whether biting force, breathing or both is
  unresolved [read: https://en.wikipedia.org/wiki/Evolution_of_fish; first 100,000 of 164,914 characters].
- **Teeth from skin denticles.** The classic "outside-in" view: teeth are skin odontodes moved into the mouth;
  the "inside-out" alternative derives oral teeth from pharyngeal denticles of endoderm, with teeth before
  jaws (Smith and Coates). A 2020 eLife study is said to favour outside-in; a 2024 study of heterostracan
  fossils also supports it; one finding is that teeth and dermal odontodes form from one founder, not teeth
  from fully formed odontodes [snippet: https://cdn.elifesciences.org/articles/60985/elife-60985-v1.pdf and
  the Cambridge news link in the search; not opened]. The fish page names "conflicting data" on tooth
  origin in its references but does not explain it [read: Evolution of fish page].
- **Jaw to ear.** The dentary bone of early synapsids grew until it touched the squamosal, making a second
  jaw joint; the old joint bones (quadrate, articular, angular) became free and joined the stapes to form three
  ear bones; *Morganucodon* has both joints; *Hadrocodium* (about 195 million years ago) may have a near
  mammalian middle ear (later doubted); *Yanoconodon* (about 125 million years ago) has ear bones still
  linked to the jaw by cartilage; *Bapx1/Nkx3.2*, *Dlx*, *Prx* and *Wnt* are implicated; eardrums arose
  independently three to six times and the full mammalian middle ear at least three times (monotremes,
  marsupials, placentals) [read: https://en.wikipedia.org/wiki/Evolution_of_mammalian_auditory_ossicles].
  The page lists disputes: *Hadrocodium*, *Teinolophos*, the timing, and whether monotreme and therian ear
  bones are independent [read: same page].
- **What this does NOT show.** The pages give no estimate of how many mutations or generations each step
  took.

### 3.4 Feathers

- Feathers grow from epidermal follicles, built from beta-keratin; Prum's developmental model (a tubular
  follicle splitting) makes scale-derived feathers hard to hold; Sox2, Zic1, Grem1, Spry2 and Sox18 can turn
  scales on a bird's foot into feather-like structures; feather keratin appears in early alligator scale
  development; a 2019 gene study places feather genes at the base of Archosauria; the eight-stage sequence is
  from Xu and Guo 2009, and Foth (2011) argued that two stages may be preservation artefacts [read:
  https://en.wikipedia.org/wiki/Evolutionary_origin_of_feathers; first 100,000 of 197,563 characters].
- **Dates.** Pennaceous feathers on limbs and tail of *Anchiornis* about 160 million years ago; branched
  feathers in *Sinornithosaurus* about 124.6 million; molecular dating puts divergence of bird feather
  beta-keratins at about 143 million [read: same page].
- **Function before flight.** Non-flying feathered dinosaurs show flight was not the first use; proposals
  include insulation, display (melanosome colour patterns in *Anchiornis*), gliding and waterproofing [read: same page].
- **Disputed.** Whether pterosaur filaments are feathers or a convergent form; whether some bumps are quill
  or ligament attachments; whether feathers go back to the Middle Triassic; whether some fossils keep true
  keratin [read: same page]. Unknown: the exact trigger signals, the first function, one or several origins
  [read: same page].
- **What it does NOT show.** The Turing page gives feather precursors as self-aggregating cells; the feathers page
  did not mention that mechanism, so I do not claim the two connect for the first feather.

### 3.5 Shells (turtle)

- Order of fossils on the Wikipedia page: *Pappochelys* (Middle Triassic) and *Eorhynchochelys* (Late Triassic)
  with short torsos, broadened ribs and long trunk vertebrae but no shell; *Odontochelys* (Late Triassic)
  with a full belly plate and part of a back shell; *Proganochelys* (Late Triassic) with both, complete
  [read: https://en.wikipedia.org/wiki/Turtle; first 100,000 of 261,566 characters]. The shell's first use may
  have been digging [read: same page].
- **Development.** In embryos the ribs grow sideways into a ridge unique to turtles (carapacial ridge) with local
  FGF10 signalling; the back shell fuses with spine and ribs; the belly plate is built from shoulder girdle,
  breastbone and belly ribs; the shell has about 50 to 60 bones; a typical turtle has 38 back scutes and 16
  belly scutes [read: same page]. The page does not mention Hox genes [read: same page].
- **Disputes.** The turtle position among reptiles (diapsid ancestry from genes versus lizard-side placement
  from form); the older idea (Versluys 1914) that skin plates fused to ribs [read: same page].
- **What it does NOT show.** The ribs-grow-sideways account has no mutation numbers on the page.

### 3.6 Other senses and effectors

- **Magnetic sense.** Reported in arthropods, molluscs and vertebrates. Leading model for birds: radical pairs
  in cryptochrome (Cry4a) responding to blue light and field; magnetite receptors are well supported in
  bacteria but claims in animals have not been independently replicated (the pigeon-beak cells were found to be
  macrophages); induction in sharks is not definitive; the receptor "has not been definitively identified in
  most animals"; human sensing has no consensus. Earth's field about 0.5 gauss; pigeons detect anomalies as
  weak as 1.86 gauss [read: https://en.wikipedia.org/wiki/Magnetoreception; first 100,000 of 141,680 characters].
- **Electric sense.** Passive electroreception is ancestral in vertebrates, with the ampullae of Lorenzini
  derived from the mechanical lateral-line organs; tuned below about 50 Hz; sharks respond to fields as weak as
  5 nV/cm; it was lost early in bony fish and tetrapods and regained by unrelated organs in electric knifefish
  and elephantfish; the platypus has about 40,000 bill receptors; the Guiana dolphin has structurally distinct
  ones (about 4.8 microvolts per cm); bumblebees detect static charge on flowers. Electric *organs* (for
  generating a field) evolved at least eight times (twice in cartilaginous fish, six in bony fish), usually
  from muscle or nerve tissue [read: https://en.wikipedia.org/wiki/Electroreception_and_electrogenesis;
  first 100,000 of 109,426]. Unsettled: absence in many groups is "incomplete" evidence, and the dolphin status
  is inconsistent across the page's own table [read: same page].
- **Lateral line.** Hair cells with 40 to 50 microvillus "hairs" each, in neuromasts; homologous to ear hair
  cells; senses water motion mostly below about 100 Hz; in lampreys over 440 million years ago; lost in land
  vertebrates; Mexican blind cavefish neuromasts near the eye are about twice as sensitive as surface fish
  [read: https://en.wikipedia.org/wiki/Lateral_line].
- **Heat (infrared) sense.** The snake pit's sensing protein is TRPA1, a temperature-sensitive ion channel, not a
  light pigment; fibres are trigeminal nerve endings; sensitivity better than 0.001 degrees C by the page's
  estimate; adapts in 50 to 150 ms; signals go to the optic tectum, which also receives vision, and the
  visual and heat maps overlap. The page gives two statements about origin (three groups independently versus
  once in pit vipers and several times in boas and pythons) [read:
  https://en.wikipedia.org/wiki/Infrared_sensing_in_snakes]. Disputed: its main use (warm prey, heat control,
  predators) [read: same page].
- **A receptor swap and the brain (Jacobs et al. 2007, Science).** Mice carrying a human long-wavelength cone
  pigment gene on one X (females with one mouse and one human X, mimicking New World monkeys) gained
  chromatic discrimination in behaviour tests; the authors argue the mouse brain can use the new
  information without a special rewiring [snippet: https://news.ucsb.edu/2007/012233/genetic-modification-enables-mice-see-new-colors
  and the Nature news link in the search; the paper itself not opened; one source lists the volume as 317,
  most as 315]. What it does NOT show: it is one engineered gene in a mammal that already had cones and
  colour-processing circuits; it does not say how a wholly new sense type is wired. Note 48 section 1.2
  holds the forced-input experiments in frogs and ferrets and the fly receptor case.
- **What this subsection does NOT show.** Nothing here measures how many generations a new sense takes to
  become useful. The lateral line to electroreceptor link is an example of a new sensor made from an old
  organ, with no mutation numbers on the page.

### 3.7 Multicellularity: the yeast snowflake

- **Ratcliff, Denison, Borrello, Travisano 2012 (PNAS 109:1595).** Ten replicate populations of one yeast
  strain, selected daily for settling by gravity (45 minutes the first week, then short centrifuge spins),
  60 daily transfers. All 10 evolved the multicellular "snowflake" form within 60 transfers; the first
  multicellular genotypes appeared at transfers 14 to 28; a second experiment of nine new populations over 35
  transfers also gave the form (the discussion says all 15 populations). Snowflakes had a 34% advantage under
  settling selection (P = 0.004) and a non-significant cost of about 10% without it (P = 0.06) [read:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3277146].
- **How it forms.** By daughter cells staying attached after division (at bud scars), not by cells meeting; each
  cluster is one lineage, genetically identical [read: same page].
- **Life history appeared.** Mean cluster size at reproduction rose from 3,042 to 9,075 square micrometres
  (transfers 14 to 60); the propagule size fell from about 40% to under 20% of the parent; clusters show a
  juvenile phase and determinate growth; at most 2% of cells were dying (programmed), by transfer 60 strongly
  correlated with settling speed (r2 = 0.91, P = 0.01) and at the centre in 76% of cases; early genotypes
  showed no correlation (r2 = 0.005) [read: same page].
- **Stated limits.** Settling is a convenient pressure, not a widespread natural one; the study shows early steps,
  not complex multicellularity with distinct cell types, which took millions of years in the known transitions;
  the cost without selection was not significant [read: same page]. A search summary adds the criticism that
  yeast ancestors were once multicellular, so it is not a from-scratch origin [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3277146 search result, Nature news and others].
- **Later.** Bozdag et al. 2023 (Nature): 600 daily rounds (about 3,000 generations) of selection for larger
  size; the anaerobic lines became macroscopic, about 2 x 10^4 times larger and about 10^4-fold tougher; all five
  anaerobic lines did so, while oxygen-competing lines stayed about six-fold larger; cells elongated and
  branches entangled [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC10425966 and
  https://sciencedaily.com/releases/2023/05/230510120531.htm; not opened]. A 2025 follow-up reported diploid
  snowflakes becoming tetraploid under such selection [snippet: same search].
- **What it does NOT show.** It does not show cell types made from nothing, nor a body plan; the units stay
  uniform (apart from a small dying fraction).

---

## 4. Modes of reproduction and inheritance

### 4.1 Sex: costs and measured benefits

- **Cost.** The Wikipedia pages say sexual reproduction carries a 50% cost because an asexual lineage passes on
  all of its genes to every offspring; the core assumption is that asexual populations grow faster each
  generation as every young can bear young [read: https://en.wikipedia.org/wiki/Sexual_reproduction; first
  100,000 of 122,235 characters]. The "two-fold" arithmetic assumes males give no more than sperm; I give that
  as [memory] (the page frames it more loosely).
- **Proposed benefits on that page**: more diversity and fewer harmful mutations, faster adaptation (Red
  Queen), coping with competition (tangled bank), DNA repair; their relative weight depends on population size;
  the benefit of meiosis is "apparently still unsettled"; fungal researchers (Wallen and Perlin) conclude DNA
  repair is most plausible [read: same page].
- **Muller's ratchet.** Without recombination the least-mutated class, once lost to drift, cannot be recovered,
  so harmful mutations accumulate, faster in small populations; this can feed into "mutational meltdown".
  Experiments on RNA viruses, bacteria and eukaryotes are cited (Chao 1990; Andersson and Hughes 1996; Zeyl et al.
  2001) but the page gives no numbers [read: https://en.wikipedia.org/wiki/Muller%27s_ratchet]. Chao's phage:
  20 lineages, 40 growth cycles with single-particle transfers, mean fitness fell to 78% of the parent;
  a commentary adds that drift could explain the fall [snippet: search summary of Maynard Smith and Nee, Nature
  1990, https://doi.org/10.1038/348454A0]. Exceptions: bdelloid rotifers, apparently asexual for about 40 million
  years but with many foreign genes; the Amazon molly, about 500,000 generations, with hybrid-origin
  heterozygosity [read: same Muller page]. Mitochondria and the Y chromosome show shrinkage, but DNA repair
  loss may explain it [read: same page].
- **Red Queen.** Morran et al. 2011: more than 70 evolution experiments with *C. elegans* by selfing, outcrossing
  or mixed; selfing lines were driven extinct quickly by the bacterial parasite while outcrossing lines kept up;
  the page gives no counts. Snail (*Potamopyrgus*) mixed populations: common clones became more vulnerable to
  parasites over time [read: https://en.wikipedia.org/wiki/Red_Queen_hypothesis; first 100,000 of 119,700].
  Against: a gecko and its relatives had *more* mites in the sexual form; Otto and Nuismer 2004 found species
  interactions usually select against sex; a plant review found no example matching the assumptions; in yeast
  outcrossing happens about once per 50,000 divisions, which sits badly with variation as the main benefit
  [read: same page]. Wild *C. elegans* outcross about 1% of the time [read: same page].
- **Yeast test of speed.** McDonald, Rice and Desai 2016 (Nature 531:233): sexual yeast populations adapted
  faster than asexual controls and sex changed which mutations fixed, in line with sex easing clonal
  interference; the commentary notes the yeast were haploid and the transfer to complex organisms is unclear
  [snippet: https://pubmed.ncbi.nlm.nih.gov/26909573 and the nature.com/nature17143 link; not opened].
- **Not-sex alternatives that exist.** Six lizard families and one snake family have unisexual clones; aphids
  give birth from unfertilised eggs and arthropod species often go back to sex when conditions worsen; the
  Amazon molly needs sperm from another species to start eggs (gynogenesis) [read: Sexual reproduction page].
- **Hermaphrodites.** Barnacles hold both sexes; some fish are simultaneous or sequential hermaphrodites, at least
  one self-fertilising; most flowering plants can self or cross [read: same page].
- **What this does NOT show.** No page gives a measured fitness cost of males in a natural population. The
  evidence for the benefit is split between several non-exclusive explanations and none is shown to be general.

### 4.2 Few costly young or many cheap ones

- **r and K.** r-selection: high growth, many offspring, low care (dandelion); K-selection: fewer, more cared-for
  offspring near carrying capacity (bald eagle). The page gives no trade-off numbers and records criticism:
  Stearns (1977; 1992 concluded it no longer serves a purpose), Parry 1981, a fly test where r-type traits
  rose under K-selection (Templeton and Johnson 1982), Reznick et al. 2002 arguing age-specific mortality is the
  better driver; the field moved to age-structured models; references fell from an average of 42 per year
  (1977 to 1982) to 16 (1984 to 1989); trees, sea turtles and humans mix the two [read:
  https://en.wikipedia.org/wiki/R/K_selection_theory].
- **Life history trade-offs.** Energy is limited, so growth, reproduction and survival compete; offspring size
  trades against offspring number; higher predation risk tends to lower investment in breeding; physical and
  historical constraints limit options (amniotic eggs cannot develop in water, so fully aquatic amniotes lay on
  land or bear live young); critics challenge several claims (menopause, mating versus parenting trade-off,
  body size and longevity) [read: https://en.wikipedia.org/wiki/Life_history_theory]. The page does not cover
  Smith-Fretwell, bet hedging or guppies [read: same page].
- **Guppies (Reznick and Endler).** High-predation guppies moved to predator-free streams evolved low-predation
  life history in as few as 4 years; male and female maturity later and larger by 4 years in one population,
  female traits later by 7.5 years; assays at 4, 7, 13 years; high-predation fish mature younger, breed more
  often and have more offspring per litter; later work found a lag tied to density and ecology [snippet:
  https://www.zoology.ubc.ca/edg/pdfs/Reznick2019.pdf and
  https://faculty.ucr.edu/~gupy/Reznick%20edit/Publications/Science1997.pdf, not opened]. What it does NOT
  show: the size of the trade-off per brood; I found no table with numbers.
- **Egg versus live birth.** Live birth arose at least 141 times among vertebrates by one source, 102 to 115
  within lizards and snakes (22 in fish, 8 in amphibians in one review); counts differ by method; in iguanian
  lizards, 20 independent lineages, 13 multi-species groups predating glacial advances (8 to 66 million years
  ago); a 2021 study correlates stable, long cold climates with transitions [snippet:
  https://commons.trincoll.edu/blackbur/?p=478, https://link.springer.com/article/10.1038/s41559-021-01555-4;
  not opened]. This is the nearest case in this reading of a body-and-life-history trait that arose over and
  over in related lineages.

### 4.3 Horizontal gene transfer

- Movement of genes other than parent to offspring: transformation, transduction (viruses), conjugation
  (plasmids), gene-transfer agents, transposons [read: https://en.wikipedia.org/wiki/Horizontal_gene_transfer; first
  100,000 of 248,049 characters]. Natural transformation in at least 67 prokaryotic species; *Bacillus* competence
  needs about 40 genes; acquired genes cluster in about 1% of a bacterial chromosome ("hotspots"), which the page
  says limits disruption [read: same page].
- Eukaryotes: organelle genes moved to the nucleus; bdelloid rotifers about 8% bacterial-origin genes (highest in
  animals); pea aphids carry a fungal gene for carotenoid (torulene) synthesis, the only carotenoid known made by
  an animal [read: same page]. Retracted or challenged: a tardigrade 17.5% claim was contamination; a claim of
  about 100 human HGT genes is challenged; sea slug algal genes were later considered an artefact [read: same
  page].
- Limit: far more frequent in prokaryotes than eukaryotes; a last universal common ancestor can still be
  identified, so transfer between lineages was relatively limited [read: same page].

### 4.4 Epigenetic inheritance: how far established

- Plants: strongest. Maize *b1* paramutation, no reversion "in over 50 years"; rice drought tolerance for 11
  generations; wild radish induced defences in the next generation [read:
  https://en.wikipedia.org/wiki/Transgenerational_epigenetic_inheritance; first 100,000 of 221,910 characters].
- *C. elegans*: starvation effects inherited by small RNAs; transient, typically 3 to 10 generations; resetting
  mechanisms actively counter inheritance [read: same page].
- Mammals: weak and disputed; Dutch famine effects "up to two generations" are called fetal programming, a
  different claim from germline inheritance; verification in mammals "remains highly controversial";
  reprogramming erases most marks; a critical review says human observational studies cannot establish it
  because of small samples and confounding [read: same page]. The page says epigenetic changes arise far more often
  than DNA mutations (about 10^-7 per generation for a 100-base gene on its figure) and that wild-population
  evidence is "in its infancy"; the page carries a banner asking for an expert's attention [read: same page].
- **What it does NOT show.** Stable confirmed inheritance in humans beyond about two generations, or that the
  effects are adaptive.

---

## 5. Closing three lists

### (a) General principles by which bodies get new parts without a parts list

Each is stated as found in the pages above, with where.

1. **A part is a pattern of where a gene set is switched on, not a thing named in the genome.**
   Gradients (2.1), self-organising Turing patterns (2.2), clocks and Hox identity (2.3) make the layout; a
   change to a switch (stickleback *Pitx1*, snake ZRS, 1.2) changes a whole structure.
2. **Repeats come from one rule with a tunable parameter.** Somite number runs from about 10 (frog) to more than 300
   (snake) through clock frequency and duration (2.3); digit number tracks Hox dose in a Turing pattern (2.2);
   gill arches, feathers and hair follicles are repeated units.
3. **A new part starts as an old one used somewhere else.** Jaw from gill arch (3.3); ear bones from jaw bones
   (3.3); teeth from skin denticles (3.3, outside-in view); electroreceptors from lateral-line organs (3.6);
   electric organs from muscle or nerve at least eight times (3.6); feathers from follicle machinery that
   alligator scales also hold (3.4); ribs turned sideways in a turtle (3.5); digits and fin rays sharing cell
   histories (3.2).
4. **Copies free one copy to change.** Opsin duplications (3.1), Hox clusters from two whole-genome doublings
   (note 48), the page's account of retained regulatory genes after doubling (1.4), sister cell types from
   duplicated genes (2.4).
5. **Parts are discovered repeatedly, so they are reachable.** Eyespots 40 to 65 times, camera or complex eyes
   several times (3.1); live birth over 100 times in reptiles (4.2); electric organs eight times;
   heat sense at least two or three times (3.6). The "how many times" depends on definition and counts differ.
6. **The same shared toolkit recurs across lineages** (Pax6, opsins, crystallins, Hox, 3.1), so a new
   independent part is often built from old machinery.
7. **Existing circuits absorb a new input when the input is a simple change of an old receptor** (the mouse with
   a human cone pigment, 3.6; fly receptor and neural pruning, note 48), though the case is single and
   engineered.
8. **Selection on a simple, single pressure gave a multi-cell unit with a life history within 60 transfers**
   (3.7), and macroscopic clusters in 600 (3.7).
9. **A new part may be used first for something else** (feathers before flight, 3.4; the turtle shell perhaps for
   digging, 3.5; jaws perhaps for breathing, 3.3). The order in each case is disputed.

### (b) What in a genome's organisation makes that possible

1. Protein recipes separate from switches; switches are short, modular, can be moved, sit far from their gene
   and can be duplicated as backups (1.2).
2. The same recipe used in many places and times (pleiotropy), with the measured limit that for many complex
   traits overlap is modest (1.3).
3. Networks of regulators whose wiring changes by gained or lost links or changed binding strength (1.1).
4. Duplication as a regular, measured event (about 10^-7 per gene per generation in one direct estimate), with
   the copy free to diverge and regulatory genes preferentially retained after whole-genome doubling (1.4).
5. Recombination between two copies per individual (diploid), with linked genes travelling together and
   misaligned crossing over the main source of duplicates (1.4).
6. Mutation rates per letter that are small (about 10^-8) but with very fast repeat-length change, which
   gives variation in the number of repeated units (1.5).
7. Maps from genotype to form that are many-to-one, so that connected sets of genotypes have the same form and a
   change can leave the form alone or move it by a step (2.5; RNA only).
8. A developmental process that turns one parameter into a coordinated body change (2.2, 2.3).
9. Outside the genome: inheritance via small RNA or marks in plants and worms for a few generations (4.4),
   and gene transfer in microbes (4.3).

### (c) Open disputes

1. Whether eyes arose once or many times (definition-dependent), and whether Pax6 is a "master" gene (3.1).
2. The units and the step count in the 364,000 estimate (3.1); whether geometry alone is a fair measure.
3. Whether teeth came from skin denticles (outside-in) or throat denticles (inside-out) (3.3); the first
   advantage of jaws (3.3).
4. Whether Tiktaalik-grade animals were tetrapod ancestors or relatives, and what the Polish trackways are (3.2);
   whether fin rays and digits are homologous (Nakamura says not as structures, 3.2).
5. Whether the Turing network is the main digit mechanism, and which molecules fill it (2.2); whether graded
   morphogens as in the French-flag model hold up against the seven stated difficulties (2.1).
6. Which advantage of sex is general (Red Queen, mutation load, speed, DNA repair), and whether Red Queen
   effects usually favour sex (4.1).
7. r and K: whether the scheme is useful at all (4.2).
8. How far epigenetic inheritance reaches in mammals (4.4).
9. Whether the first use of a new part (feather, shell, jaw) is the one it is known for (3.3 to 3.5).
10. Whether the snowflake result counts as an origin, given the multicellular ancestry of yeast (3.7).

---

## Could not open or read (and what I used instead)

- **Nilsson and Pelger 1994** itself: used Wikipedia and search summaries; the step count and the generation
  versus year units rest on secondary pages.
- **Wagner 2008** (PMC2562401): browser-check page; used the search summary. Wagner and Altenberg 1996 is in note 48.
- **Jacobs et al. 2007** full text: press and search summaries only.
- **Raspopovic 2014, Sheth 2012, Kvon 2016, Arendt 2008, Reznick papers, Andersson and Hughes 1996,
  McDonald 2016, Bozdag 2023**: search summaries only.
- **Teeth origin papers** (eLife 60985 and the Cambridge release): search summaries only.
- **Wolpert's own papers and Turing 1952**: not opened; the pages are Wikipedia.
- **Large Wikipedia pages** where the fetcher read only the first 100,000 characters (Eye, Tiktaalik, Tetrapods,
  Fish, Feathers, Turtle, Magnetoreception, Electroreception, Pleiotropy, Enhancer, HGT, Epigenetic inheritance,
  Opsin, Gene duplication, Sexual reproduction, Red Queen): later sections not read.
- **Not read at all:** the Hox/Drosophila homeotic mutants beyond note 48; teeth shape models beyond the
  Turing page; whole-genome duplication dates beyond the gene duplication page; compound-eye development
  genes; sensory-neuron wiring for a new sense beyond note 48.
- **Unverified recalled points, marked [memory]**: diploidy masking harmful alleles; the "two-fold" arithmetic
  assumption that males give only sperm.
