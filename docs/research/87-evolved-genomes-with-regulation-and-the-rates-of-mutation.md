# Research note 87: evolved artificial genomes whose genes regulate one another, and the rates and effects of mutation in real single-celled organisms. Part A: Banzhaf's artificial regulatory network, Aevol, the Hogeweg group's virtual cells, the small fixed-size network models (Wagner, Siegal and Bergman, Draghi and Wagner, ten Tusscher and Hogeweg), Avida as comparison, regulation by position against pattern match. Part B: mutations per base and per genome, the spectrum (substitutions, indels, duplications, deletions), the distribution of fitness effects, mutation rate as a trait the cell sets, loss of unused genes and genome reduction

**What was asked, and what was read.** Part A asked, for six systems or groups of systems, four things: (i) the format in exact detail (what a gene is, how a regulator finds its target, with what measure of closeness and what formula from closeness to strength, how expression is computed, what products do); (ii) the mutation operators and their rates; (iii) what was measured (shares of neutral, harmful, lethal, helpful mutations; genome length over a run and why; whether duplication then divergence gave new function; robustness and evolvability); (iv) the limits the authors state. Part B asked for five topics of real microbial mutation, each ending with "One number with its range". The note reports what sources say. It designs nothing and recommends nothing. "Reader's inference" marks my own arithmetic on a quoted number. Notes 48, 54 and 58 are cited by number and not repeated: note 54 sections 1.6 to 1.9 and 3.3 to 3.4 hold the lock-and-key rule, the NEAT-style network and the GReaNs work; note 48 holds the body-and-brain genome encodings; note 58 sections 1.3 and 1.10 hold mutation-selection balance and the neutral theory. Today is 4 Dec 2026.

**Tags.** `[page]` = a page opened through the fetch tool, which returns an extract made by a small model, not the raw page. Where the extract said it stopped short, the characters read are given. `[abstract]` = abstract or catalogue record only. `[snippet]` = a search-result summary written by the search tool, not source text. `[recalled]` = my own memory, no source opened. Grades: Established (several independent sources), Demonstrated (a named study), Reported (one source, not checked), Argued (reasoned, not measured), Not found.

**How much rests on extracts and summaries: all of it.** No raw page text was read. Every `[page]` statement is a small model's answer to my question about the page, so a number can be mis-copied and a formula can be garbled (two came back garbled and are marked). Several extracts covered only the first 100,000 characters of long pages (Cuypers and Hogeweg 2012 and 2014, Cuypers, Rutten and Hogeweg 2017, ten Tusscher and Hogeweg 2011, Luiselli et al. 2024, Rutten et al. 2019, Lee et al. 2012, Crombach and Hogeweg 2008 up to 1,302 characters short); the last part of each was not read. The Banzhaf format comes from the 2010 pole-balancing paper by Nicolau, Schoenauer and Banzhaf, which restates the model, not from Banzhaf 2003 or Kuo, Banzhaf and Leier 2006 themselves (neither opened beyond an abstract record). Many primary papers in Part B (Drake et al. 1998, Sung et al. 2012, Andersson and Hughes 2009, Eyre-Walker and Keightley 2007, Lynch and Conery 2000, Kibota and Lynch 1996, Elena et al. 1998, Perfeito et al. 2007, Sniegowski et al. 1997, Mira et al. 2001) were reached only as search summaries. PubMed Central began returning a browser-check page part-way through; I did not work round it (see "Could not open").

---

# PART A. ARTIFICIAL GENOMES THAT REGULATE THEMSELVES AND WERE EVOLVED

## A1. Banzhaf's artificial regulatory network (ARN), with Kuo, Leier, Nicolau and Schoenauer

Sources: Banzhaf 2003 chapter in Genetic Programming Theory and Practice [abstract, via search]; Nicolau, Schoenauer and Banzhaf 2010, "Evolving genes to balance a pole" (arXiv 1005.2815, read through its ar5iv HTML version) [page]; Kuo, Banzhaf and Leier 2006, BioSystems 85:177 [abstract]; Nicolau and Schoenauer 2009, BioSystems 98:137 [abstract]; Leier, Kuo and Banzhaf 2007 [snippet].

### A1.1 The format (as restated in the 2010 paper) [page]

