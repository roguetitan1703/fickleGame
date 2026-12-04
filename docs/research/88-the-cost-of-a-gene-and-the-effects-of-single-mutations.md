# Research note 88: the energy cost of a gene (Lynch and Marinov 2015) and the effects of single mutations in single-celled organisms and digital organisms

**What was asked.** (1) Lynch and Marinov 2015, "The bioenergetic costs of a gene": cost of a gene at DNA, RNA and protein level in phosphate bonds (P) and as a share of the cell's energy budget; cost of an unexpressed gene; change from bacteria to eukaryotes; total cost to build and maintain a cell; the smallest cost selection can see. (2) Single-mutation effects in single-celled organisms from primary papers: shares lethal, harmful, without measurable effect, beneficial, with method and detection limit. (3) Lenski et al. 1999 and Avida: the same shares and the mutation rates. (4) Banzhaf 2003: match rule, genome making, dynamics, evolution. (5) RAevol (Beslon et al. 2010): regulation rule, gene and link counts, selection, rates, network size against environment. The note reports what sources say and draws no conclusion about any design. "Reader's inference" marks my own arithmetic. Today is 4 Dec 2026.

**Tags.** `[page]` = a page opened through the fetch tool. That tool returns an answer written by a small model about the page, not the raw text, so a number can be mis-copied. `[snippet]` = a search-result summary, not source text. `[memory]` = recalled, not found. Grades: Established, Demonstrated (a named study), Reported (one source, not checked), Not found.

**How much was read: little of it in raw text.** Nothing was read as raw page text. Only items 1 and part of 2 were reached as `[page]` extracts. Items 3, 4 and 5 were not reached in the papers named (paywall, redirect to a login, or a bot-check page; none was worked round). Two pages (hal.archives-ouvertes.fr, hal-cea.archives-ouvertes.fr) and the PubMed pages answered with a bot-check or cookie notice. A search for the Robert et al. paper had a wrong author list in the request I made; the tool corrected it (authors Robert, Ollion, Robert, Song, Matic, Elez).

---

## 1. Lynch and Marinov 2015, PNAS 112(51):15690 [page, PMC4697398; extract of the full text, two fetches]

Units: P = phosphate bonds hydrolysed, treated as ATP equivalents. V = cell volume in cubic micrometres. t = cell-cycle length in hours. 20 degrees C.

### 1.1 The cell's budget

- Maintenance: C_M = 0.39 V^0.88, in 10^9 ATP per cell per hour. [page]
- Growth (building the cell): C_G = 26.92 V^0.97, in 10^9 ATP per cell. [page]
- Total for one cycle: C_T = C_G + t C_M. [page]
- Growth costs more than maintenance when t < about 69 V^0.09 hours. [page]
- Bacterial lifetime growth requirement: about 10^10 to 10^11 P. [page]
- Reader's inference, and the second extract's own arithmetic: for V = 1 cubic micrometre, C_G is about 2.7 x 10^10 P; with t = 0.7 h, C_M adds about 2.7 x 10^8 P, so C_T is about 2.7 x 10^10 P per cycle. The paper does not state this figure for E. coli; it gives the formulas and 0.7 h as a general bacterial minimum cycle at 20 degrees C. [page]

### 1.2 Cost of one gene, per level

Lg = gene length in bases. Nr = transcripts per cell cycle. delta_r = RNA turnover rate. Np = proteins per cell cycle. Lp = protein length in amino acids. delta_p = protein turnover.

| Level | Formula (P per gene) | Worked value given |
|---|---|---|
| DNA replication, bacteria | 101 Lg | |
| DNA replication, haploid eukaryote | 263 Lg | |
| DNA replication, diploid eukaryote | 526 Lg (about 5.2 times bacteria) | |
| RNA, bacteria | 2 Nr Lg (23 + delta_r t) | 1.0 kb transcript, Nr = 1, delta_r = 10 per hour, t about 0.7 h: about 6 x 10^4 P |
| RNA, eukaryote | Nr (46 Lr,mat + 2.17 delta_r t Lr,pre) | 2 kb transcript: about 1.5 x 10^5 Nr P; adding 5 kb of introns: about 2.8 x 10^5 Nr P |
| Protein | Np Lp [(cAA - 1) + 5 delta_p t], cAA about 25 P per amino acid at high growth | |

