# Gene regulation, cell types, context, and evolution by repurposing

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** How does gene regulation actually work? How does it turn one genome into many cell types and a
body? How does the environment enter that process? How does evolution use it to make new things by
repurposing old ones?

**Not repeated here.** Note 51 holds the gene regulatory network definition, the feed-forward loop as "most
common three-node pattern", enhancers as separate from recipes, pleiotropy, Wolpert gradients, Turing, Hox
colinearity basics, and the case studies of eyes, limbs, jaws, feathers and shells. Note 48 holds
facilitated variation and the Hox cluster counts. Note 53 holds instinct and learning. I cite them as
"(note NN)". Where I touch the same case I only add what is new (the mechanism, the number, the critic).

**Marks.** [read: URL] I opened the page and its text, as returned to me, says so. [snippet: URL] only a
search summary. [memory] recalled, not checked. [calc] my arithmetic.

**A caution on "read".** The page fetcher returns a summary made by a small model, not the raw page. Most of
my [read] pages are Wikipedia, a secondary source with its own "citation needed" tags. Six items are different:
I received the raw PDF, saved it, converted it to text, and read the text myself: Jacob 1977, Waddington
1953, Bornholdt and Kauffman 2019, Braendle and Flatt 2006, Nijhout 2025, and van Nimwegen 2004. Those
are marked [read: URL, raw PDF text]. Several fetches also covered only the first 100,000 characters of a very
long page (it says so each time); I name the large pages where it matters.

**Could not open** (full list at the end): NCBI Bookshelf (Alberts, Gilbert, Lodish, Griffiths: every page
returned a browser check), PMC for most papers, Nature and Scitable (login redirect), Davidson and Erwin 2006
full text, Peter and Davidson 2011, Carroll 2008, Hoekstra and Coyne 2007 full text, West-Eberhard 2005 (HTTP 403),
Gurdon 1962 full text, Huang 2005 original, Shubin, Tabin and Carroll 2009 full text, Alon's papers.

---

## 1. The mechanism: how one gene gets read

### 1.1 The three steps and the code

