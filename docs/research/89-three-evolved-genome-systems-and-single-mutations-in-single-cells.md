# Research note 89: three evolved-genome systems (Banzhaf's regulatory network, Aevol, RAevol) and single mutations in digital organisms and in single cells (Lenski et al. 1999, Robert et al. 2018)

**What was asked.** (A) Banzhaf 2003 and Kuo, Banzhaf and Leier 2006: how a gene is found, the binding rule and its constants, the update of amounts and any limit or cost on total product, how the first genome is made and what was observed. (B) Aevol and RAevol (Knibbe et al. 2007; Beslon et al. 2010 twice; aevol.fr): what is on the genome, every mutation kind with rates, genome length, gene number and non-coding share against rate, the rearrangement-rate result, how RAevol adds regulation and whether a product costs anything, population sizes and generations. (C) Lenski et al. 1999: shares lethal, harmful, neutral, helpful for simple and complex organisms; fall of fitness with number of mutations; the interaction measure. (D) Robert et al. 2018: lethal share and its definition, distribution of non-lethal effects, mutation rate, strains, counts. The note reports what sources say and draws no conclusion. "Reader's inference" marks my own arithmetic. Today is 4 Dec 2026. Notes 87 and 88 hold earlier readings; this note repeats none of their figures except where marked.

**Tags.** `[full text]` = the passage itself was read, but through the fetch tool, which returns an answer written by a small model about the page, so a number can be mis-copied (two fetches of the Knibbe page agreed on every figure below). `[abstract]` = the abstract only. `[snippet]` = a search summary or another paper's citation. "Not found" = not found.

**How much was read.** Of the named sources, one was read as full text (Knibbe et al. 2007, via the publisher's open page). Abstract-level: Lenski 1999, Robert 2018, Beslon 2010 (BioSystems), Banzhaf 2003. The rest were not opened (last section). Fetches of PDFs came back as compressed binary that the tool could not turn into text (Lenski 1999 copies at Princeton and at the Adami lab, Robert 2018 at crans.org, Adami's 2006 review); I did not open those files with any program.

---

## A. Banzhaf's artificial regulatory network (ARN)

**Result of the attempt:** Banzhaf 2003 (the GPTP chapter and the ECAL paper) and Kuo, Banzhaf and Leier 2006 could not be opened beyond catalogue records. The only full text of the model read is a later paper that restates it (Nicolau, Schoenauer and Banzhaf 2010, arXiv 1005.2815, ar5iv HTML), the same source note 87 used.

1. **Gene finding, length, product.** From the 2010 restatement `[full text of the restating paper, not of Banzhaf 2003]`: genes are found by a 32-bit promoter `XYZ01010101` (X, Y, Z arbitrary 8-bit blocks); the gene is the 160 bits (5 x 32) after the promoter; "each protein is 32 bits", each protein bit set by majority rule over the five 32-bit blocks. Enhancer and inhibitor sites are two 32-bit segments upstream of the promoter. TF-genes use `XYZ00000000` and P-genes `XYZ11111111`. Banzhaf 2003 itself: not found.
2. **Binding.** Same source: XOR of the 32-bit protein with the 32-bit site; the match score is the count of ones in the XOR result. The strength is `e_i, h_i = (1/N) sum_j c_j exp(beta (u_j - u_max))`; N proteins, c_j concentration, u_j match, u_max the largest match in the genome. The extract states that the paper gives no value for beta (beta: not found). Banzhaf 2003: not found.
3. **Update.** Same source: `dc_i/dt = delta (e_i - h_i) c_i - Phi(1.0)`; Phi rescales so that concentrations "sum to 1.0", described as creating competition among binding sites for proteins. delta is "a positive scaling factor (described as a time unit)", value not given. So the limit on total product is the sum-to-1 normalisation; no energy or other cost is stated. A cost of making a product: not found.
4. **First genome and observations.** Duplication and mutation (DM) genomes in the 2010 paper: start from a random 32-bit sequence, apply a series of length duplications each with a low mutation rate; 7 DM events at 2% mutation `[full text of restating paper]`. "The paper does not state a fixed gene count"; its example networks show about six genes. A search summary of another paper that uses the model says DM genomes were made with 10 duplication events and 1% mutation at a match threshold of 16 bits, and with 14 duplications at 1%, 5%, 10% and 50%, and compared with random genomes at network sizes between 2,000 and 3,000 `[snippet; that paper was not opened]`. Observations from the 2003 or 2006 papers (gene numbers, dynamics): only the abstract-level statements already in note 87 (heterochrony, evolution, stability, varied dynamics `[abstract]`; Kuo et al.: topology like natural networks from whole-genome duplication and divergence `[abstract]`). Numbers: not found.