All [page]. Protein-level cost is about 125 times the RNA-level cost as t goes to 0, and about 600 times as t goes to infinity. [page] Typical order: DNA cost < RNA cost < protein cost, one to two orders of magnitude between levels. [page]

### 1.3 Share of the cell's budget (fractional cost s_c)

- Bacterium, V = 1: DNA level about 4 x 10^-9 per base. A 10-base insertion is about 4 x 10^-8; a 1,000-base insertion about 4 x 10^-6. [page]
- Yeast-sized haploid, V = 100: DNA level about 10^-10 per base. 10 bases about 10^-9; 1,000 bases about 10^-7. [page]
- Diploid, V = 2,500: DNA level about 10^-11 per base. A 10^5-base segment about 10^-6. [page]
- Eukaryote protein level, Lp = 300, Np = 25,000: about 8 x 10^-5 at V = 100 and about 3 x 10^-6 at V = 2,500. [page]
- E. coli, total cost of a gene (all three levels): 10^-7 to 10^-3 for almost all genes (absolute 10^3 to 10^8 P). [page]
- Fractional costs are generally higher in bacteria and often large enough to be selected against. In eukaryotes costs fall with cell volume at all three levels; absolute per-gene costs are mostly above 10^6 P and in large multicellulars many exceed 10^8 P. [page]

### 1.4 Carrying a gene that is not expressed

No separate figure. The paper counts the replication cost of any DNA segment, "even if nontranscribed", so the DNA-level numbers above apply (101 Lg P in bacteria). By the paper's formulas a gene with no transcripts adds no RNA or protein cost; this is the extract's inference, not a stated result. [page] Costs of DNA repair are said to be about an order of magnitude smaller than the replication costs and are ignored. [page]

### 1.5 The smallest cost selection can see

Selection acts if |s_n| > 1/N_e (haploid) or 1/(2 N_e) (diploid), where s_n = s_a - s_c is the benefit minus the cost. Bacteria (N_e above 10^8) can see insertions as small as about 10 bases. Eukaryotes with N_e of about 10^4 to 10^6 cannot remove many gene-sized insertions on energy grounds alone. [page]

**Grade:** Demonstrated (one paper, a model with stated formulas, not a measurement). **One number with its range:** a 1 kb bacterial gene costs about 4 x 10^-6 of the cell's cycle budget at the DNA level and up to 10^-3 in total for the most expensive E. coli genes; the cell costs about 2.7 x 10^10 P to build. Reader's inference for the first part is the paper's own 4 x 10^-9 per base times 1,000.

---

## 2. Effects of single mutations in single-celled organisms

### 2.1 Robert et al. 2018, Science 359:1283, E. coli mutation accumulation seen cell by cell [snippet only]

- Method: microfluidic "mother machine", single cells followed over many generations, mutations visualised. [snippet]
- About 20,000 mutations tracked. About 1% lethal. Non-lethal mutations mostly close to neutral, mean fitness cost about 0.3%. [snippet]
- Not found: the shares neutral and beneficial, and the smallest effect the method detects. The paper was not opened (HAL and PubMed returned bot-check pages; a copy on a university site exists but is a PDF and I did not fetch files). Reported.

### 2.2 Wloch, Szafraniec, Borts and Korona 2001, Genetics 159:441, yeast [page, PMC1461830; abstract-level extract]

- Method: tetrad analysis of many clones, mutations scored directly. [page]
- U = 1.1 x 10^-3 per diploid cell division for spontaneous mutations deleterious to growth rate. [page]
- Lethal changes: about 30 to 40% of scored mutations. [page]
- Non-lethal: most selection coefficients s between 0.01 and 0.05. [page]
- Detection limit: mutations with s below 0.01 "could not be detected", so U is probably an underestimate; undetected very small effects probably account for no more than about 1% of the loss of average fitness. [page]
- Not found: neutral and beneficial shares; number of mutants scored.

### 2.3 Elena, Ekunwe, Hajela, Oden and Lenski 1998, Genetica 102/103:349, random Tn10 insertions in E. coli [snippet]

- 226 mutant clones, each with one random insertion. [snippet]
- One snippet, not clearly tied to this paper's text: at least 80% had a significantly negative effect and none a significantly positive effect; mean fitness cost about 3%; distribution skewed with a long flat tail; a compound gamma plus uniform fit. [snippet]
- Not found: lethal share, resolution of the fitness assay. Insertions are large lesions, not point mutations.

