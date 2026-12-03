# Research note 84: cell division and the circulation of water. Part A: what decides when a cell divides, how the contents are shared, what division costs, the mechanics, where the genome goes, how models implement division. Part B: how sunk matter returns to the lit layer, convection and Langmuir cells, cycling times, what a cell experiences of turbulence, how models represent mixing

**What was asked, and what was read.** Part A, six questions: (A1) what decides when a cell divides (sizer, adder, timer); (A2) how the contents are shared between the halves, including asymmetric division; (A3) what division costs in energy and material; (A4) the mechanics of splitting and parting; (A5) where the genome goes; (A6) how models and artificial-life simulations implement division of a cell with material contents. Part B, five questions: (B1) how sunk matter returns to the lit layer, with rates and vertical diffusivity by depth; (B2) convection and Langmuir cells; (B3) how long water and nutrient atoms take to cycle between deep and surface water; (B4) turbulence at the scale of a cell, and sinking against swimming against mixing by size; (B5) how plankton and artificial-life models represent circulation, and the cost. The note reports what sources say. It designs and recommends nothing. Note 70 (modes of reproduction), note 76 (how cells hold together), note 79 (energy and the chemistry of living) and note 81 are cited by number and not repeated. Note 80 (light in water) is the model for the form. Today is 3 Dec 2026. Anything marked "reader's inference" is my own arithmetic or reasoning from a quoted source, not a statement of the source.

**Tags.** `[full]` = full text of a paper or page as far as stated. `[page]` = a page opened through the fetch tool, which returns an extract made by a small model, not the raw page; where it said the page was longer than it read, the characters read are given. `[abstract]` = abstract page only. `[snippet]` = a search-result summary, not the source text. `[recalled]` = recalled, not read. Grades: Established (several independent sources), Demonstrated (named study), Reported (one source, not checked), Argued (reasoned, not measured), Not shown, Not found.

**How much of this note rests on extracts and summaries: all of it.** There is no `[full]` source. About 29 sources were opened as pages (extracts written by a small model; for 12 of the papers the extract covered only the first 100,000 characters of a longer text), 2 of them as abstract pages only. About 25 further claims rest on search summaries written by a tool. Part B is much thinner than Part A: the main reviews on lake and ocean mixing, on Langmuir circulation and on plankton in turbulence came back as binary PDFs, redirects or refusals (see below), so most of Part B rests on 6 pages and on search summaries. Where an extract said a number was only in a figure or supplement, that is repeated and the number is marked Not found. Several numbers were computed by the extraction tool, not read from the page; they are named where they occur.

**Access problems.** No PDF was converted or opened by any local program. Two PDFs came back from the fetch tool as binary (Boehrer and Schultze 2008, "Stratification of lakes", Reviews of Geophysics; Durham and Stocker 2012, thin phytoplankton layers); the tool saved its own copies and I did nothing with them. PubMed Central showed a browser-verification page ("Checking your browser") on some requests: PMC4556127 and PMC3059434 (guessed IDs, wrong papers anyway), PMC8048862 (lake and ocean turbulence review), PMC12837670 (phytoplankton sinking rates review), PMC12933148 (phosphorus recycling), and PMC8691524 (Chlamydomonas size control, three tries). I did not work round it; several PMC pages opened on a second try without any change by me. Europe PMC text service returned HTTP 500 for PMC3208402, PMC4323405 and PMC3350643. Cookie-redirect pages were not followed: Nature (Ledwell, Watson and Law 1993, article 364701a0; Weiss et al. 1991 on Lake Baikal, article 349665a0) and Springer (Aquatic Sciences 2021, s00027-021-00785-9). HTTP 403: the Southampton eprint of the 2021 lake-turbulence review, the Thorpe 2004 Langmuir review (ifremer host), bioRxiv Heldt et al. (Chlamydomonas sizer). HTTP 429 (Retry-After 3600): the Peters and Marrase 2000 PDF and the Visser 1997 abstract page (int-res.com). None was retried after the block.

---

# PART A. CELL DIVISION

## A1. What decides when a cell divides

### A1.1 The three models and their signatures

- **Definitions by slope.** In a plot of size added between birth and division against size at birth: a sizer has slope -1 (division at a fixed size), an adder slope 0 (a fixed amount added), a timer a positive slope (growth for a fixed time, so larger cells add more). Perfect sizing is a slope of -1 and a timer is 0 in the yeast review's own convention, which plots the G1 duration (not the added size) against birth size. `[page]` (Sauls et al. 2016, PMC5660915; Turner et al. 2012, PMC3350643, first 100,000 of 161,491 characters). The two conventions differ; the note gives each number in the convention of its source. Grade: Established (definitions).
- **What was measured to tell them apart.** In bacteria, birth size and generation time of single cells are negatively correlated, which excludes a timer; division size is strongly and positively correlated with birth size, which excludes a perfect sizer. `[page]` (Taheri-Araghi et al. 2015, PMC4323405: "hundreds of thousands" of cells; the text gives no fitted slope, and the figures and supplement were not in the extract). A search summary of a second paper reads the same correlations as falsifying both timer and sizer. `[snippet]` (Campos et al. 2014). Grade: Demonstrated.

### A1.2 Bacteria: the adder

- **Added size.** In E. coli and B. subtilis the extract gives only relations, not absolute values: the mean added size equals the mean birth size, which is half the mean division size (mean added = mean birth = mean division / 2). Size was length of the rod; width was roughly constant between birth and division. Seven MOPS conditions at 37 C with generation times 17.1 to 51.4 min (E. coli) and four conditions 16.9 to 38.9 min (B. subtilis). Standard deviations of growth rate and newborn size about 15% and 14% of their means. `[page]` (PMC4323405). Grade: Demonstrated.
- **Slopes of added size against birth size** (0 is an adder, -1 a sizer): E. coli -0.01 +/- 0.012 (84,699 cells), 0.0147 and 0.0189 in two other datasets; B. subtilis 0.06 +/- 0.021 (24,758 cells); C. crescentus 0.25 +/- 0.06 for area, about 0.002 for length; M. smegmatis 0.19 +/- 0.065 (520 cells); P. aeruginosa 0.03 +/- 0.023 (117 cells); S. pombe -0.76 and -0.67 +/- 0.053 (347,926 cells, length); S. cerevisiae mother 0.06 +/- 0.08 and daughter -0.47 +/- 0.08 (50 to 200 cells, volume). `[page]` (PMC5660915, Table 1). Grade: Established for the bacterial values near 0 (five independent datasets).
- **Variation.** The coefficient of variation of division size is about 10% (cited from earlier work in the extract) against 40 to 60% for generation time; added size is the most variable of the size parameters. `[page]` (PMC4323405). The model predicts a mother-daughter correlation of generation time of -1/4, which the paper says the data confirm (Fig. S4, not in the extract). Reader's inference: a size-controlled population has a narrower distribution of size than of time, as the classical sizer argument noted. Grade: Reported.
- **A deviation.** In slow growth (generation time 112 min, E. coli NCM3722) the slope of added size against birth size at division was -0.31, nearer the adder (0) than the sizer (-1), but significantly different from the adder (p = 1.4 x 10 to the minus 6). `[page]` (Si et al. 2019, PMC6548602, first 100,000 of 125,531 characters). Grade: Demonstrated.

### A1.3 What a bacterial cell measures