Pages that might hold the text were refused: cs.mun.ca (author's copies, `ECONNREFUSED`), ScienceDirect (403), core.ac.uk (403).

---

## B. Aevol and RAevol

### B.1 Knibbe, Coulon, Mazet, Fayard, Beslon 2007, Mol Biol Evol 24:2344 `[full text, publisher open page, first 100,000 of 120,264 characters; the rest was references and page furniture]`

**Genome and product.**
- Circular, double-stranded binary genome; coding sequences and non-coding intergenic sequence.
- Promoter: a sequence whose Hamming distance to "a predefined 28-bp consensus sequence" is at most d_max = 4.
- Terminator: a sequence "able to form a stem-loop", written `abcd***d-c-b-a` (4-base stem, 3-base loop).
- Start: a Shine-Dalgarno-like sequence followed by the start codon `011011***000`. Stop: the stop codon `001`. The genetic code is "not degenerated", each codon one value.
- Protein to function: each protein is a fuzzy set [m-w, m+w] with a triangular possibility shape and height H = e^|h|; three real numbers (m, w, h) gray-encoded from codons; the sign of h makes it activator or inhibitor. Phenotype: the activated and not inhibited functions combined with Lukasiewicz fuzzy operators. Fitness: the gap g between the environment's possibility distribution and the phenotype; lower is better.
- Selection: exponential ranking, N = 1,000, c in {0.9900, 0.9950, 0.9980, 0.9995}; "the closer c is to 1, the less efficient the selection." The best individual gets W = 10 reproductive trials at c = 0.9900 and W = 1.27 at c = 0.9995.

**Mutations and rates.**
- Rearrangements: inversions, translocations, large deletions, duplications. Each kind's count per genome follows a binomial B(L, u_rearr), so about u_rearr x L of each; breakpoints uniform on the chromosome.
- Local: point mutations, small insertions, small deletions; counts B(L', u_loc), L' the length after rearrangements; small indels 1 to 6 bp.
- Per-base rates: 5e-6, 1e-5, 2e-5, 5e-5, 1e-4, 2e-4, applied to local and rearrangement events together; further runs set u_loc and u_rearr apart.

**Runs.** Start genomes 5,000 bp with one beneficial gene (about 610 random genomes were needed to find each suitable start); N = 1,000 asexual organisms; 20,000 generations; 72 populations across the combinations of mutation rate and selection efficiency. Gene number and non-coding DNA reached equilibrium "after a few thousand generations".

**What was observed.**
- Low rates gave large non-coding shares, "up to 97% of the genome here"; high rates gave "viral ones, with overlapping genes and almost no noncoding sequences." Equilibrium length did not depend on the start length.
- Gene number and non-coding bases each regressed log-log on mutation rate: significant in all four selection efficiencies, r^2 about 0.87 to 0.99 (an earlier fetch of the same page said 0.95 to 0.99 for the non-coding regression).
- Table 1 (equilibrium, mean +- SD, three populations each; Fnu is the share of offspring with no change or only neutral change):

| u_loc | u_rearr | genes | non-coding positions | Fnu |
|---|---|---|---|---|
| 2e-5 | 2e-5 | 36.6 +- 3.7 | 6,106 +- 470 | 0.48 +- 0.01 |
| 2e-5 | 5e-6 | 42.2 +- 0.3 | 21,546 +- 4,563 | 0.59 +- 0.05 |
| 2e-5 | 2e-4 | 14.3 +- 5.1 | 289 +- 23 | 0.45 +- 0.04 |
| 5e-6 | 2e-5 | 45.7 +- 4.5 | 7,500 +- 1,168 | 0.50 +- 0.05 |
| 2e-4 | 2e-5 | 15.9 +- 0.5 | 2,197 +- 527 | 0.46 +- 0.02 |

- The statement on rates: both rates push towards compact genomes; changing u_loc alone has an effect "smaller than the effect induced by changing directly the rate of rearrangements"; duplications and large deletions are "indispensable" for the effect.
- The bound: the evolved Fnu sits "almost equal to its lower bound, 1/W" (at least about 10% neutral offspring at c = 0.9900; about 79% at c = 0.9995). Without selection, genomes "shrank to less than 100 bp".
- Equilibrium genome length in bp as a figure: not found (only genes and non-coding positions).
- The abstract states the interpretation as a trade-off between transmission fidelity and exploration of mutational neighbourhoods. `[abstract]`

### B.2 Beslon, Parsons, Sanchez-Dehesa, Pena, Knibbe 2010, BioSystems 102:32 (RAevol) `[snippet of abstract only]`

HAL (hal.archives-ouvertes.fr and hal.science) gave an Anubis "Access Denied" page; the Bohrium page returned only security tokens; the Elsevier link redirected with no content. Only a search summary of the HAL abstract was read:
- "Our model reproduces qualitatively these scaling laws"; "these laws are not due to differences in lifestyles but to differences in the spontaneous rates of mutations and rearrangements"; "an indirect selective pressure for robustness that constrains the genome size." `[snippet of abstract]`
- RAevol extends Aevol; selection on metabolic error; transcription factors increase faster than genes as the mutation rate falls. `[snippet]`
- Question B3 (their figures), B4 (binding, strength function, expression in time, cost of a product), B5 (population sizes and generations): **not found**.

### B.3 Other RAevol material reached

- Beslon's research page: Raevol is "an extention of aevol developped to study the evolution of genetic regulation networks"; no detail. `[full text of a short page]`
- Aevol publications page: lists Sanchez-Dehesa's 2009 thesis on RAevol and Beslon 2010; no links. `[full text of a list]`
- The primary RAevol model paper found by search: "Modelling Evolution of Regulatory Networks in Artificial Bacteria", Math. Model. Nat. Phenom. 3(2):27-66 (2008), by the Lyon group; its page and its PDF returned 403. Contents: not found.
- A 2013 PLOS Comput Biol paper using Aevol, as summarised by a search: in that version of Aevol "there is no genetic regulation via transcription factors", transcription efficiency set by promoter strength (distance to the consensus). `[snippet]`
- "From digital genetics to knowledge discovery" (Beslon, Parsons, Pena, Rigotti, Sanchez-Dehesa 2010): not found by any search.

### B.4 Aevol documentation and a recent restatement

- aevol.fr front page lists a "Detailed Model Description", "Parameters" and "WildTypes" pages; the front page gives no promoter, mutation or population figures. `[full text of the front page]` The model-description pages were not reached.
- A bioRxiv paper dated 2026 on the evolution of mutation rates in digital genomes (Aevol), which cites Knibbe 2007 and was not one of the sources asked for: rates per base pair, basal rate tested from 1e-4 to 1e-7 (seven values), "all mutation types share the same rate"; small indels uniform 1 to 6 bp; rearrangements uniform in size from 1 to the genome size; N = 1,024 in the main runs (256 and 5,041 in the population-size runs); 4 million generations in the main runs, 1 million with floating rates. It states that "more compact genomes with less non-coding DNA" go with higher mutation rates, citing Knibbe 2007 and Luiselli 2024. `[full text, first 100,000 of 128,275 characters; read only for these points]`

---

## C. Lenski, Ofria, Collier, Adami 1999, Nature 400:661

Not opened beyond the abstract (the Nature page redirects to a login; the PDFs tried were unreadable to the tool; the Adami-lab address now redirects to a lab index page).

1. Shares of single mutations lethal, harmful, neutral, helpful, genome lengths, number of mutants tested: **not found.** The abstract (Caltech authors record) says "we introduced millions of single and multiple mutations into each organism" and "The complex organisms are more robust than the simple ones with respect to the average effects of single mutations." `[abstract]` A search summary adds that the Nature text defines simple organisms as those that only self-replicate and complex ones as those that perform computational functions. `[snippet]` Genome lengths: not found.
2. Fall of fitness with number of mutations and the interaction measure: the abstract says "Interactions among mutations are common and usually yield higher fitness than predicted" and "Our findings support the view that interactions are a general feature of genetic systems." `[abstract]` The stated measure and any numbers: **not found.**

One other Avida paper with open text was read (PMC4428022, "Genetically integrated traits and rugged adaptive landscapes in digital organisms"; authors not recorded): of 46 mutational steps that lost the AND function in populations evolving in a +EQU/-AND environment, 32 were deleterious, 9 neutral and 5 beneficial when assayed in the +EQU environment. `[full text, first 100,000 of 104,089 characters]` This is not the 1999 paper and is not a share of all single mutations. It cites Lenski 1999 only in a general sentence about rugged landscapes.

---

## D. Robert, Ollion, Robert, Song, Matic, Elez 2018, Science 359:1283

Not opened beyond the abstract. The Science page returned 403; HAL pages returned an Anubis block; the crans.org PDF came back as unreadable binary with only front-matter fragments ("A smaller fraction of mutations were found to be deleterious than predicted previously from indirect"); PubMed required cookies.

1. **Lethal share and definition.** "About 1% of mutations were lethal." `[abstract]` How lethal was defined and measured (for example death of the cell after a focus, within how many generations): **not found.**
2. **Effects of non-lethal ones.** "Nonlethal mutations had a heavy-tailed distribution of fitness effects, dominated by quasi-neutral mutations with an average cost of 0.3%." `[abstract]` The fitted shape and its parameters: **not found.** Mutation rate measured: **not found** in the abstract. The abstract says mutations appear with "Poissonian dynamics". `[abstract]` A 2024 follow-up (Bena, Ollion, De Paepe, Ventroux, Robert, Elez, Nature Communications, PMC10973407) states that the rate of appearance of fluorescent foci equals the mutation rate, and that Robert et al. "showed that in cells growing in non-stressful conditions, errors are produced at a constant rate"; it gives no rate figure for the 2018 paper. `[full text of the 2024 paper, as an extract]`
3. **Strains, conditions, counts.** E. coli; microfluidic "mother machine"; a fluorescent tag on MutL (a mismatch-repair protein) marks new mismatches; "about 20,000" mutations over "hundreds of generations", genome-wide. `[abstract]` Search summaries say the foci are counted in a mutH strain, in which errors are never repaired. `[snippet]` Whether the 20,000 came from repair-deficient or wild-type cells, the number of cells and the growth medium: **not found.** The Dryad deposit lists All_data.zip and a README; I did not download them.

---

## Table of sources

| # | Reference | Read | Address |
|---|---|---|---|
| 1 | Knibbe C, Coulon A, Mazet O, Fayard J-M, Beslon G. 2007. Mol Biol Evol 24:2344 | full text (open publisher page, 100,000 of 120,264 characters, through the fetch tool) | https://academic.oup.com/mbe/article-lookup/doi/10.1093/molbev/msm165 |
| 2 | Nicolau M, Schoenauer M, Banzhaf W. 2010. arXiv 1005.2815 (restates Banzhaf's ARN) | full text (HTML) | https://ar5iv.labs.arxiv.org/html/1005.2815 |
| 3 | Banzhaf W. 2003. Artificial regulatory networks and genetic programming, GPTP | abstract (gpbib record) | https://gpbib.cs.ucl.ac.uk/gp-html/banzhaf_2003_GPTP.html |
| 4 | Banzhaf W. 2003. On the dynamics of an artificial regulatory network, ECAL, LNAI 2801:217 | snippet (search) | https://link.springer.com/doi/10.1007/978-3-540-39432-7_24 |
| 5 | Kuo PD, Banzhaf W, Leier A. 2006. BioSystems 85:177 | snippet (search) | https://gpbib.cs.ucl.ac.uk/gp-html/DwightKuo2006177.html |
| 6 | Beslon G et al. 2010. BioSystems 102:32 (RAevol) | snippet of abstract | https://hal.archives-ouvertes.fr/inria-00593709 |
| 7 | Beslon's research page (Raevol one line) | full text (short page) | https://perso.liris.cnrs.fr/guillaume.beslon/G._Beslon_home_page/research.html |
| 8 | Aevol front page and publications list | full text (front matter only) | https://www.aevol.fr and https://www.aevol.fr/publications/ |
| 9 | bioRxiv 2026 on mutation rates in digital genomes (Aevol), not asked for | full text (first 100,000 of 128,275 characters) | https://www.biorxiv.org/content/10.64898/2026.07.03.736272v1.full |
| 10 | Lenski RE, Ofria C, Collier TC, Adami C. 1999. Nature 400:661 | abstract (Caltech record) | https://authors.library.caltech.edu/58280 |
| 11 | Genetically integrated traits and rugged adaptive landscapes in digital organisms (Avida) | full text (first 100,000 of 104,089 characters) | https://pmc.ncbi.nlm.nih.gov/articles/PMC4428022/ |
| 12 | Robert L, Ollion J, Robert J, Song X, Matic I, Elez M. 2018. Science 359:1283 | abstract (AGRIS and Dryad records) | https://agris.fao.org/search/en/records/66e8553acd53c72de2cab1f1 and https://datadryad.org/dataset/doi:10.5061/dryad.75625 |
| 13 | Bena et al. 2024, Nature Communications (cites Robert 2018) | full text as extract | https://pmc.ncbi.nlm.nih.gov/articles/PMC10973407/ |

## Could not open, and what was tried

- Banzhaf 2003 GPTP chapter: cs.mun.ca (author's copy; `ECONNREFUSED` on http and https); core.ac.uk PDF (403); ECAL paper on Springer (login handshake, not followed); Kuo thesis at research.library.mun.ca (redirected to memorial.scholaris.ca, 403); 2006 paper on ScienceDirect (403). Nothing new beyond the restating paper.
- Lenski 1999: nature.com (login handshake, not followed); Princeton and Adami-lab PDFs (unreadable binary; adamilab.msu.edu redirected to a lab index); Semantic Scholar record (abstract field null; machine summary only).
- Robert 2018: science.org (403); crans.org PDF (binary, front matter only); hal-cea, hal.inrae, hal.science (Anubis block); PubMed (cookie page); Europe PMC REST (404); Nature Protocols 2019 companion (login handshake); The Scientist article (404).
- Beslon 2010 (BioSystems): HAL (Anubis block), Bohrium (tokens only), Elsevier linking hub (empty redirect); MMNP 2008 RAevol paper (403, page and PDF); EvoEvo deliverables D2.1 and D2.5 (404), D2.7 and the CSSS09 slides (over the tool's 10 MB limit); Sanchez-Dehesa thesis and "From digital genetics to knowledge discovery": no open copy found. Aevol "Detailed Model Description" and "Parameters" pages: not reached (no URLs found).
- researchgate.net pages (403), ouci.dntb.gov.ua (403), scispace page (empty).

---

## Added by the lead, 5 Dec 2026: what this note can and cannot be used for

The lead read the note whole and none of its sources. One of the named sources was read
as full text by the reader (Knibbe et al. 2007), through a fetch tool that can mis-copy a
number. So by rule 9.2 nothing here decides anything yet. What the lead takes from it, as
candidates for the law of heredity:

1. **In one model, what evolution held constant was the share of offspring left unharmed,
   not the mutation rate or the genome's length.** Over a 40-fold range of rates the share
   of offspring with no change or only neutral change stayed between 0.45 and 0.59, close
   to the least that selection of that strength allows; gene number and non-coding length
   moved to keep it there (14 to 46 genes; 289 to 21,546 non-coding positions). This is
   the same quantity the lead's candidate uses to set the mutation rate ("the share of
   daughters unharmed"). It is one model, with selection by rank on a fixed target, which
   our world does not have. Knibbe et al. 2007 is to be read by the lead before the
   figure is used.
2. **Large duplications and deletions, not point changes, are what bounded genome length
   there**, and without selection genomes shrank to under 100 positions. So a genome whose
   stretches can be duplicated and deleted needs no stated limit on length, if this
   carries over. A candidate, same condition.
3. **Still unread by anyone:** how RAevol binds a product upstream of a gene and whether a
   product costs anything; Banzhaf's own constants; Lenski et al. 1999's shares; how
   Robert et al. 2018 defined "lethal". The abstract of the last gives about 1% lethal and
   a mean cost of 0.3% among the rest, from about 20,000 mutations; without the definition
   and the strain it is not a target. The lead tries these in the browser before the law
   is written; what cannot be opened is left out of the law's reasons.

## Added by the lead, later on 5 Dec 2026: Knibbe et al. 2007 read

Read by the lead from the publisher's open page, through the fetch tool, in two passes of
the article's own text (the reference list was cut off; equations 1 and 2 and the values
plotted in figures 3 and 5 are images and were not read; the supplements were not read).
The built-in browser stops at the publisher's bot check; the fetch route loads the page.

What the text says, in its own figures:

- 72 populations of 1,000 asexual organisms, 20,000 generations, 3 populations for each
  pair of a mutation rate (six values from 5e-6 to 2e-4 for each base at each
  replication) and a strength of selection. Parents are chosen by exponential ranking
  with a parameter `c` of 0.9900, 0.9950, 0.9980 or 0.9995.
- Seven kinds of mutation: point changes and small insertions and deletions (1 to 6
  positions), whose number goes with the genome's length; inversions, translocations,
  large deletions and duplications, whose number also goes with the genome's whole
  length, non-coding included.
- `F`, "the fraction of offspring without mutation or with only neutral mutations",
  measured by making 1,000 offspring of the fittest organism at the end. Table 1 (`c` =
  0.9980, mean of 3, with the local rate and the rate of rearrangements set apart):

  | Local rate | Rearrangement rate | `F` | Genes | Non-coding positions |
  |---|---|---|---|---|
  | 2e-5 | 2e-5 | 0.48 | 36.6 | 6,106 |
  | 2e-5 | 5e-6 | 0.59 | 42.2 | 21,546 |
  | 2e-5 | 2e-4 | 0.45 | 14.3 | 289 |
  | 5e-6 | 2e-5 | 0.50 | 45.7 | 7,500 |
  | 2e-4 | 2e-5 | 0.46 | 15.9 | 2,197 |

- The bound: "`F` must be greater than 1/W", where `W` is the number of offspring of the
  best organism. At `c` = 0.9900, `W` = 10 and `F` must pass 0.10; at 0.9995, `W` = 1.27
  and `F` must pass 0.79. "The evolved `F` is always almost equal to its lower bound."
- The reason given: a longer stretch between genes makes point changes, inversions and
  translocations more often harmless, but it does not make duplications and large
  deletions more harmless, and it draws more of them. So non-coding length "is mutagenic
  for the genes" beside it.
- Its own limits: the sizes of rearrangements are drawn evenly "for lack of knowledge";
  no recombination; the link "may be difficult to reveal experimentally in living
  species".

**What changes in the reading above.** Candidate 1 stands and is sharper: what was held
was not a share near a half but **one over the offspring of the best**, and the half is
what that comes to at the one strength of selection in the table. The 40-fold range is in
the rate of rearrangements (5e-6 to 2e-4) at a fixed local rate, and separately in the
local rate. Candidate 2 stands for this model. Both may now bear on the law of heredity,
as figures read through a tool that can mis-copy a number, from one model with selection
by rank on a fixed target. Our world has no rank and no target: the number that stands
where `W` stands is how many living descendants a unit at the source leaves, which E026's
marked run shows is large for a few and nothing for most.

## Added by the lead, later on 5 Dec 2026: Robert et al. 2018 read (main text)

Read by the lead from the authors' copy on HAL (cea-01886121), saved as a file with Om's
yes and turned to text on this machine. The four pages of the article were read whole;
the supplement (55 pages: methods, the estimate of the distribution, the tables) was not.

- **What was followed.** Single cells of *E. coli* held one to a channel, the mother cell
  kept at every division whatever its growth, so **no selection acts**. About 1,000
  channels at once, an image every 4 minutes for 3 days, about 200 generations. Fitness
  is the cell's rate of elongation.
- **Which mutations.** Point mutations from replication errors only. To have enough of
  them the strains lack error repair (`mutH`: about 0.32 mutations an hour against 0.0022
  in the wild type) or proofreading (MF1, about 20 times `mutH`); a third strain (`mutT`)
  makes almost only one kind of change. About 20 mutations a line in 60 hours in `mutH`.
  The three strains give much the same distribution.
- **Arrival.** The times between replication errors are exponentially distributed and
  uncorrelated: a Poisson process, with the rate following the number of replication
  forks (a factor of about 3 within one cell cycle). Slow or oversized cells had no higher
  rate for each fork.
- **Effects of the mutations that do not kill.** Mean cost 0.31% (plus or minus 0.04) of
  the growth rate; coefficient of variation 9.5, skewness 16.6, kurtosis 360: "dominated
  by quasi-neutral mutations relative to infrequent, strongly deleterious mutations". A
  beta distribution with parameters 0.0074 and 2.4 has the same first moments.
- **Large effects.** Mutations costing over 30% of the growth rate are 0.3% of all
  mutations (156 in 5,272 cell lines). **About 1% of mutations are lethal**, lethal
  meaning that the cell stops growing for good. No mutation with a gain over 20% was
  seen; the strain grows near its best already.
- **No interaction seen.** Both kinds arrive at a constant rate whatever a line has
  already gathered.

**What it may bear on, and its limits.** It is a measured target for the shape of what
single small changes do in a cell that grows near its best in a steady, rich medium: most
do almost nothing, about one in a hundred kills, about one in three hundred costs a
third. It says nothing about insertions, deletions, duplications or rearrangements
(Knibbe's model above finds those are what bound a genome), nothing about a poor or
changing medium, and nothing about gains. The 1% rests on what the supplement counts as a
mutation and as a death, which the lead has not read. So it is a candidate target for
point changes only, to be set beside the law's worked figures, not a constant.