### 2.4 Sarkisyan et al. 2016, Nature 533:397, one protein (avGFP, fluorescence) [page, PMC4968632; extract]

- Library: 56,086 nucleotide sequences, 51,715 protein sequences; 1,114 protein sequences and 1,336 nucleotide sequences carry a single mutation. [page]
- At least 75% of single mutations deleterious to fluorescence; 9.4% gave more than a fivefold decrease. [page]
- Estimated share of neutral mutations 0.23. [page]
- Error rates of the sort: false negative 0.08% (wild type) and false positive 0.24% (known dark genotypes); no detection limit in effect size given. [page]
- Fully dark single mutants: not reported as a share. Most genotypes with five or more missense mutations were dark. [page] A search summary says two versions of the text (abstract: four mutations; main text: five) disagree. [snippet]
- This is one protein's fluorescence, not cell fitness.

### 2.5 Sanjuan, Moya and Elena 2004, PNAS, single-base changes in a virus [not opened]

PNAS answered with HTTP 403. Not found. [memory only; I do not give a number]

### 2.6 Eyre-Walker and Keightley 2007

Not opened here; note 87 section B3 holds a snippet. Not found.

**Where the sources disagree:** lethal share about 1% (E. coli, point and other mutations in a cell-by-cell line) against about 30 to 40% (yeast, tetrad scoring, mutations that reached scoring). Both are Reported at this level of reading, and the methods differ (what kinds of mutation arise, and when lethals are scored); the extracts do not say which causes the gap.

---

## 3. Lenski, Ofria, Collier and Adami 1999, Nature 400:661, and Avida

- Lenski et al. 1999: only the abstract level was reached through a search summary. Complex organisms were more robust than simple ones to the average effect of single mutations; interactions among mutations were common and mostly gave higher fitness than a multiplicative expectation, mainly in complex organisms. [snippet] The Nature page redirected to a login; not followed. **Shares lethal, harmful, neutral, beneficial: Not found.**
- A different Avida paper, opened as `ar5iv` text (quant-ph/0301075, "Selective pressures on genomes in molecular evolution", Adami, not the 1999 paper) [page extract]:
  - Mutation rate: per instruction copied per organism; sets I to IV at 0.75%; sets V to VII at 0.5%, 1.0%, 1.5%. [page]
  - Ancestor length 20 instructions (except set I); length variable except in sets V to VII, which were held at 100 instructions. [page]
  - "Neutral" means fitness changed by less than 1/N, N = 3,600 organisms (so the detection limit is population-size dependent). Neutrality is the share of mutations that are neutral or beneficial. [page]
  - Reader's inference (the extract's arithmetic): 0.5% to 1.5% per instruction at 100 instructions is about 0.5 to 1.5 mutations per genome copy.
  - The text gives no shares lethal, deleterious, neutral, beneficial; neutrality is only drawn in a figure. [page]
- A snippet from another Avida paper says most mutations in Avida are deleterious or neutral and a small share raise fitness; no number. [snippet]

---

## 4. Banzhaf 2003 (ARN) [not opened]

Not read. The paywalled ECAL 2003 paper (LNCS 2801) and the GPTP chapter gave only catalogue records and snippets: network reproduces heterochrony, evolution, stability, varied dynamics, including point attractors, damped oscillation and heterochronic control; a later paper says the network is coded as a sequence of 32-bit values. [snippet] The exact match rule is in note 87 section A1.1 (from Nicolau, Schoenauer and Banzhaf 2010), not repeated. **Not found:** anything new from the 2003 text.

Two other artificial-genome papers were reached and are different models, not Banzhaf's:
- Rohlf and Winkler 2009 (arXiv 0908.3610), a model "originally introduced by Reil (1999)": point mutations have strongly non-linear effects on network wiring; structurally neutral mutations occur; under stabilising selection robustness to single-base mutations and to perturbed initial states emerges together. No numbers in the abstract. [page, abstract only]
- Ar5iv 0804.4714 (digit-string genomes; sections I, II.A, III.A to D, IV read as an extract): base 4 digits, promoter such as 01010; a transcription factor binds where its translated digit string is found exactly in the genome; activating or inhibiting by whether the digit cross-sum sg is above half the maximum; random threshold dynamics with weights +1 or -1, threshold 0, synchronous updates, limit cycles. Evolved: 64 genes, a fixed-point target with at least 5 other attractors, per-base mutation probability pm, a mutant kept only if it still reaches the target within 200 iterations; fluctuation robustness and mutational robustness correlated positively and could be held only for a finite number of generations. Genome size fixed; duplication not used. [page]