- **A threshold on division proteins.** The model in Si et al.: division occurs when a fixed number of division-protein molecules (2N*) has accumulated; production is proportional to volume growth ("balanced biosynthesis"); each daughter inherits half the threshold. Measured as total FtsZ-mVenus fluorescence per cell: the fluorescence added per cycle and the production rate per unit volume were constant across birth sizes; maximum Z-ring intensity was constant. Inducing FtsZ made size at division oscillate and broke the adder; inducing DnaA made size at initiation oscillate but left division size and the adder unchanged. `[page]` (PMC6548602). Grade: Demonstrated (one group, two species).
- **An absolute count.** A model fit to E. coli gave a threshold of N* = 286 FtsZ molecules (an alternative with a fixed threshold used 251), a mean added size per origin of 0.6 micrometres (CV 0.1) between initiations, and a mean constriction duration of 18.3 min (CV 0.2). The model predicts FtsZ limits constriction in 68% of wild-type divisions, which the authors call probably an overestimate ("at least half"). FtsN and FtsA were not limiting at native levels. `[page]` (bioRxiv 2024.03.01.582948, first 100,000 of 142,572 characters; M9 glucose with casamino acids at 28 C). The numbers are model-fit values, not direct counts. Grade: Reported.
- **Initiation has its own adder.** Cell size per origin at initiation 0.30 cubic micrometres in the reference condition, CV 8%; initiation follows an independent adder per origin; division and initiation are controlled independently at the level of gene expression. `[page]` (PMC6548602). Grade: Demonstrated. The cell-cycle intervals are in A5.
- **Not found:** a measured absolute FtsZ copy number per cell in an extract; a search summary gave 683 +/- 439 molecules per polymer assembly (n = 2,039 peaks), which is a cluster, not a cell. `[snippet]`.

### A1.4 Yeast

- **Fission yeast (S. pombe).** Size variation at division, coefficient of variation about 0.06; cells average more than 10 micrometres long just before division; a membrane gradient of the protein Pom1 decays with a length scale of about 1.5 micrometres. After release from an arrest, abnormally large cells completed cycles in about 60% of normal time. `[page]` (PMC3350643). The review treats sizers and timers and does not discuss adders. Slope of added length against birth length -0.67 to -0.76 (A1.2). Grade: Reported (review), Demonstrated for the slope.
- **Budding yeast (S. cerevisiae).** Coefficient of variation of size at budding about 0.17; the slope of G1 duration against birth size is about -0.7 in wild type and about -0.3 with WHI5 deleted. Haploid daughters can be under 20% of the mother's size under nutrient limitation. Diploids are about twice the size of haploids; size scales linearly with ploidy over a six-fold range. `[page]` (PMC3350643). Grade: Reported.
- **Whi5 dilution.** Whi5 is made mostly in S/G2/M (89% of the total in one experiment; synthesis 6.6-fold higher than in G1), its synthesis rate follows gene copy number and not cell size, and its half-life is over 6 hours; so a larger cell has a lower concentration. Whi5 concentration is 1.49 +/- 0.03-fold higher in daughters than in mothers at the start of G1. Nuclear exit of Whi5 is about 9 min before cytokinesis. A pulse experiment split cells at 295 femtolitres. `[page]` (Schmoller et al. 2015, PMC4600446). Search summaries add that later papers (2020) dispute the linear-accumulation form of this model. `[snippet]`. Grade: Demonstrated for the numbers; the interpretation is disputed.

### A1.5 Algae

- **Chlamydomonas (multiple fission).** Cells pass a "commitment" point in mid-G1 at a minimum size roughly twice the average birth size, then stay in G1 a further 5 to 8 hours; a second ("mitotic") sizer sets the number of divisions n from mother size so that daughter sizes fall in a narrow range; about 40% of daughters fell outside the 2-fold range a perfect multiple-fission sizer would give; the kinase CDKA1 and the Rb/E2F/Dp1 pathway are named regulators; one preprint proposes a single light-responsive size-dependent switch. `[snippet]` (search summaries of Liu et al. 2023, Cross, Heldt et al., Umen; the PMC page for the Cross paper and the bioRxiv page for Heldt et al. could not be opened). Grade: Reported (search summaries only). Numbers of divisions per mother and volumes: Not found.
- **Diatoms.** Division inside a rigid silica shell gives one daughter the size of the parent and one slightly smaller, so the mean size of a clone falls; at a critically small size cells turn to sexual reproduction and an auxospore restores the large size; the threshold is taxon-specific; one species was reported at 1.9 micrometres diameter. `[snippet]` (several search results, including diatoms.org). Grade: Reported. One universal minimum size: Not found; the rule does not hold for all taxa (Jewson, as summarised).

### A1.6 Animal cells

