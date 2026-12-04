# Research note 86: the quantities of gene regulation in single cells. The input function of one gene (Hill coefficients, dynamic range, two regulators on one promoter), binding strength against site match (energy per mismatch, site length, copies, crosstalk), times (messenger RNA and protein lifetimes, response times), costs of expression, what a cell is made of, how a cell decides to divide and holds its size, and global regulation by internal state (ppGpp, cAMP)

**What was asked, and what was read.** Seven questions, bacteria first and yeast second: (1) the
input function of one gene, how two regulators combine, and whether threshold or piecewise-linear
approximations were compared with measured functions; (2) binding strength against how well a site
matches, and spurious binding; (3) lifetimes and response times; (4) costs of expression; (5) shares
of dry mass and of the proteome; (6) the decision to divide and the control of size; (7) global
regulation by the cell's own state. Notes 55 (sections 1 and 2: the mechanism, motifs, kernels,
Boolean networks) and 57 (a single cell's chemistry, sensing, memory) are not repeated; where they
hold a figure it is cited by number. Note 55 section 1.4 already holds gene and TF counts for human
and for bacteria in general (3 TFs of 504 genes up to 801 of 7,717; quadratic scaling); this note adds
only E. coli and yeast counts. The note reports what sources say. It designs and recommends nothing.
Anything marked "reader's inference" is my own arithmetic from a quoted number, not a statement of the
source. Today is 4 Dec 2026. The organism of each number is named in each line.

**Tags.** `[page]` = a page opened through the fetch tool, which returns an extract written by a small
model, not the raw page. `[abstract]` = abstract page only. `[snippet]` = a search-result summary
written by the search tool, not the source text. `[recalled]` = from my own memory, no source opened
(none is used as a finding below; where a number was only recalled I say so and list it as not found).
Grades: Established (several independent sources), Demonstrated (a named study), Reported (one
source, not checked), Argued (reasoned, not measured), Not found.

**How much rests on extracts and summaries: nearly all of it.** There is no full text of any primary
paper in this note. The PubMed Central site returned a browser-check page to the fetch tool on every
try (Setty 2003, Kaplan 2008, Buchler 2003, Friedlander 2016, Taheri-Araghi 2015 and others), and I did
not work round it. Nature, Springer and PNAS pages redirected to a sign-in cookie step or refused (403)
and I did not follow them. Most PDFs came back as binary. Two kinds of open copy did work: arXiv
abstract pages and the "ar5iv" text renderings of some arXiv papers, and the BioNumbers book pages. So
the best-read primary sources are Gerland, Moroz and Hwa 2002 (ar5iv extract), Friedlander et al. 2016
(ar5iv extract, first 100,000 of 203,749 characters), Mayo et al. 2006 (PLOS page), a 2015 arXiv
commentary on the adder, and a Caulobacter shape paper on arXiv. For everything else the content
comes from search summaries, which can be wrong in detail. Each such number is tagged `[snippet]` and
should be treated as a pointer to a source, not as a checked value. Some search summaries also
disagree with each other about what a paper contains; those cases are marked.

---

## 1. The input function of one gene

### 1.1 What the sources say about the shape of the curve (bacteria)

- **Lac promoter, steepness and range, one source.** In a fit to the response to the inducer IPTG
  (E. coli, a lac promoter reporter), the Hill coefficient was about 4.5 and the overall fold change
  about 1,200. The authors noted that this steepness is much higher than basic biochemistry predicts,
  tested whether sugar transport explained it (a lacY deletion strain), and used the Hill function
  only as a descriptive tool [snippet: search summary of Kuhlman, Zhang, Cox, Hwa and colleagues,
  arXiv q-bio/0703056; the arXiv abstract page itself holds no numbers, [abstract]]. Grade: Reported.
- **Why 4.5 is more than one binding step gives (Argued by the sources).** The same abstract says that
  after removing "extraneous factors" that altered lac expression, the behaviour was explained by a
  thermodynamic model with a cooperative interaction between CRP and LacI-mediated DNA looping, with
  CRP raising the sensitivity of the response to inducer [abstract: arxiv.org/abs/q-bio/0703056].
- **The same abstract disagrees with the 2003 map.** It states that an earlier in-vivo study (Setty et
  al., 2003) found disagreement with expected behaviour, and attributes it to those extra factors
  [abstract]. A search summary reports the later paper as saying Setty et al. had found "gross
  disagreement between the observed promoter activities and the expected behavior based on the known
  molecular mechanisms" [snippet]. My reading of the two summaries: they report the dispute from
  different sides, and I could not tell from them which paper's curve is the better measure of the
  classic lac promoter. Grade: Not settled.
- **The 2003 map itself.** Setty, Mayo, Surette and Alon (PNAS 100:7702) measured the lacZYA input
  function with GFP reporters over about a hundred combinations of the two inducers (cAMP for the
  activator CRP, IPTG for the repressor LacI), and said a model of CRP and LacI binding matched it
  [snippet]. The inducer ranges used by the same group in the 2006 follow-up were cAMP 0 to 20 mM and
  IPTG 0 to 200 micromolar, 88 combinations in all [page: Mayo et al. 2006, PLOS Biology
  10.1371/journal.pbio.0040045]. That page gave no Hill coefficients, half-maximal concentrations or
  fold ranges in numbers (the model uses symbols n for CRP and m for LacI cooperativity). Not found:
  the numeric Hill coefficient and half-maximal IPTG of the 2003 map.
- **Simple repression as a Hill function.** Garcia and Phillips (PNAS 2011) tested the simple
  repression model over a fold change spanning nearly four orders of magnitude and a repressor copy
  number spanning about two orders of magnitude, and inferred in-vivo binding energies and a census of
  the lac repressor [snippet]. Not found: the energies and counts themselves (I did not read the
  paper). Gerland et al. give lac repressor as about 10 copies per cell with under 10% unbound in
  vivo (section 2.1 below). A later (2018) paper is summarised as arguing that a Hill fit describes one
  data set but does not extrapolate, and as summarising a response by its dynamic range, its EC50 and
  the effective Hill coefficient at the midpoint [snippet: Razo-Mejia et al., via search]. A 2024
  arXiv paper derives that for a weak promoter the fold change of a thermodynamic model "closely
  tracks" a Hill function, and that promoter strength and TF-TF interactions decide whether a Hill
  fit reflects the underlying biochemistry [abstract: arxiv.org/abs/2403.01702]; the page held no
  numbers.
- **Negative autoregulation, the one measured effect on a curve's use.** In E. coli, negative
  autoregulation cut the rise time (time to reach half the final level) to about one fifth of a cell
  cycle, against about one cell cycle for a gene with no self-regulation (Rosenfeld, Elowitz and Alon,
  J Mol Biol 2002) [snippet]. The same summary says negative autoregulation appears in over 40% of known
  E. coli transcription factors [snippet]. A 2014 arXiv paper is summarised as noting that the 2002
  result assumed no leaky expression of the self-repressed gene [snippet; the summariser's reading of a
  commentary]. See also 3.4.

**One number with its range (question 1, bacteria, one gene, one regulator):** Hill coefficient about
4.5 at fold change about 1,200, lac promoter with IPTG, E. coli, one study [snippet], Reported; the
authors themselves caution it is higher than one binding step predicts.

### 1.2 Dynamic range and leakiness

- **Fold change of the lac operon.** About 1,200 [snippet, as above]. Garcia and Phillips: fold change
  tested over nearly four orders of magnitude, by varying repressor copies and operator strength
  [snippet]. Nothing in the pages I opened gives a "fully on over fully off" ratio for any single named
  promoter in a table I could read.
- **Leaky transcription is used.** Note 55 section 1.2 records that a little leaky lac transcription
  lets a trace of permease reach the membrane so the cell can detect lactose. That is not repeated.
- **Yeast, GAL1.** A review-style source attributes to earlier work that induced versus uninduced YFP
  under the GAL1 promoter differed by an average of 33 to 37.5 fold, with a bistable region at 0.06 to
  0.3% (weight per volume) galactose (2005), and induced to uninduced ratios of 40 up to 330 with
  bistability at 0.1 to 0.4% galactose in a later paper from the same group (Acar et al., 2010) [snippet;
  the source attributes both figures to the cited papers; I did not open them]. Grade: Reported, and the
  two figures differ by a factor of ten at the top end.
- **Hill coefficients in yeast.** A galactose-network model uses a Hill coefficient of 2 for
  Gal4-mediated induction [snippet; a modelling choice, not a measurement]. In a synthetic yeast GAL1
  library, repressor-engineered variants were fitted with h = 6.67 and h = 11.13, and the authors judged
  the second too high for a molecular reading [snippet: appendix of a promoter-engineering paper].
  Gertz, Siggia and Cohen (Nature 2009): percent repression by the repressor Mig1 against the number of
  Mig1 sites in a synthetic yeast promoter fitted by a Hill coefficient of 3.4 plus or minus 0.25 with
  a half-maximal site number about 1.8, assuming full repression at five sites; a fit with n = 1 was
  substantially worse. A Hill coefficient here counts sites, not repressor concentration [snippet].
  Grade: Demonstrated (for Mig1 in that library only).

**One number with its range (question 1, yeast):** induced over uninduced, GAL1 promoter, 33 to 37.5 up
to 40 to 330 fold, S. cerevisiae [snippet], Reported. Not found: a single agreed Hill coefficient of
a natural yeast promoter in response to a regulator concentration.

### 1.3 Two or more regulators on one promoter

- **Lac, two inputs (CRP and LacI).** Note 55 section 1.2 states the logic as lactose AND NOT glucose.
  Mayo et al. 2006 found that 12 point-mutant variants (each with 3 to 9 point mutations) of the 113-base
  pair regulatory region showed AND-like, OR-like and single-input switch input functions; 62 variants
  were isolated, 25 (about 40%) gave a detectable signal, 12 unique ones were mapped [page: Mayo et al.
  2006]. The page says that of the 16 two-input Boolean gates only 6 are realisable by this kind of
  promoter and 10 are not [page; this is the extract's wording of the paper's argument, grade
  Demonstrated for the gates found]. Reading: a few point mutations move the function between gate
  types, and the fold change for shutoff in a case without the O2 operator was "about 5-fold weaker"
  [page].
- **19 sugar genes (Kaplan, Bren, Zaslaver, Dekel and Alon 2008, Mol Cell 29:786).** The two inputs were
  cAMP and a sugar; the 2D input functions of 19 E. coli sugar-utilisation genes were mapped at high
  resolution in living cells. The shapes varied widely although the circuit is similar; some were
  non-monotonic (peaking at an intermediate signal level); most showed "separation of variables", that
  is the function is approximately a product of two single-input functions [snippet]. A commentary
  describes the finding as non-Boolean and often non-monotonic logic [snippet]. Grade: Demonstrated.
  Not found: how many of the 19 were separable, and the Hill coefficients (I could not open the paper).
- **Buchler, Gerland and Hwa 2003 (PNAS 100:5136).** The authors state that bacterial transcription can
  carry out many of the logic functions seen in higher cells, by specific protein-DNA binding plus weak
  protein-protein interaction, with binding-site strengths and positions fixing the function; they
  describe the machine as a Boltzmann machine and identify limits that restrict complex genome-wide
  control in bacteria [abstract: arxiv.org/abs/cond-mat/0301312; no numbers in the abstract]. The paper's
  parameters (energies, copy numbers) were not readable: the PDF came back as binary, and PMC refused.
  Not found: the numbers.
- **Cooperativity energies (from the crosstalk paper, see 2.3):** documented prokaryotic values about
  3 kT, commonly reported 3 to 5 kT, a simulated strong limit 10 kT [page: Friedlander et al. 2016
  extract].
- **Yeast.** Gertz, Siggia and Cohen fitted a thermodynamic (Shea-Ackers type) model to synthetic yeast
  promoter libraries: about 6 parameters per model fitted to an average of over 400 promoters; the
  model captured 49% of the variance in the L1 library [snippet]. Wikipedia: of 182 gene-specific
  transcription factors in S. cerevisiae, deletions of 171 were studied; about half had no strong effect
  on expression and a median of 19 transcripts changed per deletion [page: en.wikipedia.org/wiki/
  Saccharomyces_cerevisiae; the page cites a study I did not open]. Grade: Reported.

### 1.4 Threshold and piecewise-linear approximations against measured functions

- **Glass and Kauffman 1973; de Jong 2002.** Only bibliographic records were found: Glass and Kauffman,
  "The logical analysis of continuous, non-linear biochemical control networks", J Theor Biol 39:103;
  de Jong, "Modeling and simulation of genetic regulatory systems: a literature review", J Comput Biol
  9:67, a survey of directed graphs, Bayesian networks, Boolean networks and their generalisations, and
  differential equations [snippet]. The search summary could not confirm that de Jong's review treats
  piecewise-linear models, and I did not open it.
- **A direct comparison of a threshold or piecewise-linear function with a measured promoter.** Not
  found. What the other sources offer instead: the lac promoter's measured Hill coefficient is about
  4.5 (above), a value near the steep end that is closer to a switch than a Hill coefficient of 1 or 2
  is [reader's inference]; the 19 sugar genes' shapes include non-monotonic ones that a monotone
  threshold function cannot describe [snippet: Kaplan 2008, as above]; and Mayo et al. report that of
  the 16 two-input Boolean gates only 6 are realised by one kind of promoter [page]. These bear on
  whether a Boolean rule fits; none tests a piecewise-linear one.
- Note 55 section 2.3 holds the random Boolean network material; not repeated.

---

## 2. Binding strength against how well a site matches

### 2.1 Energy per mismatch, length of site, copies, non-specific binding

All values in this subsection are from the ar5iv text of Gerland, Moroz and Hwa 2002 (PNAS 99:12015)
[page: ar5iv.labs.arxiv.org/html/physics/0112083; the extract is a small-model summary], bacterial
transcription factors, theory compared with measured factors. Grade: Demonstrated (a named theory
compared with several measured factors), with the caveat in the paper that the measured ones are
bacteriophage factors.

- **Energy per mismatch.** About 2 kT per additional mismatch from the best-binding sequence is the
  optimum of the model (kT is thermal energy; kT is about 0.6 kcal/mol at body temperature). The
  well-studied factors have mismatch energies of about 1 to 3 kT.
- **Length of site.** Typical bacterial binding sites are 10 to 20 base pairs; the optimal length in
  the model is 15 base pairs, and the paper says binding sequences are no longer than about 15.
- **Copies of a regulator.** Typical copies range from "a few to a few hundred per cell"; the analysis
  covers 1 to 1,000. A finding by one-dimensional sliding alone in a few minutes would need at least
  100 copies (a hypothetical estimate). Lac repressor: about 10 copies per cell, under 10% unbound
  in vivo.
- **Non-specific binding.** The energy of non-specific binding to the genome, in the model, is kT times
  ln N, about 16 kT for N about 10 million bases; that is about 10 kcal/mol for lac repressor.
- **Mismatches until binding is no better than background.** The paper reports (as a private
  communication) that non-specific binding is reached only at 4 to 5 mismatches from the best binder.
  [Reader's inference: 16 kT divided by 2 kT per mismatch is 8 mismatches. The paper's own
  4 to 5 and this 8 are not the same number; the extract did not reconcile them.] At the optimum each
  mismatch raises the binding threshold (concentration needed) nearly ten-fold.
- **Genome sizes used.** Model genome about 10 million bases; E. coli about 5 million base pairs.
- **Comparison with measured factors (Table in the paper):** free-energy offset F_b of -1.2 kT (Mnt),
  -1.6 kT (Cro), -0.8 kT (cI), against 0 in theory; information content H of 8.9 bits (Mnt), 13.5
  (Cro), 12.7 (cI), against about 10 bits in theory; non-specific energy 17 kT (Mnt, from a cited
  reference), about 16 kT (lac repressor), 16 in theory.
- **Another source for the per-base figure.** A later arXiv paper is summarised as reporting
  discrimination energies of about 2 to 4 kT per base pair, "consistent with experimental results"
  [snippet: arXiv 1505.01215, via the search that found Gerland et al.]. Grade: Reported.

**One number with its range (question 2, mismatch energy):** about 2 kT per mismatch, range 1 to 3 kT
among well-studied bacterial factors (up to 4 kT in one later source), 10 to 20 base pairs per site,
E. coli and other bacteria, Demonstrated.

### 2.2 Measured energy landscapes: Berg and von Hippel, Maerkl and Quake, Kinney

- **Berg and von Hippel.** Not opened. Not found.
- **Maerkl and Quake 2007 (Science 315:233).** They measured binding energy landscapes of four
  eukaryotic basic helix-loop-helix factors with a microfluidic method (MITOMI): over 41,000 data
  points, more than 17 devices and 464 target sequences, used to predict in-vivo function for two yeast
  factors, to test the assumption that bases contribute additively, and to test whether the basic region
  alone sets specificity [snippet]. The values of energies per mismatch and the result of the additivity
  test were not in any summary I read. Not found.
- **Kinney, Murugan, Callan and Cox 2010 (PNAS 107:9158).** From a library of partially mutated lac
  promoter sequences (region -75 to -1) partitioned by in-vivo activity and sequenced, they found the
  CRP and RNA polymerase sites de novo, estimated the sequence-dependent binding energy of each, and
  measured their in-vivo interaction energy in the bound state [snippet]. The numbers were not in the
  summary. Not found.

### 2.3 Spurious binding (crosstalk) and what limits it

All numbers from the ar5iv extract of Friedlander, Prizak, Guet, Barton and Tkacik 2016 (Nature
Communications 7:12307), the first 100,000 of 203,749 characters [page]. This is a statistical
mechanics model of every factor binding every non-cognate site, in equilibrium. Grade: Demonstrated for
the model; the energies are inputs taken from the literature. The extract did not name E. coli; it
compares prokaryotes with eukaryotes.

- **Site length:** 10 base pairs in the basic model; prokaryotes 10 to 20; eukaryotes 6 to 10.
- **Genes:** 5,000 at baseline; 20,000 for a metazoan example. Co-activated genes 2,500 at baseline.
- **Mismatch energy:** 2 kT at baseline; hydrogen-bond scale 2 to 4 kT.
- **Specificity S** (binding-site similarity; log S): baseline -10.5; prokaryotes -20 to -13;
  eukaryotes -15 to -9.
- **Crosstalk X*** (the minimum fraction of genes mis-regulated, in the model, that cell cannot go
  below by equilibrium schemes): baseline 0.23; more than 0.40 for 20,000 genes in the basic model;
  prokaryotes 1 to 10% in the basic model and under 1% with cooperativity; eukaryotes 20 to 50% basic,
  about 10% with cooperativity. Cooperativity exclusive to cognate binding 0.006; generic cooperativity
  0.064; perfect AND gate 0.07; each factor regulating 10 genes 0.08; activator plus overlapping
  repressor 0.15, plus non-overlapping repressor 0.20, plus a global repressor 0.23 (no reduction);
  mixed activators and repressors 0.14.
- **When regulation is possible at all:** the model has a regime only when S(M - Q) < 1, so the number
  of genes M is limited to about 1/S; above S = 1/(M - Q) there is "no regulation" [page; formula as
  quoted by the extract: X* = (Q/M)(-S(M - Q) + 2 sqrt(S(M - Q)))]. The extract's note that an
  AND-gate scheme needs about sqrt(2M), roughly 200 factor species for M = 20,000, is flagged by the
  extract as its own estimate, so I treat it as reader's inference of an extract, Argued.

**One number with its range (question 2, crosstalk):** minimum mis-regulated fraction 1 to 10% in
prokaryotes and 20 to 50% in eukaryotes, basic model, Demonstrated (theory). Not found: a direct
measurement of spurious-binding frequency in a living cell.

---

## 3. Times

### 3.1 Lifetimes of messenger RNA and protein against generation time

All from the BioNumbers book page "How fast do RNAs and proteins degrade?" [page:
book.bionumbers.org/how-fast-do-rnas-and-proteins-degrade/], except where marked. Grade: Established for
E. coli mRNA (several independent measurements are cited in the book and a search summary agrees), Reported
for the rest.

- **E. coli messenger RNA:** median about 5 minutes; most between 3 and 8 minutes; measured by
  blocking transcription with rifampicin. Budding yeast: mean about 20 minutes. Human cells: mean about
  600 minutes (10 hours). The page's rule of thumb: mRNA lifetime is about one fifth of the cell-cycle
  time in fast growth (E. coli about 30 minutes, yeast about 90, human about 3,000).
- **Bacterial protein:** only 2 to 7% of the proteome is actively degraded, with a half-life about
  1 hour (1960s radiolabelling). Protein lifetimes in rapidly growing bacteria exceed the cell cycle
  time. Dilution by growth is a major loss route: each division halves the copy number, and the total
  loss rate is the sum of the active rate and the dilution rate.
- **Yeast protein:** mean half-life about 40 minutes (cycloheximide chase). Human HeLa (non-dividing):
  median 36 hours over 4,100 proteins; H1299: removal rate 0.03 to 0.82 per hour, average 0.1 plus or
  minus 0.09, half-life about 7 hours. Mouse: histones about 200 days. The N-end rule for mammals
  gives under about 1 hour for some N-termini and tens of hours for others.
- **Reader's inference (arithmetic from the above):** dilution alone removes a protein at ln 2 divided
  by the doubling time, about 0.023 per minute at a 30-minute doubling, a half-life of 30 minutes;
  the E. coli mRNA median of 5 minutes is a decay rate about 0.14 per minute, six times faster. A
  50-minute-lived stable protein is therefore removed mostly by dilution at fast growth.
- **Another source.** A kinetic-model paper assumed yeast mRNA half-lives of 20 to 30 minutes and protein
  half-lives of 30 minutes to 1 hour [snippet: arXiv 1204.5941; modelling assumption, not measurement].

### 3.2 Speeds of the machinery (the delay the chain imposes)

- **E. coli, from one primary study:** transcription elongation 42 nucleotides per second and
  translation 14 amino acids per second without chloramphenicol; with chloramphenicol 27 nucleotides per
  second and 9 amino acids per second, taken by the authors to show the ribosome sets the RNA polymerase
  rate [snippet: summary of a Science paper, via BioNumbers entries BNID 108488 and 108489]. Other
  numbers from the same search: rRNA operon elongation 42 nt/s, stable RNA 85 nt/s, translation
  19.2 amino acids per second; a review range of 4 to 22 amino acids per second; the BioNumbers key
  number sheet gives polymerase 10 to 100 bases per second, ribosome 10 to 20 amino acids per second
  [snippet]. At a 24-minute doubling, translation is about 20 amino acids per second and about 10
  at slow growth [page: book.bionumbers.org, "how many ribosomes"].
- Note 55 section 1.1 holds elongation of 10 to 100 nt/s for all cells; not repeated.
- **Reader's inference:** a 1,000-codon gene (3,000 bases) at 42 nt/s takes about 70 seconds to
  transcribe and, at 14 amino acids per second, about 70 seconds to translate; the two overlap in
  bacteria. Before any copy of a stable protein has doubled it takes a cell-cycle fraction.

### 3.3 Messenger RNA and protein per gene

- **E. coli:** about 8,000 mRNA per cell in LB and about 3,000 in minimal medium by RNA-sequencing; more
  than 4,000 genes, so the mean in LB is about one per cell per gene and most genes have fewer, with
  FISH giving 0.1 to 1 per cell at slow growth [page: book.bionumbers.org, "how many mRNAs"].
  Protein: 2 to 4 million per cell (1 cubic micrometre) [page: book.bionumbers.org, "how many proteins"].
  Another source reports that half of all E. coli proteins are present at fewer than 10 molecules per
  cell and 20% at under one on average; protein and mRNA copy numbers of one gene in one cell are
  uncorrelated [snippet: Taniguchi et al. 2010, Science 329:533, via a Nature Methods highlight].
  Schmidt et al. 2016: 2,359 proteins quantified under 22 conditions; copy numbers range from about
  92,000 (Mdh on acetate) to 2 (YbhA in stationary phase) [snippet].
- **Yeast:** 20,000 to 60,000 mRNA per cell, "a few" per gene at one time [page, same BioNumbers page];
  90 to 140 million proteins per haploid cell (40 cubic micrometres) [page].
- **Reader's inference:** 3 million proteins over 4,225 genes is about 700 proteins per gene on
  average; 3,000 to 8,000 mRNA over 4,225 genes is 0.7 to 1.9 per gene; 20,000 to 60,000 over about
  6,000 genes (see 5.4) is 3 to 10 per gene.

### 3.4 Response time of a gene after its regulator changes

- **Rise time of an unregulated gene is a cell cycle.** From Rosenfeld et al.: the rise time of a unit
  with no self-regulation is about one cell cycle in E. coli; with negative autoregulation about one
  fifth of a cell cycle [snippet; the search summary is the only source; it matches the first-order
  argument that a stable product is set by dilution, 3.1]. Grade: Demonstrated.
- **Lag after a sugar switch (lac).** In a preprint on single cells, 30% induced the lac operon in under
  50 minutes after a glucose to lactose switch while 70% took between 1 and 3 hours, the difference
  tied to pre-existing lac expression; a microfluidic diauxic shift reported a lag phase of about
  20 minutes at population level [snippet]. Grade: Reported. Not found: the time from IPTG addition to
  new enzyme in single cells (the search returned a different condition).
- **Coherent feed-forward loop delay.** Note 55 section 2.1 records that the Mangan, Zaslaver and Alon
  delay times could not be found. Still not found.
- **Reader's inference from 3.2 and 3.1:** the machinery takes about a minute or two to make one copy
  of a mid-sized protein, but a stable product reaches half its final level only over about a cell
  cycle, because dilution sets the approach.
- **The fastest internal signal:** ppGpp rises on a time scale under about 5 seconds after starvation
  (7.1).

**One number with its range (question 3):** E. coli mRNA median lifetime about 5 minutes (3 to 8
minutes) against a fast-growth cell cycle of about 30 minutes; most bacterial proteins last longer than
the cell cycle and are removed mostly by dilution, with 2 to 7% actively degraded at a half-life about
1 hour. Established (mRNA), Reported (the proteome fraction).

---

## 4. Costs

### 4.1 Cost of an unneeded gene to growth

- **Direction and size, bacteria.** One review-style source says that in theory a useless protein costs
  a fraction of growth equal to the fraction of all protein it makes up (a coefficient of 1), and that
  the measured fitness cost of a useless and harmless protein is about 1 to 2 times that fraction in
  laboratory environments [snippet: a summary found with search on O'Brien, Utrilla and Palsson 2016].
  Same source: unused-protein cost accounts for over 95% of the variance in growth rates of E. coli over
  16 environments (O'Brien et al.). Grade: Reported (one search summary, two papers behind it).
- **Scott, Gunderson, Mateescu, Zhang and Hwa 2010 (Science 330:1099).** A theory of the interdependence
  of growth and expression that accounts for the effect of translation-inhibiting antibiotics on gene
  expression and the effect of gratuitous protein expression on growth; tested on a mutant with slower
  ribosomes and one that overproduces a useless protein [snippet]. The proportionality of the growth
  loss to the useless fraction is "predictable and linear" [snippet: O'Brien et al. citing it]. I did
  not find the slope in a source I read. Not found: the number in the paper.
- **Dekel and Alon 2005 (Nature 436:588).** They measured the growth burden (cost) of making and
  keeping the Lac proteins and the benefit when lactose is present; the fitness function (benefit
  minus cost) has an optimal expression level in each lactose environment, and cells evolved to near
  the predicted optima. One source reports that the cost is a concave function of expression, and the
  cost per protein seems to increase with the amount made [snippet; the search failed to confirm
  a figure such as "0.1% per percent", so none is stated here]. Not found: the numeric cost.
- **Stoebel, Dean and Dykhuizen 2008 (Genetics 178:1653).** The cost of constitutive lac expression
  is "associated with the process of making the lac gene products" (transcription and/or translation),
  not with the protein itself or its waste of amino acids, in all environments tested; permease
  activity could be costly or beneficial depending on the environment [abstract: scholarship.
  claremont.edu/hmc_fac_pub/844; no numbers]. A later study of 27 redesigned operons is summarised as
  finding that permease activity, which relates linearly to cost, is the major burden [snippet]. These
  two disagree about what part of the cost is the process and what part is the product.
- **Kafri, Metzl-Raz, Jona and Barkai 2016 (Cell Reports 14:22), yeast.** Using mCherry overexpressed
  at varying copy number and a destabilised-mRNA library to separate the two steps, transcription
  dominated cost under low phosphate, translation under low nitrogen, both in rich medium; cells forced
  to make protein grew larger and raised their own protein, which the authors read as limited
  competition for shared resources; on a non-fermentable carbon source limitation was mapped to
  translation initiation [snippet]. Not found: the percent growth rate per percent of protein.

### 4.2 Energy cost of a gene

- **Lynch and Marinov 2015 (PNAS 112:15690).** Relative to a cell's lifetime ATP need, the cost of a
  gene at the DNA, RNA and protein levels falls as cells get larger, in bacteria and eukaryotes; the
  authors conclude the burden of a gene is generally no greater in larger cells, and so there is no
  energetic barrier to genome complexity [snippet]. A press summary gives that bacteria need about
  100 million ATP over their lives and ciliates more than 1,000 times that [snippet; the summary does
  not say whether "lives" means one cell cycle]. Critics (Lane and Martin) argue that energy supply
  was not considered; the authors reply that they derive the three costs and divide by lifetime
  energy use and cell division time [snippet]. The sources I could read held no per-gene ATP figure.
  Not found: ATP per gene, share of the budget per gene, ATP per amino acid. (A recalled figure of
  about 4 to 5 ATP per amino acid was not confirmed and is not used.)
- **The lecture slide** that lists the protein-level cost as "ATPs per residue x steady-state number of
  proteins per gene x length" came back as binary and was not read; the search summary showed only
  that formula [snippet].

### 4.3 Carrying DNA that is not expressed

Not found in the sources read. Lynch and Marinov's DNA-level cost is included in the paper's decline
with cell volume [snippet] but no figure was seen. The BioNumbers pages say that about 12% of the
E. coli genome (4.6 million base pairs) is non-coding [page: book.bionumbers.org, "how many genes"],
and that DNA is about 3% of E. coli dry mass (5.1). Nothing found on the growth cost of unexpressed DNA.

**One number with its range (question 4):** growth cost of a useless, harmless protein about 1 to 2
times its share of the total protein, laboratory E. coli, Reported (one summary). Not found: percent of
growth per percent of protein for the lac proteins, for yeast, and any ATP per gene figure.

---

## 5. What a cell is made of

### 5.1 E. coli, shares of dry mass

From the BioNumbers book page [page: book.bionumbers.org/what-is-the-macromolecular-composition-of-the-
cell/]: for E. coli at a 40-minute doubling in glucose minimal medium at 37 degrees C, as approximate
percent of dry mass: protein about 55%; RNA about 20% (ribosomal RNA more than an order of magnitude
above all mRNA); mRNA about 1%; lipid about 10%; DNA about 3%; the remainder (polysaccharides,
metabolites, ions) unstated. Dry mass about 300 femtograms per cell. The page says composition
"changes with growth rate but not as significantly" as volume and mass per cell, which change
"several fold", and gives no numbers for the change. Grade: Established for protein (55% appears in
several sources in the search results; one gives 55 with a range of 42 to 76 across a table of cell
types [snippet]).

### 5.2 How the shares change with growth rate

- **Ribosomes.** At a 24-minute doubling, 72,000 ribosomes per cell, over a third of dry mass; ribosomal
  RNA about 85% of the cell's RNA [page: book.bionumbers.org, "how many ribosomes"]. A source reports a
  measured ribosomal mass fraction of 30% at a 20-minute doubling [snippet]. A preprint is summarised
  as giving a translation-limited maximum of about 7 minutes per doubling, assuming all protein were
  ribosomes (a bound, not a measurement) [snippet].
- **The growth law, in form.** The mass fraction of ribosomal proteins rises linearly with growth rate
  when nutrient quality sets the rate, independent of the nutrient: phi_R = phi_R_min + lambda over
  kappa_t, where kappa_t is proportional to translation speed; the intercept is not zero; a second
  line with negative slope applies when growth is slowed by a translation inhibitor, bounded by a
  maximum phi_R_max [snippet: several search summaries of Scott et al. and later papers]. The values of
  the intercept and the maximum (recalled as about 0.07 and 0.55) were NOT confirmed by any source I
  read and are not used. Not found.
- **Proteome sectors (Hui, Silverman, Chen, Erickson, Basan, Wang, Hwa and Williamson 2015, Mol Syst
  Biol 11:784).** Quantitative mass spectrometry of about 1,000 E. coli enzymes in several limiting
  conditions; coarse-grained sectors, each with a linear relation to growth rate; the growth-rate
  dependent sectors make up about half of the proteome by mass; a flux-matching model with two
  effective parameters [snippet]. Another summary names the sectors as a growth-rate independent core Q,
  a ribosomal sector R and a metabolic sector P (which holds transporters and catabolic and anabolic
  enzymes) [snippet: Scott, Klumpp, Mateescu and Hwa 2014].
- **Cell size.** Mean size scales exponentially with the nutrient-set growth rate (the 1958 law of
  Schaechter and co-workers) [page: arXiv 1504.00043 commentary]. Cooper and Helmstetter and Donachie:
  replication initiates at about a constant mass per origin, so size rises with growth; this is
  contested, since a 1994 study found initiation mass depends on growth rate and a later paper found
  Donachie's relation does not hold in its data [snippet]. DNA: Dennis and Bremer 1974 found
  RNA to DNA, RNA to protein and protein to DNA ratios linear in growth rate above about 1.2 doublings
  per hour [snippet]; the per-cell table of Bremer and Dennis 1996 was not opened. Not found: the
  numbers by doubling time.

### 5.3 Share of the proteome that is regulators, transporters, ribosomes, enzymes

Ribosomal and ribosome-affiliated proteins, a third of dry mass at fast growth (5.2). The sector papers
do not give a percentage for transcription factors or sigma factors separately [snippet]. Low-copy:
half of E. coli proteins under 10 per cell [snippet, 3.3], and a typical regulator is "a few to a few
hundred per cell" with lac repressor about 10 [page: Gerland 2002]. Not found: a proteome mass
percentage for regulators or for transporters.

### 5.4 Numbers of genes and of transcription factors (E. coli and yeast; what note 55 lacks)

- **E. coli K-12:** genome 4.6 million base pairs; 4,225 genes (best current count); about 12% non-coding
  [page: book.bionumbers.org, "how many genes"]. Not found: the number of E. coli transcription factors
  in a source I read (the "some hundreds" figure is only recalled and not used).
- **Yeast:** genome about 12.16 million base pairs; 6,275 genes of which about 5,800 are believed
  functional; 16 chromosomes; 182 gene-specific TFs counted in a deletion study [page: Wikipedia
  Saccharomyces cerevisiae].
- **CRP regulon, E. coli:** more than 100 genes [page: Wikipedia, CRP]; a microarray study found 176
  operons activated by CRP in vitro and 16 repressed; a genome-wide prediction gave 195 known plus 183
  new target operons, at least 378 promoters [snippet]. Grade: Reported.
- **Yeast storage and macromolecules:** see 5.5.

### 5.5 Yeast

- Protein about 45% of dry mass, glycogen 8.4%, trehalose 0.8%, RNA 6.3%, lipid 2.9% in a glucose-limited
  anaerobic chemostat at dilution 0.1 per hour (a 1995 source quoted on BioNumbers); a literature
  summary gives protein 51% (40 to 60), RNA 11% (6 to 12), carbohydrates 27% (17 to 50), lipid 7% (3 to 8)
  [snippet]. BioNumbers book: protein about 40% of dry mass in yeast, 55% in E. coli; water about 60%
  against 70% [page: book.bionumbers.org, "how many proteins"].
- Growth rate: in glucose-limited chemostats protein and RNA rise roughly linearly with dilution rate at
  the cost of storage carbohydrate: protein from 420 to 530 mg per gram biomass, RNA from 93 to 113 mg per
  gram; over dilution rates 0.1 to 0.4 per hour trehalose fell from 33 to 8.6 mg per gram and glycogen
  from 150 to 93 [snippet: BioNumbers entries]. One modelling convention assumes no change with growth
  rate, which the chemostat data contradict [snippet]. Grade: Reported.

**One number with its range (question 5):** E. coli at a 40-minute doubling: protein 55, RNA 20, lipid
10, DNA 3, mRNA 1 percent of dry mass; ribosomes more than one third of dry mass at a 24-minute doubling.
Established for the first, Reported for the rest. Not found: wall and storage shares for E. coli; a
proteome percentage for regulators.

---

## 6. How a cell decides when to divide, and how its size is held

### 6.1 The adder, sizer and timer

- **Definition used by the sources.** Added size = a times birth size + Delta; slope a of +1 is a perfect
  timer, -1 a perfect sizer, 0 a perfect adder; under symmetric division newborn size converges to
  Delta over (1 - a) when -1 < a < 1 and Delta > 0 [page: arXiv 1504.00043, "Cell-size maintenance:
  universal strategy revealed", ar5iv text; a commentary, not a primary paper].
- **Measured slopes [page, same]:** E. coli about 0 (perfect adder); Caulobacter crescentus +0.21 to
  +0.33 (a timer would give +0.8; cells divide at about 1.8 times birth size); budding yeast about 0 for
  mothers to -0.52 for daughters; fission yeast -0.76 (text elsewhere says up to -0.8). The values
  are as the extract gave them. Grade: Demonstrated (named studies, Campos et al. 2014 and Taheri-Araghi
  et al. 2015 are the two primary ones; see below).
- **Taheri-Araghi et al. 2015 (Curr Biol 25:385).** Hundreds of thousands of Gram-negative E. coli
  cells in a mother machine; the adder explains data at population and single-cell level; the device
  was later applied to E. coli and B. subtilis in fast growth [snippet]. Not found: coefficient of
  variation values and the added size (not in any summary read).
- **Campos et al. 2014 (Cell 159:1433).** High-precision time-lapse of C. crescentus and E. coli,
  symmetric and asymmetric divisions: homeostasis by adding a roughly fixed amount per cycle regardless
  of birth size; the size added is implemented at or near division, which the authors take to make
  initiation of replication or FtsZ ring formation unlikely to set division timing [snippet]. A
  later work is summarised as finding C. crescentus more timer-like and E. coli closer to a perfect
  adder, and the adder pattern weaker in slow-growing E. coli [snippet]. Campos et al. place the added
  size at division, while Si et al. (6.2) place the control in the accumulation of division proteins.
- **Size at division, E. coli.** The commentary says the variance of the size distribution at division
  is about 10% of the average [page, 1504.00043; phrase as extracted]. A modelling paper using mother
  machine data states the coefficient of variation of the volume ratio at division is below 10% [snippet:
  arXiv 1905.13377 and neighbours]; the exact value (about 5% was in my query, not found) was not
  confirmed.
- **Yeast.** Schmoller et al. 2015 (Nature 526:268): Whi5 synthesis is largely independent of cell size,
  so smaller daughters are born with a higher Whi5 concentration and spend longer in G1 before Start;
  size control acts in the first G1 of the smaller daughter [snippet]. This is disputed: Barber, Amir
  and Murray (2020) argue size control does not originate from Whi5 accumulation; Litsios et al. 2019 find
  little dilution; a letter reports apparent dilution factors of 12 to 25% [snippet]. Grade: Disputed.

### 6.2 What quantity triggers division

- **Si, Le Treut, Sauls, Vadia, Levin and Jun 2019 (Curr Biol 29:1760).** Homeostasis in E. coli and
  B. subtilis arises from division proteins accumulating to a threshold together with their balanced
  synthesis during elongation; oscillating FtsZ changed the size at division and broke the adder;
  periodically inducing the initiator DnaA changed size at initiation but left division size and the
  adder intact; the authors conclude that division and initiation are controlled independently at the
  level of gene expression and that division alone drives homeostasis [snippet]. Grade: Demonstrated
  (one group). The Campos et al. summary says the same direction (initiation not the cause), which
  makes two sources.
- **DnaA at the origin.** A model paper (arXiv 1201.1030, ar5iv text) states about 20 DnaA-ATP
  molecules must bind the origin for initiation (from its supplement); about 300 high-affinity DnaA
  binding sites on the chromosome; replication rate 1 over 40 genome equivalents per minute, a C period
  about 40 minutes (citing Cooper and Helmstetter); the model covers doubling times of 20 to 60
  minutes; the dnaA basal transcription rate 75 molecules per minute and a regulatory inactivation rate of
  10 molecules per minute are model inputs [page]. These are model inputs, not measurements of the
  cell; Grade: Argued. The D period was not given.
- **Number of origins at initiation:** 2 to the power n, with n overlapping rounds; one example, 4
  origins at n = 2 [page, same].

### 6.3 How unequal the daughters are

- **Caulobacter crescentus.** From a time-lapse of 260 single cells (9,672 divisions): the stalked
  cell's share of length at division is 0.54 plus or minus 0.05 (54.3 plus or minus 5.2% in the
  supplementary table), so the swarmer cell gets 45.7 plus or minus 5.2% [page: arXiv 1503.07147, ar5iv
  text]. [Reader's inference: swarmer to stalked length ratio 0.84; coefficient of variation of the
  division position about 9 to 10%, i.e. 0.05 divided by 0.54.] Stalked and swarmer maximum widths 0.85
  and 0.83 micrometres, ratio about 1.04; generation time 73 plus or minus 7 minutes; length grows
  exponentially with a time constant 125 plus or minus 8 minutes; cells divide at about 1.8 times the
  initial size (cited from earlier work). A second search summary gave 0.56 plus or minus 0.04 (n = 706)
  for a different data set [snippet: Springer srep09155, not opened]. Grade: Demonstrated.
- **Budding yeast.** The daughter emerges at about two thirds of the mother's size and the mother changes
  little [page: Wikipedia, S. cerevisiae]; the page cites no primary source for that figure. Not found:
  a primary measurement of the daughter's share of volume, and the coefficient of variation.
- **E. coli, symmetric division:** the volume ratio at division has a coefficient of variation below 10%
  (6.1) [snippet].

**One number with its range (question 6):** E. coli adder slope a about 0 (a perfect adder, steady-state
fast growth), with division-size variance about 10% of the mean; Caulobacter stalked-cell share of length
0.54 plus or minus 0.05 (division-position CV 9 to 10%). Demonstrated; the E. coli division-ratio CV is
Not found as a single value (below 10%).

---

## 7. Global regulation by the cell's own state

### 7.1 ppGpp and the stringent response (E. coli)

- **Reach.** The stringent response "modulates transcription of up to 1/3 of all genes in the cell";
  ppGpp lowers synthesis of ribosomal RNA and transfer RNA and raises transcription of biosynthetic
  genes; RelA is the ribosome-associated synthetase that makes pppGpp from GTP and ATP, SpoT breaks
  ppGpp down [page: Wikipedia, Stringent response; no concentrations]. A 2019 RNA-sequencing study is
  summarised as finding 757 genes whose response after 5 minutes of ppGpp induction depended on ppGpp
  binding to RNA polymerase, most (over 75%) not reported before [snippet; the paper is unnamed in the
  summary]. Grade: Reported.
- **Concentrations.** Basal ppGpp 10 to 90 picomoles per OD unit (15 to 90 in laboratory-adapted
  strains), inversely correlated with growth rate in most media (with exceptions, such as pyrimidine
  auxotrophs, where it rose from 15 to 44 as growth rate rose); replicate variability about 20 to 23%;
  acute starvation 600 to 1,000 pmol per OD in earlier studies, with levels above about 600 taken as the
  threshold of an "emergency brake" response [page: a Frontiers in Microbiology 2020 article,
  10.3389/fmicb.2020.574872; the extract did not name the OD wavelength]. Basal ppGpp "mildly inhibits"
  rRNA promoters; no fold change was given. Not found: fold change of rRNA transcription, number of
  genes in steady state.
- **Speed.** The article says the rapid response occurs on a time scale under 5 seconds and that studying
  it needs fast sampling [page, same]; it gives no measured rise rate. A single 5-second figure from a
  single page is Reported.
- **Control.** E. coli uses at least two systems, stringent control and growth-rate-dependent control,
  to adjust rRNA output to amino-acid supply and to steady-state growth rate [snippet]. ppGpp also acts
  in starvation for carbon, nitrogen, phosphate, iron and fatty acid limitation (Potrykus and Cashel)
  [snippet].

### 7.2 cAMP-CRP

- **CRP.** A homodimer; cAMP binds each subunit with negative cooperativity; the cAMP-bound form binds
  specific DNA, bends it about 90 degrees, and activates mainly by recruiting RNA polymerase through
  its alpha subunit; sites lie upstream of the core promoter (class I) or overlap the -35 element
  (class II) [page: Wikipedia, CRP]. cAMP rises when glucose uptake is low (cAMP concentrations not
  given; note 55 section 1.2 holds the lac logic).
- **You, Okano, Hui and co-workers 2013 (Nature 500:301).** cAMP signalling coordinates catabolic
  protein expression with biosynthetic and ribosomal protein expression according to metabolic need;
  catabolic expression rises as growth slows when carbon influx is limited, but falls as growth slows
  when nitrogen or sulphur influx is limited; biosynthetic genes show the opposite pattern; the
  authors propose an integral feedback scheme in which metabolic precursors (alpha-ketoacids)
  inhibit cAMP production [snippet: abstract and a News and Views summary]. The Nature page redirected
  to a sign-in step and was not read; no proteome fractions or cAMP levels were found. Grade: Demonstrated
  (qualitative).
- **Regulon size:** see 5.4 (over 100 genes, 176 plus 16 operons, 378 promoters).

### 7.3 How a few signals set hundreds of genes, and how fast

The sources I could read give: ppGpp (one nucleotide signal) touches up to a third of genes (7.1);
cAMP (one signal) touches more than 100 genes and 192 operons in one microarray study (7.2, 5.4).
Speed: ppGpp under 5 seconds; cAMP not found. A bioRxiv preprint on "transcriptional competition" by
second messengers was noted in a search but not read [snippet title only]. The number of internal
signals that suffice (energy, amino acid, carbon) is not stated in any source read.

**One number with its range (question 7):** stringent response alters up to one third of all genes in
E. coli; ppGpp basal 10 to 90 and peak 600 to 1,000 pmol per OD, rise time under about 5 seconds.
Reported. Not found: cAMP concentration or kinetics; fold change of regulated genes.

---

## Summary: the numbers in one table

| Quantity | Value with range | Organism | Source | Tag | Grade |
|---|---|---|---|---|---|
| Hill coefficient, lac promoter vs IPTG | about 4.5 | E. coli | Kuhlman et al. 2007 | snippet | Reported |
| Fold change, lac promoter | about 1,200 | E. coli | same | snippet | Reported |
| Hill coefficient, Mig1 sites | 3.4 +/- 0.25 | S. cerevisiae (synthetic) | Gertz et al. 2009 | snippet | Demonstrated |
| GAL1 induced over uninduced | 33 to 37.5; 40 to 330 | S. cerevisiae | Acar et al. | snippet | Reported |
| Two-input gates realisable | 6 of 16 | E. coli lac | Mayo et al. 2006 | page | Demonstrated |
| lac regulatory region | 113 base pairs; 12 mutants mapped | E. coli | same | page | Demonstrated |
| Energy per mismatch | about 2 kT (1 to 3) | bacteria | Gerland et al. 2002 | page | Demonstrated |
| Site length | 10 to 20 bp (optimum 15) | bacteria | same | page | Demonstrated |
| Site length | 6 to 10 bp | eukaryotes | Friedlander 2016 | page | Demonstrated |
| Copies of one regulator | few to few hundred; lac repressor about 10 | E. coli | Gerland 2002 | page | Demonstrated |
| Non-specific binding energy | about 16 kT (N = 10 million) | E. coli | same | page | Demonstrated |
| Mismatches to background | 4 to 5 (private comm.); 8 by arithmetic | bacteria | same | page | Argued |
| Cooperativity energy | about 3 kT (3 to 5; 10 limit) | prokaryotes | Friedlander 2016 | page | Demonstrated |
| Crosstalk floor | 1 to 10% prokaryote; 20 to 50% eukaryote | model | same | page | Demonstrated |
| mRNA lifetime | median about 5 min (3 to 8) | E. coli | BioNumbers book | page | Established |
| mRNA lifetime | mean about 20 min | S. cerevisiae | same | page | Reported |
| Protein actively degraded | 2 to 7% of proteome, half-life about 1 h | bacteria | same | page | Reported |
| Protein half-life | mean about 40 min | S. cerevisiae | same | page | Reported |
| Transcription speed | 42 nt/s (27 with chloramphenicol) | E. coli | Science paper via BioNumbers | snippet | Reported |
| Translation speed | 14 aa/s; 20 aa/s fast, 10 slow | E. coli | same; BioNumbers book | snippet; page | Reported |
| Rise time, unregulated gene | about 1 cell cycle | E. coli | Rosenfeld et al. 2002 | snippet | Demonstrated |
| Rise time, negative autoregulation | about 0.2 cell cycle | E. coli | same | snippet | Demonstrated |
| Genes with negative autoregulation | over 40% of known TFs | E. coli | same | snippet | Reported |
| Single-cell lac lag after switch | 30% under 50 min; 70% 1 to 3 h | E. coli | preprint | snippet | Reported |
| Cost of useless protein | 1 to 2 times its protein share | E. coli | O'Brien et al. summary | snippet | Reported |
| mRNA per cell | 3,000 (minimal) to 8,000 (LB) | E. coli | BioNumbers book | page | Reported |
| mRNA per cell | 20,000 to 60,000 | S. cerevisiae | same | page | Reported |
| Proteins per cell | 2 to 4 million | E. coli | same | page | Reported |
| Proteins per cell | 90 to 140 million | S. cerevisiae | same | page | Reported |
| Proteins under 10 copies | half of proteins | E. coli | Taniguchi 2010 | snippet | Reported |
| Dry mass shares | protein 55, RNA 20, lipid 10, DNA 3, mRNA 1 % | E. coli, 40 min | BioNumbers book | page | Established (protein) |
| Ribosomes per cell | 72,000, over 1/3 of dry mass, at 24 min | E. coli | same | page | Reported |
| Yeast dry mass | protein 40 to 51, RNA 6 to 11 % | S. cerevisiae | BioNumbers/summary | snippet; page | Reported |
| Genes | 4,225 (E. coli); 6,275 (yeast) | both | BioNumbers book; Wikipedia | page | Reported |
| CRP regulon | over 100 genes; 192 operons; 378 promoters | E. coli | Wikipedia; search | page; snippet | Reported |
| Adder slope a | about 0 (E. coli); +0.21 to +0.33 (Caulobacter); 0 to -0.52 (budding yeast) | three species | arXiv 1504.00043 | page | Demonstrated |
| Division size variance | about 10% of the mean | E. coli | same | page | Reported |
| Division volume ratio CV | under 10% | E. coli | search summary | snippet | Reported |
| Stalked share of length | 0.54 +/- 0.05 | C. crescentus | arXiv 1503.07147 | page | Demonstrated |
| Yeast daughter size | about two thirds of mother | S. cerevisiae | Wikipedia | page | Reported |
| DnaA-ATP at origin for initiation | about 20 | E. coli (model supplement) | arXiv 1201.1030 | page | Argued |
| C period | about 40 min | E. coli | same (citing Cooper-Helmstetter) | page | Reported |
| ppGpp basal; acute | 10 to 90; 600 to 1,000 pmol/OD | E. coli | Frontiers 2020 | page | Reported |
| ppGpp rise time | under 5 s | E. coli | same | page | Reported |
| Genes under stringent response | up to 1/3 of genes; 757 at 5 min | E. coli | Wikipedia; search | page; snippet | Reported |

---

## Not found (plainly)

1. Numeric Hill coefficient, half-maximal concentration and dynamic range of the 2003 lac map and of
   the 19 sugar genes (question 1).
2. Any direct test of a piecewise-linear or threshold approximation against a measured input function
   (question 1).
3. Berg and von Hippel; Maerkl and Quake and Kinney energy values; measured frequency of spurious
   binding in a living cell (question 2).
4. Numeric cost to growth per percent of protein from Scott 2010, Dekel and Alon 2005, Stoebel 2008, Kafri
   2016; ATP per gene and share of the energy budget per gene (Lynch and Marinov); cost of carrying
   unexpressed DNA (question 4).
5. Ribosomal fraction intercept and maximum from a source read; the growth-rate table of Bremer and
   Dennis; proteome share of regulators and transporters; the number of E. coli transcription
   factors; wall and storage shares in E. coli (question 5).
6. The coefficient of variation of the E. coli division ratio as one value; the yeast daughter's
   volume share from a primary paper; the added size (Delta) of Taheri-Araghi (question 6).
7. cAMP concentration and kinetics; fold change of rRNA under ppGpp; signal-to-gene counts at steady state
   (question 7).

## Could not open

- PubMed Central (pmc.ncbi.nlm.nih.gov), every article tried: browser-check page. Setty 2003
  (PMC164651), Kaplan 2008 (PMC2366073), Buchler 2003 (PMC404558), Friedlander 2016 (PMC4976215),
  Gerland 2002 (PMC129390: timed out), Garcia and Phillips 2011, Lynch and Marinov 2015, Hui 2015, Taheri-
  Araghi 2015, Campos 2014, You 2013, Scott 2010 and others. I did not try to get round the check.
- Europe PMC full-text service: server error (HTTP 500) for three articles.
- nature.com articles (Schmidt 2016 nbt.3418, You 2013 nature12446, Schmoller 2015 nature14908) and
  Springer (srep09155): redirect to a cookie sign-in step; not followed.
- pnas.org (Lynch and Marinov): HTTP 403.
- eLife 47033 page: site error text only.
- PDFs returned as binary and not parsed, saved by the tool to disk and not opened further:
  arxiv.org/pdf/cond-mat/0301312 (Buchler et al.), arxiv.org/pdf/2311.12143, the ASU lecture
  "ECB_Course_Lecture17_CostsCellularFeatures.pdf". The ar5iv rendering of arXiv 1712.00194 (a review of
  bacterial physiology and cell size) held only image placeholders. A bioRxiv PDF (478818, Si et al.)
  exceeded the size limit.
- ar5iv for q-bio/0703056 and cond-mat/0301312 redirected to the abstract page (abstract read only).
- BioNumbers entries 104059 and 112799: timed out. Two BioNumbers book pages guessed by name
  ("how fast do cells grow", "how long do cellular proteins and mRNA live") do not exist (404).
- Berg and von Hippel, Glass and Kauffman, de Jong, Alon 2007 book: not opened.

## Sources

1. Kuhlman T, Zhang Z, Saier MH, Hwa T. Combinatorial transcriptional control of the lactose operon of
   Escherichia coli. PNAS 2007. https://arxiv.org/abs/q-bio/0703056 [abstract] and search summary
   [snippet].
2. Setty Y, Mayo AE, Surette MG, Alon U. Detailed map of a cis-regulatory input function. PNAS
   2003;100:7702. https://pmc.ncbi.nlm.nih.gov/articles/PMC164651 [snippet; page blocked].
3. Mayo AE, Setty Y, Shavit S, Zaslaver A, Alon U. Plasticity of the cis-regulatory input function of a
   gene. PLoS Biol 2006;4:e45. https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.0040045
   [page].
4. Kaplan S, Bren A, Zaslaver A, Dekel E, Alon U. Diverse two-dimensional input functions control
   bacterial sugar genes. Mol Cell 2008;29:786. https://pmc.ncbi.nlm.nih.gov/articles/PMC2366073
   [snippet].
5. Buchler NE, Gerland U, Hwa T. On schemes of combinatorial transcription logic. PNAS 2003;100:5136.
   https://arxiv.org/abs/cond-mat/0301312 [abstract].
6. Garcia HG, Phillips R. Quantitative dissection of the simple repression input-output function. PNAS
   2011;108:12173. https://pmc.ncbi.nlm.nih.gov/articles/PMC3141941 [snippet].
7. Hill-function model of transcriptional response. https://arxiv.org/abs/2403.01702 [abstract].
8. Gertz J, Siggia ED, Cohen BA. Analysis of combinatorial cis-regulation in synthetic and genomic
   promoters. Nature 2009. https://www.nature.com/articles/nature07521 [snippet].
9. Acar M, Mettetal JT, van Oudenaarden A. Stochastic switching as a survival strategy; Acar et al. 2010
   (as quoted in a review) https://pmc.ncbi.nlm.nih.gov/articles/PMC8964464 [snippet].
10. Glass L, Kauffman SA. J Theor Biol 1973;39:103; de Jong H. J Comput Biol 2002;9:67.
    https://sites.chemengr.ucsb.edu/~ceweb/courses/che154/pdf/DeHong_JCompBiol_2002.pdf [snippet].
11. Gerland U, Moroz JD, Hwa T. Physical constraints and functional characteristics of transcription
    factor-DNA interaction. PNAS 2002;99:12015. https://ar5iv.labs.arxiv.org/html/physics/0112083 [page];
    https://arxiv.org/abs/physics/0112083 [abstract].
12. Friedlander T, Prizak R, Guet CC, Barton NH, Tkacik G. Intrinsic limits to gene regulation by global
    crosstalk. Nat Commun 2016;7:12307. https://ar5iv.labs.arxiv.org/html/1506.06925 [page, 100,000 of
    203,749 characters].
13. Maerkl SJ, Quake SR. Science 2007;315:233. https://infoscience.epfl.ch/record/117345 [snippet].
14. Kinney JB, Murugan A, Callan CG, Cox EC. PNAS 2010;107:9158.
    https://pmc.ncbi.nlm.nih.gov/articles/PMC2889059 [snippet].
15. BioNumbers book, Milo and Phillips. How fast do RNAs and proteins degrade?
    https://book.bionumbers.org/how-fast-do-rnas-and-proteins-degrade/ [page].
16. BioNumbers book. What is the macromolecular composition of the cell?
    https://book.bionumbers.org/what-is-the-macromolecular-composition-of-the-cell/ [page].
17. BioNumbers book. How many proteins are in a cell? https://book.bionumbers.org/how-many-proteins-are-in-a-cell/
    [page].
18. BioNumbers book. How many mRNAs are in a cell? https://book.bionumbers.org/how-many-mrnas-are-in-a-cell/
    [page].
19. BioNumbers book. How many ribosomes are in a cell?
    https://book.bionumbers.org/how-many-ribosomes-are-in-a-cell/ [page].
20. BioNumbers book. How many genes are in a genome? https://book.bionumbers.org/how-many-genes-are-in-a-genome/
    [page].
21. BioNumbers entries on elongation rates (BNID 108488, 108489, 101904). https://bionumbers.hms.harvard.edu/
    [snippet].
22. Rosenfeld N, Elowitz MB, Alon U. Negative autoregulation speeds the response times of transcription
    networks. J Mol Biol 2002;323:785. https://www.cruk.cam.ac.uk/publications/negative-autoregulation-
    speeds-the-response-times-of-transcription-networks/ [snippet].
23. Taniguchi Y et al. Science 2010;329:533. https://pmc.ncbi.nlm.nih.gov/articles/PMC2922915 [snippet];
    Nature Methods highlight https://www.nature.com/articles/nmeth0910-673.pdf [snippet].
24. Schmidt A et al. Nat Biotechnol 2016;34:104. https://www.nature.com/articles/nbt.3418 [snippet].
25. Dekel E, Alon U. Nature 2005;436:588. https://doi.org/10.1038/nature03842 [snippet].
26. Stoebel DM, Dean AM, Dykhuizen DE. Genetics 2008;178:1653. https://scholarship.claremont.edu/hmc_fac_pub/844
    [abstract].
27. Scott M, Gunderson CW, Mateescu EM, Zhang Z, Hwa T. Science 2010;330:1099.
    https://pmc.ncbi.nlm.nih.gov/articles/PMC2818994 [snippet].
28. O'Brien EJ, Utrilla J, Palsson BO. PLoS Comput Biol 2016. https://pmc.ncbi.nlm.nih.gov/articles/PMC4924638
    [snippet].
29. Kafri M, Metzl-Raz E, Jona G, Barkai N. Cell Rep 2016;14:22. https://pmc.ncbi.nlm.nih.gov/articles/PMC4709330
    [snippet].
30. Lynch M, Marinov GK. PNAS 2015;112:15690. https://pmc.ncbi.nlm.nih.gov/articles/PMC4697398 [snippet];
    https://www.eurekalert.org/news-releases/802746 [snippet].
31. Hui S et al. Mol Syst Biol 2015;11:784. https://pmc.ncbi.nlm.nih.gov/articles/PMC4358657 [snippet].
32. Yeast composition, BioNumbers entries 102327, 102328, 111755. https://bionumbers.hms.harvard.edu/
    [snippet].
33. Cell-size maintenance: universal strategy revealed. https://ar5iv.labs.arxiv.org/html/1504.00043 [page].
34. Taheri-Araghi S et al. Curr Biol 2015;25:385. Known only from search summaries
    [snippet]; no copy opened.
35. Campos M et al. Cell 2014;159:1433. https://pmc.ncbi.nlm.nih.gov/articles/PMC4258233 [snippet].
36. Si F, Le Treut G, Sauls JT, Vadia S, Levin PA, Jun S. Curr Biol 2019;29:1760.
    https://escholarship.org/uc/item/08z5z4pw [snippet].
37. Schmoller KM et al. Nature 2015;526:268. https://www.nature.com/articles/nature14908 [snippet].
38. Intergenerational continuity of cell shape dynamics in Caulobacter crescentus. Sci Rep 2015.
    https://ar5iv.arxiv.org/html/1503.07147 [page].
39. DnaA and the timing of chromosome replication as a function of growth rate.
    https://ar5iv.labs.arxiv.org/html/1201.1030 [page, 100,000 of 142,683 characters].
40. Wikipedia: Saccharomyces cerevisiae. https://en.wikipedia.org/wiki/Saccharomyces_cerevisiae [page,
    100,000 of 178,410 characters].
41. Wikipedia: Stringent response. https://en.wikipedia.org/wiki/Stringent_response [page].
42. Wikipedia: cAMP receptor protein. https://en.wikipedia.org/wiki/Cyclic_AMP_receptor_protein [page].
43. ppGpp levels, Frontiers in Microbiology 2020. https://www.frontiersin.org/articles/10.3389/
    fmicb.2020.574872/full [page].
44. You C et al. Nature 2013;500:301. https://www.nature.com/articles/nature12446 [snippet].
45. Notes 55 and 57 of this repository, cited by number.

---

## Added by the lead, 5 Dec 2026: what this means for the law of heredity

Inferences from the note, marked as such. The lead read the summary table, the list of what
was not found, and sections 2 and 3 in full; the other sections through their closing lines.
No source was read as full text by anyone: 16 came as extracts made by a small model and
about 45 as search summaries. Nothing below is settled by this note alone.

**What the note gives, in numbers.**

| | |
|---|---|
| Binding energy lost for each mismatch between a site and its best sequence | about 2 kT (1 to 3), bacteria: each mismatch weakens binding about 7 times (the lead's arithmetic: e to the power 2) |
| Mismatches at which binding is no better than anywhere on the genome | 4 to 5 (reported in the paper as a private communication); 8 by the reader's arithmetic. Not reconciled |
| Length of a site; information in it | 10 to 20 base pairs; 9 to 13.5 bits in three measured factors |
| Least share of genes mis-regulated by spurious binding, in a model | 1 to 10% for prokaryotes, 20 to 50% for eukaryotes |
| Steepness of two well-measured promoters (Hill coefficient); on over off | 3.4 and 4.5; 33 to 1,200 |
| Logic gates of two inputs reachable at one promoter by mutations of its sites | 6 of 16 (lac, a model fitted to 12 mutants) |
| Lifetime of messenger RNA against the cell cycle, E. coli | 5 minutes against 30: a sixth |
| Proteins broken down actively | 2 to 7% of the proteome, half gone in about an hour; the rest are lost only by dilution as the cell grows |
| Time for a gene's product to reach half its new level | about 1 cell cycle; about 0.2 with negative autoregulation (over 40% of known regulators) |
| A cell's dry matter | protein 55%, RNA 20%, lipid 10%, DNA 3% |
| Cost to growth of a protein that does nothing | 1 to 2 times its share of the protein (one summary) |
| Size added between birth and division, against size at birth | no dependence in E. coli (it adds a fixed amount); set by an initiator reaching a fixed number at the origin (a model) |
| Share of the mother to each daughter | E. coli even to under 10% variation; Caulobacter 0.54 and 0.46; budding yeast daughter two thirds of the mother |
| Genes whose expression one internal signal of state changes | up to a third of all genes, 757 within 5 minutes; the signal itself rises in under 5 seconds |
| Found: a piecewise-linear response tested against a measured one; the cost of carrying a gene that is not expressed; energy per gene | 0, 0, 0 |

**Readings.**

1. **The measure of closeness that note 87 pointed to has a real number behind it.** Each
   mismatch costs about 2 kT, which is a factor of about 7. A shift of three binary places
   for each differing bit is a factor of 8, which is 2.08 kT, inside the measured range
   of 1 to 3. With a full strength of 1,024 the strengths are 1,024, 128, 16, 2, and nothing
   from four differing bits on: the whole-number cut-off falls where the paper puts the
   background (4 to 5 mismatches). This is the candidate form. It is exact, needs no
   exponential, and no number in it is tuned.
2. **The length of a pattern is a real choice with a known trade-off, and it is ours.**
   Short patterns give many chance matches: a regulator one small mutation from a new
   target, and spurious regulation. Long ones give neither. Real sites carry about 9 to
   13.5 bits. Worked by the lead for patterns of bits with matches counted up to three
   differing bits: two random patterns of 16 bits match in 1.06% of pairs (0.026% at one
   bit or none); of 24 bits in 0.014%; of 32 bits in about a millionth. The model's
   floor for prokaryotes is 1 to 10% of genes mis-regulated. So 16 bits sits at the real
   regime and 32 far outside it. The length is set in the worked program from this
   arithmetic, and stated as our hand.
3. **A product should be held as an amount, with its concentration following from the
   unit's size.** In a real cell nearly all products are lost only by dilution as the cell
   grows, so a product's level follows changes with a delay of about one generation, and a
   few are broken down faster. If a product is an amount, dilution comes from growth with
   no constant of ours, and a gene's own rate of decay (choice 5) is what makes a product
   fast. Choice 5 says "held as a concentration"; that is kept as what a site responds to.
   What is stored is the amount. At division the amounts are shared with the matter, so
   concentrations pass to the daughters unchanged, as choice 4 says.
4. **Expression changes on the scale of a generation, so the network need not be worked at
   every step.** A generation at scale 3 is about 1,400 steps; messenger RNA lasts a sixth
   of a cycle, about 230 steps. Fast responses in cells are made by small molecules of
   state, not by expression, and our readings of state already reach every site at once.
   So a law in which the network is worked once in a fixed number of steps (16 or 32)
   loses nothing that is observed, and is a large lever on cost. A candidate; decided with
   the law, and the fixed number stated.
5. **Steep responses are real; that a piecewise-linear response stands in for them is our
   hand.** Measured promoters are steep (Hill coefficients of 3.4 and 4.5). Nobody found
   has tested a piecewise-linear form against a measured promoter. A ramp between two
   levels can be as steep as its weights make it, so steepness is reachable, by mutation
   of weights. It is stated as untested.
6. **One promoter changing its logic by small mutations of its sites has one measured
   case** (6 of 16 gates at lac). That is the kind of change choice 5 counts on.
7. **In a real cell the products are the working matter, and in our specification they
   are not.** Protein is 55% of dry matter; the genome 3%. In choice 4 the working matter
   is the built share B, and products only drive what the unit does; expression is charged
   in energy alone. The measured cost of a useless protein (1 to 2 times its share) is a
   cost of matter and of machinery kept busy. A charge in energy alone may make
   expression nearly free. The lead takes this to the law as an open point: what a
   product is made of, and whether making it draws on the same rate as every other
   transformation (the share of B).
8. **Dividing at a fixed size is our hand; the cell measured adds a fixed amount.** Law
   L10's trial unit divides at a set amount of built matter. With a genome the drive to
   divide comes from a product. If products are amounts (reading 3), a product that
   builds up to a fixed amount gives the adder with nothing written for it; a reading of
   built matter gives division at a size. Both are then possible to a genome and neither
   is built in.
9. **A few readings of the unit's own state regulating a large share of its genes is what
   cells do.** It supports giving each reading of state a pattern, as choice 5 does.

**Not found, and wanted before the law's numbers are set.** The cost of carrying a gene
that is not expressed; the energy to make a product against the energy of the matter it is
made of; a measured frequency of spurious binding in a cell. The law's form does not wait
for these; its numbers of cost are trial values until they are read.

## Added by the lead, 5 Dec 2026: Gerland, Moroz and Hwa 2002 read in full

Read by the lead as text from its PubMed Central page (PMC129390), whole, because reading 1
above rests on it and the reader had only an extract. Its equations are images and were not
captured; every relation below is one the text writes out.

**What the paper measures and what it argues. The table above joins the two; they are
separate.**

| Statement | What it is | Where it comes from |
|---|---|---|
| A mismatch costs 1 to 3 kT | Measured, in the test tube, for every single-base change of the best site | Three regulators, Mnt, Cro and the lambda repressor, all of bacteriophages. The authors say these may not be typical |
| A mismatch costs about 2 kT | The value the authors' argument picks, in a model where every mismatch costs the same | Not a measurement. It follows from their demand below with sites of 15 bases at most and a genome of 10 million bases |
| Binding stops depending on sequence at 4 to 5 mismatches | A private communication (G. Stormo) | Not measured for these regulators, by the paper's own words |
| The energy at which binding stops depending on sequence is about 16 kT above the best site | Argued for a genome of 10 million bases; measured about 17 for Mnt and about 16 for the lac repressor | At 2 kT a mismatch that is 8 mismatches |
| A regulator is present at a few to a few hundred copies; the lac repressor about 10 | Cited | |
| Contributions of the bases of a site add | Measured for Mnt; the authors say it does not hold for all regulators | |

**The paper's argument, which is what our law can use.** Two demands fix the numbers:

1. **The whole of the rest of the genome must not hold a regulator more strongly than its
   one best site does.** For a genome of N places taken as random, a site of L positions
   and a factor f lost for each mismatch, with two letters at each position the condition
   is N × ((1 + 1/f) / 2)^L ≤ 1. (The paper has four letters: (1 + 3/f) / 4.)
2. **A site's sequence alone should set the amount of regulator at which it is occupied,
   in fine steps over the whole range of amounts a cell holds** (1 to 1,000 copies, about
   7 kT). This asks for the smallest loss for each mismatch that demand 1 allows, so the
   longest site.

**Worked for a pattern of two letters** (the lead's arithmetic; exact fractions):

| Shift for each differing bit | Factor | kT | Greatest N at 12 bits | at 16 bits | at 24 bits | Least bits for N = 64 | N = 256 | N = 1,024 |
|---|---|---|---|---|---|---|---|---|
| 2 | 4 | 1.39 | 281 | 1,844 | 79,228 | 9 | 12 | 15 |
| 3 | 8 | 2.08 | 996 | 9,954 | 993,251 | 8 | 10 | 13 |
| 4 | 16 | 2.77 | 1,978 | 24,843 | 3,915,843 | 7 | 9 | 11 |

N here is the number of places in one genome a regulator could bind, so the number of
sites, which for us is a few times the number of genes.

**What the lead takes from it.**

1. **Reading 1 stands, with its support stated correctly.** A shift of 2, 3 or 4 places
   for each differing bit all sit inside the measured 1 to 3 kT. Three is the value nearest
   the paper's argued optimum and is not a measured centre. The choice among 2, 3 and 4 is
   ours and is to be stated as such.
2. **The paper gives the law a condition to meet, as arithmetic, where we had only a
   table of chance matches.** For a genome of up to about 1,000 sites, 16 bits with a
   shift of 3 keeps the whole background under a tenth of one best site (1,000 against
   9,954). Twelve bits is at the edge for 1,000 sites and safe for 100.
3. **The second demand argues for the smaller shift.** A shift of 3 moves the amount of
   regulator a site answers to by 8 times for each bit, so three bits span the whole
   range a cell holds. A shift of 2 gives steps of 4 times and five steps in the range. A
   finer step is a more gradual path for change by mutation, which choice 5's first test
   of a failed format is about. The cost: at a shift of 2, 16 bits hold the background
   down for 1,844 sites, not 9,954. Both are far above the genomes we expect. So the
   candidate becomes "2 or 3", to be settled by the law's worked program: the share of
   single-bit changes that change an output by less than a stated amount, under each.
4. **Strength cut to nothing after a fixed number of differing bits is as cells are.**
   Binding that no longer depends on sequence is the same for every site, so it selects
   nothing; leaving it out drops a constant. With whole numbers the cut falls where the
   shifted value reaches 0, which depends on the full strength chosen.
5. **Not answered by this paper:** how many copies of a regulator our units hold, which
   the second demand turns on. That is set by how products are made and diluted, in the
   law itself.