---

## 5. RAevol (Beslon, Parsons, Sanchez-Dehesa, Pena, Knibbe 2010, BioSystems 102:32) [not opened]

The HAL page returned a bot-check page. From search summaries only:
- RAevol extends Aevol; proteins can have metabolic or regulatory activity; the model qualitatively reproduces prokaryote scaling laws, attributed to differences in spontaneous mutation and rearrangement rates, not lifestyle; an indirect selection for robustness constrains genome size. [snippet]
- Number of transcription factors grows faster than number of genes as the mutation rate falls; super-linear growth of transcription factors; hypotheses for "pure" transcription factors. [snippet]
- **Not found:** how a protein matches a gene (what with what), the strength formula, counts of genes and links, what the organism was selected for, mutation rates, network size against variability of the environment. Note 87 section A2 holds Aevol without regulation.

---

## Table 1. Numbers judged most solid (all from extracts or snippets, none from raw text)

| Quantity | Value | Organism, conditions | Tag |
|---|---|---|---|
| Growth cost of a cell | C_G = 26.92 V^0.97 x 10^9 P per cell (about 2.7 x 10^10 at 1 cubic micrometre) | cell-size scaling, 20 degrees C | page |
| Maintenance | C_M = 0.39 V^0.88 x 10^9 P per cell per hour | same | page |
| DNA replication per base | 101 P (bacteria), 263 P (haploid eukaryote), 526 P (diploid) | | page |
| Fractional cost of a base | 4 x 10^-9 (V = 1), 10^-10 (V = 100), 10^-11 (V = 2,500) | | page |
| Total cost of an E. coli gene | 10^-7 to 10^-3 of budget (10^3 to 10^8 P) | E. coli | page |
| Protein cost over RNA cost | about 125 to 600 times | | page |
| Smallest selectable cost | 1/N_e (haploid); bacteria N_e above 10^8 | | page |
| Yeast deleterious mutation rate | U = 1.1 x 10^-3 per diploid division; lethal about 30 to 40%; s mostly 0.01 to 0.05; limit s about 0.01 | S. cerevisiae, tetrad scoring | page |
| E. coli mutation effects, cell by cell | about 1% lethal; mean non-lethal cost about 0.3% | E. coli, mother machine | snippet |
| GFP single mutants | at least 75% deleterious; 9.4% over fivefold loss; neutral estimate 0.23 | avGFP fluorescence, not cell fitness | page |
| Avida rate | 0.5 to 1.5% per instruction (about 0.5 to 1.5 per 100-instruction genome); neutral means change below 1/3,600 | Avida, Adami's sets | page |

## Not found

- Lenski et al. 1999 shares of lethal, harmful, neutral, beneficial, for simple and complex digital organisms.
- Robert et al. 2018 shares neutral and beneficial, and its detection limit (only a snippet).
- Elena et al. 1998 lethal share and assay resolution; Sanjuan et al. 2004 any number; Eyre-Walker and Keightley 2007 microbial shares.
- Banzhaf 2003 text; RAevol rules, counts and rates.
- A bacterium's total cost of a gene as a measured figure (the paper's values are model outputs).

## Sources

- Lynch M, Marinov GK. 2015. The bioenergetic costs of a gene. PNAS 112:15690. https://pmc.ncbi.nlm.nih.gov/articles/PMC4697398/ [page]
- Wloch DM, Szafraniec K, Borts RH, Korona R. 2001. Genetics 159:441. https://pmc.ncbi.nlm.nih.gov/articles/PMC1461830 [page]
- Sarkisyan KS et al. 2016. Nature 533:397. https://pmc.ncbi.nlm.nih.gov/articles/PMC4968632 [page]
- Adami C et al., ar5iv quant-ph/0301075. https://ar5iv.labs.arxiv.org/html/quant-ph/0301075 [page]
- Rohlf T, Winkler CR. 2009. arXiv 0908.3610. https://arxiv.org/abs/0908.3610 [page, abstract]
- Digit-string genome model, arXiv 0804.4714. https://ar5iv.labs.arxiv.org/html/0804.4714 [page]
- Robert L et al. 2018. Science 359:1283, doi 10.1126/science.aan0797 [snippet]
- Elena SF et al. 1998. Genetica 102/103:349 [snippet]
- Lenski RE, Ofria C, Collier TC, Adami C. 1999. Nature 400:661 [snippet]
- Beslon G et al. 2010. BioSystems 102:32, doi 10.1016/j.biosystems.2010.07.009 [snippet]
- Banzhaf W. 2003. ECAL, LNCS 2801, and GPTP chapter [snippet]