- **Mammalian cells (Cadart et al. 2018).** Direct single-cell volume tracking: five of six cultured lines (HT29, HeLa, MDCK, RPE1, L1210) and primary human fibroblasts behaved as adders or near-adders; Raji cells were an exception (added volume rose with birth volume). In the convention of that paper the slope of volume at mitosis against volume at birth was 0.7 to 1.2 across datasets (reader's inference: an adder gives slope 1 in that plot). Size control used two levers: G1 duration fell with birth volume in control cells (HeLa slope -4 +/- 0.1 per unit of log volume, R squared 0.888) and growth rate was higher in smaller cells (instantaneous growth speed against volume: slope 0.119 +/- 0.008 for the smallest 20% of cells, 0.05 +/- 0.01 for the largest 20%). Mean G1 7.0 h with a minimum of about 4 h; coefficient of variation of G1 18% (HeLa) to 53% (HT29); S-G2 17 to 18%; mean volume ratio mitosis/birth 1.5 to 1.6 (fibroblasts) and 1.8 (HeLa); cycle 16.2 h (HeLa in dish), 24.9 h (HeLa in channels), 19.5 h (MDCK). `[page]` (PMC6095894, first 100,000 of 138,329 characters). Growth was described as approximately exponential. A roscovitine-treated line (larger cells) lost the G1 dependence (slope 0 +/- 0.2). Grade: Demonstrated.
- **One number with its range:** slope of added size on birth size about 0 (adder) in E. coli, B. subtilis, P. aeruginosa and most mammalian lines; -0.3 to -0.76 (nearer a sizer) in fission yeast, budding-yeast daughters and slow-growing E. coli; 0.19 to 0.25 in M. smegmatis and C. crescentus area; coefficient of variation of size at division 0.06 (fission yeast) to about 0.10 (E. coli) to 0.17 (budding yeast). Which quantity the cell measures: a count of division protein (bacteria, a model with a measured fluorescence), a diluted inhibitor (budding yeast, disputed), a gradient (fission yeast), a size-dependent switch (Chlamydomonas, proposed).

---

## A2. How the contents are shared

### A2.1 Binomial partitioning

- **The law.** If each of N molecules goes independently to either daughter with probability 1/2, the normalised variance added at each division is 1/N (the paper's Q = A/<x>, with A = 1 for binomial). Partitioning error is A < 1 for molecules paired or actively segregated and A > 1 for molecules in clusters. `[page]` (Huh and Paulsson 2011, PMC3208402; the paper reports no new measurements, only theory and simulation). Grade: Established (theory).
- **Numbers.** The paper gives no worked daughter CV; the tool derived CV = 1/sqrt(N) (N = 25: 0.20; N = 5: 0.45). Reader's inference: the same rule gives about 0.10 for 100 molecules and 0.03 for 1,000. Simulation examples in the text: 13 proteins per vesicle (clustered), bursts of average size 4.4, 5 transcription factors and 25 mRNAs per newborn cell. Organelles named as partitioned at division (endosomes, lysosomes, carboxysomes, mitochondria, Golgi vesicles, chloroplasts) have no numbers in the paper. Grade: Argued (model).
- **Measured partitioning of ribosomes, organelles and protein in a named organism:** Not found as numbers in any extract.

### A2.2 Equality of volume, and damage

- **Volume.** E. coli: new-pole progeny were 0.9% (+/- 0.1%) longer than old-pole progeny at division (7,953 sister pairs). `[page]` (Stewart et al. 2005, PMC546039; 94 microcolonies, 35,049 cells, up to nine generations, doubling time 28.2 +/- 0.1 min). Division position variability under 5% and division ratio standard deviation 0.03 in the E. coli model. `[page]` (PMC6548602; bioRxiv 2024). Budding yeast: daughters under 20% of the mother under nutrient limitation (A1.4). Grade: Demonstrated.
- **Old pole against new pole in E. coli.** Old-pole progeny grew 2.2% (+/- 0.1%) slower than their new-pole sisters and made 3.1% (+/- 0.3%) less biomass from the fifth generation on; 16 cells stopped growing and never resumed (about 4.6 x 10 to the minus 4, a rate the authors compare with a persister frequency about 400 times lower). `[page]` (PMC546039). In another dataset the old-minus-new growth difference was -3.95 +/- 0.5% (MG1655, 5,860 cells), old-pole cells grew slower in 90.5% of pairs, and about 47.7% of newborn cells had at least one inclusion body of the heat-shock protein IbpA; the abstract attributes more than 30% of the loss of reproductive ability of old-pole cells to aggregate inheritance. `[page]` (Lindner et al. 2008, PMC2268587). Grade: Demonstrated (two groups).
- **A contrary report.** In a microfluidic run of 24 generations old-pole daughters still had significantly longer doubling times (chi-square 11.2, p < 0.001) but no progressive accumulation of aggregates and no asymmetric aggregate inheritance was detected (n = 10 pairs; the authors say the aggregates may be too small for the method). Another study cited in a search summary found no progressive growth decline after generation 10 over 200 generations; a reanalysis argued for an asymptotic state. `[page]` (Lapinska et al. 2019, PMC6792439, first 100,000 of 124,145 characters); `[snippet]` (Wang et al., Rang et al., as summarised). Grade: Not shown (the cause is open); Established (a small old-pole growth deficit, 2 to 4%).

### A2.3 What asymmetric division is for

- **Ageing.** The authors of the E. coli studies propose that passing damage to one lineage lets the other lineage stay rejuvenated and sustains the population; a second view is that asymmetric partitioning of essential components, such as ribosomes localised at the poles, gives new-pole daughters a growth advantage. `[page]` (PMC6792439; PMC2268587). Grade: Argued.
- **Budding and fission yeast.** Budding yeast divide asymmetrically with ageing of the mother; fission yeast have no clear morphological asymmetry but partition damage. `[page]` (PMC6792439, as cited from other work). Grade: Reported.
- **Other asymmetric divisions.** Caulobacter divides into a stalked and a swarmer cell, the older daughter with a longer doubling time `[page]` (PMC6792439). Stem-cell asymmetric division and the size-restoring auxospore of diatoms (A1.5): no extract opened covers stem cells. Grade: Not found for stem cells.
- **One number with its range:** difference in size between sister cells at division 0.9% (E. coli) to over 80% (budding-yeast daughter against mother, under 20% of the mother's size); old-pole growth deficit 2.2 to 3.95%; partitioning noise of a molecule present in N copies 1/sqrt(N).

---

## A3. What division costs in energy and material

- **The whole cell.** Lynch and Marinov: the energy to build one cell is 26.92 V to the 0.97 x 10 to the 9 ATP (V in cubic micrometres; about 2.7 x 10 to the 10 ATP at 1 cubic micrometre); basal maintenance is 0.39 V to the 0.88 x 10 to the 9 ATP per hour; growth exceeds maintenance when the generation time is below about 69 V to the 0.09 hours; bacterial lifetime costs of 10 to the 10 to 10 to the 11 ATP; minimum bacterial division time about 0.7 h at 20 C. `[page]` (PMC4697398, whole extract; the supplement was not in it). Grade: Reported (one model, fitted to literature).
- **A division step on its own.** The same paper does not give a separate division cost, nor costs for membrane, cell wall or ribosomes; it gives DNA replication at about 101 ATP per nucleotide of a bacterial gene (and 263 for a haploid, 526 for a diploid eukaryote), about 50 ATP per nucleotide for synthesis, and about 4 x 10 to the minus 9 x gene length as the share of the budget of a 1 cubic micrometre cell. `[page]` (PMC4697398). Reader's inference: for a genome of 4.6 million nucleotides this gives about 4.6 x 10 to the 8 ATP, against 2.7 x 10 to the 10 for the cell, about 1.7%; this uses the page's per-nucleotide figure and the cell figure at 1 cubic micrometre (a cell with that genome is larger, so the share is smaller). Grade: Argued.
- **The septum, new wall and membrane.** A search for the share of the cell budget spent on membrane or wall found none. `[snippet]`. Share of cell mass or surface added at the septum: Not found. The surface area of a cell goes from one to two cells' worth over the cycle by growth, with division adding two new poles; no extract opened gave the area or protein share of the new poles. Grade: Not found.
- **The machinery.** FtsZ is rate-limiting; the model threshold is 286 molecules (A1.3). Light-harvesting and other protein shares are in note 80. The division machinery as a share of the proteome: Not found. A search summary reports that the amount of FtsZ per cell is roughly constant regardless of cell size and inversely dependent on growth rate (an old study). `[snippet]`.
- **Material lost.** In a protocell model with a fixed lipid threshold, two daughters each get half the lipid, each daughter's volume is (1/2) to the 3/2, 0.354 of the parent, and two daughters hold 70.7% of the parent's volume, so about 29% of internal material is lost if concentrations stay the same. `[page]` (Villani et al. 2014 model, PMC4284470; the figures were stated by the extract). This is a feature of a model with a thin-shell volume law and is not a measurement. Grade: Argued.
- **One number with its range:** energy to build a 1 cubic micrometre cell 2.7 x 10 to the 10 ATP; DNA replication about 1.7% of it for a bacterial genome (reader's inference, upper bound); cost of the division machinery: Not found.

---

## A4. The mechanics: how a cell splits, and how daughters part

### A4.1 Timing of splitting

- **Delay from ring to constriction.** In E. coli constriction starts about a quarter of the cell cycle after a persistent Z-ring forms, across growth conditions. `[page]` (bioRxiv 2024; the same figure appears in several search summaries `[snippet]`). Constriction duration, as a model parameter: 18.3 min (CV 0.2); the onset threshold measured from the start of DNA replication: 75.6 min. `[page]` (bioRxiv 2024). Reader's inference: with a generation time near 60 min 18.3 min is about 30% of the cycle; the paper does not give the share and its conditions are slower (28 C). Grade: Reported.
- **Septum speed.** Septum constriction speed in nm per minute: Not found in any extract. Search summaries say FtsZ treadmilling sets the rate of septal wall synthesis; the Z-ring keeps its width until late and then collapses fast. `[snippet]`. Grade: Reported.
- **Budding yeast.** Nuclear exit of Whi5 about 9 min before cytokinesis; the start point about 12 min before full exit. `[page]` (PMC4600446). Other cytokinesis durations: Not found.

### A4.2 What lets daughters part, and what holds them

- **Amidases.** E. coli has three cell-wall amidases (AmiA, AmiB, AmiC) that split septal peptidoglycan; EnvC activates AmiA and AmiB, NlpD activates AmiC; mutants lacking all three grow in long chains. `[snippet]` (several PMC titles and summaries; the pages were not opened). Time taken to separate: Not found. Grade: Reported.
- **Filaments and chains.** Cyanobacterial filaments fragment, and chaining in bacteria is a failure of separation; the extracts opened give no numbers for filament breakage. Whether daughters part is therefore set by wall enzymes in the sources found; adhesion between cells is in note 76. Grade: Not found for numbers.

### A4.3 Position of the split

- **Where the ring forms.** Position variability under 5% of cell length; two negative regulators (the Min system and nucleoid occlusion) keep the ring from poles and from the chromosome; when Min is absent cells make anucleate minicells at the poles; loss of both is lethal in rich medium and tolerated in poor medium. `[page]` (PMC6548602 for the 5%); `[abstract]` (Jaffe et al. 1988, PMC211254: only the abstract opened); `[snippet]` for the lethality. Grade: Reported.

---

## A5. Where the genome goes

### A5.1 Copies per cell

- **Cyanobacteria.** Synechococcus elongatus PCC 7942 had about 2 to 4 chromosomes per cell in linear growth and 4 to 10 per cell at 18 h after light exposure in a lag phase; replication began 6 to 9 h after transfer, before the cell number doubled (about 18 to 24 h); replication started asynchronously among cells and among chromosomes within one cell, and the authors conclude replication is not tightly coupled to division, in contrast to E. coli and B. subtilis. `[page]` (Watanabe et al. 2015, PMC4558043; flow-cytometry figures not in the extract). Search summaries add: 3 to 6 copies per cell for S. elongatus in another study, more than 10 for Synechocystis PCC 6803, and a single chromosome for marine Prochlorococcus and most marine Synechococcus. `[snippet]`. Grade: Demonstrated for S. elongatus; Reported for the others.
- **E. coli and B. subtilis.** Overlapping rounds of replication let cells double faster than the time to copy the genome. See A5.2.

### A5.2 How copying is tied to division

- **Cooper-Helmstetter periods.** C (initiation to termination of replication) is about 40 min, roughly constant, in strain B/r over doubling times of about 20 to 60 min; D (termination to division) is at least about 20 min, reached at a doubling time near 60 min. In K12 at 55 min doubling, C was 55 min and D 45 min (C + D = 100 min). In slow growth division and initiation lie close together and can occur in either order; in fast growth all origins fire together. `[page]` (PMC6046412, whole extract). The same paper proposes that a complex between the terminus regions and the septum permits closure and the next initiation; replication still runs in ftsZ mutants, which cannot divide. Grade: Demonstrated.
- **Constant coupling in one model.** The independent-initiation-and-division model gives a normalised C + D of 0.7 with a CV of 15% and an initiation size CV of 8% to 10%. `[page]` (PMC6548602). Grade: Argued (model).

### A5.3 Cells that divide without a copy

- **Frequencies.** Wild-type E. coli in log phase: under 0.03% anucleate cells; a chromosome segregation mutant (ftsK) about 1%; a mukA mutant 0.5 to 3% of cells as normal-sized anucleate cells; Min deletion strains in cylindrical cells make many DNA-less minicells (no figure found); round-cell strains under 1 to 2% without DNA stain. `[snippet]` (search summary of several 1988 to 2002 papers; only one abstract was opened, with no numbers). Grade: Reported.
- **Polyploid segregation.** Synechocystis segregates its many chromosomes at random into daughters, which implies variable copy numbers; anucleate daughters are not discussed in the extract. `[page]` (PMC4558043, Discussion). Grade: Not shown.
- **One number with its range:** 1 copy (marine Prochlorococcus) to 2 to 10 (S. elongatus) to over 10 (Synechocystis); C about 40 to 55 min, D 20 to 45 min in E. coli; anucleate cells under 0.03% (wild type) to 3% (a mutant).

---

## A6. How models and artificial-life simulations implement division of a cell with material contents

| Model | Division rule | Contents | Source and tag |
|---|---|---|---|
| Lagrangian plankton model with super-individuals (PIBM 1.0) | Divides when cellular carbon reaches C_div, set at twice the initial carbon; death below C_div/4 | Parent splits into two equal daughters; each gets half the carbon, nitrogen and chlorophyll; the cell count of the super-individual doubles; the traits C_div, optimum temperature and chlorophyll affinity are inherited with mutation probability nu_0 times the number of cells; to keep 20,000 super-individuals the one with most nitrogen is split into two with half the cells each | `[page]` GMD 2025, first 100,000 of 186,603 characters |
| Protocell with a lipid container (Villani et al.) | Fixed lipid threshold; at threshold the cell splits into two identical daughters | Molecules split in identical proportion; a species present in one copy can end up in one daughter only; Gillespie rate constants scale as K/V | `[page]` PMC4284470, first 100,000 of 123,816 characters |
| Vesicle with area-difference elasticity (Taneja and Higgs) | Two rules: equal split when reduced volume v = 1/2; or attempted division at rate r_div accepted only if the energy change is not positive, with the volume split x drawn at random | Lipid area split unequally; the paper does not say how solutes are partitioned; division only possible for r_flip <= 0.18; bursting at v about 1.15 with about 10% of volume lost | `[page]` PMC12113545, first 100,000 of 123,445 characters |
| Metabolism and vesicle model (Macia and Sole) | Division spontaneous when the membrane passes a critical size | Not read | `[snippet]` (arXiv q-bio/0511041) |
| Rod-shaped bacterial colony models (CellModeller and others) | Division at a set or uniformly chosen length threshold; mother replaced by two equal daughters; a rule-based flag "divide" | Contents partitioning not covered in the results; random elongation rates per daughter used in some models to avoid synchronised divisions | `[snippet]` |

- **What the table shows.** In the three models opened as pages, the division rule is a threshold on one quantity (carbon, lipid, or a reduced volume), contents are halved or split in proportion, and the daughters inherit the parent's parameters, with mutation in one. Only the protocell paper states the consequence of discrete copy numbers (one copy goes to one daughter). Only the plankton model states a population-size device (a fixed count of super-individuals kept by splitting). No page opened used binomial draws for contents, so that the binomial law of A2.1 is applied by none of them as far as the extracts say. Grade: Reported (extracts).
- **Cost.** The plankton model's cost is the count of super-individuals (20,000, with runs at 5,000, 10,000 and 50,000), 1,000 passive particles and 200 random-walk steps per 10 min biological step; no run time is given. `[page]` (GMD 2025). Grade: Reported.
- **Artificial life not read.** I did not open sources for Tierra, Avida, Lenia or similar artificial-life systems; whether their division copies a genome, halves a resource, or both: Not found.
- **One number with its range:** equal halves in all three opened models (ratio 1:1); an energy-based rule allows ratios far from equal when a parameter is small (no ratio given in text); fixed super-individual counts 5,000 to 50,000.

---

# PART B. THE CIRCULATION OF WATER

## B1. How matter that has sunk returns to the lit layer

### B1.1 Rates

- **Coastal upwelling.** About 5 to 10 metres per day, citing Anderson and Prell 1993 and Bakun and Nelson 1991; the extract notes these two citations are not obviously about that rate. Five upwelling regions cover 5% of ocean area, supply about 25% of global marine fish catch and about 50% of marine productivity (Jennings 2001; Blanchette 2009 as cited). `[page]` (Wikipedia, Upwelling, first 100,000 of 274,542 characters). Equatorial upwelling rate, upwelling in m per day for lakes: Not found. Grade: Reported (one secondary page).
- **Search summary for lakes.** In Lake Baikal, deep water renewal is episodic (13 events in 13 years carried cold surface water to 1,350 m in the south basin); water age is under about 16 years everywhere (CFC tracer, Weiss et al. 1991 as cited); nutrient supply to the photic zone is regulated by vertical mixing of nutrient-rich deep water and by summer upwelling. `[snippet]`. The Nature article could not be opened. Grade: Reported (snippet).
- **Winter mixing, and wind mixing of the surface layer.** Convection from surface cooling deepens the mixed layer in winter (Kraus and Turner 1967) `[snippet]`; the depth of the mixed layer in one model is taken as the depth where the diffusivity falls below 10 to the minus 4 square metres per second `[page]` (GMD 2025). Numbers for winter mixed-layer depth by region: Not found. Wave-breaking dissipation: the extent of a wave-affected layer is about 0.6 times the significant wave height (Terray et al. 1996 as cited), and the power law of dissipation with depth is disputed (z to the minus 2/3, minus 1, minus 3/2 and minus 3.4 proposed by different authors). `[snippet]`. Grade: Argued.
- **Internal waves.** No extract or summary gave a rate for return of sunk matter by internal waves. Grade: Not found.

### B1.2 Vertical diffusivity by depth, against molecular

- **Thermocline of the open ocean.** A tracer release in the thermocline (North Atlantic Tracer Release Experiment) gave a diapycnal diffusivity of 0.11 +/- 0.02 square cm per second (about 1.1 x 10 to the minus 5 square metres per second), averaged over hundreds of kilometres and 5 months; such a low value supports only a small nitrate flux into the lit layer. `[snippet]` (Ledwell, Watson and Law 1993; the Nature page redirected to a cookie page and was not followed). A second summary gives microstructure estimates for the open-ocean thermocline of about 0.1 square cm per second, often a tenth of basin-wide tracer balances. `[snippet]` (Wuest et al.).
- **Abyssal ocean.** Tracer release over rough topography in the Brazil Basin gave about 3 x 10 to the minus 4 (Rye et al. 2012) and 4.4 +/- 1 x 10 to the minus 4 square metres per second (Ledwell 2024) at about 4 km depth, larger than dissipation-based estimates of order 10 to the minus 5 (St. Laurent et al. 2001, as cited). `[snippet]`. Grade: Reported; the tracer and dissipation values disagree (see Contradictions).
- **Lakes.** Boehrer and Schultze 2008 and the 2021 review of lake turbulence (the main numbers by depth: hypolimnion, metalimnion, benthic boundary layer) could not be opened. One Springer study found vertical diffusivity in a lake "close to molecular", with negligible turbulent flux `[snippet]`. A Wikipedia page cites heat diffusion across one vertical metre as taking "about a month" (Boehrer and Schultze 2009) `[page]`. Diffusivity by depth in lakes as numbers: Not found.
- **Molecular.** Molecular thermal diffusivity of water about 1.4 x 10 to the minus 7, and of salt about 1 x 10 to the minus 9 (1.1 per the search tool) square metres per second. `[recalled]` (the search tool gave the same values from its own knowledge, not from a source). Reader's inference: a diffusion time is L squared over K. For heat over 1 m this is 7 x 10 to the 6 s, about 83 days (about 41 days with a factor of 1/2), which is of the order of the page's "about a month". Over 100 m with K = 10 to the minus 5 it is 10 to the 9 s, about 32 years; with K = 4 x 10 to the minus 4 about 0.8 years. For a solute of diffusivity 10 to the minus 9, a metre takes about 30 years; turbulence in the thermocline at 10 to the minus 5 is about 10 thousand times faster than molecular diffusion of salt and about 70 times faster than that of heat (reader's inference, from the recalled values).
- **Surface layer.** Turbulent diffusivity in the upper mixed layer from daily k-epsilon model output; the extract gives no range. A 3D model's table gives vertical diffusion of 0.001 to 10 square metres per day (units as printed there; an inconsistent passage in the same page gives 10 to the minus 5 for Mikawa Bay). `[page]` (GMD 2025; PMC10564959, first 100,000 of 147,825 characters). Reader's inference: 0.001 to 10 square metres per day is 1.2 x 10 to the minus 8 to 1.2 x 10 to the minus 4 square metres per second.
- **One number with its range:** vertical diffusivity about 1 x 10 to the minus 5 square metres per second in the open thermocline (tracer and microstructure agree on order); 3 to 4.4 x 10 to the minus 4 over rough abyssal topography (tracer); against 1 x 10 to the minus 9 to 1.4 x 10 to the minus 7 for molecular diffusion `[recalled]`; coastal upwelling 5 to 10 m per day (one secondary page).

---

## B2. Convection and Langmuir cells

### B2.1 Convection from surface cooling or heating from below

- **Scales.** The Deardorff (convective) velocity scale w* is built from the surface buoyancy flux and the mixed-layer depth; the convective turnover time is the depth divided by w*; rotation matters when it exceeds 1/f. `[snippet]` (AMS Glossary; a Scientific Reports paper on rotating convection). The AMS summary says typical values are about 1 m per second for the atmosphere, "close to the updraft speed of convective thermals"; that value is for air, not water. Values for a cooled lake or a cooled ocean surface layer: Not found. Grade: Argued (scales); Not found (numbers for water).
- **Heating from below** (bottom heating of a lake or heating at the sea floor): Not found.

### B2.2 Langmuir circulation

- **Spacing and depth.** Spacing of surface convergence zones "of the order of 1 to 300 m"; the downward flow reaches "meters or tenths of meters" and is stopped by the pycnocline; in one measured case (Weller et al. 1985, FLIP platform) at a wind of 14 m per second the cells were spaced about 20 m, aligned 15 degrees to the right of the wind, with a maximum downward velocity of 0.18 m per second at 23 m depth, no downward velocity in or below the thermocline at 50 m. `[page]` (Wikipedia, Langmuir circulation, whole extract; Stewart, Introduction to Physical Oceanography, section 9.5, whole extract). Grade: Demonstrated (one field case); Reported (the range).
- **Speed.** Maximum vertical velocity 2 to 10 cm per second for winds of 2 to 12 m per second; the ratio of downwelling to wind speed -0.0025 to -0.0085 (Leibovich 1983 as cited by the Wikipedia page); a search summary of the review itself says downwelling jets reach "roughly one percent of the wind speed". `[page]`; `[snippet]`. Reader's inference: the 14 m per second case gives 0.18 / 14 = 1.3%, above both. The upper end of the Wikipedia range, 8.5 x 10 to the minus 3 of 12 m per second, is 10 cm per second. Grade: Reported, with a mismatch between summaries (see Contradictions).
- **Period.** Overturn time: not reported by either page. Reader's inference: a parcel going down 23 to 50 m at the peak speed of 0.18 m per second spends at least 130 to 280 s on the descent alone; at a mean vertical speed of 0.05 m per second a 50 m circuit one way is about 17 minutes (the 0.05 value is my assumption, within the 2 to 10 cm per second range). A real period was not found. Grade: Argued.
- **Mechanism and effect.** Surface heating or cooling "only slightly modifies" the circulation for winds of 3 m per second or more (Leibovich 1983, summary); Langmuir cells form in a layer above the thermocline and trap or collect floating matter in windrows; medusae aggregated at a mean spacing of 129 m in the Bering Sea; the circulation was invoked for high chlorophyll at about 100 m in Lake Tahoe. `[page]` (Wikipedia); `[snippet]`. Grade: Reported.
- **One number with its range:** cell spacing 1 to 300 m (20 m at 14 m per second wind); maximum downward speed 2 to 10 cm per second (0.18 m per second at 14 m per second wind, measured); downwelling 0.25 to 1.3% of the wind speed.

---

## B3. How long a parcel and a nutrient atom take to cycle between deep and surface water

- **Ocean overturning.** The oldest deep waters have a transit time of about 1,000 years and upwell in the North Pacific; no overturning time, transport, or upwelling velocity in numbers is on the page. `[page]` (Wikipedia, Thermohaline circulation, first 100,000 of 122,526 characters). The NOAA page on the conveyor gives no numbers. `[page]`. A summary says the oceanic mixing time is about 1,500 years. `[snippet]` (one review of phosphorus cycling; one source). Grade: Reported (three sources, not independent measurements, 1,000 to 1,500 years).
- **Nutrient atoms.** Phosphorus turnover time of the surface ocean 1 to 3 years or less; of deep water about the oceanic mixing time, 1,500 years; 80 to 90% of primary production is remineralised in the upper about 200 m; the residence time of dissolved phosphate against burial has been put at 80,000, 16,000 to 38,000, 10 to 20 thousand, and 20 to 100 thousand years. `[snippet]` (several papers; PMC12933148 could not be opened). Reader's inference: with a surface turnover of 1 to 3 years and a deep-water cycle of 1,000 to 1,500 years, most nutrient atoms regenerate in the upper layer and reach the deep water rarely; the number of surface cycles per atom per deep trip is not stated by any source. Number of times an average atom cycles: Not found. Grade: Reported.
- **Lakes.** Baikal water age under 16 years (summary above); many of the largest lakes (Caspian, Baikal, Tanganyika, Malawi) do not fully overturn in a year. `[snippet]`. Overturn in temperate lakes occurs in spring and autumn (dimictic) and mixing types are holomictic, monomictic, dimictic, polymictic, meromictic and amictic. `[page]` (Wikipedia, Lake stratification: no numeric turnover dates or residence times). A renewal time for Tanganyika and for small lakes: Not found.
- **One number with its range:** deep ocean water about 1,000 to 1,500 years; surface-ocean phosphorus turnover 1 to 3 years or less; Baikal water age up to about 16 years; lakes in numbers: Not found beyond that.

---

## B4. What small organisms experience

### B4.1 Turbulence at the scale of a cell

- **Dissipation, Kolmogorov scale, shear.** Dissipation rate of turbulent kinetic energy in the ocean 10 to the minus 9 to 10 to the minus 5 watts per kilogram; Kolmogorov length (nu cubed over epsilon, to the 1/4) 0.5 to 5 mm with nu about 10 to the minus 6 square metres per second; Kolmogorov shear rate (epsilon over nu, to the 1/2) 0.03 to 3 per second; the majority of phytoplankton are smaller than the Kolmogorov scale, so a cell sees a locally linear flow. `[page]` (Barry et al. 2015, PMC4685850, first 100,000 of 108,049 characters). A second range, 10 to the minus 4 to 100 square mm per cubic second (10 to the minus 10 to 10 to the minus 4 watts per kilogram) from deep ocean to the upper ocean layer. `[snippet]` (a 2024 preprint). Shear below 10 m typically under 1 per second and 1 to 10 per second in the upper 10 m. `[snippet]`. Reader's inference, from the formula on the Wikipedia page for the Kolmogorov scales (length eta = (nu cubed over epsilon) to the 1/4): epsilon = 10 to the minus 10 gives 10 mm and 10 to the minus 4 gives 0.1 mm, which extend the range above. Grade: Established (formula; three sources for the order of range).
- **Cell sizes against it.** Phytoplankton 0.2 to over 1,000 micrometres (note 80). Reader's inference: a cell of 10 micrometres is 50 to 500 times smaller than the Kolmogorov length at the quoted dissipation range. Effects on cells in the lab appeared above about 1 per second shear (mean shear tested 0.125 to 25 per second), and the authors call that strong for most marine settings. `[page]` (PMC4685850). Peters and Marrase 2000 (organisms respond below the Kolmogorov scale) could not be opened (HTTP 429). Grade: Demonstrated for the lab; Reported for the field.
- **Encounter and relative velocity.** Hill, Nowell and Jumars (1992) found relative velocities between particles near the Kolmogorov scale contradicting an assumption that viscosity dominates there `[snippet]`. Grade: Reported.

### B4.2 Sinking, swimming, mixing

- **Sinking.** Whole-assemblage rate about 0.64 m per day with a range 0.32 to 1.69 (one study); large diatoms such as Coscinodiscus can exceed 10 m per day, small or motile cells often sink under 1 m per day; resting spores about five times faster than vegetative cells; Stokes' law predicts a rate rising as the square of the radius but diatom shells make effective density depend on size, and some studies find rates independent of size in fast-growing diatoms. `[snippet]` (a 1981 plankton paper, a 2025 review, a Marine Ecology Progress Series abstract). In the 3D model table the sinking velocity of phytoplankton is 0.012 to 6 m per day. `[page]` (PMC10564959). Picoplankton: Not found. Grade: Reported.
- **Swimming.** Mean swimming speed 62 +/- 22 (Heterosigma), 32 +/- 11 (Dunaliella), 89 +/- 33 (Amphidinium), 58 +/- 24 (Chlamydomonas) micrometres per second. `[page]` (PMC4685850). Reader's inference: 32 to 89 micrometres per second is 2.8 to 7.7 m per day if held straight for a day. The same model table gives a swimming velocity of 0.01 to 5 m per day. `[page]` (PMC10564959). Chlamydomonas near 75 micrometres per second (note 80).
- **Mixing.** Compare with B1.2: K from 10 to the minus 5 (thermocline) to the order of 10 to the minus 2 square metres per second (not sourced; the summaries gave no Kz for the surface layer, only that the mixed layer boundary is at K below 10 to the minus 4). Reader's inference: a sinking cell at 1 m per day in a 60 m column has a Peclet number w H / K of about 70 with K = 10 to the minus 5 (0.86 square metres per day) and about 0.07 with K = 10 to the minus 2 (864 square metres per day); where Pe is much less than 1 mixing dominates sinking.
- **Thin layers.** Thin dense layers of cells persist despite turbulent dispersion; the proposed mechanisms include swimming trapped by shear ("gyrotactic trapping") and sinking cells reaching a pycnocline. `[snippet]` (Durham and Stocker 2012 abstract; the PDF came back binary). Grade: Argued.
- **One number with its range:** Kolmogorov length 0.5 to 5 mm (epsilon 10 to the minus 5 to 10 to the minus 9 W per kg); shear 0.03 to 3 per second; sinking 0.01 to over 10 m per day, swimming 2.8 to 7.7 m per day (reader's conversion).

---

## B5. How models represent circulation and mixing

| Representation | Where used (as found) | Cost and failing, as stated | Source and tag |
|---|---|---|---|
| Eddy diffusivity as a random walk with drift term (Visser) | Plankton super-individual model PIBM | Mixed-layer depth where K < 10 to the minus 4; 200 substeps of 3 s per 10 min biological step; no run time; no vertical current applied | `[page]` GMD 2025 |
| The naive random walk without the drift term | Visser 1997, as summarised | Particles pile up in low-diffusivity regions; a peak about 3 times the uniform level; fix: evaluate K at a shifted position, shift = half a time step times dK/dz | `[snippet]` |
| Analytical or numerical 1D water column with constant or given diffusivity and sinking | Critical-turbulence models (Huisman and others) | Existence of a critical turbulence for bloom; maximum sustainable sinking velocity inversely proportional to the turbidity; a turbulence window and a thermocline-depth window that both vanish at high sinking | `[snippet]` |
| 3D nutrient-phytoplankton-zooplankton model with eddy diffusion and a mean vertical velocity | PMC10564959 | Second-order moment closure, down-gradient diffusion; critical vertical diffusivity falls as the mean vertical velocity rises | `[page]` first 100,000 of 147,825 characters |
| Hybrid Lagrangian and Eulerian | PIBM: 20,000 super-individuals and 1,000 passive particles; other tracers on an Eulerian grid | A super-individual does not exchange with neighbours; single-cell tracking lacks growth, death and division | `[page]` GMD 2025; `[snippet]` (Paparella and Vichi 2019, abstract) |
| Prescribed circulation in box or conveyor form | Box models of ocean overturning | No source opened | Not found |
| Fixed flow field in artificial-life worlds | Not searched beyond one search | None found | Not found |

- **Costs stated.** In a model with eddy diffusivity from a turbulence closure (k-epsilon, as used in the GMD paper), the vertical grid is 100 levels over 250 m; time steps are fixed at 10 min with 3 s random-walk steps. A model with a mean vertical velocity needs the diffusivity to exceed a critical value that falls as the velocity rises (no numbers by lake or sea were in the extract; the table is in the supplement). Grade: Reported.
- **What is not covered.** A prescribed overturning (a fixed return rate), models of Langmuir cells as resolved flow, and artificial-life worlds with fluid flow were not found in the sources opened; the one search for individual-based models with turbulence returned the PIBM paper and a PhD thesis not opened.

---

## Contradictions and weak points

1. Adder or sizer: slopes in one table range from -0.76 (S. pombe) through -0.47 (budding-yeast daughters) and -0.31 (slow E. coli) to 0 (fast E. coli). The same review that tabulates them says most microbes are adders or near adders and yeast nearer sizers (search summary). Conventions for the slope differ between the yeast review and the mammalian paper.
2. Old-pole ageing: Stewart et al. (2.2%) and Lindner et al. (3.95%) report a growth deficit and aggregate inheritance; Lapinska et al. found a deficit but no aggregate inheritance; Wang et al. found no progressive decline (summary).
3. Kolmogorov and dissipation ranges: 10 to the minus 9 to 10 to the minus 5 W per kg (Barry et al.) against 10 to the minus 10 to 10 to the minus 4 (a preprint summary). The Kolmogorov length range 0.5 to 5 mm of Barry et al. follows from the first and not the second.
4. Langmuir downwelling: Leibovich 1983 is given as "about one percent of the wind" in one summary and as 0.25 to 0.85% on the Wikipedia page; the Weller case is 1.3%.
5. Diffusivity: tracer-based abyssal values (3 to 4.4 x 10 to the minus 4) against dissipation-based (about 10 to the minus 5); the thermocline values agree. A mismatch of about 30 times at 4 km depth is quoted in the summaries.
6. Upwelling rate 5 to 10 m per day rests on one page whose two citations do not obviously match the claim.
7. The overturn time of the deep ocean is 1,000 years on one page and 1,500 in a summary, and the phosphorus residence time ranges over an order of magnitude (10 to 100 thousand years).
8. The diffusivity of molecules is `[recalled]`, with the search tool giving the same values without a source.
9. Part B lacks the lake numbers (Boehrer and Schultze 2008, the lake-turbulence review), the Langmuir review (Thorpe 2004), the Peters and Marrase review, convection numbers, and period of Langmuir cells: all Not found.
10. Part A lacks ribosome and organelle partitioning numbers, a septum or wall cost, a constriction speed, cell-separation times and the Chlamydomonas numbers beyond search summaries.

---

## Sources

| # | Source | Used in | URL | Tag |
|---|---|---|---|---|
| 1 | Sauls, Li, Jun 2016, Adder and a coarse-grained approach to cell size homeostasis in bacteria, Curr Opin Cell Biol, PMC5660915 | A1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC5660915 | `[page]` |
| 2 | Taheri-Araghi et al. 2015, Cell-size control and homeostasis in bacteria, Curr Biol, PMC4323405 (author manuscript) | A1, A2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4323405 | `[page]` (supplement absent) |
| 3 | Jun and Taheri-Araghi, arXiv 1504.00043 | A1 | https://arxiv.org/abs/1504.00043 | `[abstract]` |
| 4 | Si et al. 2019, Mechanistic origin of cell-size control and homeostasis in bacteria, PMC6548602 | A1, A4, A5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6548602 | `[page]` first 100,000 of 125,531 characters |
| 5 | Determining the rate-limiting processes for cell division in E. coli, bioRxiv 2024.03.01.582948 | A1, A4 | https://www.biorxiv.org/content/10.1101/2024.03.01.582948.full | `[page]` first 100,000 of 142,572 characters |
| 6 | Cadart et al. 2018, Size control in mammalian cells, Nat Commun, PMC6095894 | A1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6095894 | `[page]` first 100,000 of 138,329 characters |
| 7 | Turner, Ewald, Skotheim 2012, Cell size control in yeast, PMC3350643 | A1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3350643 | `[page]` first 100,000 of 161,491 characters |
| 8 | Schmoller et al. 2015, Dilution of the cell cycle inhibitor Whi5, Nature, PMC4600446 | A1, A4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4600446 | `[page]` |
| 9 | Huh and Paulsson 2011, Non-genetic heterogeneity from random partitioning at cell division, PMC3208402 | A2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3208402 | `[page]` |
| 10 | Stewart et al. 2005, Aging and death in an organism that reproduces by morphologically symmetric division, PMC546039 | A2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC546039 | `[page]` |
| 11 | Lindner et al. 2008, Asymmetric segregation of protein aggregates, PNAS, PMC2268587 | A2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2268587 | `[page]` |
| 12 | Lapinska et al. 2019, Bacterial ageing in the absence of external stressors, PMC6792439 | A2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6792439 | `[page]` first 100,000 of 124,145 characters |
| 13 | Lynch and Marinov 2015, The bioenergetic costs of a gene, PNAS, PMC4697398 | A3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4697398 | `[page]` (supplement absent) |
| 14 | Watanabe et al. 2015, chromosome copy number in Synechococcus elongatus, PLoS One, PMC4558043 | A5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4558043 | `[page]` |
| 15 | Cooper-Helmstetter and the progression-permission model, PMC6046412 | A5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6046412 | `[page]` |
| 16 | Jaffe, D'Ari, Hiraga 1988, Minicell-forming mutants of E. coli, PMC211254 | A4, A5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC211254 | `[abstract]` |
| 17 | Villani et al., Growth and division in a dynamic protocell model, PMC4284470 | A3, A6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4284470 | `[page]` first 100,000 of 123,816 characters |
| 18 | Taneja and Higgs 2025, Protocell dynamics: growth and division of lipid vesicles, Life, PMC12113545 | A6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC12113545 | `[page]` first 100,000 of 123,445 characters |
| 19 | PIBM 1.0, GMD 18:4155 (2025) | A6, B1, B5 | https://gmd.copernicus.org/articles/18/4155/2025/gmd-18-4155-2025.html | `[page]` first 100,000 of 186,603 characters |
| 20 | Paparella and Vichi 2019, Stirring, mixing, growing, arXiv 1909.04334 | B5 | https://arxiv.org/abs/1909.04334 | `[abstract]` |
| 21 | Barry, Rusconi, Guasto, Stocker 2015, J R Soc Interface, PMC4685850 | B4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4685850 | `[page]` first 100,000 of 108,049 characters |
| 22 | Critical eddy diffusivity and bloom dynamics in a 3D NPZ model, PMC10564959 | B1, B4, B5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC10564959 | `[page]` first 100,000 of 147,825 characters |
| 23 | Stewart, Introduction to Physical Oceanography, section 9.5, Langmuir circulation (LibreTexts) | B2 | https://geo.libretexts.org/Bookshelves/Oceanography/Introduction_to_Physical_Oceanography_(Stewart)/09%3A_Response_of_the_Upper_Ocean_to_Winds/9.5%3A_Langmuir_Circulation | `[page]` |
| 24 | Wikipedia: Langmuir circulation; Upwelling; Thermohaline circulation; Lake stratification; Kolmogorov microscales | B1, B2, B3, B4 | https://en.wikipedia.org/wiki/ plus each title | `[page]` (Upwelling and Thermohaline first 100,000 characters) |
| 25 | NOAA, What is the global ocean conveyor belt | B3 | https://oceanservice.noaa.gov/facts/conveyor.html | `[page]` |
| 26 | Search summaries used: Willis and Huang 2017; Campos et al. 2014; Chlamydomonas sizer papers (Liu, Cross, Heldt, Umen); diatom size reduction; FtsZ timing; cyanobacterial ploidy; minicells; amidases; Ledwell et al. 1993 and the Brazil Basin tracer papers; Wuest and Lorke; Leibovich 1983; Weiss et al. 1991 (Baikal); AMS Glossary (Deardorff velocity); Visser 1997; Huisman and others on critical turbulence; Durham and Stocker 2012; phytoplankton sinking; phosphorus residence times; Terray et al. 1996 and later; CellModeller | throughout | (search pages only) | `[snippet]` |
| 27 | Research notes 70, 76, 79, 80, 81 of this repo | throughout | docs/research/ | read (note 80 for form) |

**Could not open:** Boehrer and Schultze 2008 (Reviews of Geophysics, PDF returned as binary; the tool saved its own copy, not touched); Durham and Stocker 2012 (PDF binary; same); Peters and Marrase 2000 and Visser 1997 (int-res.com, HTTP 429); Nature articles 364701a0 and 349665a0 (cookie redirects, not followed); Springer s00027-021-00785-9 (cookie redirect, not followed); Southampton eprint 452094 and the Thorpe 2004 review (ifremer host) (HTTP 403); bioRxiv 648436 (HTTP 403); PMC8691524, PMC8048862, PMC12837670, PMC12933148 (browser-verification page, not worked round); Europe PMC text for PMC3208402, PMC4323405, PMC3350643 (HTTP 500). Taheri-Araghi 2015 supplement, Cadart 2018 final 38,329 characters, and the Lynch and Marinov supplement were not in extracts.

**Instructions seen inside pages:** none of the pages opened asked for any action. Several fetches returned browser-verification pages or cookie redirects with their own text ("Checking your browser before accessing", a redirect URL); I treated these as blocks, not as instructions, and did nothing in response.

---

## Added by the lead, 4 Dec 2026: what part A means for the law of division

Inferences from the note, marked as such. The lead read part A (division) in full and none of
its sources. Part B (circulation) is read when that law is written. Most of part A rests on
extracts of papers; the slopes and partitioning figures are from pages, the algae from search
summaries only.

1. **When to divide is decided by the cell, from something it counts inside itself.** Bacteria
   and most mammalian cells add a fixed amount between birth and division; yeasts are nearer
   to dividing at a fixed size; one alga waits for twice its birth size and then divides
   several times. What is counted differs (a division protein reaching a number, an inhibitor
   being diluted, a gradient). So there is no law of nature for the moment of division to put
   in the world: it belongs to the unit's own network, which reads its own built matter.
2. **Contents are shared in proportion, and by chance where there are few.** Volume is shared
   within 1% in one bacterium and 5 to 1 in budding yeast. A molecule present in N copies is
   shared with an error of one over the square root of N. Our amounts are thousands of
   millions of units, where that error is nothing; the one thing present in few copies is the
   genome, which is the law of heredity's.
3. **Unequal division is real and is under the cell's control** (budding, stalked and swarmer
   cells, a diatom's smaller daughter), and even equal division leaves one daughter with the
   older parts, growing 2 to 4% slower. A chosen share for each daughter has support. Nothing
   here keeps "older" matter apart, so that slower daughter will not appear.
4. **No source gives a cost of division itself.** Copying the genome is under 2% of the cost
   of building a cell (the reader's arithmetic, an upper bound); the cost of the machinery
   and of the new surface was not found. So the law charges nothing for the act; what a
   daughter costs is the matter it is made of, and the genome's matter when heredity is in.
5. **Whether daughters part is separate from dividing:** enzymes cut the wall between them,
   and without them cells grow in chains. In our laws that is adhesion (law L3): daughters
   whose facing halves adhere stay joined.
6. **Every model read halves the contents at a threshold on one quantity.** None uses
   chance in sharing; one notes that a thing in one copy goes to one daughter only.

Not known after this part: the cost of the division machinery; how long splitting takes as a
share of a cell's life beyond one bacterium (about a third); what artificial-life systems do.

---

## Added by the lead, 4 Dec 2026: what part B means for the law of circulation

Inferences from the note, marked as such. The lead read part B in full and none of its sources.
Part B is thin: the lake numbers, the reviews of Langmuir cells and of turbulence at the scale
of plankton, and every number for convection in water were not found.

1. **Below about a millimetre water does not swirl.** The smallest eddies are 0.5 to 5 mm
   (established). A cell is 50 to 500 times smaller, so it sits in water that slides smoothly
   past its neighbours. Mixing is something that happens to a cell's whole neighbourhood, which
   is carried together.
2. **What mixing does to a column is move everything at once:** water, what is dissolved, heat
   and the cells in it. Models write it as an extra spreading 100 to 100,000 times the
   molecular one, strong in the upper layer and near nothing below it (the thermocline is 10
   thousand times molecular for salt but only 70 times for heat).
3. **Whether a cell stays up is sinking against mixing.** With sinking of 1 m a day over 60 m,
   mixing wins by ten times in a stirred upper layer and loses by seventy times in the
   thermocline (the reader's arithmetic). Models find a least amount of mixing below which a
   sinking population cannot last, and a greatest above which it is carried out of the light.
   Check 4 found the same need in our world.
4. **A random walk for cells laid over a separate spreading for water is known to go wrong:**
   cells pile up where mixing is weak, to three times the even level, unless a correction is
   added. A law that moves the water and the cells in it by one and the same act cannot make
   that error.
5. **Ordered overturning exists too:** wind rows 1 to 300 m apart with water going down at 2
   to 10 cm a second, stopped by the layer below; and overturning when the surface cools. They
   gather floating matter in lines and carry sinking matter down and up.
6. **Return from depth is slow and rare:** an atom is used again in the upper layer many times
   for each trip to deep water.

**What the law must therefore do.** Carry water, dissolved matter, heat and pieces together,
exactly, so that nothing is made or lost and cells do not pile up. Be strong near the surface
and weak or absent at depth. Not pass through pieces more than it must. Be cheap for a
graphics card.

**The form the lead will work first (not yet a law).** A fixed set of closed loops of cells,
nested like the rings of an overturning cell, each of which shifts what its cells hold by one
cell round the loop every so many steps: a rearrangement of cells, which conserves every
amount without arithmetic. A piece whose centre lies in a shifted cell is moved by the same
step, and law L2 settles contacts. Rings nearer the middle of a cell turn more slowly, so
neighbouring water shears and mixes as it does in a real cell; law L1 does the rest. How fast
the loops turn can later be tied to the heat of law L8 (cold over warm turns faster). Open
before it can be a law: what happens to a body larger than a ring's width, and to water
enclosed by a ring of pieces; what a block of heat does when its cells move; the cost of
moving every species.