- **Genome.** A binary string. The 2010 paper's text does not give a fixed length in the extract; random genomes are random bit strings. Demonstrated (one paper).
- **Promoter and gene.** A gene starts after a 32-bit promoter of the form `XYZ01010101`, where X, Y and Z are arbitrary 8-bit sequences, so only the last 8 bits are fixed. The 160 bits after the promoter (5 blocks of 32) code one 32-bit protein. Each protein bit is the **majority value** of the same bit position in the five blocks. [page] A search summary of a Banzhaf slide deck says the chance of a promoter at a given position is 2 to the power minus 8; reader's inference: 8 fixed bits give 1 in 256 per position, which agrees. [snippet]
- **Regulatory sites.** Two 32-bit segments upstream of the promoter: an **enhancer** site and an **inhibitor** site. [page]
- **How a regulator finds its target.** Not by position in a list but by **pattern match**: each protein's 32-bit signature is compared with each regulatory site's 32 bits using XOR. The paper counts the ones in the XOR result as the "degree of match". The extract flags that a count of ones in an XOR is normally a count of mismatches, so the wording is ambiguous; I could not resolve it. [page] (Reader's inference: the match score `u_j` therefore runs 0 to 32.)
- **From closeness to strength.** For protein *i* the enhancing signal `e_i` and the inhibiting signal `h_i` are
  `e_i, h_i = (1/N) * sum over j of c_j * exp(beta * (u_j - u_max))`
  where `N` is the number of proteins, `c_j` the concentration of protein *j*, `u_j` its match with that site, `u_max` the largest match found anywhere in the genome, and `beta` a positive scaling factor. Only proteins whose match is near `u_max` count. No value of `beta` was given in the extract. [page]
- **Expression each step.** `dc_i/dt = delta * (e_i - h_i) * c_i - Phi(1.0)`, where `delta` is a positive time scale and `Phi` is a term that rescales concentrations so that they sum to 1.0, which makes proteins compete for sites. [page]
- **Inputs.** Extra proteins not made by genes, with fixed concentration; for pole balancing, four 32-bit signatures (all zeros; 16 zeros then 16 ones; 16 ones then 16 zeros; all ones), concentration scaled to 0.0 to 0.1. [page]
- **Outputs and products.** Two gene kinds by their promoter tail: TF-genes (`XYZ00000000`) whose proteins regulate genes, and P-genes (`XYZ11111111`) whose protein concentration is read as output (above 0.5, push the cart right). [page] Products are therefore only regulators and read-out proteins; no products build a body or move matter.
- **Genome creation.** Two ways: a random bit string, or **duplication and mutation (DM)**: start from a random 32-bit sequence and apply a series of length-doubling duplications each with a low mutation rate. In the pole-balancing runs, 7 DM events at 2% mutation rate. [page] (Reader's inference: 2 to the 7th times 32 gives 4,096 bits.)

### A1.2 Mutation operators and rates [page]

- Only operator in the pole-balancing evolution: **bit flip**, starting rate 1%.
- Rate adapted by a 1/5 success rule: doubled if more than 20% of mutations reduce the error, halved otherwise; also doubled if the number of flipped bits per generation falls below 250.
- Evolution strategy (250+250), up to 50 iterations. No insertion, deletion or gene duplication operator was applied during evolution; duplication entered only through DM genome creation.

### A1.3 What was measured

- **Pole balancing, 50 runs, all found solutions.** Concentration-based output converged faster than tendency-based. On 625 test cases, best result 422 cases balanced for 1,000 steps (random genome, concentration output; mean 202.2, SD 110.0); DM genomes gave mean 235.7 (SD 107.9). Exhaustive search found 168 cases unsolvable, so 457 was the ceiling. [page] Demonstrated.
- **Shares of neutral, harmful, lethal, helpful mutations:** Not found in the 2010 paper's extract.
- **Genome length over a run:** the genome is fixed in length under bit-flip mutation. Not found.
- **Duplication then divergence.** Abstract-level statements only: Kuo, Banzhaf and Leier built networks by **whole-genome duplication and divergence**, found topology measures (scale-free, small-world, subgraph counts like natural networks) and suggest natural topology may partly reflect how networks were created; evolved to produce three simple output dynamics, the resulting networks varied widely in topology and gene count, "fairly easy to evolve". [abstract] [snippet] Nicolau and Schoenauer 2009: starting from duplication-and-divergence genomes gave more scale-free-like networks and needed only a few evolutionary cycles. [abstract] [snippet] Kuo's thesis and a 2005 arXiv review (q-bio/0510022) are said to show three-node motif frequencies of random genomes pulled by duplication-divergence towards those of E. coli and yeast. [snippet] Reported.
- **Robustness, evolvability:** the 2003 abstract claims the model reproduces heterochrony, evolution, stability and varied dynamics. [abstract] No numbers.

### A1.4 Limits stated

The extract states none beyond remarks that the output and input coding are a design choice and that the best 422 is below 446 reported in the literature for another method. [page] Not found otherwise.

**One number with its range (A1):** Not found for mutation shares. Format number: promoter has 8 fixed bits of 32; gene body 5 x 32 = 160 bits; DM genomes 7 doublings at 2% mutation. [page] Reported.

---

## A2. Aevol (Knibbe, Beslon and colleagues)

Sources: Batut et al. 2013 BMC Bioinformatics 14:S11 [page, PMC3851946]; Luiselli et al. 2024 Genome Biology and Evolution, "Genome streamlining: effect of mutation rate and population size on genome size reduction" [page, PMC11666309; the first 100,000 of 117,716 characters]; Rutten, Hogeweg and Beslon 2019 BMC Evol Biol 19:191 [page, PMC6800497; 100,000 of 124,487 characters]; Knibbe et al. 2007 Mol Biol Evol 24:2344 [abstract, via search]; Liard et al. 2020 Artificial Life 26:38 [abstract, via search]; Mérot et al. 2020 [snippet]. Luiselli et al. 2025 (Mol Biol Evol, PMC12690204) used a separate Python model, not Aevol [page]; it is used below only in A2.5. The RAevol paper (Beslon et al. 2010) was not found or opened.

### A2.1 The format (Batut et al. 2013) [page]

- **Genome.** A circular, **double-stranded** binary chromosome (0 pairs with 1); genes lie on either strand, separated by non-coding stretches. Population size N fixed (1,000 in Batut), each generation fully replaced, asexual.
- **Promoter, found by distance to a consensus.** A promoter is any site within **Hamming distance d <= d_max** of a 22-bit consensus `0101011001110010010110`; d_max = 4. **Expression level** `e = 1 - d/(1 + d_max)`. (Reader's inference: with d_max = 4, e runs over 1, 0.8, 0.6, 0.4, 0.2.) Terminator: a hairpin with a 4-bit stem and 3-bit loop. Promoter and terminator delimit transcribed regions on both strands.
- **Translation.** Start signal `011011****000` (a ribosome-binding motif then a start codon 000); stop codon 001; read three bits per codon; no stop means no protein. Overlapping genes and operons occur.
- **Gene to function.** Codons map through a genetic code onto three parameters of a triangle: centre `m` in [0,1], half-width `w` in [0, w_max] (the extract gives w_max = 5x10^-3), height `h` in [-1,1], each decoded from Gray code. Height of the protein's triangle `H = e * |h|`; sign of h = activator (h > 0) or inhibitor (h < 0). [page]
- **Phenotype and fitness.** Activator and inhibitor triangles combined with Lukasiewicz fuzzy operators (the extract's formula was garbled; not stated here). Environment `f_E` is a sum of three Gaussians whose means move as an AR(1) process (sigma 0.005, tau 2,500). Fitness comes from the gap `g` between `f_E` and the phenotype `f_P`, integrated over [0,1]. Reproduction probability proportional to `exp(-k * g)`, with selection strength k = 750 (control) or 250 (relaxed). [page]
- **What products do.** They are not regulators in the 2013 model: they contribute to one curve that is compared with a target. "The model has no regulatory or metabolic networks" (Rutten et al. 2019 limit). [page] RAevol (Beslon et al. 2010) adds regulation; not read.

### A2.2 Mutation operators and rates

Per base pair per replication, Batut et al. (genome ~11,800 bp) [page]:

| Operator | Rate |
|---|---|
| point mutation (bit flip) | 5e-6 |
| small insertion (1 to 6 bp) | 5e-6 |
| small deletion (1 to 6 bp) | 5e-6 |
| large deletion | 5e-5 |
| duplication | 5e-5 |
| inversion | 5e-5 |
| translocation | 5e-5 |

Rearrangement counts per replication are drawn from binomial laws, rearrangements are applied in random order before local mutations, genome length can change. Reader's inference: at 11,836 bp the local mutations total about 0.18 per genome per replication and the four rearrangements about 2.4.

Other rate sets: Luiselli et al. 10^-6 per bp for each of the same seven types, fixed per base so that the per-genome rate scales with genome length; mutation rate varied 1x to 16x and N from 64 to 16,384. [page] Rutten et al.: point 10^-6 (wild type) or 10^-4 (mutators, x100), small indels 10^-6, inversion, translocation, large duplication and large deletion 10^-5 per bp. [page] Reader's inference: at 8,052 bp (their wild-type mean) the rearrangements total about 0.32 per genome per generation and point mutations about 0.008 (wild type) or 0.8 (mutator).

### A2.3 What was measured

- **Genome length and its cause.** Under relaxed selection (k 750 to 250) for 300,000 generations: genome 11,836 +/- 261 to 7,746 +/- 652 bp (-35%); non-coding 5,038 +/- 168 to 2,293 +/- 329 (-55%); coding bases -20%; genes 107 +/- 9 to 91 +/- 8; coding fraction 57.4% +/- 1.7 to 70.2% +/- 5. Authors attribute most of the loss to non-coding DNA, through indirect selection for mutational variability. Four replicates per condition. [page] Demonstrated.
- **Population size and mutation rate (Luiselli et al.).** Five wild types, N = 1,024, 10 million generations; baseline genome 14,045.5 bp, coding 9,675.4, non-coding 4,370, coding fraction 0.69. Raising N 4x or 16x cut genome size mainly through non-coding DNA, coding fraction rising to about 80% and 88%. Raising mutation rate 4x or 16x cut coding and non-coding DNA, coding fraction again about 80% and 88%. Along constant N times mu, coding fraction stayed near-constant while genome size varied (13,821 down to 7,561 bp). Deletion bias gave 11,623 bp (coding 0.78), duplication bias 16,350 bp (0.61). [page] Demonstrated.
- **Neutral share (robustness).** The proportion of offspring with no or only neutral mutations: **92% at the baseline rate, 71% at 4x, 26% at 16x**, below 50% at 16x throughout. Robustness rose with N, mainly through chromosomal rearrangements. The paper reports no general neutral/deleterious/lethal split. [page] Demonstrated.
- **Mutational neighbourhood (Rutten et al.).** From 2 million offspring per clone: beneficial fraction 0.31% (generation 300,000) to 0.55% (390,000); neutral offspring stayed near 37% on average. The 100 mutator clones fixed 4,140 large duplications, the "overwhelming majority" exactly neutral. Mutators lost 359 bp of coding, gained 1,314 bp non-coding, whole genome +954 bp; 62 of 100 mutator lineages ended better than their start, 25 beat the controls. [page] Demonstrated. (Reader's inference: the 37% neutral figure here is not comparable to the 92% above; the mutation rates and genome lengths differ.)
- **Why genome size is set (Knibbe et al. 2007).** A trade-off between faithful transmission and exploration of nearby variants led robustly to non-coding DNA accumulating; the abstract frames non-coding DNA as indirectly selected because it eases rearrangement. [abstract] [snippet] Mérot et al.: rearrangements regulate genome size through indirect selection for reproductive robustness. [snippet]
- **Duplication then divergence giving new function.** Not found as a measured quantity in the Aevol texts read. Liard et al. 2020 report a "complexity ratchet" from epistasis: in a large share of runs the organism evolved a complex structure though less fit than simple ones, with no robustness or evolvability advantage. [abstract] [snippet]
- **Robustness and evolvability.** As above: robustness 92%, 71%, 26% neutral offspring.

### A2.4 Limits stated

Simulated organisms are not real bacteria and values are not directly comparable; four replicates; parameters chosen after preliminary analyses; relaxed selection reproduces a Prochlorococcus-like pattern but not the endosymbiont pattern (Batut). [page] Census N used, not effective N; N reduced and mutation raised to keep N times mu comparable; per-base rate fixed so it cannot evolve; no mobile elements, recombination or resource limits (Luiselli). [page] Population about 10^3 against about 10^7 in the long-term E. coli experiment; no regulatory or metabolic network; no mutational bias; constant environment; mutators cannot lose the mutator state (Rutten). [page]

### A2.5 One related model, not Aevol [page]

Luiselli et al. 2025 give closed forms: the probability that a deletion is neutral `nu_del = z_nc (z_nc + g) / (2 g L^2)` and for a duplication `nu_dupl = (z_nc + z_c - g)(z_nc + g) / (2 g L^2)`, where `z_nc` is non-coding length, `z_c` coding length, `g` gene count and `L` genome length; the equilibrium non-coding fraction depends on N times mu and on deletion against duplication bias. All gene-base deletions and promoter-covering duplications are lethal in that model. Tentative (the paper says structural rates are unknown).

**One number with its range (A2):** neutral offspring share 92% to 26% as the per-base mutation rate rises 1x to 16x at about 14,000 bp. [page] Demonstrated, one study.

---

## A3. The Hogeweg group's virtual cells

Sources: Cuypers and Hogeweg 2012, "Virtual genomes in flux", Genome Biol Evol [page, PMC3318439, 100,000 of 133,232 characters]; Cuypers and Hogeweg 2014, whole-genome duplication [page, PMC3990473, 100,000 of 123,149]; Cuypers, Rutten and Hogeweg 2017 [page, PMC5329926, 100,000 of 113,506; identification by search result]; Crombach and Hogeweg 2008, PLoS Comp Biol 4:e1000112 [page, PMC2432032]; van Dijk (Virtual Microbes) 2016 workshop slides [snippet only].

### A3.1 The Virtual Cell format (Cuypers and Hogeweg 2012, adapted from Neyfakh et al. 2006) [page]

- **What the cell must do.** Keep two internal molecules, resource A and energy carrier X, near target concentration 1 each while the outside concentration of A changes.
- **Genome.** A circular genome of genes in order; initially about 10 genes, transcription factors twice as many as enzymes and pumps. A gene codes for one of five protein types: **pump** (imports A using X; parameters Ka, Kx, Vmax), **catabolic enzyme** (converts A to X, 1:4), **anabolic enzyme** (consumes A and X), and **two transcription-factor types** (ligand A or ligand X).
- **How a regulator finds its target.** Each gene has a **promoter strength** and an **operator value**, both integers 1 to 10; each TF has a **binding-sequence type** from a closed discrete set. A TF acts on a gene whose operator value matches its binding type; binding and dissociation constants bounded 0.1 to 10; regulatory effect differs in ligand-free and ligand-bound states. [page] I could not read how a mismatch is scored; the 2014 paper's authors say "discrete binding motifs prevented fine-grained subfunctionalization". Not found: any closeness-to-strength formula.
- **Expression and products.** Concentrations follow differential equations; protein degradation fixed at 0.1; a cell that does not reach a steady state gets fitness 0 (in the 2017 paper, failure to equilibrate within 1,000 steps). Products are catalysts and transporters acting on A and X, plus TFs.
- **Population.** 1,024 cells, 10,000 generations by default. Fitness from how close steady-state A and X sit to target in sparsely sampled environments, changing with probability 0.4. [page]

### A3.2 Mutation operators and rates [page]

- 2012: **per-gene mutation rate 0.05**, split equally among point mutations, duplications, deletions and rearrangements. Point mutations rescale a parameter by a random factor bounded 0.1 to 10; operator and binding-sequence values are redrawn 1 to 10. Large-scale events occur at most once per generation, affect up to half the genome, average about a quarter. No explicit bias towards gain or loss. Reader's inference: at 10 genes that is 0.5 events per genome per generation, rising with gene count.
- 2014: segmental duplications, deletions and reinsertions covering up to a quarter of the genome at about **0.024 per generation** (reinsertion 0.048); whole-genome duplication (WGD) about 0.3% of the population per generation, roughly ten times less often than small-scale duplication; point-mutation rate per gene about five times that of large-scale events.
- 2017: point mutation multiplies one attribute by a log-distributed factor in 0.1 to 10; large events delete, duplicate or invert a stretch of 1 to a quarter of the genome; WGD duplicates the whole genome; the numeric per-gene rate is not stated in the extract.

### A3.3 What was measured

- **Genome length over a run.** Across 74 runs genomes expanded on average **8.3-fold (SD 6.7) in the first 1,000 generations**, then streamlined by up to 4.7-fold (SD 2.6). Doubling population size lowered the minimum genome size (22 against 37 genes). Single-gene duplications and deletions alone did not reproduce the expansion: it needed large-scale events. [page] Demonstrated.
- **Why.** Early duplications were more often beneficial; deletions became more lethal as redundancy was lost; later neutral stretches expanded and contracted without cost; mutational load (from point mutants of neutral genes) was high during expansion and fell during streamlining. [page] Demonstrated. A summary also says the early inflation is "largely neutral" and adds degrees of freedom for adaptation. [snippet]
- **Neutral, lethal, helpful shares.** Tracked over time as curves; no overall percentages in the extracts. Within an individual, mutations of large benefit were about 10^-5 to 10^-3 (2017); point mutations alone sufficed to readapt in about 10% of early environmental changes, about 50% of later ones. [page] Reported.
- **Duplication then divergence.** WGD became fixed in about 30% of lineages; accepted WGDs came almost always within 500 generations of the environmental change; without WGD the neutral control lost about two thirds of its original gene content, while WGD lineages kept a larger share of ancestral genes for over 5,000 generations. Retained duplicate pairs showed **almost no subfunctionalization**; retention was attributed to dosage balance, strongest for TFs of high out-degree. Singletons in WGD lineages diverged faster and had lower connectivity. The text gives no exact share of retained pairs (figure only). [page] Demonstrated.
- **Evolvability.** 2017: recovery from a change got faster and needed fewer mutations; 83% and 86% of populations reached fitness above 0.85 within 1,000 generations in two environments; across 14,000 generations 52% and 75% of replicates failed to readapt at some point; success on the next change 55% after a failure and 93% after a success; modular regulators in 27% (full environments) and 94% (simplified); no evolved mutation rate reported. [page] Demonstrated.
- **Crombach and Hogeweg 2008 (a smaller, fixed-gene-type model).** Linear chromosome of n = 20 genes, about 2 binding sites per gene; each gene has an expression threshold in {-2,-1,0,1,2} and an identification tag (gene types, a closed set); each binding site has a preferred tag and a sign (+1, -1). Threshold network updated in parallel, 11 propagation steps; loss of a gene type is lethal. Rates per gene or site: gene duplication 2e-4, gene deletion 3e-4, threshold change 5e-6, site duplication 2e-5, site innovation 1e-5, site deletion 3e-5, preference change 2e-5, weight change 2e-5, deletions deliberately more frequent than duplications. "The majority of mutations was still neutral"; 11 of 15 runs evolved "evolutionary sensors" (hub genes or genes feeding a hub); of 106 deleterious ancestor mutations, 70 became advantageous after an environmental switch. Limit: on a small lattice neutral mutations accumulated (a Muller's ratchet) and evolvability was lost. [page] Demonstrated. Reader's inference: at 20 genes the gene-level rates come to 4e-3 duplications and 6e-3 deletions per genome per generation.
- **ten Tusscher and Hogeweg 2011 (body-plan patterning).** Genes are nodes of 16 types; links from upstream binding sites, each +1 or -1; ODE expression with fixed rates; mutations duplicate or delete genes and sites and change a site's type or sign; population about 600; mutation rate raised tenfold in a robustness test. Two strategies evolved, segments first (SF) or segments and domains together (SS); default 66.7% SS, 33.3% SF; at mutation x10 SF 78%; SF-derived genomes succeeded in 13.3 of 20 further runs (67%) against SS 3 of 20 (15%). Networks had about 24 to 26 genes and 75 to 97 connections. The authors conclude that evolvability arose as a by-product of selection for robustness. [page] Demonstrated.

### A3.4 Limits stated

Only tandem duplications; no protein folding stability; sparse stochastic fitness; results depended on the mutation scheme; parameters chosen pragmatically; yeast comparison qualitative (2012). WGD only by autopolyploidy; discrete motifs prevent fine subfunctionalization; proxy environmental changes (2014). Results contingent on history; some lineages stay stuck (2017). [page]

**One number with its range (A3):** genome length rose 8.3-fold on average (SD 6.7, over 74 runs) in the first 1,000 generations, then fell by up to 4.7-fold (SD 2.6). [page] Demonstrated.

---

## A4. The classic small models with fixed size

Sources: Wagner 1996, Evolution 50:1008 [snippet only]; Siegal and Bergman 2002, PNAS 99:10528 [snippet; companion commentary by Stearns read as page, PMC124892]; Draghi and Wagner 2009, J Evol Biol 22:599 [snippet; PDF binary]; Wikipedia, "Wagner's gene network model" [page]; Huerta-Sanchez and Durrett (secondhand statement, snippet).

### A4.1 The format [page, Wikipedia]

- **Genes and matrix.** N transcription-factor genes; an N x N regulatory matrix with real-valued entries (positive activate, negative repress, 0 none). **No pattern, no position, no closeness measure**: the wiring is the matrix, stored directly. The page gives no values of N or of entry range.
- **State and update.** State of each gene -1 (off) or +1 (on) in the original; next state = a filter function of the weighted sum of all current states; original filter a step function (-1, 0, +1); variants use a sigmoid with steepness parameter. Start from an initial state; a genotype is viable if it reaches a **stable** expression pattern; oscillating ones are discarded.
- **Evolution cycle.** Fixed population size, non-overlapping generations, one random viable founder cloned, parents sampled with replacement, offspring asexual or recombined; each matrix element mutates with probability mu; a mutant survives with probability equal to its fitness (1 if stable, 0 if not in the simplest version). The page gives no values for N or mu.
- A secondhand statement: Wagner (1996) and Siegal and Bergman (2002) "primarily considered the case N = 10". [snippet] Reported.

### A4.2 What was measured and shown

- Wagner 1996, per the Siegal and Bergman framing: canalization against perturbations evolves under stabilizing selection. [snippet] Reported.
- Siegal and Bergman 2002: robustness to genetic perturbation can appear as a by-product, not only as adaptive canalization. [snippet]; Stearns's commentary: genetic canalization is plausibly selected only at mutation rates above 10^-4 per locus. [page] Reported. Bergman and Siegal 2003: knocking out almost any gene releases hidden variation in the network model. [snippet]
- Draghi and Wagner 2009: fluctuating selection can raise evolvability of the networks, with a genotype-phenotype-map analysis linking evolvability, architecture and robustness. [abstract] [snippet] Later work (Steiner 2012) found evolvability emerged more readily under positively autocorrelated environmental noise. [snippet] Reported.
- Shares of neutral, harmful, lethal mutations: Not found in the text I could open.

### A4.3 What fixed-size networks could not show

Reader's inference from the formats: the matrix has a fixed gene count and every entry exists, so gain or loss of genes, of regulatory links by duplication, or of genome length cannot occur. Against that, the Hogeweg models (A3) let the number of genes and binding sites vary by duplication and deletion, and Aevol (A2) lets genome length vary. The papers I read for the fixed-size models do not state this limit themselves; no authors' statement was found.

**One number with its range (A4):** Not found (rates and N not obtained). Secondhand: N = 10 genes; genetic canalization selected only above 10^-4 mutations per locus (Stearns's commentary). [page] Reported.

---

## A5. Avida as the comparison on mutational effects

Sources: Lenski, Ofria, Collier and Adami 1999, Nature 400:661 [abstract only, via search; the Nature page redirected to a login handshake]; Wilke et al. 2001, Nature 412:331 [snippet of abstract]; Adami, "Selective pressures on genomes in molecular evolution" (arXiv quant-ph/0301075) [page].

- **What Avida is.** Self-replicating programs that mutate and adapt. [snippet]
- **Lenski et al. 1999.** More complex digital organisms were more robust than simple ones to the average effect of single mutations; interactions among mutations (epistasis) were common. The shares of lethal, harmful, neutral mutations were **not found** in the text I could open. [abstract] [snippet] Reported.
- **Definitions in the Avida work read.** Neutral = fitness change smaller than 1/N, N = 3,600; "neutrality" = fraction of mutations that are neutral or beneficial; mutation rates in the sets 0.5%, 0.75%, 1.0%, 1.5% per copied instruction; the ancestor 20 instructions long, some sets fixed at 100. The numeric shares appear only in a figure. [page, Adami]
- **Wilke et al. 2001 ("survival of the flattest").** Forty pairs of populations from 40 ancestors, one of each pair with a 4-fold higher mutation rate; in 12 cases the low-rate population's dominant genotype replicated more than 1.5 times faster; at high mutation rates the winner shifted to the slower but flatter, more robust genotype. [snippet] Demonstrated.

**One number with its range (A5):** Not found for lethal, harmful and neutral shares. Wilke et al.: 12 of 40 pairs with a more-than-1.5-fold replication gap at a 4-fold mutation difference. [snippet] Reported.

---

## A6. Regulation by position against regulation by pattern match; kept duplicates in artificial genomes

- **A direct comparison of the two schemes** (the same task, regulation by position against by match, with measured outcomes): **Not found.** One search found no source that models fixed pre-specified connections beside sequence matching in one study. [snippet]
- **Related, from search summaries only.** Sequence-matching models in the style of Reil, where a protein that matches a genome site becomes a transcription factor of the next downstream gene, show that a point mutation can rewire several links at once and that structurally neutral mutations exist; one 2007 Artificial Life paper notes that the match must be perfect there. Which of two arXiv results (0908.3610, 0804.4714) held which statement was not separated. [snippet] Reported. A 2011 PLoS Comp Biol study of real fly genomes found that local duplication was the likely origin of neighbouring TF binding sites up to about 50 bp apart. [snippet]
- **Share of gene duplications kept and diverged in an artificial genome.** Closest measurement: in Cuypers and Hogeweg 2014 the conserved WGD pairs showed almost no subfunctionalization, and about two thirds of ancestral gene content was lost without WGD (A3.3). The share of single-gene duplicates kept, as a number: **Not found.** In Aevol, 4,140 large duplications fixed by 100 mutator clones were mostly neutral (A2.3); share kept as new function: Not found.

**One number with its range (A6):** Not found.

---

# PART B. MUTATION IN REAL SINGLE-CELLED ORGANISMS

## B1. Mutations per base and per genome per generation

Sources: Lynch 2010, Trends in Genetics [page, PMC2910838]; Drake et al. 1998, Genetics 148:1667 [snippet; PMC page returned a browser check]; Lee et al. 2012, PNAS 109:E2774 [page, PMC3478608, 100,000 of 132,634 characters]; Sung et al. 2012, PNAS 109:18488 [snippet]; Wikipedia, drift-barrier hypothesis [page, gave no numbers].

- **Per base.** E. coli 0.26e-9 and S. cerevisiae 0.33e-9 per site per generation (Lynch 2010, Table 1). [page] Lee et al. 2012 (mutation-accumulation lines plus whole-genome sequencing): **2.2e-10 per nucleotide per generation** (midpoint of limits), Table 1 values 1.88e-10 (3,080 generations, 38 lines, 93 substitutions, 9 indels) and 2.45e-10 (6,356 generations, 21 lines, 140 substitutions, 12 indels); per genome 0.87e-3 and 1.14e-3; the paper's own best estimate about 1.0e-3 per genome per generation, about three times lower than earlier figures (press-release wording). [page] [snippet] Demonstrated.
- **Per genome.** Drake et al. 1998: DNA microbes about 0.003 (1/300) per genome per replication, nearly constant while genome sizes span about 6x10^3 to 4x10^7 bases; lytic RNA viruses about 1; retroviruses and one retrotransposon about 0.1; budding yeast 2.7e-3 (BioNumbers entry based on the review). [snippet] Lynch 2010 repeats the figure: microbes "about 0.003 per cell division", unexplained. [page] Established (two sources agreeing). Reader's inference: Lee's 1.0e-3 is about a third of Drake's 3e-3.
- **Scaling with genome size.** Lynch 2010: dsDNA viruses, bacteria and archaea pooled `log10(u) = 0.24 - 1.12 log10(G)` (G in megabases, r^2 = 0.72; the extract says it depends largely on bacteriophage data); cellular organisms `log10(u) = -0.81 + 0.68 log10(G)`, r^2 = 0.80; vertebrates nearly 100x above prokaryotes per generation. [page] Reported. Reader's inference: a slope of -1.12 on per-site rate means the per-genome rate falls only slightly with G, which fits the near-constant per-genome figure.
- **Drift-barrier hypothesis.** Selection lowers the mutation rate until the power of drift stops it. Lynch 2010: per-site rate against effective population size Ne, slope -0.60 (SE 0.16, r^2 = 0.84) for nuclear genomes, -0.52 (SE 0.02, r^2 = 0.99) if prokaryote Ne is 10x too low; an antimutator is invisible to selection unless it cuts the genome-wide deleterious rate by more than about `[1/(2Ne) + s_r] / (2 s_d)`, with mean harmful effect `s_d` of 10^-3 to 10^-2, i.e. "perhaps an order of magnitude" cut. Large genomes are said to expand passively as Ne falls, not to lower fidelity directly. [page] Sung et al. 2012 fit `log10(u * Ge) = 3.109 - 0.757 log10(Ne)`, r^2 = 0.844 (genome size and Ne). [snippet] Massey 2013 argued proteome size, not drift, is the main determinant; the authors replied that drift does matter. [snippet] Demonstrated, disputed.
- **Unicellular eukaryotes.** Lynch 2010 gives no separate number beyond "intermediate"; archaea not separately estimated. [page] Not found for archaea.

**One number with its range (B1):** substitution rate 2.2e-10 per nucleotide per generation for E. coli (1.88e-10 to 2.45e-10 in two experiments), about 1.0e-3 per genome per generation; Drake's DNA-microbe figure about 3e-3 per genome. [page] [snippet] Established.

## B2. The spectrum of mutation types

Sources: Lee et al. 2012 [page]; Andersson and Hughes 2009, Annu Rev Genet 43:167 [snippet via citing works]; Anderson and Roth 1977, Annu Rev Microbiol 31:473 [snippet: existence only]; Reams and Roth 2015, Cold Spring Harb Perspect Biol [abstract]; Lynch and Conery 2000, Science 290:1151 [snippet]; Kuo and Ochman 2009 (via search summary) [snippet].

- **Substitutions.** E. coli wild type (233 substitutions): transitions 56%, transversions 44%; G:C to A:T 35%, A:T to G:C 21%. Mismatch-repair-defective (MutL minus) strain (1,625 substitutions): transitions about 97 to 98%, A:T to G:C 70%; rate **138x** wild type (2.75e-8 per nucleotide per generation). [page] Demonstrated.
- **Small indels (4 nucleotides or fewer).** About **one tenth** of the substitution rate in both strains (wild type 21 indels against 233 substitutions in the two sets; MutL minus 306 against 1,625); loss of mismatch repair raised the indel rate 288-fold. [page] Reader's inference: 21/233 is about 9%.
- **Duplication and amplification.** Citing papers give a range of **10^-6 to 10^-2 per cell per generation** for duplication of genes or regions, "orders of magnitude" above point mutation, and say that at 10^-3 to 10^-1 per generation a duplication reverts to one copy or amplifies further. [snippet] Reported. The brief gave 1e-5 to 1e-2; the lower bound 1e-5 was **not confirmed**, the summaries say 1e-6. Anderson and Roth: duplication frequency measured at 38 chromosomal sites in Salmonella, arising mostly by unequal recombination between ribosomal RNA operons; the values I was asked to check (about 1e-4 per cell, loss about 1e-2 per division) were **not confirmed**. [snippet] Reams and Roth say formation rates are "difficult to measure" and mechanisms vary with position. [abstract]
- **Deletions.** Kuo and Ochman 2009: deletions outweigh insertions by at least 10 to 1 in most prokaryotes, near 1 to 1 in eukaryotes. [snippet] Reported. Koskiniemi et al. see B5.
- **Fate of duplicates (eukaryotes).** Lynch and Conery 2000: between **50% and 92%** of duplicate genes eventually lost, depending on parameters; selection on the survivors rises about tenfold as duplicates evolve new function. The half-life and per-gene duplication rate I was asked to check (about 4 million years) were **not confirmed**. [snippet] Reported.
- **Rearrangements per genome.** Not found as a per-genome rate for a microbe.

**One number with its range (B2):** gene duplication 10^-6 to 10^-2 per cell per generation (two citing papers); small indels about 0.1 of the substitution rate (E. coli). [snippet] [page] Reported for duplication, Demonstrated for indels.

## B3. The distribution of fitness effects (DFE) of new mutations in microbes

Sources: Sanjuan, Moya and Elena 2004, PNAS 101:8396 [page, PMC420405; virus, not a cell]; Robert et al. 2018, Science [snippet]; Kibota and Lynch 1996, Nature 381:694 [snippet]; Elena et al. 1998 [snippet]; Perfeito et al. 2007, Science 317:813 [snippet, plus BioNumbers excerpt]; Eyre-Walker and Keightley 2007, Nat Rev Genet 8:610 [snippet only; the open PDF copy returned 404].

- **Single substitutions in vesicular stomatitis virus (91 clones).** Lethal **26.4%** (24), deleterious **35.2%** (32), neutral **29.7%** (27), beneficial **8.8%** (8); mean deleterious effect about **-19.9%** of fitness; deleterious effects log-normal; beneficial effects gamma distributed with expected gain 1% for random mutations. [page] [snippet] Demonstrated. The page's shares sum to 100.1%, rounding. This is an RNA virus; no cellular microbe was read with these four shares.
- **E. coli, single cells followed with a repair-system marker (Robert et al. 2018).** About 20,000 mutations over hundreds of generations; **1% lethal**; non-lethal effects heavy-tailed, mostly quasi-neutral, **average cost 0.3%**. [snippet] Reported.
- **E. coli, mutation accumulation (Kibota and Lynch 1996).** 50 lines, 300 bottlenecks; genomic deleterious mutation rate `Ud` about 1.9e-4 per genome per generation after bias correction (BioNumbers lists 1.7e-4). Mean selection coefficient not obtained. [snippet] Reported. Reader's inference: against about 1.0e-3 total (B1), a deleterious fraction near 0.19 would follow, but the two come from different strains, assays and years, so the ratio is not a measurement.
- **E. coli, 226 random Tn10 insertions (Elena et al. 1998).** A compound gamma-plus-uniform distribution fit; mean fitness reduction about 3%, long flat tail (a catalogue snippet next to the reference list, flagged by the search tool as uncertain). [snippet] Reported. Insertions are not point mutations.
- **Beneficial mutations (Perfeito et al. 2007).** Rate about **1e-5 per genome per generation** (a smaller-population estimate 2e-5), mean advantage about 1%, about 1,000 times above earlier estimates; the estimate assumes no clonal interference and would be an underestimate if it is strong. [snippet] Reported. Reader's inference: 1e-5 beneficial against about 1e-3 total per genome gives about 1% beneficial among new mutations, subject to the caveats above.
- **Eyre-Walker and Keightley 2007.** Review's stated conclusion that the deleterious DFE is complex and multi-modal; the shares for microbes were not obtained. A related human estimate: under 15% of amino-acid mutations strongly deleterious. [snippet] Not found for microbial shares.

**One number with its range (B3):** lethal share 1% (E. coli single cells, Robert et al.) to 26.4% (single substitutions in an RNA virus); mean harmful effect 0.3% to about 20%. The two differ in organism, mutation class and method. [snippet] [page] Reported.

## B4. Mutation rate as something the cell sets

Sources: Sniegowski, Gerrish and Lenski 1997, Nature 387:703 [snippet]; Lee et al. 2012 [page]; Lynch 2010 [page]; Rutten et al. 2019 (in silico) [page].

- **Mutators in the long-term experiment.** Three of twelve populations became mutators with genome-wide rates about **100-fold** above the ancestor, by DNA-repair defects, in the first 10,000 generations; spread by hitchhiking with beneficial mutations, not through a benefit of the mutator state. Later work saw spontaneous mutators spread in the mouse gut. [snippet] Reported. Lee et al.: loss of mismatch repair gave **138-fold** (substitutions) and 288-fold (indels). [page] Demonstrated.
- **Cost of fidelity.** Lynch 2010 states the repair-cost idea (Drake 1991) predicts higher replication cost in multicellular species, argues multiple replication origins offset it, and favours drift over cost; a quantity "cost of copying more exactly" was **not found** as a number. [page] Argued. Transcription error per base: E. coli 1e-5; yeast 2e-6 to 3e-4; translation error per codon 6e-4 (E. coli) and 2e-3 (yeast). [page] Reported.
- **Stress-induced mutagenesis.** **Not found**; not opened.
- **In silico.** Rutten et al.: mutator populations (100x point rate) first lose fitness, then 62% of 100 lineages recovered their starting fitness and 25% overtook controls by reducing coding DNA and expanding non-coding DNA. [page] Demonstrated (simulation).
- **The Aevol evolved per-base rate:** the rate is fixed and cannot evolve (Luiselli, Rutten). [page]

**One number with its range (B4):** mutator effect on the genome-wide rate about 100-fold (E. coli, 3 of 12 populations), 138-fold for substitutions in a mismatch-repair mutant. [snippet] [page] Demonstrated.

## B5. Loss of genes not in use; genome reduction

Sources: Koskiniemi et al. 2012, PLoS Genet 8:e1002787 [page, PMC3386194]; Mira, Ochman and Moran 2001, Trends Genet 17:589 [snippet; PDF title page only]; Kuo and Ochman 2009 [snippet]; Giovannoni streamlining theory (Wikipedia and a Genome Biology Evolution reference list) [snippet]; Batut et al. 2013 and Luiselli et al. 2024 (A2) [page].

- **Deletion rate, Salmonella enterica, 11 chromosomal positions.** Apparent rates about **0.5e-9 to 2.2e-8 per cell per generation**; normalized per kilobase of deletable DNA about 0.5e-11 to 1.25e-9, a roughly 225-fold range; three highest in a region of about 2 Mbp near the replication terminus. Deletions isolated 2 to 67 kbp; of 30 sequenced, 19 had 6 to 15 bp homology at the ends. [page] Demonstrated.
- **Fitness of deletions.** 15 of 55 deletions grew faster in rich or poor medium (13 of 55 in the screen, about 25%); selection-coefficient gains +0.017 to +0.054; in serial passage for 1,000 generations 2 of 6 reconstructed deletions raised fitness (by 4.7% and 3.2%). Authors: selection can be a significant driver of gene loss. [page] Demonstrated.
- **Deletional bias.** Mira et al.: pseudogene comparison shows the mutational process in bacteria is biased to deletions, so superfluous sequence is removed; Kuo and Ochman quantified deletions over insertions at least 10 to 1 in most prokaryotes, near 1 in eukaryotes. [snippet] Reported (several secondhand sources agree: Established as a direction, Reported as a ratio).
- **Streamlining.** Giovannoni's argument: small genomes lower replication cost, and large effective population size makes selection efficient; the 2024 Prochlorococcus study and others dispute the large-Ne assumption, noting reduction may date from the distant past. The genome sizes of Pelagibacter (the figure 1.3 Mbp from my brief) were **not confirmed**. [snippet] Argued. In silico: relaxed selection shrank an Aevol genome 35%, and raising N cut non-coding DNA only (A2.3). [page]
- **Rate of loss of a gene not in use, as a per-gene per-generation figure:** the Salmonella data are the nearest; reader's inference: a 10-kb unit at the apparent-rate range above corresponds to loss of order 10^-9 to 10^-8 per generation, the numbers for the deletable region scaled by length not being given in the extract.

**One number with its range (B5):** spontaneous deletion rates 0.5e-9 to 2.2e-8 per cell per generation across 11 positions (225-fold range per kb), about 25% of deletions beneficial in at least one medium. [page] Demonstrated, one study.

---

# Summary tables

## Table 1. Formats

| System | How a regulator finds its target | Closeness measure | Mutation operators | What was measured |
|---|---|---|---|---|
| Banzhaf ARN | by pattern: protein 32 bits against enhancer/inhibitor site | count of ones in XOR (u, 0 to 32); strength `exp(beta (u - u_max))` | bit flip (adaptive 1% start); duplication only at genome creation | pole balancing, robustness not given as shares; duplication-divergence gives scale-free motifs |
| Aevol | no regulators in the base model; promoter by distance to a 22-bit consensus; protein as fuzzy triangle | Hamming distance d <= 4; `e = 1 - d/5` | 7 types: point, small indel, large deletion, duplication, inversion, translocation | genome size, coding fraction, share of neutral offspring (92% to 26%) |
| Hogeweg virtual cell | TF binding-sequence type against gene operator value, discrete 1 to 10 | match of a discrete type; no distance formula found | per-gene 0.05: point, duplication, deletion, rearrangement; WGD | genome 8.3x inflation then 4.7x streamlining; WGD fixed in 30% |
| Crombach and Hogeweg | binding site tag against gene tag | exact tag (closed set) | gene and site duplication, deletion, innovation, change | most mutations neutral; evolutionary sensors in 11 of 15 runs |
| Wagner, Siegal and Bergman | fixed N x N matrix | none (matrix entry) | change of entries, probability mu | stability, robustness, canalization (numbers not obtained) |
| Avida | not a regulation model (program instructions) | none | per-instruction copy errors 0.5% to 1.5% | neutrality, epistasis, survival of the flattest |

## Table 2. Numbers

| Quantity | Value with range | Organism or system | Source | Tag | Grade |
|---|---|---|---|---|---|
| Substitution rate per site per generation | 2.2e-10 (1.88e-10 to 2.45e-10) | E. coli | Lee 2012 | page | Demonstrated |
| Substitution rate per site | 0.26e-9 and 0.33e-9 | E. coli, yeast | Lynch 2010 | page | Reported |
| Mutations per genome per replication | about 3e-3 | DNA microbes | Drake 1998 | snippet | Established |
| Mutations per genome per generation | about 1.0e-3 (0.87e-3 to 1.14e-3) | E. coli | Lee 2012 | page | Demonstrated |
| Mismatch-repair loss, substitutions | 138-fold | E. coli | Lee 2012 | page | Demonstrated |
| Small indels against substitutions | about 0.1 | E. coli | Lee 2012 | page | Demonstrated |
| Gene duplication rate | 1e-6 to 1e-2 per cell per generation | bacteria | Andersson and Hughes (cited) | snippet | Reported |
| Duplicate genes lost | 50% to 92% | eukaryotes | Lynch and Conery 2000 | snippet | Reported |
| Lethal, deleterious, neutral, beneficial | 26.4, 35.2, 29.7, 8.8 % (n = 91) | vesicular stomatitis virus | Sanjuan 2004 | page | Demonstrated |
| Lethal share; mean non-lethal cost | 1%; 0.3% | E. coli single cells | Robert 2018 | snippet | Reported |
| Deleterious genomic rate Ud | 1.9e-4 (1.7e-4) | E. coli | Kibota and Lynch 1996 | snippet | Reported |
| Beneficial rate | 1e-5 (2e-5) per genome per generation | E. coli | Perfeito 2007 | snippet | Reported |
| Mutator strength | about 100-fold, 3 of 12 populations | E. coli | Sniegowski 1997 | snippet | Reported |
| Deletion rate per cell per generation | 0.5e-9 to 2.2e-8 | Salmonella | Koskiniemi 2012 | page | Demonstrated |
| Deletions that raise fitness | about 25% | Salmonella | Koskiniemi 2012 | page | Demonstrated |
| Deletions against insertions | at least 10 : 1 | most prokaryotes | Kuo and Ochman 2009 | snippet | Reported |
| Drift-barrier slope, rate against Ne | -0.60 (SE 0.16); -0.52 (SE 0.02) | nuclear genomes | Lynch 2010 | page | Reported |
| Neutral offspring share | 92%, 71%, 26% at 1x, 4x, 16x rate | Aevol | Luiselli 2024 | page | Demonstrated |
| Genome change under relaxed selection | 11,836 to 7,746 bp (-35%) | Aevol | Batut 2013 | page | Demonstrated |
| Genome inflation then streamlining | 8.3x (SD 6.7), then 4.7x (SD 2.6) | virtual cell | Cuypers 2012 | page | Demonstrated |
| WGD lineages fixed | about 30% | virtual cell | Cuypers 2014 | page | Demonstrated |

---

# Could not open

- arXiv PDF 1005.2815 (Banzhaf model restated): binary; read its ar5iv HTML instead. Banzhaf 2003 chapter and Kuo, Banzhaf and Leier 2006: abstract records only; the Kuo thesis link redirected to a page that returned 403. core.ac.uk abstract page: 403.
- Binary PDFs returned and not parsed: Draghi and Wagner 2009, Siegal and Bergman 2002, Huerta-Sanchez and Durrett. Wagner 1996 (Evolution) not opened.
- Login handshakes (the fetch tool returned a redirect to an identity page, which I did not follow): Lenski et al. 1999 (nature.com), Rutten et al. 2019 PDF (springer), Nature Scitable page on DFE, Genome Biology spotlight on Lynch and Conery.
- PubMed Central browser-check pages (not worked round): Drake et al. 1998 (PMC1460098), Sung et al. 2012 (PMC3494944), Andersson and Hughes (PMC2040452) after earlier attempts; earlier fetches of PMC6829849 and the Reams and Roth PMC page. PubMed returned a cookie notice. Europe PMC full text returned HTTP 500. Eyre-Walker and Keightley copy at an arizona.edu host returned 404; the BioNumbers and Lynch-Conery follow-up fetches timed out or redirected.
- Not found at all: RAevol (Beslon et al. 2010), Liard et al. 2020 full text, Mira et al. 2001 full text, Giovannoni genome sizes, Anderson and Roth rates, Reams and Roth rate figures, stress-induced mutagenesis.
- No page contained text directed at me as an instruction.

# Sources

1. Nicolau M, Schoenauer M, Banzhaf W. Evolving genes to balance a pole (ARN restated). https://ar5iv.labs.arxiv.org/html/1005.2815 (arXiv 1005.2815) [page]
2. Banzhaf W. Artificial regulatory networks and genetic programming (2003). https://gpbib.cs.ucl.ac.uk/gp-html/banzhaf_2003_GPTP.html [snippet]
3. Kuo PD, Banzhaf W, Leier A. BioSystems 85:177 (2006). https://gpbib.cs.ucl.ac.uk/gp-html/DwightKuo2006177.html [snippet]
4. Nicolau M, Schoenauer M. BioSystems 98:137 (2009). https://gpbib.cs.ucl.ac.uk/gp-html/Nicolau2009137.html [snippet]
5. Batut B, Parsons DP, Fischer S, Beslon G, Knibbe C. BMC Bioinformatics 14:S11 (2013). https://pmc.ncbi.nlm.nih.gov/articles/PMC3851946/ [page]
6. Luiselli et al. Genome streamlining (Aevol). https://pmc.ncbi.nlm.nih.gov/articles/PMC11666309/ [page]
7. Luiselli et al. Structural mutations set an equilibrium noncoding fraction (Mol Biol Evol 2025). https://pmc.ncbi.nlm.nih.gov/articles/PMC12690204/ [page]
8. Rutten J, Hogeweg P, Beslon G. BMC Evol Biol 19:191 (2019). https://pmc.ncbi.nlm.nih.gov/articles/PMC6800497/ [page]
9. Knibbe C et al. Mol Biol Evol 24:2344 (2007). https://hal.archives-ouvertes.fr/hal-00391447 [snippet]
10. Liard V et al. Artificial Life 26:38 (2020). https://www.pubmed.gov/32027534/ [snippet]
11. Cuypers TD, Hogeweg P. Virtual genomes in flux. https://pmc.ncbi.nlm.nih.gov/articles/PMC3318439 [page]
12. Cuypers TD, Hogeweg P. Whole-genome duplication in virtual cells. https://pmc.ncbi.nlm.nih.gov/articles/PMC3990473 [page]
13. Cuypers TD, Rutten JP, Hogeweg P. Evolution of evolvability and phenotypic plasticity in virtual cells. https://pmc.ncbi.nlm.nih.gov/articles/PMC5329926 [page]
14. Crombach A, Hogeweg P. PLoS Comp Biol 4:e1000112 (2008). https://pmc.ncbi.nlm.nih.gov/articles/PMC2432032/ [page]
15. ten Tusscher KH, Hogeweg P. PLoS Comp Biol 7:e1002208 (2011). https://pmc.ncbi.nlm.nih.gov/articles/PMC3188509/ [page]
16. Wagner's gene network model. https://en.wikipedia.org/wiki/Wagner%27s_gene_network_model [page]
17. Stearns SC. Progress on canalization. https://pmc.ncbi.nlm.nih.gov/articles/PMC124892 [page]
18. Siegal ML, Bergman A (2002); Draghi J, Wagner A (2009). https://draghi.biol.vt.edu/wp-content/uploads/2019/10/draghi_wagner_2009.pdf [snippet; PDF binary]
19. Lenski RE et al. (1999) Nature 400:661. https://www.nature.com/articles/23245 [snippet]
20. Wilke CO et al. (2001) Nature 412:331. https://ui.adsabs.harvard.edu/abs/2001Natur.412..331W/abstract [snippet]
21. Adami C. Selective pressures on genomes in molecular evolution. https://ar5iv.labs.arxiv.org/html/quant-ph/0301075 [page]
22. Reil-style models and local duplication: https://ar5iv.arxiv.org/html/0908.3610 ; https://ar5iv.arxiv.org/html/0804.4714 ; https://arxiv.org/abs/1105.4751 [snippet]
23. Lynch M. Evolution of the mutation rate. https://pmc.ncbi.nlm.nih.gov/articles/PMC2910838 [page]
24. Drake JW et al. (1998) Genetics 148:1667. https://pubmed.ncbi.nlm.nih.gov/9560386/ [snippet]
25. Lee H, Popodi E, Tang H, Foster PL. PNAS 109:E2774 (2012). https://pmc.ncbi.nlm.nih.gov/articles/PMC3478608/ [page]
26. Sung W et al. PNAS 109:18488 (2012). https://pmc.ncbi.nlm.nih.gov/articles/PMC3494944 [snippet]
27. Andersson DI, Hughes D. Annu Rev Genet 43:167 (2009), via citing works. https://pmc.ncbi.nlm.nih.gov/articles/PMC2040452 [snippet]
28. Anderson RP, Roth JR (1977); Reams AB, Roth JR (2015). https://escholarship.org/uc/item/0p28q29b [snippet/abstract]
29. Lynch M, Conery JS. Science 290:1151 (2000). https://pubmed.ncbi.nlm.nih.gov/11073452/ [snippet]
30. Sanjuan R, Moya A, Elena SF. PNAS 101:8396 (2004). https://pmc.ncbi.nlm.nih.gov/articles/PMC420405/ [page]
31. Robert L et al. Science (2018). https://hal-cea.archives-ouvertes.fr/cea-01886121 [snippet]
32. Kibota TT, Lynch M. Nature 381:694 (1996). https://www.nature.com/articles/381694a0 [snippet]
33. Elena SF et al. (1998). https://pubmed.ncbi.nlm.nih.gov/9720287/ [snippet]
34. Perfeito L et al. Science 317:813 (2007). https://bionumbers.hms.harvard.edu/bionumber.aspx?id=112768 [snippet]
35. Eyre-Walker A, Keightley PD. Nat Rev Genet 8:610 (2007). https://doi.org/10.1038/nrg2146 [snippet]
36. Sniegowski PD, Gerrish PJ, Lenski RE. Nature 387:703 (1997). https://ideas.repec.org/a/nat/nature/v387y1997i6634d10.1038_42701.html [snippet]
37. Koskiniemi S et al. PLoS Genet 8:e1002787 (2012). https://pmc.ncbi.nlm.nih.gov/articles/PMC3386194/ [page]
38. Mira A, Ochman H, Moran NA. Trends Genet 17:589 (2001); Kuo CH, Ochman H (2009). https://computingbiology.github.io/docs/mira2001.pdf [snippet]
39. Streamlining theory (Giovannoni). https://en.wikipedia.org/wiki/Streamlining_theory [snippet]
40. Drift-barrier hypothesis. https://en.wikipedia.org/wiki/Drift-barrier_hypothesis [page, no numbers]

---

## Added by the lead, 5 Dec 2026: what this means for the law of heredity and for mutation

Inferences from the note, marked as such. The lead read the whole note and none of its
sources. Nothing in it was read as full text: the formats come from extracts made by a small
model, and most of Part B from search summaries. So nothing below is settled by this note
alone. Note 86 (the measured quantities of gene regulation in cells) is not yet in; the law
is not written until it is.

**What the note gives, in numbers.**

| | |
|---|---|
| Ways a regulator finds its target in the systems read | 3: a graded match of patterns (Banzhaf: strength `exp(beta (u - u_max))` over 32 bits); equality of a discrete tag (the Hogeweg models: one of 10 values); a fixed table (Wagner) |
| Systems of variable length in which genome length was measured over a run | 2 (Aevol, the virtual cell). In both, length was set by the load of mutation and by early duplication, not by a charge for carrying the genome |
| Mutations per genome per generation, real DNA microbes | 0.001 to 0.003 |
| The same in the artificial systems that evolved | 0.2 to 2.6 (Aevol, reader's arithmetic); 0.5 at 10 genes (virtual cell) |
| Population and generations in those systems | about 1,000 individuals; 10,000 generations (virtual cell) to 10 million (Aevol) |
| Offspring with no mutation or only neutral ones, Aevol | 92%, 71%, 26% as the rate rises 1, 4 and 16 times |
| New mutations in E. coli cells that kill; mean cost of the rest | 1%; 0.3% (one study, from a summary) |
| Share of new mutations that help, E. coli | about 1% (the reader's ratio of two summaries; not a measurement) |
| Duplication of a gene or region, bacteria | 0.000001 to 0.01 per cell per generation; deletions outnumber insertions at least 10 to 1 |
| Loss of mismatch repair | 100 to 138 times the rate; 3 of 12 long-term populations became such mutators |
| Measurements found of: position against pattern match; the share of duplicated genes kept and changed; the cost of copying more exactly | 0, 0, 0 |

**Readings.**

1. **Choice 5's "closeness of patterns" has a form that is exact in whole numbers.** In
   Banzhaf's network the strength falls by a fixed factor for each bit that differs. That
   is also what the physics of binding gives if each mismatch costs a fixed energy (to be
   confirmed or not by note 86). A fixed factor for each differing bit is a shift: no
   exponential is needed. This is a candidate for the measure choice 5 left open, not yet
   a decision.
2. **Two devices of Banzhaf's network are not physical and are not candidates:** the
   strength taken relative to the best match anywhere in the genome, and concentrations
   forced to sum to one. Ours are amounts of matter with a cost.
3. **A discrete tag is the alternative, and its own authors name its limit.** In the
   virtual cell, kept duplicates showed almost no division of function, and the authors
   say the discrete motifs prevented fine change. That supports a graded match. It is the
   authors' argument, not a measurement.
4. **Choice 5's claim that a duplicated gene becomes a new part is still only argued.** No
   system read measured the share of duplicates kept and changed. In the one that looked,
   duplicates were kept for dosage, not for new function. The lead does not expect new
   parts from duplication on the strength of this note; an experiment of step 2 has to
   measure it.
5. **Genome length will not be held by the charge for element C alone.** In both systems
   read, length rose early by duplication of stretches (8.3 times in the first 1,000
   generations of the virtual cell) and was later held by the load of mutation: the
   product of population and mutation rate set the share of the genome that codes. So a
   world of ours should be expected to grow its genomes early, and the cost of a step per
   unit grows with them. The engine and the card need a stated limit of genes in a genome
   (a run stops if it is passed; nothing is dropped), and the limit has to be measured, as
   for bonds.
6. **Duplication and deletion of a stretch of genes, not only of one gene, belongs among
   the mutations.** In the virtual cell, single-gene duplication and deletion did not give
   the early growth; stretches did. Choice 5 lists a gene duplicated or deleted and a
   stretch moved. Whether a stretch duplicated or deleted is added is decided with the law.
7. **The real rate of mutation cannot be used, and the reason is the number of
   individuals, not the format.** Worked for the world we would run: world E holds about
   1,000 units (E021); a generation is about 1,400 steps; the card runs that world at 325
   to 410 steps a second by the builder's measurement (the lead's own run is under way),
   so about 4 seconds a generation and about 20,000 generations in a day. At the real rate
   of 0.001 to 0.003 per genome that is 1 to 3 new mutations a generation in the whole
   world, about 1 in 100 of them helpful, most of those lost by chance: a handful of
   changes kept in a day. Real populations make up for the low rate by numbers a thousand
   to a million times ours. The artificial systems all set the rate a hundred to a
   thousand times above the real one, and Aevol shows what limits it: the share of
   offspring left unharmed (92% at the base rate, 26% at 16 times). So the rate is our
   hand, to be stated with its reason, and the measure to set it by is the share of
   daughters with no harmful change, not a real cell's rate.
8. **A unit setting its own mutation rate (choice 4) has support in direction only.**
   Mutators arise by loss of repair, about a hundredfold, and spread by being carried with
   a helpful change. No source gives what exactness costs. A law that charges energy for
   exactness would rest on our own number.
9. **Choice 5's first test of failure needs a sharper measure before it is used.** It
   reads: most single mutations to the starting genome either do nothing or kill; then the
   format gives selection nothing to work with. By the one study of cells in this note, a
   real genome nearly fits that wording: most mutations do almost nothing (mean cost 0.3%)
   and 1% kill. What matters is the share with a small effect that is not nothing, and the
   share that help. The lead does not reword the test; an addition, dated and before any
   run, goes to plan check 8.
10. **The cost of matching can be paid once for each genome, not at each step.** Which
    product binds which site, and how strongly, depends only on the genome. Units of one
    lineage share a genome until it mutates. So the strengths can be worked when a genome
    is made and held once for all units that carry it; a step then only sums. This is a
    thought for the engine's design (the card as its target), not a decision.

**Still to read before the law is written.** Banzhaf 2003 itself and the regulated form of
Aevol (neither opened); the shares of neutral, harmful and lethal mutations in Avida
(Lenski and others 1999, not opened); the effects of new mutations in cells from a primary
source (the 1% and 0.3% are from a summary).

## Added by the lead, 5 Dec 2026: Lee, Popodi, Tang and Foster 2012 read at the source

Read by the lead in the browser at pnas.org (PNAS 109:E2774; the author summary, the
results on the rates and on selection, the table of small insertions and deletions, and
the first nine paragraphs of the discussion; the sections on strand and sequence context
were not read). What the paper itself says, for law L13:

- **The rate.** Lines of wild-type *E. coli* (MG1655, genome 4,639,675 bases) passed
  through single cells on rich medium: 93 substitutions in 38 lines over 3,080
  generations and 140 in 21 lines over 6,356, that is 0.87 and 1.14 mutations in a
  thousand genomes a generation; the authors take **1.0 in a thousand** (2.2 in ten
  thousand million bases). The counts fit a Poisson distribution in both sets.
- **Beside other figures**, as the paper gives them: Drake's 3 to 4 in a thousand from
  single genes; 0.41 from changes that do not alter the protein in a long experiment;
  0.1 to 0.2 from comparing genomes. So the figure is known to within a factor of about
  ten, and this measurement is in the middle.
- **Small insertions and deletions** (4 bases or fewer) are a tenth of the
  substitutions: about 8 in a hundred thousand genomes a generation.
- **Little selection in the lines**: changes that alter the protein, changes to rarer
  codons and stop codons were all found about as often as chance gives. The paper cites
  earlier work for the rate of harmful mutations (0.05 to 0.2 in a thousand genomes a
  generation, at most a quarter of all) and for most effects being under 3%; those
  papers were not opened.
- **Without mismatch repair** the rate is about 150 times higher: 0.15 mutations a
  genome a generation (1,625 substitutions in 34 lines over 375 generations). The paper
  says that strains lacking this repair are often found in nature, that such strains
  often take over in long experiments, that about a fifth of 699 bacterial genomes lack
  one or more of its genes, and that its activity is regulated. So the rate is a trait
  of the cell, and a range of 150 times is found within one species.
- **Not in this paper**: gene duplications, large deletions, moves of a stretch of
  genes. It counts single-base changes and insertions or deletions of up to 4 bases
  only.

**What it means here** (the lead's inference). A genome of law L12 has about ten genes
and some hundred numbers, not millions of bases, so a rate "per genome" cannot be carried
over by counting sites. What can be carried is the scale of the outcome: in a real
bacterium between one in a thousand and one in seven daughters carries a new change, and
the high end is a known, living condition (the repair lost). The rate is our choice
within that range and is stated as such in law L13; choice 6 already makes fidelity
something a unit pays for.