---

## Added by the lead, 5 Dec 2026: Lynch and Marinov 2015 read, and what this note means for the law of heredity

**What the lead read.** The main text of Lynch and Marinov 2015 from its PubMed Central page
(PMC4697398), whole, without the supplement. The page's formulas and the numbers set inside
them did not come through as text. So the relations below that the paper writes in words are
confirmed by the lead; the figures in section 1 above that sit inside formulas (101 P a base,
the two scaling laws, the shares of 4 x 10^-9 and so on) rest on the reader's extract alone.

**Confirmed in the paper's own words.**

- The costs are computed, not measured for any gene: the cell's budget from chemostat
  studies (resource used against growth rate), each level's cost from the biochemistry of
  the steps, the numbers of molecules from surveys of single cells.
- A cell growing fast spends nearly all of its budget on building the daughter; upkeep
  passes building only when a cycle takes more than about 69 hours (at 20 degrees C).
- Cost at the DNA level < at the RNA level < at the protein level, with one to two orders
  of magnitude between each. The protein level costs about 125 times the RNA level in fast
  growth and about 600 times in slow growth.
- The protein-level cost has two parts: one paid once for each cycle, in proportion to the
  number of molecules kept and their length (the making of the amino acids is the larger
  part of it), and one for replacing molecules that decay, in proportion to the cycle's
  length. Proteins decay at 0.1 to 0.9 an hour in bacteria; messenger RNA at about 10 an
  hour.
- Whether selection can act on a cost is set by the population: the cost must exceed about
  one over the effective population size. Bacteria (above a hundred million) are held to
  lean genomes by costs of a few bases. Eukaryotes with ten thousand to a million are not,
  and DNA that is carried or even transcribed without use is not removed; only what is
  translated costs enough to be seen.

**What the lead takes from it.**

1. **The cost of a gene is the cost of its product, and the cost of a product is mostly the
   matter it is made of.** This settles the direction of the open point at the end of note
   86 (products that only steer and are charged in energy alone). The law should charge a
   product in proportion to the amount held, once for each cycle through dilution by growth,
   and again for what decays. Holding products as amounts of the unit's own built matter
   does this with no constant of ours, and is what cells do (protein is 55% of dry mass).
   Whether products are built matter or a charge equal to it is decided when the law is
   worked; a charge in energy alone that is small beside the matter is not supported.
2. **In a world of about a thousand units, selection cannot see a cost smaller than about a
   thousandth of the budget.** By the paper's argument our units stand where eukaryotes
   stand, not bacteria. Two consequences:
   - A cost for carrying a gene that is not expressed, at anything like the real share
     (about a millionth of the budget for a gene by the reader's extract), would do nothing.
     Genome length will not be held by cost. It is held by the load of mutations (note 87)
     or it grows; the stated, measured limit of genes for each genome stays a candidate,
     and a carrying cost large enough to be seen would be our hand and is not proposed.
   - Expression that is useless and small will not be removed either. This is how real
     populations of that size behave, so it is not a fault to be mended. It is something
     the recorder must be able to show: the share of a unit's products that change nothing.
3. **The upkeep part is small in fast growth.** A decay rate for products adds a cost that
   matters only when a unit grows slowly. In our units a generation is about 1,400 steps and
   starving units live much longer, so decay of products is where slow growth is made costly.
   The size of the decay is a number of ours, to be set with the others by choice 7.
4. **The measured shares of mutation effects in section 2 cannot yet serve as a target.**
   One per cent lethal (E. coli, a snippet) and 30 to 40 per cent lethal (yeast) are not
   shares of the same thing: the yeast figure is of the mutations that had a detectable
   effect on growth. Neither paper was read. If plan check 8 takes a measured share as the
   sharper form of choice 5's first test, Robert et al. 2018 is read by the lead first.
5. **Still not read by anyone:** Banzhaf 2003, Aevol with regulation, Lenski et al. 1999.
   Note 87 holds Banzhaf's rule from a later paper. None of the three is needed for the
   law's form; they bear on what to expect from it.