- **The code.** Information is read in three-letter units called codons. There are 64 possible codons: 61
  name an amino acid, three (UAA, UAG, UGA) mean stop. Twenty standard amino acids share the 61, so the code
  is redundant: leucine and serine have six codons each; methionine (AUG) and tryptophan (UGG) have one. AUG is
  the usual start. The ribosome strings amino acids in the order the messenger RNA (mRNA) dictates, and transfer
  RNAs read the message three letters at a time [read: https://en.wikipedia.org/wiki/Genetic_code].
- **Near-universal, with exceptions.** The standard code is used by the great majority of genes; variants exist
  (the first, in human mitochondria, was found in 1979), and two rare amino acids (selenocysteine via UGA,
  pyrrolysine via UAG) extend the set [read: same page].
- **Transcription** (DNA to RNA) has four stages: initiation, promoter escape, elongation, termination.
  Elongation runs at "about 10-100 nts/sec" in both bacteria and higher cells [read:
  https://en.wikipedia.org/wiki/Transcription_(biology)]. [calc] A 10,000-letter gene therefore takes about
  100 to 1,000 seconds to copy, a few minutes to a quarter of an hour, before any protein exists.
- **Bursts, not a steady stream.** Tagging single RNAs with a fluorescent label (MS2) showed transcription
  happens "in discontinuous bursts, or pulses". Most methods average over many cells and cannot see this
  [read: same page]. So the output of a single gene in one cell is noisy; the smooth curves in textbooks are
  population averages.
- **Translation** (RNA to protein). One mRNA is translated into many proteins, "on average about 2,800 in
  mammals" [read: https://en.wikipedia.org/wiki/Gene_expression]. The speed of the ribosome (a few to some
  tens of amino acids per second) and typical protein lifetimes (minutes to days) are [memory]; I did not
  open a source with those figures.
- **Every step is a control point.** The Gene expression page lists control at transcription (factors,
  enhancers, silencers, chromatin), after transcription (export from the nucleus, RNA stability, the 5' cap
  and poly(A) tail), at translation, and after translation (phosphorylation, acetylation, ubiquitin tagging,
  cutting). A product that is unstable gives low expression, so lifetimes are themselves a dial [read: same
  page].

What this does NOT show: the pages give no per-cell molecule counts and no timing of the whole chain from
signal to new protein. Those I could not source.

### 1.2 The first worked switch: the lac operon (Jacob and Monod)

- **The set-up.** In *E. coli* three genes (lacZ, lacY, lacA) sit together under one promoter and make the
  enzymes to take up and break down lactose. A separate gene, lacI, makes a repressor that is always made.
  Without lactose the repressor sits on the operator (a short DNA site next to the promoter) and blocks RNA
  polymerase. A little leaky transcription still happens, "which lets a small amount of permease reach the
  membrane so the cell can detect lactose" [read: https://en.wikipedia.org/wiki/Lac_operon].
- **Switching on.** Lactose that enters is converted to allolactose, which binds the repressor and pulls it
  off the operator, so the genes are read [read: same page].
- **A second input: glucose.** When glucose is scarce, cAMP rises and binds the catabolite activator protein
  (CAP); CAP-cAMP binds near the promoter and helps polymerase bind, "greatly increasing expression". Glucose
  transport lowers cAMP and also inhibits the permease [read: same page].
- **The logic table.** Lactose absent: very low. Lactose present and glucose present: low ("leaky"). Lactose
  present and glucose absent: high [read: same page]. In plain terms it is an AND gate with one negative
  and one positive input: the genes are strongly on only if lactose is there AND glucose is not.
- **History.** Monod saw diauxie (cells eat glucose first, then lactose, with a pause between); Jacob and
  Monod worked out the repressor mechanism; Nobel Prize 1965 [read: same page].
- **What the page does not cover**: bistability (all-or-none switching of single cells) and numbers. That
  single cells flip all-on or all-off at intermediate inducer levels (Ozbudak et al., 2004) is [memory].

What it shows: a gene is not "on" by itself; it is on or off because a protein sensing the cell's state sits
on or off a DNA site. What it does NOT show: that animal gene control is the same. Animal control is much
more combinatorial (next section) and sits inside chromatin.

### 1.3 Promoters, enhancers, transcription factors

- **Transcription factors (TFs)** bind enhancer or promoter DNA through at least one DNA-binding domain and
  recognise short sequence motifs; they bind a family of related sequences with graded strength, with extra
  specificity from several domains or pairing (dimers). Families are named for the domain shape: zinc fingers,
  homeodomain, basic helix-loop-helix, bZIP, nuclear receptors, and others [read:
  https://en.wikipedia.org/wiki/Transcription_factor].
- **Activators and repressors.** Activators help recruit RNA polymerase; repressors block it. Both can also
  recruit enzymes that add acetyl groups to histones (opening chromatin) or remove them (closing it). In one
  yeast study 55% of tested TFs were activators and 39% repressors [read: same page].
- **Enhancers.** A short DNA stretch (50 to 1,500 letters) where activators bind and raise the chance a given
  gene is read. It can sit up to about 1 million letters away, upstream or downstream, even inside the introns
  or exons of unrelated genes. Chromatin looping brings it to the promoter; a relay complex called Mediator
  (about 26 proteins) passes the message to RNA polymerase II. A distant enhancer can raise expression up to
  100-fold. The human genome has "hundreds of thousands" of enhancers, but one tissue uses a subset (one
  study of cortical neurons found 24,937 enhancer-promoter loops) [read:
  https://en.wikipedia.org/wiki/Enhancer_(genetics)].
- **Shadow enhancers.** Secondary enhancers with overlapping function, kilobases from the main one; in flies,
  having both "helps maintain normal expression under heat stress" [read: same page]. Two models of how
  factors on an enhancer cooperate: the "enhanceosome" (tightly coordinated, all factors needed) and the
  "billboard" (flexible, factors act more independently) [read: same page].
- **Combinatorial control.** A gene usually has binding sites for several different TFs, and efficient
  expression usually needs several to act together. The page says this combinatorial use of about 2,000
  human TFs can account for the unique regulation of each human gene [read: Transcription factor page]. The
  logic is the same as the lac operon's AND gate, scaled up: a gene responds to a combination of inputs, so
  the same few hundred factors, in different mixtures, give thousands of different on-off patterns.
  [calc] Twenty factors, each present or absent, make over a million (2^20 = 1,048,576) combinations.

### 1.4 How many regulators, compared with genome size

- **Human.** About 1,600 TFs (the page also cites a list of 1,639 known or likely, and one passage "about
  2,000"). About 2,800 human proteins have DNA-binding domains; about half the presumed TFs (about 800) are one
  family, the C2H2 zinc fingers. The TF page says about 10% of human genes code for TFs, "the largest family of
  human proteins" [read: Transcription factor page]. **Discrepancy:** the Transcription page gives "about
  1,400 transcription factor genes ... roughly 6% of human protein-coding genes (a 2009 census)" [read:
  Transcription page]. The two pages differ (6% against 10%); the count of TFs depends on what is counted.
- **Bacteria.** TF number rises faster than genome size. One search summary: from 3 TFs of 504 genes in
  *Buchnera aphidicola* to 801 of 7,717 [snippet: https://arxiv.org/pdf/1703.09822 and related results].
  van Nimwegen's cross-genome survey of about 150 sequenced microbes found the "transcription regulation"
  category shows "approximately quadratic scaling with the total number of genes in the genome"; he notes it
  "obviously cannot extend to arbitrarily large genome sizes" because regulators would exceed total genes
  [read: https://arxiv.org/pdf/q-bio/0405022, raw PDF text]. [calc] Quadratic means doubling the genome
  quadruples the regulators. A later family-level study found the steep trend is driven by a few big
  superfamilies and the rest scale below linear [snippet: https://arxiv.org/pdf/1703.09822].
- **Non-coding space.** Non-coding DNA is about 80% of the fly genome and over 98% of the human genome
  [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2613234, Stern and Orgogozo 2008]. Much of it is regulatory
  or unknown; the page does not give the regulatory fraction.
- **Cell-type counts.** Bornholdt and Kauffman cite "on the order of 285 cell types by histological
  criteria" in humans [read: https://arxiv.org/pdf/1902.00483, raw PDF text].
- **Axolotl, a warning about size.** The axolotl genome is about 32 billion letters, roughly ten times the
  human, but encodes 23,251 proteins against about 20,000 in humans; the size is mostly repeats [read:
  https://en.wikipedia.org/wiki/Axolotl]. Genome size alone does not measure complexity.

### 1.5 Chromatin and "epigenetic" marks

- **Packaging.** DNA wraps around a core of eight histone proteins; a nucleosome core holds about 147 letters,
  with 20 to 60 letters of linker between cores. Open "euchromatin" is active; compact "heterochromatin" is
  repressed [read: https://en.wikipedia.org/wiki/Chromatin].
- **Marks.** Acetylation of histones is generally linked to open chromatin and active reading. Trimethylation of
  histone H3 at position K4 marks activation; at K9 and K27 it marks repression. Developmental genes in
  embryonic stem cells can carry both kinds at once ("bivalent"). Polycomb-group proteins regulate through
  chromatin structure [read: same page].
- **Memory through division.** During cell division reading stops, but some promoters of formerly active genes
  stay less compacted; this "bookmarking" is believed to pass a memory of which genes were active to
  daughter cells [read: same page]. The page flags that the 30-nanometre fibre long drawn in textbooks may not
  exist in living cells.
- **DNA methylation** is not covered by that page. It is shown at work in honeybees (section 4.5).
- What this does NOT show: how long marks last across organisms' lifetimes, or how much is inherited between
  generations. Note 51 section 4.4 holds the evidence on inheritance.

### 1.6 RNA regulation

- **MicroRNAs** are 21 to 23 letters long and bind messenger RNAs by partial matching (as few as 6 to 8 letters
  at one end can do it), then cleave the message, shorten its tail, or reduce its translation. In animals
  they mostly destabilise targets. One microRNA can have hundreds of targets, and microRNAs "appear to target
  about 60%" of mammalian genes. Counts: over 1,900 candidate human microRNAs, about 500 meeting a strict
  database standard. The first was lin-4, found in 1993 by Ambros and colleagues; it times larval development
  in the worm by repressing lin-14. Ambros and Ruvkun shared the 2024 Nobel Prize [read:
  https://en.wikipedia.org/wiki/MicroRNA].
- The effect of one microRNA on protein output is often mild [read: Gene expression page]. It is a dimmer, not
  a switch.

---

## 2. Networks: regulators regulating regulators

### 2.1 Small circuits and what each does (Alon)

- **Feed-forward loop (FFL).** Three genes, three links: X regulates Y, and X and Y together regulate Z.
  Of the eight sign combinations, two are far more common in *E. coli* and yeast than the rest: the
  coherent type 1 (C1-FFL) and the incoherent type 1 (I1-FFL) [read:
  https://en.wikipedia.org/wiki/Network_motif].
- **C1-FFL with AND gate.** A "sign-sensitive delay" and persistence detector: it ignores short pulses of
  input, responds to a lasting input after a delay, and switches off fast when the input goes. A sum-gate
  variant reacts fast and shuts off slowly [read: same page]. The experimental test in the arabinose system of
  *E. coli* is Mangan, Zaslaver and Alon 2003 (J Mol Biol), with a GFP reporter; I did not find its delay
  times [snippet: https://cris.huji.ac.il/en/publications/the-coherent-feedforward-loop-serves-as-a-sign-sensitive-delay-el/].
- **I1-FFL.** A pulse generator and response accelerator; it can also make the target respond non-monotonically
  and adapt to changes in how much template DNA there is [read: Network motif page].
- **Negative autoregulation.** A TF represses its own gene. It speeds up the response and makes the protein
  level less noisy, which reduces cell-to-cell variation [read: same page]. [memory] Alon's argument is
  that a strong repressor lets the gene start with a fast burst and then level off.
- **Single-input module.** One regulator controls a set of genes, switching them on together; by tuning link
  strengths it can run a timed program, as with the flagella genes of *E. coli* (multi-output FFLs set the
  order) [read: same page].
- **Positive feedback and toggle.** Not on the pages I read. Two genes that repress each other form a
  toggle switch with two stable states; Gardner, Cantor and Collins built one in *E. coli* in 2000 [memory].
  Positive autoregulation holds a state after the input ends [memory].
- **Oscillator.** Elowitz and Leibler 2000 built a ring of three repressors in *E. coli* with a GFP
  reporter; first synthetic oscillation in a living cell. The cells oscillated, but the oscillations
  "drifted out of phase over time", and cell growth affected the circuit, which "made natural circadian
  clocks seem far more robust". A 2016 refit (reporter moved onto the same plasmid, degradation tags
  removed) lengthened the period and made the beat more regular [read:
  https://en.wikipedia.org/wiki/Repressilator]. The period of about 150 minutes against the cell cycle is
  [memory]; the page did not give it.

**What is disputed.** Structure does not always fix function; a motif can behave differently in a different
network. Some motif counts can arise from the network's general shape without selection for the motif's
function. In the *C. elegans* neural wiring, uncoloured motifs showed no significant excess over chance, but
colouring nodes by role revealed some bias [read: Network motif page; this page's text was 142,267 characters
and I read the first 100,000]. Note 51 records that some read the FFL as an adaptation and others as a
by-product.

What this does NOT show: that motifs are the *units* of design the way parts are in a machine; the page gives
no abundance counts.

### 2.2 Davidson's sea urchin network, kernels and plug-ins

- **The claim (Davidson and Erwin 2006, Science).** Animal body plans are controlled by large gene regulatory
  networks (GRNs); since they are hierarchically organised, some changes touch only terminal features (as in
  speciation) while others change major body morphology. A class of GRN components, "kernels", is especially
  resistant to change "because of their developmental role and internal structure". The authors propose
  that conservation of body plans since pre-Cambrian times "may reflect retention of these kernels" [read:
  https://authors.library.caltech.edu/51956, abstract]. **Plug-ins**, as the search summary has it, are
  structurally conserved subcircuits "used flexibly", so even in homologous processes their use differs
  [snippet: web search on the paper]. **Input/output switches and differentiation gene batteries** are
  part of the same scheme [memory]; I did not confirm them.
- **The evidence.** Hinman et al. 2003 (PNAS) compared the endomesoderm network of the sea urchin with
  that of a starfish, *Asterina miniata*. The two lineages split 520 to 480 million years ago. A three-gene
  feedback loop central to urchin endoderm specification "appears in almost identical form in starfish".
  Meanwhile there are "numerous specific differences" in connections; only the urchin has a skeleton-making
  lineage, and a gene that drives skeletogenesis in the urchin is used "entirely differently" in the starfish.
  Changes concentrate in certain regulatory elements while others stay unaltered [read:
  https://authors.library.caltech.edu/1189]. A later paper reports a five-gene subcircuit "triply linked by
  positive feedback loops", very conserved, with structure upstream and downstream diverged [snippet:
  Hinman and Davidson 2007, PNAS, via search]. A 2020 sea-star network paper (Cary and colleagues)
  reports that kernels "stabilize evolutionary changes in signaling modes" [snippet: Nature Communications
  2020, via search].
- **What it says about change.** Parts of the network that set up the basic layout are conserved and nearly
  impossible to alter without breaking the body; the outer layers (plug-ins, terminal gene batteries) can be
  rewired freely [read for kernel; plug-in as snippet]. The most direct answer from these pages: the same
  feedback loop persisted for about half a billion years while surrounding wiring turned over.
- **Disputes.** Whether "kernel" is a clean category or a post-hoc label, and whether the starfish and urchin
  are enough to generalise, are not argued on the pages I read. The word "impervious" in the abstract is
  strong; that is the authors' claim, not a general law. [memory] Critics note the networks were built from
  perturbation experiments in a few species.

What this does NOT show: that kernels cannot ever change (it shows they did not, in this comparison, over
this time); or that other body plans (plants, fungi) work this way.

### 2.3 Kauffman's random Boolean networks

- **The model.** Each gene is on or off; each gene reads K others and applies a random rule. The network cycles
  through states until it falls into a repeating set, an attractor. Kauffman proposed attractors are cell
  types. Dynamics fall into order, critical, or chaos depending on K and the bias p; Derrida and Pomeau's
  formula gives the critical connectivity Kc = 1/[2p(1-p)], which for p = 0.5 is 2 [read:
  https://en.wikipedia.org/wiki/Boolean_network; the page says K=2 is my calculation, not its statement].
- **The claim ("order for free").** In critical K=2 networks the number of states on a cycle and the number
  of attractors both scaled as the square root of N, the number of genes. "A net with 100,000 genes would
  have on the order of 318 attractors, hence cell types. But humans have on the order of 285 cell types"
  [read: https://arxiv.org/pdf/1902.00483, raw PDF text; Bornholdt and Kauffman 2019, Kauffman is a co-author
  and so is defending his idea]. [calc] sqrt(100,000) = 316, matching the 318 they quote.
- **The criticisms, in their own words.** "Large sample-to-sample fluctuations and the lack of
  self-averaging resulted in an Odyssey of wandering exponents": the square root persisted through the
  1990s, then Bilke and Sjunnesson (2001) found exponent one, then Troein and Samuelsson (2003) "proved a
  superpolynomial scaling", "to the horror of many earlier researchers, and destroyed one central prediction
  of the 1969 [model]" [read: same PDF]. Other summaries: Socolar and Kauffman 2003 report a median attractor
  number growing faster than linearly; Klemm 2005 argues the square-root idea was falsified for stable
  attractors [snippet: arXiv cond-mat/0212306, cond-mat/0411102]. A Wikipedia table (as the fetcher
  summarised it) lists Kauffman's 1969 estimate as linear and a 2023 result as (2/e)N for the critical
  model [read: Boolean network page]. **That disagrees with the Bornholdt and Kauffman text (original
  claim square root); I trust the primary PDF, but I have not opened the 1969 paper.**
- **The rescue.** Bornholdt and Kauffman argue the *critical* ensemble still predicts a power law of attractor
  number against DNA content with exponent 0.63, against a measured exponent of 0.88 for cell-type number
  against DNA per cell [read: same PDF, abstract]. They say there is "strong evidence" that regulatory
  networks are critical, with a caution that the same PDF's wording is the authors' view. The abstract
  claims the theory "correctly predicts a power law relationship ... and a comparable slope", but 0.63 and
  0.88 are not the same number.
- **The experiment.** Huang and colleagues (2005, Physical Review Letters) took HL-60 cells, a blood cell line,
  and pushed them toward neutrophil-like cells with two different agents (vitamin A was one). They followed
  expression of about 23,000 genes at three time points. The two paths diverged and then converged on the
  same pattern, read as the target pattern being an attractor [read: Bornholdt and Kauffman PDF, a
  secondary account; the original not opened. Also [snippet: https://necsi.edu/cell-fates-as-highdimensional-attractor-states-of-a-complex-gene-regulatory-network]].
- **Wikipedia's own caution:** Boolean networks are "a crude simplification of genetic reality", though they
  still convey some expression patterns [read: Boolean network page].
- What it does NOT show: that real cell types *are* attractors of a random network. Real networks are not
  random; the match of count to cell types is a coincidence of order of magnitude, since "cell type" is not
  counted uniformly (285 by one criterion). It also says nothing about how a cell chooses among attractors,
  or how a body is shaped.

### 2.4 Waddington's landscape, and Huang's reading

- **The picture.** Waddington used the "epigenetic landscape" (1942 onward): cell fates are set by canalisation,
  like a marble rolling down to the lowest nearby point; ridges rise between valleys to show increasing
  irreversibility of differentiation. He coined "epigenetics" in 1942 [read:
  https://en.wikipedia.org/wiki/Epigenetic_landscape; the page is 262,490 characters and I read the first
  100,000].
- **Modern formalisation.** Systems-dynamics work predicts cell-fate dynamics as convergence to attractors
  (a steady point, a cycle, or a chaotic orbit) or oscillation [read: same page]. Huang's reading (cell fates
  are high-dimensional attractors of the network; the HL-60 result above) [read via Bornholdt and Kauffman;
  the Wikipedia page does not mention Huang].
- **Evidence from the page.** None directly testing the landscape: "conceptual metaphor" plus formalisation.
  It notes heritable transcription states and DNA methylation help cells keep their identity through
  division [read: same page]. The experimental support is the HL-60 work above.
- **Canalisation** (Waddington's word): under natural selection, development "tends to become canalised so
  that more or less normal organs and tissues are produced even in the face of slight abnormalities of the
  genotype or of the external environment" [read: https://www.inters.org/files/waddington1953.pdf, raw PDF
  text, opening of the 1953 paper].
- What it does NOT show: that the picture has a measured landscape with heights; it is a map of what
  stable states exist and which are reachable, with no shape measured except through attractor data.

---

## 3. Differentiation: one genome, many cells

### 3.1 All cells keep the whole genome (Gurdon; Yamanaka)

- **Gurdon 1962.** He put nuclei from the gut lining of feeding tadpoles of the clawed frog *Xenopus* into
  eggs whose own nucleus had been removed. Ten of 726 first transfers gave normal feeding tadpoles
  (about 1.4%); the paper argued at least 7% of gut nuclei had the information for a tadpole, from first and
  serial transfers combined. A later review: 1.5% from gut nuclei against 36% from early-embryo nuclei
  [snippet: search results citing embryo.asu.edu and nig.ac.jp copies of the paper; full text not opened].
  The conclusion: a differentiated cell's nucleus can still carry the whole genome for building an animal.
- **What it does NOT show.** Most transfers failed, and the donor was a feeding-tadpole gut cell, not an
  adult cell; it shows that *some* nuclei keep full potential, and that the egg's environment can reset it.
  The low rate means the reset is hard and partial, not that all cells reset freely. [calc] 1.4% means 98.6%
  did not.
- **Yamanaka 2006.** Takahashi and Yamanaka started with 24 candidate genes linked to embryonic stem-cell
  function, narrowed to four: Oct4, Sox2, c-Myc, Klf4. Putting them into mouse fibroblasts made induced
  pluripotent stem cells (iPSCs). In the mouse study "about 0.01-0.1% of cells became iPSCs", taking one to
  two weeks in mouse and three to four weeks in human cells. Human cells followed in November 2007
  (Yamanaka with the same four factors; Thomson used Oct4, Sox2, Nanog and Lin28). Gurdon and Yamanaka shared
  the 2012 Nobel Prize. Risks: c-Myc is a proto-oncogene; in one study 25% of mice given c-Myc iPSCs
  developed lethal teratomas; removing oncogenes raises safety but cuts efficiency [read:
  https://en.wikipedia.org/wiki/Induced_pluripotent_stem_cell; page text 162,645 characters, first 100,000
  read].
- **Reading together.** A cell's identity is a maintained pattern of regulator activity, not a loss of
  genes; a handful of regulators (four, found by whittling 24) can push a cell back to the earlier state, but
  rarely (about 1 in 1,000 to 10,000 cells).

### 3.2 Master regulators (MyoD, Pax6)

- **MyoD.** Davis, Weintraub and Lassar (Cell 1987) showed that one transfected gene turned fibroblasts into
  muscle precursors (myoblasts); a 1988 follow-up converted fat-cell precursors. MyoD raises its own activity
  and that of p21 and myogenin, so it stabilises the state (positive feedback). But mice lacking MyoD still make
  muscle, because relatives Myf5 and Mrf4 compensate; very high MyoD can trigger cell death; the effect on
  satellite cells depends on dose [read: https://en.wikipedia.org/wiki/MyoD; page 132,389 characters, first
  100,000 read]. [memory] Not every cell type converts to muscle; the page does not say so.
- **Pax6.** The page says mouse Pax6 can trigger eye development in flies ("interspecifically induced
  expression of ectopic eyes"), despite the very different eyes; mouse embryos with two mutant copies make no
  eyes or nose; in humans one mutant copy gives aniridia. The mouse protein is 422 amino acids; the locus has 3
  promoters, 16 exons and at least 6 enhancers; insects have at least four Pax6 paralogs. The caveat: many
  genes are needed for eye development, so "master control" "may be inaccurate" and the mechanism of many
  Pax6 functions "remain[s] largely unresolved" [read: https://en.wikipedia.org/wiki/PAX6]. The leg-and-wing
  ectopic eyes of Gehring are [memory]; the page did not describe them.
- **A sharper caution.** Sanetra et al. 2005 note that eyes have clearly arisen several times
  independently (the pattern is "clearly polyphyletic"), and that Pax6 may have been "integrated into several
  independently evolved genetic programmes" rather than be one master regulator of a single ancient eye
  [read: https://kops.uni-konstanz.de/server/api/core/bitstreams/b725b4e2-d7c5-4049-bea8-f69ace34742f/content,
  raw PDF text]. Note 51 section 3.1 holds the eye evidence.
- What it does NOT show: that a "master regulator" alone builds an organ. It shows that one factor can sit at
  the top of a cascade that, in the right cells, gets the rest of the network going.

### 3.3 Induction by neighbours (Spemann-Mangold)

- Hilde Mangold, a student of Hans Spemann, grafted the upper lip of the blastopore from one newt species into
  another. The donor cells lacked pigment, so the graft was trackable. The graft induced a second embryo
  (a "secondary axis") in the host. Spemann got the 1935 Nobel Prize; Mangold had died. Later work found
  organizer signals that block BMP: Chordin, Noggin, plus Follistatin and Cerberus [read:
  https://en.wikipedia.org/wiki/Spemann-Mangold_organizer].
- **What it does NOT show.** The graft mainly supplied mesoderm and notochord; the neural plate was almost
  all host tissue, so the organizer *induces* neural tissue rather than becoming it. The 1924 work
  identified no molecules; they took decades [read: same page].

### 3.4 The reused signalling pathways

- **Notch.** A receptor in the cell membrane that needs direct contact with a ligand (Delta or Serrate in
  flies; Delta-like or Jagged in mammals) on a *neighbouring* cell. Binding triggers two cuts, releasing an
  intracellular piece that enters the nucleus and turns the CSL protein from a repressor into an activator.
  **Lateral inhibition:** if one cell adopts a trait, it signals neighbours to switch it off; feedback loops
  amplify small initial differences. In the fly nervous system Notch-Delta lateral inhibition generates
  neuron and glial precursors. Reused in somite formation, blood vessel tip and stalk selection, heart valves,
  pancreas and gut cell choices, bone, T cells, mammary gland, lung. Mammals have four receptors
  (NOTCH1-4); the worm has two (glp-1, lin-12). Notch is mutated in at least 65% of T-cell leukaemia cases
  [read: https://en.wikipedia.org/wiki/Notch_signaling_pathway; page 192,357 characters, first 100,000 read].
- **Hedgehog.** Classic chick-limb grafts (Saunders and Gasseling 1968) gave the morphogen concept: a
  diffusible factor from the limb's posterior zone sets digit identity, later identified as Sonic hedgehog.
  The current model: both the concentration and the *duration* of exposure matter; digit V from cells
  expressing it longest, digit I needs none (the default). Reused in adult stem cells and hair-follicle
  cycling. Two rounds of whole-genome duplication gave the Desert, Indian and Sonic subgroups. Cyclopia occurs
  with the pathway disrupted; holoprosencephaly occurs in about 1 in 8,000 live births [read:
  https://en.wikipedia.org/wiki/Hedgehog_signaling_pathway].
- **Wnt.** Found in 1982 as mouse Int1 in breast tumours, then shown to be the fly gene Wingless. With no Wnt, a
  "destruction complex" (Axin, APC, PP2A, GSK3, CK1) tags beta-catenin for destruction; with Wnt bound to
  Frizzled and LRP5/6, the complex is disrupted, beta-catenin accumulates, enters the nucleus and coactivates
  TCF/LEF factors. Roles: head-to-tail and back-to-belly axes, fate choices, cell division (cyclin D1, c-myc),
  cell migration. Humans have 19 WNT genes (the page does not state it; the count is from its table, mine)
  [read: https://en.wikipedia.org/wiki/Wnt_signaling_pathway; first 100,000 characters read].
- **BMP.** Appears only as the signal that organizer molecules block [read: Spemann page].
- **The point.** Five or six pathways, with a few dozen ligands and receptors in total, direct nearly all
  animal cell choices. The same pathway gives different answers in different cells because the cell's
  existing regulator mix decides what the signal's transcription factor can turn on. [memory] That
  "same signal, different readout" claim is standard teaching (Gilbert); the pages above support
  the reuse list but do not state the competence principle in those words.

### 3.5 Hox: identity, not construction

- Hox genes sit in the same order on the chromosome as their expression along the head-to-tail axis; why is "not
  yet completely understood". Homeotic mutants: bithorax (found by Calvin Bridges in Morgan's lab, 1915)
  partly doubles the thorax; Antennapedia puts a leg where an antenna should grow; in Ultrabithorax loss the
  haltere becomes a wing, giving four-winged flies. Lewis, Nusslein-Volhard and Wieschaus shared the 1995
  Nobel. The fly has eight Hox genes in two complexes; mouse and human 39 in four clusters (A-D); amphioxus
  15 in one; the worm six, scattered; salmon at least 13 [read: https://en.wikipedia.org/wiki/Hox_gene].
- Hox proteins "confer positional identity but do not form the segments themselves" [read: same page]. A
  Sanetra et al. example: in crustaceans a shift in the front border of Ubx expression coincides with where
  feeding legs (maxillipeds) appear [read: Sanetra PDF]. The same paper: the worm's Hox count is the result
  of loss, at least five fewer than most relatives.

---

## 4. The environment inside development

### 4.1 Reaction norms, plasticity, polyphenism

- **Definition.** Phenotypic plasticity is change in behaviour, form or physiology in response to the
  environment; it may or may not be permanent. When environments give *discrete* forms it is polyphenism
  [read: https://en.wikipedia.org/wiki/Phenotypic_plasticity]. A **reaction norm** is the curve of
  phenotype against environment for one genotype; the Manduca case below shows one being reshaped
  [read: Braendle and Flatt].
- **Examples on the page.** Sun and shade leaves differ in thickness and area; the speckled wood butterfly's
  spot number depends on season; swordtail males develop "courter" or "sneaker" forms; aphids grow wings
  when crowded; red squirrels advanced their birth date by 18 days with warming-linked food; plasticity is
  expected to evolve when it raises fitness, limited by cost and unreliable cues; freshwater snails show a plastic
  response can be adaptive or maladaptive depending on whether the cue reliably predicts a predator [read: same
  page; first 100,000 of 138,219 characters read; it did not cover Daphnia, spadefoots or reaction norms].
- **Critical fact:** the same genome has to contain *both* programmes and a sensor/switch. Plasticity is
  therefore not "the environment writing the body"; it is a decision circuit that was itself selected.
  [memory] This is the standard view; the pages above support the pieces.

### 4.2 The axolotl and thyroid hormone

- Axolotls reach sexual maturity while keeping gills and an aquatic life (neoteny). They lack the signal that
  triggers thyroxine production and metamorphosis; thyroid hormone (thyroxine, T3 or thyroid-stimulating hormone)
  triggers metamorphosis in the lab. Injected Lugol's iodine does it; iodine in the bath does not; iodide alone
  speeds metamorphosis once begun. Larvae start taking up iodide at about 30 days after fertilisation. The
  genes tied to neoteny in lab animals are not tied to wild populations (suggesting artificial selection);
  they narrow to a region called met1 [read: https://en.wikipedia.org/wiki/Axolotl].
- **The Dumeril story.** The page says 34 adults went from Mexico City to the Jardin des Plantes in Paris in
  **1863** (my brief said 1865; the page and I differ, [memory] says 1865). Auguste Dumeril was surprised to find
  a new salamander-like form in the vivarium; later Vilem Laufberger in Prague injected thyroid hormone
  and turned an axolotl into a land salamander, and Julian Huxley repeated it with ground thyroid glands. The
  page does not mention Marie von Chauvin or Gudernatsch [read: same page; first 100,000 of 147,475
  characters read].
- **What it shows.** The adult land-salamander programme is still in the genome, held off by a missing
  hormonal signal. **What it does NOT show:** whether the pond form is "the same species doing the same thing".
  The page says the capacity is kept, not why selection kept it.

### 4.3 Temperature-dependent sex

- Incubation temperature sets sex in many reptiles; the sensitive window is "the middle third of embryonic
  development", after which sex cannot be changed. The pivotal temperature gives 50:50. Pattern IA (most turtles):
  male at low, female at high, with a transition of about 1-2 C. Pattern IB (some fish and the tuatara): the
  reverse. Pattern II (some turtles, lizards, crocodilians): males at intermediate temperatures, females at
  both extremes; some propose all TSD is really pattern II [read:
  https://en.wikipedia.org/wiki/Temperature-dependent_sex_determination].
- **Mechanism so far.** Aromatase (makes estrogen) is implicated in female development. In 2018 KDM6B, a
  chromatin modifier, was shown to switch on male development in red-eared slider turtles by acting at the
  DMRT1 promoter; knocking it down at 26 C caused most surviving embryos to reverse from male to female.
  In bearded dragons hot incubation made genetically male (ZZ) females that could reproduce [read: same
  page].
- **Unknown, per the page:** "the controlling mechanism that commits an embryo to male or female has not
  been identified", and the adaptive reason for TSD is not well understood. Only the pivotal temperature is
  significantly heritable; matching a 4 C rise would need "about 27 standard deviations" of shift [read:
  same page].
- A temperature enters through a chromatin enzyme and a regulator promoter: the environment acts through the
  switch circuitry already there.

### 4.4 Polyphenism in insects

- **Locust phases.** Crowding makes hind legs bump each other and starts a cascade. Solitary hoppers can behave
  gregariously "within a few hours" of crowding; gregarious locusts reverted only after "one or more
  generations" in isolation. Solitary hoppers are green or brown, gregarious ones yellow and black; adults
  are shorter bodied with narrower saddle-shaped pronotum; they fly by day in dense swarms and emit an
  attracting pheromone [read: https://en.wikipedia.org/wiki/Desert_locust; first 100,000 of 114,705
  characters]. The serotonin step is [memory] and the page does not mention it.
- **Daphnia.** Predator chemical cues (kairomones) bring larger hatchling size, bulk and "neck-teeth". In *D.
  pulex* and *D. magna* juveniles exposed to *Chaoborus* cues grow larger and develop neck-teeth, which cut
  predation by that gape-limited predator. Fish cues shorten and *Chaoborus* cues lengthen the time to first
  reproduction in *D. magna*. Chitin-related genes are thought to help. The page says some North American
  species grow helmets and body spines but does not name *D. cucullata* or give the cost [read:
  https://en.wikipedia.org/wiki/Daphnia]. "Helmet" heights and cost trade-offs are [memory].
- **Seasonal butterflies.** Sommer's 2026 review: Wallace and Edwards used breeding to show that "species"
  were one polyphenism; Weismann converted summer *Araschnia levana* to spring form with temperature but not
  the reverse; Poulton found light and background colour changed *Pieris* pupae. Sommer proposes four
  "plasticity coordinates": continuous or discrete; reversible or not; conditional or stochastic;
  adaptive or not [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC13809685]. The hormone (ecdysone) route
  in *Bicyclus* is [memory]; that page did not cover it.
- **Honeybee castes.** Worker bees feed all larvae royal jelly; drone and worker larvae lose it after about
  three days; queen larvae keep it. Royal jelly is about 67% water, 12.5% protein, 11% sugars, 6% fatty
  acids, 3.5% 10-HDA; five major royal jelly proteins make up 83 to 90% of its protein; the family has nine
  genes. The page names royalactin (MRJP1) as the likely driver. Kucharski et al. 2008: silencing a DNA-
  methylating enzyme in newly hatched larvae gave "a royal jelly-like effect"; most with reduced methylation
  emerged as queens with developed ovaries. **Caveats on the page:** "the majority", not all; newer work
  suggests absent nutrients in the worker diet may matter more than the presence of jelly; the page does not
  name the enzyme (Dnmt3 is [memory]); human relevance not established [read:
  https://en.wikipedia.org/wiki/Royal_jelly].
- What this shows: a diet or a crowding signal reaches the nucleus through hormones and chromatin and sends
  the *same* genome down one of two stable paths. What it does NOT show: how many other cases work through
  methylation rather than hormones; the bee case is one of the few with a gene-level manipulation.

### 4.5 Waddington's genetic assimilation, in full

- **The 1953 experiment (Evolution 7:118-126).** The procedure, from the paper itself: pupae of a wild
  Edinburgh strain (S/W5) were given a temperature shock of **4 hours at 40 C, at 17 to 23 hours after
  puparium formation**; "a fair number" of adults had crossveinless wings, though "none appeared under
  normal conditions". He ran two lines: upward (breed only crossveinless survivors of the shock) and
  downward (breed only those still normal). Grades 1 to 4 of crossveinless were scored; large numbers
  per generation [read: https://www.inters.org/files/waddington1953.pdf, raw PDF text].
- **The numbers.** Upward line, share crossveinless after shock: 33.8% (parents), 22.9, 22.5, 22.6, 36.0% in
  generation 5; after the heat shock window was narrowed to 21-23 hours from generation 5, 62.2% in
  generation 6, about 73% by generation 10, 79.9% in generation 11, about 85-94% by generation 17-18 and
  96-98% from generation 19 to 23. Downward line fell to between 6.7 and 8.6% around generations 11 to 14
  and then rose again to 21-27% in generations 15 to 18 (the paper says "it is not easy to find an explanation
  for this") [read: same PDF, Table 1, from the OCR text, which is garbled; the pattern is clear, individual
  digits may be off by a place].
- **The assimilation itself.** In the upward line, flies from *untreated* pupae were checked each generation.
  "No crossveinless individuals were found until generation 14, when a few isolated ones appeared. By
  generation 16 there were some 1-2% of these." Pair matings from them gave a heritable condition. Four "high"
  lines (H1, H16, H24, H26) were bred from them: at 25 C with no shock they showed crossveinless in **68%, 87%,
  67% and 95%** of flies, and at 18 C in 99-100% (the paper: "the frequency is higher at 18 than at 25 C, which
  might hardly be expected"). Low lines gave 0.8 to 19% at 25 C. The wild strain gave 0% at both
  temperatures [read: same PDF].
- **Genetic analysis.** Crosses of high lines to wild types and backcrosses showed the trait was inherited in
  a pattern with several factors; "there was thus still considerable genetic variability within the lines"
  [read: same PDF, partial; I read the first part of section 2 only].
- **Waddington's interpretation.** Development is canalised; a shock pushes development off its channel;
  selection can build a new channel. He chose the provocative title but meant no inheritance of acquired
  characters [read: https://dukespace.lib.duke.edu/server/api/core/bitstreams/7451945d-86f5-4434-bb54-6621a6da8083/content,
  Nijhout 2025 commentary, raw PDF text]. The bithorax assimilation (1956, ether-induced thorax changes)
  followed the same design; the Wikipedia page gives about 20 generations [read:
  https://en.wikipedia.org/wiki/Genetic_assimilation]. A summary says Waddington's 1953 phenocopy rate
  was "about 40%" [read: same Wikipedia page]; the paper's own first-generation figure is 33.8%.
  **The page and the paper differ; the paper wins.**
- **What it shows.** A trait first made by a stress can become expressed without the stress, within
  about 14-16 generations of selection, using variation already in the stock (the starting stock was a
  wild-caught, not inbred, line [memory]).
- **Competing explanations.** Waddington: canalisation and a new channel. Quantitative genetics: many genes sum
  to a threshold; stress lowers the threshold; selection raises allele frequencies until the trait crosses
  unaided. Mutational: Fanti and Piacenti 2017 found heat-induced mutations, including small deletions and
  transposable-element insertions, underlay the wing phenotypes [read: Genetic assimilation page].
- **Critics.** Dobzhansky and Mayr read it as supporting Lamarckism or just selection on existing variation;
  Williams argued assimilation costs plasticity, a net loss [read: same page].
- **Follow-up.** Rutherford and Lindquist 1998 (Nature) showed disrupting the chaperone Hsp90 by mutation
  or drug in *Drosophila* produced varied adult abnormalities (crossveinless wings, notched wings, black
  eye facets, bristle, eye and leg defects) that depended on genetic background and that selection could
  fix [snippet: https://www.doi.org/10.1038/24550]. A 2007 critical review states the capacitor
  hypothesis "suggests that storage and release of developmental variation by stress allows the generation of
  novel forms" [read: https://www.icts.res.in/sites/default/files/Rutherford%20et%20al%20The%20Hsp90%20Capacitor%20Critical%20review2007.pdf,
  raw PDF text, opening and a few passages only]. Nijhout 2025 says Waddington's work led "in the short term"
  to the discovery of heat shock proteins' role in masking defective proteins and accumulating hidden
  variation; and "genomes in natural populations harbor large amounts of cryptic genetic variation" [read:
  Nijhout PDF]. A 2023 transcriptome analysis by Chen and Zhang found assimilation of gene expression
  "rare" in environmental adaptations; island tiger snakes show larger heads, apparently by assimilation
  [read: Genetic assimilation page].
- **A cleaner case: Manduca.** Suzuki and Nijhout (Science 2006): a related hornworm species is black at
  20 C and green at 28 C. Wild *M. sexta* is always green and shows no response to heat shock; a black mutant
  (reduced juvenile hormone) did, with colours from black to green. Selecting those that turned greenest
  after shock gave a polyphenic line; selecting the blackest gave a monophenic line. After **13 generations**
  the polyphenic line always went green after shock; the other lost the response after **7**. At 13
  generations the polyphenic line was mostly black below 28.5 C and mostly green above, a switch-like
  reaction norm they had not selected for directly [read: Braendle and Flatt 2006,
  https://unifr.ch/bio/en/assets/public/Research/Thomas-Flatt/Braendle%20and%20Flatt%202006.pdf, raw PDF
  text]. The authors call this "the first clear experimental demonstration" that an environmentally
  sensitive trait can evolve by genetic accommodation, "at least in the laboratory". The same authors write
  that genetic accommodation "remains controversial", mainly "because of a lack of convincing empirical
  evidence", and "more work is required to test how this mechanism acts and how often it is involved"
  [read: same PDF].
- **What it does NOT show.** That this goes on in nature at any frequency; that the new form
  is adaptive in the wild; or that mutation was unnecessary (Fanti and Piacenti). Waddington's trait had no
  adaptive value (he says so), so it tests the mechanism only.

### 4.6 West-Eberhard and "genes as followers"

- **The claim.** In *Developmental Plasticity and Evolution* (2003) and PNAS 2005, Mary Jane West-Eberhard
  argues that new traits often start as environmentally or developmentally induced variants; selection then
  refines (genetic accommodation) and genes follow the phenotype, "genes are followers, not leaders"; most
  novelty is reorganisation of existing parts. Examples she uses (the two-legged goat; spadefoot toads) and
  the quoted phrase are [memory]. I could not open her paper (HTTP 403).
- **Support found.** Genetic accommodation in Manduca (above); assimilation in Drosophila (above); a 2016
  review by Levis and Pfennig sets four criteria for plasticity-first evolution and says the hypothesis "has
  some empirical support, but more studies are needed" [snippet: https://core.ac.uk/download/304667583.pdf,
  whose full text I could not open]. Tiger snakes and Hsp90, above.
- **Critics found.** Wray, Hoekstra and colleagues (Nature 2014, in reply to Laland et al.) argue none of
  the phenomena Laland's side champions is neglected and call the standard view "a caricature" [snippet:
  https://www.doi.org/10.1038/514161A]. Laland and colleagues, including Uller, Moczek, Jablonka and
  Odling-Smee, say standard theory treats the environment as a "background condition" and focuses on genetic
  inheritance [snippet: same]. Williams (1966) on cost of assimilation [read, via Genetic assimilation page].
  Chen and Zhang 2023 (rarity of assimilation of gene expression) [read, same page]. Pigliucci and Hall are
  sources, not critics, on that page.
- **What it does NOT show.** The pages show cases where plasticity *could* lead; they do not show how many
  evolutionary novelties started that way.

---

## 5. Evolution by repurposing

### 5.1 Jacob: tinkering (1977)

- **The argument.** In *Science* 196:1161-1166, Jacob says natural selection "does not work as an engineer
  works. It works like a tinkerer", who "does not know exactly what he is going to produce but uses whatever
  he finds around him" (pieces of string, wood, a broken chair, a radio cabinet). The engineer has a plan,
  specially made materials and tools, and approaches perfection; "evolution is far from perfection". Evolution
  "makes a wing from a leg or a part of an ear from a piece of jaw" [read: https://williams.chemistry.gatech.edu/course_Information/6572/papers/jacob_evolution_tinkering_1977.pdf,
  raw PDF text; two-column OCR, some words run together].
- **Lung example.** Following Mayr, terrestrial lungs began in freshwater fish in stagnant pools, as
  diverticula of the esophagus that increased the absorbing surface and then enlarged under continuous
  selection; later evolution was "an elaboration of this theme" [read: same PDF].
- **Molecular tinkering.** New molecular structures rested on alteration of existing ones; large DNA segments
  are homologous across distant organisms; a duplicated gene is "released from the constraints" selection
  places on the original [read: same PDF]. De novo creation of a protein by chance is "practically zero"
  probability.
- **Regulatory circuits.** "It is known, however, that ... divergence and specialization of mammals, for
  instance, resulted from mutations altering regulatory circuits rather than chemical structures. Small
  changes modifying the distribution in time and space of the same structures are sufficient to affect deeply
  the form, the performance, and the behavior." (quoted loosely; two short phrases are verbatim, the rest
  paraphrased because the OCR is interleaved) "Very little is known as yet about the regulatory circuits that
  operate in the development of complex organisms" [read: same PDF]. So the 1977 essay predates the
  discovery of Hox and enhancers by years and states the regulatory view.
- **Eyes.** "Eyes appeared a great many times in the course of evolution, based on at least three
  principles" (vertebrate and octopus eyes both work alike but are wired differently: retina points away
  from light in vertebrates, toward it in mollusks) [read: same PDF; wording partly paraphrased].
- **What it does NOT show.** It gives no mechanism of how often or how fast; it was an essay, not a test.

### 5.2 Exaptation (Gould and Vrba 1982)

- Two categories: a trait shaped by selection for one function and later co-opted for another; and a trait
  not traceable to selection for anything ("nonaptation") later co-opted. Examples: feathers (warmth, then
  display, then flight); lungs becoming gas bladders in fish; two jaw bones becoming the hammer and anvil of
  the mammalian ear. "Preadaptation" was dropped because it implies goal-direction. Critics' point, via
  Mivart: half a wing would be useless; exaptation answers that earlier functions sustain intermediate forms
  [read: https://en.wikipedia.org/wiki/Exaptation; first 100,000 of 113,498 characters].
- **Disputed.** Whether selection reshapes the trait after co-option is left open in the definition, so
  "exaptation" and "co-option" are ambiguous; Buss and colleagues proposed "co-opted adaptation" for traits
  that did evolve after co-option [read: same page].
- **Gene-level analogue: co-option.** Sanetra et al. frame the alternative to "a shared ancestral role":
  conserved genes and pathways put to new use in non-homologous structures [read: Sanetra PDF]. They say
  homology decisions based only on gene expression are "particularly problematic".

### 5.3 Shubin and the best-evidenced cases

Note 51 section 3 holds eyes, fin-to-limb, ear bones, and feathers in detail. Added here:

- **Lungs before land.** The common ancestor of bony fish likely had an air-breathing lung, later the swim
  bladder in most ray-finned fish; in lungfish, bichirs and bowfin the swim bladder is fed by pulmonary
  arteries from the sixth aortic arch, as early tetrapods probably were; rising Devonian oxygen and oxygen-poor
  shallows favoured air breathing [read: https://en.wikipedia.org/wiki/Evolution_of_tetrapods; page 174,882
  characters, first 100,000 read]. Jacob's 1977 lung story (Mayr) and this fit.
- **Limbs in water.** *Tiktaalik* had limb-like fins and pelvic fossils suggest hind appendages and
  pelvic-driven movement began in water. *Acanthostega* had feet with eight digits; five digits became
  standard in the mid-Carboniferous Romer's Gap (about 360 to 345 million years ago). The fin-to-limb change
  is linked to HOXD13 expression and loss of actinodin 1 and 2. Tracks at Zachelmie (about 395 million years
  ago) are about 18 million years older than the oldest body fossils; **disputed:** whether the makers
  were true tetrapods, whether early forms were aquatic, why they moved to land [read: same page]. Date for
  *Tiktaalik* of 375 million years is [memory]; the page did not give it.
- **Ear bones.** Malleus and incus develop from the first pharyngeal arch, the lower-jaw arch, via Meckel's
  cartilage; Reichert proposed it from embryology in 1837. Fossils: *Morganucodon* had two jaw joints at once;
  *Yanoconodon* (about 125 million years ago) had ear bones separated from the jaw yet attached through
  ossified Meckel's cartilage. Bapx1 (Nkx3.2) is implicated; the middle ear arose independently at least three
  times (monotremes, marsupials, placentals), and eardrums three to six times [read:
  https://en.wikipedia.org/wiki/Evolution_of_mammalian_auditory_ossicles]. Hadrocodium's claimed mammal-like ear
  is doubted [read: same page].
- **Feathers.** The Wikipedia feather page returned 404. The warmth-then-display-then-flight sequence is
  on the Exaptation page [read].
- **"Same genes in fins and hands."** HoxA and HoxD genes that shape mammalian digits also control ray-fin
  development in zebrafish, though those structures were thought non-homologous; a 2020 study found
  overlapping cell types in fins and fingers [read: https://en.wikipedia.org/wiki/Deep_homology].
- *Some Assembly Required* (Shubin 2020) itself I did not open; its examples are [memory] and match the above.

### 5.4 Deep homology

- **The term.** Growth and differentiation controlled by homologous, deeply conserved genetic mechanisms, which
  may underlie analogous, parallel or truly homologous traits. First used in a 1997 Shubin, Tabin and Carroll
  paper (the 2009 Nature review, 457:818-823, covers eyes, tetrapod limbs and beetle horns) [read: Deep homology
  page; the 2009 abstract opening is [snippet: https://ui.adsabs.harvard.edu/abs/2009Natur.457..818S/abstract]].
- **Cases on the page.** Hox in fish fins and limbs; Pax6 in mammal and insect eyes ("likely an ancestral
  light-sensing cell"); FOXP2 in song birds and humans (parallel evolution). Two items on the page are
  weak: the cancer-stem-cell parallel with *Entamoeba* is "weakly sourced and contested" and the page
  says so itself; the "serial homology" 2026 claim I did not check [read: Deep homology page].
- **Criticism.** Eye origin is polyphyletic and Pax6 may be recruited separately (Sanetra et al., above).
  Recurrent loss and regain matters: a stick-insect study suggests wings re-evolved as many as four times,
  against 13 independent losses; compound eyes may have returned in an ostracod group [read: Sanetra PDF].
  The same genes reused does not mean the same structure inherited.
- **What it does NOT show.** That sharing a toolkit gene explains the novelty. The toolkit explains why
  evolving an eye is *easy to start*; the shape still depends on everything downstream.

### 5.5 Form evolves by switches (Carroll) versus Hoekstra and Coyne

- **Carroll's claim** (Cell 2008, 134:25-36; also *Endless Forms Most Beautiful*): form evolves mainly by
  changes in regulatory DNA (enhancers), because a coding change affects every place a protein works
  (pleiotropy) while an enhancer change affects one tissue. I could not open the paper; the claim is
  [memory] and the title and journal are confirmed [snippet: web search]. Note 51 section 1.2 holds
  the enhancer-modularity evidence.
- **Examples with numbers.** Threespine stickleback: marine adults 30-40 lateral armour plates, freshwater
  0 to 12; in Loberg Lake the fully-plated form fell from 100% to 11% in 12 years. Reduced Pitx1 expression "contributes to an evolutionary reduction of
  pelvic structures", and Chan et al. 2010 link it to recurrent deletion of a Pitx1 enhancer [read:
  https://en.wikipedia.org/wiki/Threespine_stickleback; the page does not mention Eda or Colosimo 2005, which are
  [memory]]. The Enhancer page lists Pitx1 in sticklebacks and *yellow* enhancers in fly wing pigment as
  its examples [read: Enhancer page]. In both, the enhancer losses **remove** a feature.
- **Hoekstra and Coyne 2007** ("The locus of evolution", Evolution 61:995-1016): the claim that adaptive
  morphological mutations are more likely in cis-regulatory than coding regions is "at best premature";
  genome-wide studies detect adaptation in coding regions, including TFs, while few examine regulatory
  regions; the cited regulatory examples "focus on trait loss rather than gain", and "none have yet pinpointed
  an evolved regulatory site" [snippet: web search; I could not open the full text; the "none" statement is
  from the search summary and may overstate the paper, which was written in 2007].
- **The tally (Stern and Orgogozo 2008).** Of 331 identified genetic changes causing phenotypic
  evolution in multicellular organisms, **234 coding, 74 cis-regulatory, 23 other** (cis about 22%; the
  authors say these are minimum estimates and that finding coding changes is easier, which inflates
  that share). For morphological traits: 62 coding and 43 cis-regulatory; cis-regulatory changes were
  proportionally more common for morphology than physiology (P < 10^-6), but about 20% in both groups once
  gene-network class was controlled. Between-species differences have more cis changes than within-species
  or domestication cases. About 37% of changes within species (domesticated and some wild) knock out gene
  function, against about 7% (5 of 75) above species level; the authors suggest weak selection over long
  periods favours subtle mutations and strong selection favours big, pleiotropic ones. Only two known
  phenotypic changes come from synonymous mutations, though about 24% of random substitutions would be
  synonymous [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC2613234; page 199,593 characters, first 100,000
  read]. They conclude that the cis-regulatory hypothesis "is not proven", genetic evolution is partly
  predictable, and shavenbaby and scute in the fly act as "bottleneck switches" where cis changes are most
  specific (a post-hoc idea needing test) [read: same page].
- **What neither shows.** The tally depends on which traits and species got studied. It shows coding
  changes are not rare, and that regulatory changes dominate in some well-studied morphology cases; it does
  not give the true share across all evolution.

### 5.6 How regulatory networks themselves change

- By gaining or losing nodes, or by changing how tightly a factor binds a site (e.g. vulval fate in
  *Caenorhabditis*; a single-letter change that made a new promoter in *E. coli*) [read: note 51's page,
  https://en.wikipedia.org/wiki/Gene_regulatory_network, already cited there].
- Most known regulatory links in *E. coli* and yeast arose by duplication: "more than two-thirds" of known
  interactions in both [snippet: PLOS ONE review citing Teichmann and Babu, via search; the original not opened].
- Davidson's kernels: some wiring is nearly fixed; the rest turns over (section 2.2).

---

## Closing

### (a) The working parts of gene regulation, as a mechanic would say it

1. **A gene is a recipe plus a dial.** The recipe is a stretch of DNA read three letters at a time into a
   protein. The dial is nearby DNA (promoter, enhancers, up to about a million letters away) that other proteins
   grip.
2. **The dial is read by proteins called transcription factors.** Humans have about 1,600; they are products of
   other genes. Activators help polymerase start; repressors block it; many recruit enzymes that open or close
   the packaging.
3. **A gene reads a combination.** Several factors, each present or absent, are needed together (an AND), or
   one blocks another (a NOT). The lac operon is the worked example: on only if lactose present and glucose
   absent. [calc] 20 factors give over a million possible mixtures.
4. **Output is slow and noisy.** Copying runs 10 to 100 letters a second, so a gene takes minutes; reading comes
   in bursts; one mRNA makes about 2,800 proteins in mammals.
5. **There are other dials downstream:** RNA lifetime, microRNAs (about 60% of mammal genes targeted, each a
   dimmer), protein tagging and cutting, and chemical marks on histones and DNA that hold a gene's state
   through cell division.
6. **Regulators regulate regulators.** The result is a network. A few small wirings recur: delay (coherent
   FFL), pulse (incoherent FFL), speed-up and noise-cut (negative autoregulation), timed batch (single-input),
   memory (positive feedback), toggle (mutual repression), oscillator (ring of repressors; the first built one
   drifted out of phase).
7. **Cell type is a stable pattern of the network.** Feedback holds it. A handful of the right factors can
   reset it (4 of 24 candidates in Yamanaka's work), rarely. Every cell keeps the whole genome
   (Gurdon: 1.4% of gut nuclei gave tadpoles).

### (b) How context decides what the same genome builds

1. **Neighbour cells** send signals (Notch, Wnt, Hedgehog, BMP and a few others); the same signal gives
   different outcomes because the receiving cell's regulator mix differs [read for the reuse; the competence
   principle is [memory]]. Lateral inhibition (Notch-Delta) turns a tiny difference into a binary choice.
2. **Position** is set by gradients and Hox identity. Hedgehog dose and *duration* both matter for digits.
3. **The outer environment** enters through the same switches. Temperature acts on a chromatin enzyme at a sex
   gene in turtles (KDM6B at DMRT1). Diet and methylation in bee queens. Crowding in locusts (hours to
   switch on; generations to switch off). Predator smell in *Daphnia* (neck-teeth). Iodine and thyroid hormone
   unlock the axolotl's hidden land form.
4. **Timing windows**: sex set in the middle third of development; crossveinless response in a 2-hour window
   (21-23 hours after pupation); queen fate in the first days.
5. **The genome carries both outcomes** and a sensor. This is plasticity as a decision circuit rather than
   the environment moulding the body.
6. **Stabilisers hide variation.** Hsp90 and similar systems keep development on its path and let hidden
   variants build up until stress or mutation exposes them (Rutherford and Lindquist; Nijhout 2025).

### (c) How evolution makes new things from this, with the best-evidenced cases

1. **Re-using switches and parts** (Jacob's tinkering): the same few factors and pathways reappear in
   different places.
2. **Moving the switch rather than the gene** (cis-regulatory change): stickleback pelvic loss by a Pitx1
   enhancer deletion (best evidence; the repeated deletion in separate populations; armour plates falling from
   100% to 11% in 12 years in one lake); fly pigment enhancers. The tally: 74 of 331 changes are cis, 234
   coding.
3. **Old function, new job** (exaptation): lung to swim bladder; jaw bones to ear bones (fossil series from
   *Morganucodon* to *Yanoconodon*, plus developmental tie to the first pharyngeal arch); feather for
   warmth/display before flight; fin to limb with Hox genes (Hoxa/d in zebrafish fin rays), with five digits
   standardised after eight in *Acanthostega*.
4. **Network rewiring around a fixed core** (Davidson): the urchin-starfish three-gene feedback loop retained
   for about 500 million years while the skeletogenic lineage and the connections around it changed.
5. **Plasticity first, then fixation** (Waddington; West-Eberhard): a stress-induced form becomes constitutive
   within about 14-16 generations in flies (Waddington 1953: 68-95% in "high" lines at 25 C without shock); a
   black/green hornworm polyphenism evolves within 13 generations by selection after heat shock (Suzuki and
   Nijhout 2006). These are laboratory demonstrations.
6. **Gene duplication** frees one copy to take a new job (Jacob 1977; Hox cluster counts of 4 to 8 in vertebrates;
   two rounds of whole-genome duplication gave the three hedgehogs; more than two-thirds of known
   regulatory links in *E. coli* and yeast arose by duplication [snippet]).
7. **Loss and regain**: the worm's Hox genes lost; stick-insect wings possibly regained four times.

### (d) Open disputes

1. **Coding versus regulatory change.** Carroll says form evolves mainly by enhancers; Hoekstra and Coyne say
   "premature". Data: 74 cis of 331 (22%), with the authors noting ascertainment bias in both directions
   (coding easier to find). Unsettled.
2. **Plasticity-first evolution and genetic accommodation.** Laboratory demonstrations exist; evidence that it
   drives novelty in nature is thin ("more work is required", Braendle and Flatt; "some empirical support",
   Levis and Pfennig). Mutational explanations (Fanti and Piacenti 2017) and a rarity result for expression
   (Chen and Zhang 2023) cut against it. Whether the Laland versus Wray exchange ("rethink" versus "all is
   well") is a matter of evidence or emphasis is itself disputed.
3. **How far Kauffman's "order for free" holds.** The 1969 square-root law of attractors was overturned for
   large networks (Bilke 2001, Troein and Samuelsson 2003); defenders retreat to critical networks with exponent
   0.63 against a data exponent of 0.88. Evidence for criticality in real networks is claimed by the same
   authors. Open.
4. **Master regulators.** Pax6 and MyoD are not sufficient or unique (Myf5 and Mrf4 compensate; many genes
   needed for eyes); eyes are polyphyletic. "Master" is a convenience.
5. **Kernel and plug-in as natural categories** (Davidson). Evidence from a small number of species pairs.
6. **Are motifs designed units?** Alon's motifs versus the view that they are by-products of network
   structure and context.
7. **Homology versus co-option.** Is conserved gene use a sign of shared ancestry of a structure or of
   independent recruitment? (Sanetra: expression patterns alone are "particularly problematic" for homology
   calls.)
8. **Epigenetic inheritance and methylation as cause** (bee queens: "majority", plus newer nutrient-absence
   views; TSD: switch still unidentified). Note 51 section 4.4 holds inheritance.
9. **The adaptive purpose of temperature-dependent sex** and of neoteny in axolotls (page: artificial
   selection suspected).
10. **Several counts disagree across sources**: human TF share (10% versus 6%); Dumeril shipment date (1863
    on the page, 1865 in the brief); Waddington's first-generation rate (about 40% on Wikipedia, 33.8% in the
    paper); the Kauffman 1969 scaling (Wikipedia table versus the authors' PDF).

---

## Could not open

- **NCBI Bookshelf** (Alberts, Gilbert, Lodish, Griffiths): all returned a browser-check page. NCBI PMC
  also blocked for most articles (PMC3076009 Peter and Davidson 2011; PMC2652435 Huang 2009; PMC13809685
  worked, and PMC2613234 worked once, Stern and Orgogozo).
- **Nature, Scitable, Science, Cell:** login redirects (Scitable differentiation page; Shubin, Tabin and Carroll
  2009 PDF).
- **Davidson and Erwin 2006:** only the abstract record (Caltech) and a search summary; PDF host refused
  connection. Peter and Davidson 2011 only by search summary.
- **Carroll 2008 (Cell)**; **Hoekstra and Coyne 2007 full text** (only abstract-level search summary);
  **West-Eberhard 2005 PNAS** (HTTP 403); **Gurdon 1962** and the Development "cloning of a frog" retrospective
  (403); **Huang et al. 2005** original (only through Bornholdt and Kauffman); **Alon's papers** (Weizmann PDF reset);
  **Levis and Pfennig 2016** full text (403); **Laland et al. and Wray et al. 2014** (only snippet); **Mangan
  and Alon 2003** delay times; **Rutherford and Lindquist 1998** percentages.
- **Wikipedia pages that were absent (404):** Genetic switch, Plasticity-first evolution, Genetic
  accommodation, Evolution of feathers.
- **Not attempted:** Shubin's *Some Assembly Required*; Gilbert's text; Ozbudak et al. 2004; Gardner et al. 2000;
  Kucharski et al. 2008 and Suzuki and Nijhout 2006 originals (read only through secondary accounts).
