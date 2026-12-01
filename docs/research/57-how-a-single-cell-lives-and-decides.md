# How a single cell lives and decides: energy, matter, sensing, chemical computing, memory, and cells acting on each other

Research reading, 2 December 2026. Findings only; no recommendations and no design.

**Question.** From real biology, chemistry and biochemistry, how does the simplest kind of living thing, one cell with no
nervous system, stay alive, sense, decide, move and remember using chemistry alone?

**What the project already holds, not repeated here.** Note 50 (food chains and pack hunting), note 51 (how genes build
bodies and how real parts arose), note 53 (instinct and learning, one system or several), note 47 (real brains for
survival). Where I lean on them I write "(note NN)". I do not reopen them.

**Marks.** [read: URL] I opened the page and it says so. [snippet: URL] only a search summary or a page stub.
[memory] recalled from training, not checked. [calc] my arithmetic.

**How the reading went.** The page fetcher summarises each page with a small model, so a [read] claim is what that
summary said the page contained; where the summary said "the page does not give this", I say so. NCBI Bookshelf (Alberts,
Berg/Stryer, Lodish, Cooper) returned a bot check, so none of those textbooks were read. The eLife Gershman paper
opened through Europe PMC's XML service, but only the first 100,000 of 150,000 characters were read. The Saigusa 2008
PDF was read in full by saving it and running pdftotext (the first part of it; the later model discussion is partly cut off).
Wikipedia pages opened but the fetcher read only the first 100,000 characters of the long ones. Many claims below
are therefore [memory] where no open source covered them. I have kept those clearly marked. A summary-model can also
slip, so numbers from Wikipedia carry the page's own "citation needed" flags where the fetcher reported them.

**Could not open** (full list at the end): all NCBI Bookshelf textbooks, Europe PMC book pages, the eLife site itself, the
Nature page for Bray 1995, the full text of Rajan 2023 (Current Biology), Berg and Purcell 1977 itself, Boisseau 2016
full text, Stanley 1973 full text, the Hennessey 1979 paper.

---

## 1. Staying alive as chemistry

### 1.1 What metabolism is, and the energy currency

**Claim.** A cell is a bag of chemical reactions kept going by a steady flow of energy. Reactions that break molecules
down and release energy (catabolism) are linked to reactions that build molecules and need energy (anabolism) through a
small shared carrier, ATP.

**Evidence and numbers.**
- Hydrolysing ATP to ADP plus phosphate releases about 30.5 kJ/mol under standard conditions, and about 57 kJ/mol
  under the conditions inside a cell, because cells hold ATP at roughly five times the ADP level, far from equilibrium
  [read: https://en.wikipedia.org/wiki/Adenosine_triphosphate].
- An adult human recycles about 50 kg of ATP a day (about 100 moles), while holding only about 0.1 mol at one time, so each ATP
  molecule is made and spent about 1,000 to 1,500 times a day [read: https://en.wikipedia.org/wiki/Adenosine_triphosphate].
  The page itself mixes units in one line, so I trust the 50 kg and the 1,000 to 1,500 figures more than the "mol/L" one.
- Burning one glucose completely yields about 30 ATP equivalents; glycolysis alone nets 2
  [read: https://en.wikipedia.org/wiki/Adenosine_triphosphate].
- For a bacterium: one full E. coli cell cycle needs on the order of 10 to 50 billion ATP molecules (Moran, Phillips and Milo, Cell
  2010) [snippet: https://is.muni.cz/el/sci/podzim2018/F5351/um/SnapShot2010.pdf]. Measured ATP use in exponential growth is about
  6.4 million ATP per cell per second, falling to about 0.23 million in stationary phase [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC8130387/table/Tab1].
  [calc] 6.4 million per second over a 20-minute generation is about 7.7 billion, which sits at the low end of the 10 to 50 billion
  range; the sources are not the same measurement, so I do not force them to agree.
- Where it goes: protein synthesis takes more than two-thirds of an E. coli's ATP budget in rapid growth [snippet: https://bionumbers.hms.harvard.edu/bionumber.aspx?id=110047].
  Translation is the most expensive process in fast growers and takes up to half the proteome (the ribosomal machinery) [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7568582].
  Dry weight is roughly 55% protein, 20% RNA, 10% lipid [snippet: https://alum.mit.edu/www/nslavov/Slavov-Lab-Publications/Protocols/KeyNumbers.pdf].
  A ribosome adds about 10 to 20 amino acids a second [snippet: same Slavov source].
- Cilia-swimming ciliates: one estimate says Paramecium spends more than half its energy on swimming, with ciliary swimming
  under 1% efficient [read: https://en.wikipedia.org/wiki/Paramecium].

**Who showed it.** ATP's role as the coupling agent is Lipmann's idea (1941) [memory]. The turnover figures come from
standard biochemistry texts, not a single paper.

**Disputed / does not show.** The Wikipedia figures are textbook-level approximations. They do not say what a particular
protist's turnover is. The 10 to 50 billion and 6.4 million per second figures come from different measurements. None of this shows that
a "low-cost" lifestyle is possible at any particular size; it shows what one well-studied bacterium spends.

### 1.2 Enzymes, and how cells turn them up and down

**Claim.** Reaction rates are set by enzymes, and cells regulate them at the level of the existing protein, in
milliseconds to seconds, before any new gene expression is needed.

**Evidence.**
- Feedback inhibition: an end product of a pathway binds the first enzyme of its own pathway and slows it, so a cell stops
  making what it already has. Allosteric inhibition means the inhibitor binds a site away from the active site and
  changes the protein's shape [read: https://en.wikipedia.org/wiki/Feedback_inhibition].
- Example from glycolysis: ATP binds an allosteric site on phosphofructokinase-1 and slows it, while ADP and fructose
  2,6-bisphosphate speed it. This keeps ATP steady [read: https://en.wikipedia.org/wiki/Feedback_inhibition].
- The page did not mention Umbarger 1956 (isoleucine inhibiting threonine deaminase), aspartate transcarbamoylase and
  CTP, or Monod, Wyman and Changeux's model of allostery, which I recall as the classic cases [memory].

**Does not show.** Nothing here gives how many such regulatory links a cell has; that count is not in the sources I could
open.

### 1.3 Membranes, gradients, and Mitchell's chemiosmosis

**Claim.** Cells make most of their ATP not by direct chemical transfer but by pumping protons across a membrane and
letting them flow back through a rotary enzyme, ATP synthase. The same stored gradient also drives the flagellar
motor, nutrient uptake and other work.

**Evidence and numbers.**
- Peter Mitchell proposed the chemiosmotic hypothesis in 1961. The page calls it "a radical proposal at the time";
  the prevailing idea was a high-energy chemical intermediate that was never found. Mitchell won the 1978 Nobel Prize in Chemistry
  [read: https://en.wikipedia.org/wiki/Chemiosmosis].
- Mitochondrial membrane potential is about -170 mV, inside negative. The protein-motive force must exceed about 460 mV
  (45 kJ/mol) for ATP synthase to run. The relation is Δp = -Δψ + 59.1 mV x ΔpH at 298 K [read: https://en.wikipedia.org/wiki/Chemiosmosis].
- ATP synthase needs about 8/3, roughly 2.7, protons per ATP made; counting the proton cost of moving ATP, ADP and phosphate across,
  a eukaryotic cell pays closer to 3.7 [read: https://en.wikipedia.org/wiki/Chemiosmosis].
- Bacteria and archaea also use chemiosmosis. Cyanobacteria, green sulfur and purple bacteria use it with light; non-photosynthetic
  E. coli has ATP synthase too [read: https://en.wikipedia.org/wiki/Chemiosmosis]. In bacteria the membrane is the cell's
  outer plasma membrane, so the whole cell is the "mitochondrion" [memory].
- The flagellar motor is powered by this same proton-motive force (some Vibrio species use sodium) [read: https://en.wikipedia.org/wiki/Bacterial_flagellum].

**Disputed / does not show.** The page did not give the Slater rivalry or the ATP synthase rotation experiments (Boyer, Walker,
Yoshida and Kinosita [memory]). It does not tell how many protons a small cell holds or how quickly a gradient collapses.

### 1.4 The main ways of making a living

| Way | Energy source | Carbon source | Example and fact |
|---|---|---|---|
| Photosynthesis | light | CO2 | Cyanobacteria, algae, plants; releases O2 when water is the electron source [memory] |
| Respiration | oxidising food with O2 or other acceptors | organic | Mitochondria in eukaryotes, the plasma membrane in bacteria; ~30 ATP per glucose [read: ATP page] |
| Fermentation | partial breakdown without an outside acceptor | organic | Glycolysis, 2 ATP per glucose [read: ATP page]; much less yield [memory on why it is used: speed and no oxygen] |
| Chemosynthesis | oxidising inorganic compounds (H2S, H2, Fe2+) | CO2 or methane | Vent tube worm Riftia has no gut; a trophosome holds bacteria that fix carbon [read: https://en.wikipedia.org/wiki/Chemosynthesis] |

- Chemosynthesis facts: Winogradsky proposed living on inorganic matter in 1890, Pfeffer coined "chemosynthesis" in 1897,
  vents were found by Alvin at the Galapagos Rift in 1977, and Colleen Cavanaugh proposed that sulfur-oxidising symbionts
  feed the worms. The page's example reaction is 18 H2S + 6 CO2 + 3 O2 -> C6H12O6 + 12 H2O + 18 S. A 2013 report found bacteria in
  ocean crust living on hydrogen made when seawater reacts with olivine [read: https://en.wikipedia.org/wiki/Chemosynthesis].
- The page gave no vent depth figures.

**Does not show.** These are categories drawn by biologists, not sharp walls. Many microbes switch between modes
(mixotrophs) [memory].

### 1.5 Osmotrophy versus phagocytosis, and what a cell must build

**Claim.** Cells either soak up small molecules through the membrane (osmotrophy) or swallow whole particles (phagocytosis).
Phagocytosis needs a flexible membrane and cytoskeleton, so it is mostly a eukaryote habit.

**Evidence.**
- Dictyostelium amoebae eat bacteria, including both Gram-positive and Gram-negative; about 1% of slug cells act as
  "sentinel" cells that engulf toxins and pathogens [read: https://en.wikipedia.org/wiki/Dictyostelium_discoideum].
- Bacteria take in food small-molecule by small-molecule through pumps and transporters [memory]; Myxococcus xanthus instead
  releases enzymes and lyses prey outside the cell, and a pack concentrates these enzymes [read: https://en.wikipedia.org/wiki/Myxococcus_xanthus].
  This is "external digestion", a third route between the two.
- What must be built: a cell is mostly protein (about 55%), RNA (about 20%) and lipid (about 10%) by dry weight
  [snippet: Slavov key numbers]. Proteins from 20 amino acids, nucleic acids from nucleotides, lipids from fatty acids and
  glycerol, with sugar-derived carbon skeletons as the common feedstock [memory].

**Does not show.** I did not open a source on the first engulfment event; that comes in section 5.

### 1.6 "Costly molecules": why some can be taken rather than made

**Claim.** Making a molecule has an energy and enzyme cost. If it can be had from the environment reliably, selection can drop
the pathway. Humans cannot make nine amino acids, and must eat them.

**Evidence.**
- The nine human essential amino acids are histidine, isoleucine, leucine, lysine, methionine, phenylalanine, threonine, tryptophan, valine;
  six more are conditionally essential [read: https://en.wikipedia.org/wiki/Essential_amino_acid]. The page says nothing about cost.
- Akashi and Gojobori (2002, PNAS) counted the energy to make each amino acid in E. coli and B. subtilis in high-energy phosphate bonds
  and hydrogen atoms carried by NADH, NADPH and FADH2. In highly expressed proteins, the cheaper amino acids are over-represented,
  using codon bias as a proxy for expression [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC122586]. I did not get the per-amino-acid costs.
- Vitamins and auxotrophy (cells that lost a pathway and depend on others) [memory]. Not found in a source I opened.

**Disputed.** Whether the loss of pathways is mainly due to saving energy or due to a lucky supply from neighbours (Black Queen idea [memory])
is not covered by anything I read.

### 1.7 Homeostasis: pH, osmotic balance, ion pumps

**Evidence.** A two-component pair EnvZ with its regulator controls the porins OmpF and OmpC in E. coli to manage osmotic
conditions, and KdpD regulates potassium transport [read: https://en.wikipedia.org/wiki/Two-component_regulatory_system].
A Paramecium handles calcium by channel inactivation through calmodulin and then clearing by diffusion, buffering and pumps
including PMCA [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9946239]. Beyond this: contractile vacuoles in freshwater
protists pump out water [memory]; Na/K-ATPase and its large share of the energy budget [memory]. I found no opened source with numbers for
these.

---

## 2. Sensing and moving

### 2.1 E. coli chemotaxis

**Claim.** E. coli swims in runs and tumbles. It cannot tell a gradient across its own 1 to 2 micrometre body, so it
compares the concentration now with a moment ago, and biases its tumbling.

**Evidence.**
- Run and tumble: 4 to 10 flagella; when the motors turn counter-clockwise the flagella bundle and the cell runs; clockwise
  breaks the bundle and the cell tumbles. Runs lengthen going up an attractant gradient [read: https://en.wikipedia.org/wiki/Bacterial_chemotaxis].
  Berg and Brown (1972) tracked cells in three dimensions to show it [read: same page].
- Receptors (methyl-accepting chemotaxis proteins): Tar, Tsr, Trg, Tap. Tsr binds serine; Trg ribose and galactose; Tap dipeptides
  [read: same page].
- The pathway: when no attractant is bound, CheA autophosphorylates on a histidine and passes the phosphate to CheY and CheB. CheY-P
  binds the motor switch FliM and causes clockwise rotation (tumble). Attractant binding lowers CheA activity, CheY-P falls,
  the cell runs [read: same page]. The page marks CheB's phosphorylation by CheA as "citation needed".
- Adaptation by methylation: CheR adds methyl groups to receptor glutamates; CheB-P removes them. Attractant lowers CheA activity;
  methylation then rises and pushes CheA activity back up, so the cell returns to its baseline tumbling. Methylation therefore carries a memory of
  concentration "a few seconds" back [read: same page].
- Temporal sensing: bacteria "measure the rate at which perceived chemical concentration changes" because they are too small to detect
  a gradient directly [read: https://en.wikipedia.org/wiki/Chemotaxis].
- Adaptation time over a very wide range: a FRET study reports the adaptation timescale stays roughly constant across a ~10,000-fold
  range of background concentration (fold-change detection) [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4272591 and neighbours in the search].
  The "five orders of magnitude" figure is attributed in an Edgington and Tindall paper to earlier work; I could not tie it to named authors
  [snippet, same search]. Receptors in clusters change activity together and so amplify weak signals [snippet, same search].
- The motor is highly switch-like: Hill coefficient about 10 for CheY-P, half-point near 3 micromolar, switching about 1.5 times per second near that point [read:
  https://ar5iv.arxiv.org/html/physics/0301001 and https://en.wikipedia.org/wiki/Ultrasensitivity, which lists the same n of about 10].
- Rotation speed: with the filament attached, usually 200 to 1,000 rpm. Eleven to 16 stators per motor, engaging more when torque is needed.
  Direction flips with a small shift in FliG [read: https://en.wikipedia.org/wiki/Bacterial_flagellum].

**Who showed it.** Engelmann (1881) and Pfeffer (1884) saw bacterial chemotaxis; Adler in the 1970s modernised the assay and the signalling
work; Berg and Brown 1972 for runs and tumbles [read: https://en.wikipedia.org/wiki/Bacterial_chemotaxis]. Berg and Anderson (1973) showed that
flagella rotate [read: https://en.wikipedia.org/wiki/Bacterial_flagellum, citation only].

**Disputed / does not show.** The page gave no run and tumble durations or swimming speeds, so I have none from an open source
(I recall runs near 1 s, tumbles near 0.1 s, speeds near 20 micrometres per second [memory]). The methylation "memory" lasts seconds only; it
is a comparison device, not a store of the past. The origin of the "five orders" claim is unconfirmed.

### 2.2 Berg and Purcell, the physics of sensing

**Claim.** A cell counting molecules that hit it is limited by chance. No cleverness in the chemistry can beat the count.

**Evidence.**
- Berg and Purcell (Biophysical Journal 1977): the least fractional error in finding a concentration c is about 1/sqrt(D a c T), where D is
  the diffusion constant, a the size of the sensor and T the time of averaging [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC1473391 via the search summary].
- Bialek and Setayeshgar (2005) re-derived it for receptors with realistic binding, and found the bound holds to within a factor of sqrt(pi); adding receptors
  helps, but the gain stops at the size of the cluster [read: https://ar5iv.arxiv.org/html/physics/0301001].
- Numbers there: in E. coli gene regulation, about 100 transcription-factor copies in about 1 cubic micrometre; precision of about 10% needs averaging
  over about a minute. A single flagellar motor reads CheY-P to about 10% in two seconds; the ring of about 34 subunits could give about 5% [read: same page].
- The authors conclude that these cellular sensors operate close to the counting limit [read: same page].
- The search summary also notes later reviews (Kaizu and colleagues) that argue the limit should be revised, so the original is not final [snippet, same search].

**Does not show.** That every cell reaches the limit; it shows that some well-studied ones come within a small factor.

### 2.3 Eukaryotic chemotaxis: sensing across the cell

**Claim.** A larger cell can compare the front with the back directly, and then steer with its cytoskeleton.

**Evidence.**
- Eukaryotes have receptors spread over the surface and compare activation at opposite ends. Cells use G-protein coupled receptors; the
  gradient becomes Ras and PIP3 gradients that drive actin to make a front pseudopod and a back uropod. A "local excitation, global inhibition"
  (LEGI) model, "a fast excitation and delayed inhibition", is described as explaining eukaryotic chemotactic memory [read: https://en.wikipedia.org/wiki/Chemotaxis].
- Neutrophils chase formyl peptides such as fMLF, and C5a and LTB4 [read: same page].
- Dictyostelium senses cAMP. Cells signal in cycles of about six minutes, move about 60 seconds then pause; waves travel as spirals; a slug is 2 to 4 mm
  long and holds up to 100,000 cells; about 20% of cells die to make the stalk [read: https://en.wikipedia.org/wiki/Dictyostelium_discoideum].
- Sensitivity: cells respond to a front-to-back difference as small as about 2% (a figure quoted in papers following Devreotes and Parent), which at
  maximum efficiency means about 16,000 occupied receptors in all and a front-back gap of roughly 130 molecules; near threshold, about 200 occupied receptors,
  noise of about 14, and a front-back gap of about 5 [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC1948060 and neighbours]. Above about 10 nM/mm in a microfluidic study cells lost direction [snippet, same search].

**Disputed.** One 2010 study found the simple receptor-occupancy model violates the data-processing inequality, meaning the cell's output carries more information
than the receptors could have supplied, so something inside the cell must add to or use the signal differently [snippet, same search].

### 2.4 Flagella, cilia, and amoeboid crawling

**Evidence.**
- Bacterial flagellar motor: described above; hollow filament about 20 nm thick; some bacteria swim about 60 body lengths a second [read: https://en.wikipedia.org/wiki/Bacterial_flagellum].
  Bdellovibrio swims up to about 160 micrometres a second, over 100 body lengths a second [read: https://en.wikipedia.org/wiki/Bdellovibrio].
- Eukaryotic cilia are a different structure with a different power source: each cilium has a fast effective stroke and a slow recovery stroke [read: https://en.wikipedia.org/wiki/Paramecium].
  (Ciliary dynein ATPase, 9+2 microtubules [memory].)
- Myxococcus moves two ways: A-motility (gliding, with Glt complexes and an Agl motor powered by the proton gradient, more than 37 genes) and S-motility (type IV pili extend and retract)
  [read: https://en.wikipedia.org/wiki/Myxococcus_xanthus].
- Amoeboid crawling: actin at the front, driven by the Ras/PIP3 chain above [read: https://en.wikipedia.org/wiki/Chemotaxis].

### 2.5 Light: eyespots, phototaxis, and the origin of opsins

**Evidence.**
- Chlamydomonas: the eyespot is part of the chloroplast, a sandwich of membranes and carotenoid granules; the granule stacks act as a quarter-wave plate that reflects light
  back to the receptors and shields them from light from other directions. Light switches retinal from all-trans to 13-cis and opens a channel, changing membrane voltage
  and calcium. The eyespot has about 200 proteins. A sudden strong light gives a "photoshock": stop, back up, change direction [read: https://en.wikipedia.org/wiki/Eyespot_apparatus].
- Euglena: the receptor is a blue-light-activated adenylyl cyclase that makes cAMP [read: same page].
- The page did not discuss Darwin, or whether animal opsins descend from such spots. I recall that the microbial rhodopsins of Chlamydomonas (channelrhodopsins, Nagel 2002) are in a different
  protein family from animal opsins and that the link is contested [memory].

**Does not show.** A single spot with one receptor cannot see a picture; it supplies "more or less light, from which side", and the cell rotates to scan [memory, and the page says the cell
rotation role was not explained there].

### 2.6 Paramecium, "a swimming neuron"

**Claim.** A single cell has an electrical action potential, built on calcium, which reverses its cilia.

**Evidence.**
- Avoidance reaction: on meeting an obstacle the cell reverses its cilia, swims back a short way, turns its front end and goes on [read: https://en.wikipedia.org/wiki/Paramecium].
- A calcium-based action potential through voltage-gated calcium channels in the cilia drives this (Eckert 1972); Kung and colleagues 1975 on ending it; calcium entering
  the cilia turns the power stroke toward the front; Kung and Saimi (1985) coined "swimming neuron" [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9946239].
- A 2023 model fitted to electrophysiology and particle-image velocimetry reproduces the action potential and graded avoiding reactions in a swimming cell, claimed as the first
  empirically based model [snippet, same source].
- Jennings (1906) described the avoiding reaction in ciliates [read: https://en.wikipedia.org/wiki/Bacterial_chemotaxis, one line].

**Does not show.** Nothing here says a Paramecium "decides" beyond the voltage rule; the graded version means stronger stimuli give longer backing [snippet].

---

## 3. Chemistry as computation

### 3.1 Bray: proteins as computing parts

**Claim.** Many proteins in a cell exist to handle information, not to make or build; wired together they do amplification, integration and storage.

**Evidence.** Bray, Nature 376:307-312, 27 July 1995, a review. The abstract states that much of what proteins do is information handling; the summary says proteins link into circuits
that amplify, integrate and store [snippet: https://www.nature.com/articles/376307a0 and https://www.ovid.com/journals/natr/abstract/00006056-199507270-00015]. His 1998 Nature paper "Receptor
clustering as a cellular mechanism to control sensitivity" and his 2009 book "Wetware: a computer in every living cell" are listed, with no content, on his Wikipedia page [read:
https://en.wikipedia.org/wiki/Dennis_Bray].

**Does not show.** Paywalled; I did not read the paper's own examples. "Computer" is an analogy, and I have no source here saying where it fails.

### 3.2 Cascades, thresholds, switches

**Evidence.**
- Hill coefficient above 1 means sharper-than-hyperbolic response. Zero-order ultrasensitivity (Goldbeter and Koshland 1981) arises when the modifying enzymes are saturated.
- MAPK cascade (Huang and Ferrell 1996): response like an enzyme with Hill n of about 4 to 5; hemoglobin is 2.8. Cdc25C in Xenopus extracts n about 11; one dephosphorylation step n about 32;
  CaMKII about 8 (10% at 1.0 micromolar calcium, 90% at 1.5); the bacterial motor switch about 10 [read: https://en.wikipedia.org/wiki/Ultrasensitivity]. The page flags several of these
  for citations, so these are page-level numbers.
- Ferrell et al. (1997): for Hill-type modules in series, overall n is at most the product of the individual n [read: same page].
- Ferrell and Machleder (1998) is cited for an all-or-none G2 exit switch in Xenopus oocytes; Wee1/Cdc25C positive feedback gives bistability with hysteresis (no value on the page).
- Second messengers: cAMP in Euglena and Dictyostelium, calcium in Paramecium and cilia (above); calcium and cAMP as general messengers [memory].

**Does not show.** That cells use these at the exact figures a simulation would want; the table above is a range from different organisms.

### 3.3 Two-component systems

**Evidence.** A membrane histidine kinase senses a stimulus, autophosphorylates a histidine using ATP, and passes the phosphate to an aspartate on a response regulator that usually changes gene expression.
In hybrid kinases a phosphorelay passes through more steps (almost 25% of bacterial kinases). The average genome has about 30 such systems, or 1 to 2% of the genome; a few bacteria have none (typically
endosymbionts and pathogens), others over 200. Crosstalk is rare in vivo in bacteria but common in eukaryotic signalling. Examples: EnvZ (osmoregulation), CheA, KdpD (potassium), Rcs (envelope stress)
[read: https://en.wikipedia.org/wiki/Two-component_regulatory_system]. The page gives no E. coli counts, so the "30 and 32" I recall for E. coli stays [memory].

### 3.4 Noise, bet-hedging, persisters, phase variation

**Evidence.**
- Elowitz, Levine, Siggia and Swain (Science 2002): two equivalent reporters in one E. coli separate intrinsic noise (the chance in making a protein) from extrinsic noise (shared fluctuations);
  both matter. Later time-lapse work: intrinsic fluctuations last under about 9 minutes, extrinsic about 40 minutes, near a cell cycle [snippet: https://pubmed.ncbi.nlm.nih.gov/12183631/].
- Persisters: Bigger (1944) found that after penicillin a small surviving fraction were not resistant mutants but a subpopulation he called persisters; they are thought to arise spontaneously by
  a stochastic switch, though inducible routes exist; tolerance has been seen as passive but some evidence shows it is energy-dependent; mechanisms "largely unknown"; hipA is the best understood
  factor in E. coli [read: https://en.wikipedia.org/wiki/Bacterial_persistence]. The page did not give Balaban 2004's one-in-a-million fraction or hipA7 switching, which I recall [memory].
- Novick and Weiner (PNAS 1957): enzyme induction in E. coli is all-or-none at the single-cell level with a non-metabolised inducer; a single random event could flip a cell; later work attributes
  the bistability and hysteresis to positive feedback via permease [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC528498 and neighbours]. I did not find Ozbudak 2004 in the results.
- Phase variation, bet-hedging by random switching on and off of genes: [memory].

**Does not show.** Noise as an adaptive design, versus noise that selection merely tolerates, is not settled by these sources.

### 3.5 Circadian clocks: KaiABC in a test tube

**Evidence.** Nakajima and colleagues (2005): KaiA, KaiB, KaiC and ATP mixed in vitro at ratios measured in the cell showed KaiC phosphorylation rhythm for three cycles without damping, temperature-compensated;
mutant KaiC gave periods matching mutant cells. KaiA raises KaiC phosphorylation, KaiB lowers it; ATP is required [read: https://en.wikipedia.org/wiki/KaiABC]. The page gave no numeric period; I recall
about 24 hours [memory].

**Does not show.** That the test-tube clock is the entire cellular clock; in the cell it works together with gene expression, and the page's conclusion is only that KaiC phosphorylation is the basis of the rhythm.

---

## 4. Memory and learning without neurons

I use four rungs, my own sorting, none stated by the sources: (A) a state that persists seconds, as in the bacterial methylation; (B) habituation, a response that declines with repetition and recovers with rest,
with stimulus specificity; (C) anticipation or timing of repeated events; (D) associative learning, where a neutral signal comes to predict an important one.

### 4.1 Rung A: bacterial short memory and heritable states

- Chemotaxis methylation, a few seconds (section 2.1).
- Lac operon hysteresis: a cell that was induced stays induced for a time (section 3.4).
- CRISPR: after infection Cas1 and Cas2 insert a piece of phage DNA as a new spacer next to the leader, building a time-ordered record of past infections; spacers pass to daughters; Koonin called it Lamarckian, some
  critics disputed the label. Barrangou 2007 in S. thermophilus: adding or deleting matching spacers changes resistance. Mojica named the repeats and with Jansen proposed the name CRISPR in 2001. The page
  gives about 50% of sequenced bacterial genomes and nearly 90% of archaea. Repeats usually 28-37 bp, spacers 32-38 bp, arrays under 50 units; in S. thermophilus up to 3 new spacers in a week under one phage
  [read: https://en.wikipedia.org/wiki/CRISPR].
- Epigenetic marks in cells: DNA methylation persists through replication; histone marks; discussed as candidate memory stores in the Gershman paper (below) [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC7781593/fullTextXML].

**Does not show.** CRISPR memory is heritable record keeping; it is an immune memory of one kind of event, not a general learner.

### 4.2 Rung B: habituation in Stentor

**Claim.** The trumpet-shaped ciliate Stentor coeruleus contracts when tapped, contracts less after repeated taps, and recovers over hours.

**Evidence.**
- Jennings (1906) reported that repeated disturbance of Stentor produced a sequence of escalating avoidance acts; Reynierse and Walsh (1967) failed to reproduce, but Gershman and colleagues
  say they used a different species [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC7781593/fullTextXML]. The Wikipedia page lists the sequence (ignore or bend toward the source, bend
  away, reverse cilia or contract, and detach only as a last resort) [read: https://en.wikipedia.org/wiki/Stentor_(genus)]. The page does not cover habituation itself.
- A later group (Dexter and colleagues) reportedly revisited the classical experiments with Jennings' species S. roeseli [snippet: search on Tang and Marshall]; I did not open the paper and cannot state its result.
- Tang and Marshall 2018, "Cell learning", Current Biology 28:R1180-R1184, a primer using Stentor coeruleus as a clear case [snippet, same search].
- Method paper: a stepper-motor armature taps a ruler under the dish; the default level is about 0.288 N peak force, one tap a minute; about 100 cells in a 35 mm dish with 4 mL of spring water; contraction
  probability falls over an hour at level 4 (n = 22 to 27) but not at the stronger level 2 (n = 7 to 33); cells must rest at least 2 hours since forgetting takes "2 to 6 hours"; analysis is population-level, and
  dishabituation, sensitisation and per-cell variability are not shown there [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC9876600, which is Rajan and Marshall's JoVE paper and not the Current Biology paper].
- Rajan, Makushok and Marshall, "Single-cell analysis of habituation in Stentor coeruleus", Current Biology 33:241-251 (2023): earlier work reported a graded response; the paper re-examines single cells and argues
  that population averages can mislead. The identity of the mechanosensory channel remains unknown; earlier electrophysiology suggested habituation changes how the channel works, not how many there are
  [snippet: search results on Rajan 2023]. The search summary did not give the paper's own conclusion about single-cell behaviour; I could not read it.
- Later items reported in snippets: a 2024 bioRxiv receptor-inactivation model; a 2026 Current Biology paper saying findings fit that model, and a UCSF release saying Stentor store memories by modifying proteins they
  already have; a reviewed preprint says Rajan and Marshall 2025 replicated a potentiation effect [snippet: same search; note the 2026 items appear forward-dated against my training and I did not open them].

**Disputed.** Whether Jennings' graded hierarchy is real. Whether the Stentor decline is true habituation or sensory fatigue; the stronger tap not habituating over the same hour is one check the method paper shows, and
dishabituation by other stimuli is only cited, not shown there.

**Does not show.** Association, or any memory beyond a few hours.

### 4.3 Rung B and C: Physarum

**Claims and evidence.**
- Maze solving (Nakagaki 2000): the organism withdraws from all but the shortest route between two food sources; a 2010 study with oat flakes for Tokyo and 36 towns gave a network like the rail system
  "with comparable efficiency, fault tolerance, and cost" [read: https://en.wikipedia.org/wiki/Physarum_polycephalum]. The page itself says models are "externally consistent but not internally explanatory", claims rest partly
  on a book and preprints, logic gates built from it did not scale, and complex computation is not currently possible [read: same page].
- Anticipation, Saigusa, Tero, Nakagaki and Kuramoto, PRL 100:018101, 2008 [read, full first part: https://eprints.lib.hokudai.ac.jp/repo/huscap/all/33004/PhysRevLett_100_018101.pdf]:
  - Setup: plasmodium of about 15 mg (range 10-19 mg) in a lane 0.5 x 28 cm at 26 C and 90% humidity; tip position measured every 10 minutes; "dry stimulation" of 23 C and 60% for 10 minutes, applied three times at an
    interval tau of 30 to 90 minutes; speed about 1 cm per hour.
  - Result: speed fell at each real pulse and then fell again, "spontaneously", at the time the next pulse would have come (the "SPS"). At tau = 60 minutes (121 repeats), SPS appeared once in 30%, twice in 20%, three times in 10%,
    and not at all in 40%. Overall frequency about 40-50% at all tested intervals. Tested n: 36 (30 min), 46 (40), 24 (50), 121 (60), 20 (70), 20 (80), 19 (90). In the main group, 43 repeats against 39 controls.
  - After SPS faded, one more pulse (S4) revived it ("SPSD") at 63%, 39%, 40%, 39%, 33% for S4 at 420, 480, 510, 570, 600 minutes; SPSD was seen at tau 60 but not 40 or 80 min. Smaller plasmodia (5-10 mg) were more sensitive; under 5 mg could be damaged.
  - Their model: many chemical phase oscillators of different periods, nudged by the periodic pulses until those near the pulse frequency synchronise; the state persists after the total speed looks flat. They state SPS and SPSD "can therefore be accounted for by these simple dynamics".
  - Their own words say "implied the anticipation", and "hint at the cellular origins of primitive intelligence".
- Habituation, Boisseau, Vogel and Dussutour 2016, Proc R Soc B: cells crossed an agar bridge with quinine (4 mM) or caffeine (1 mM) over five days (n = 140 quinine, 70 caffeine, 200 control); crossing sped up; aversion returned after
  two days without the chemical; cells habituated to quinine still avoided caffeine and vice versa, used to argue against general fatigue or sensory adaptation. A 2019 follow-up (Boussard and colleagues) reported habituation surviving a month of
  dormancy, with sodium retained as a possible substrate [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4855389 and neighbours].

**Disputed.** The anticipation effect appears in only part of the animals (about 40-50%); time windows of "60 yes, 40 and 80 no" for SPSD are narrow; the authors' own paper says controversy over non-human intelligence "requires
evaluation by modern scientific techniques". Wikipedia warns that applications and computing claims are thin. The sources I opened did not contain an independent replication of the anticipation result.

**Does not show.** That the slime mould "remembers" in a stored place: the model says the information is in the phases of a population of oscillators; and the paper's own wording is "implied".

### 4.4 Rung D: Paramecium conditioning and the Gershman reconsideration

**Evidence** [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC7781593/fullTextXML, first two-thirds only]:
- Gelber 1952, experiment 1: paramecia trained with a wire swabbed with bacteria every third trial clung to a clean wire more than untrained ones; experiment 2: wire alone gave no response. Controls: single mating type, small food amounts to
  avoid autogamy, fission counts. Later: no approach to the wire in the dark (1956), retention after spaced but not massed training, 3 hours (1958), up to 12 hours (1962), "reminiscence".
- Critics: Jensen said attachment was thigmotropism induced by bacterial products and that Gelber used different bacterial concentrations, orders of magnitude apart, and distilled water; Gelber said she stirred between trials and
  wire plus food beat food alone. Katz and Deterline (1958): vigorous stirring after the last trial abolished responding. Hennessey and colleagues (1979), with the "truly random control" from Rescorla, eliminated avoidance learning
  to a vibratory signal [as reported in the Gershman paper]. Day and Bentley, and French, tube-escape studies were confounded by tube orientation (Hinkle and Wood, 1994).
- Gershman, Balbi, Gallistel and Gunawardena, eLife 10:e61907 (2021): argue the criticisms can be answered, that stirring is better read as contingency degradation, that the thigmotropism account would predict inhibition, not enhancement,
  and conclude "Gelber's experiments, though not without their limitations, convincingly demonstrated Pavlovian conditioning in Paramecia". They add that critics "seem to have won in the long term" and that critics were sometimes less rigorous
  with results matching their expectations. They add no new experiments; "We still do not understand how Paramecia accomplish this feat"; evolutionary conservation of memory mechanisms is "tantalizing yet untested".
- Proposed storage: intracellular molecules rather than synapses (they cite an estimate of about 13 orders of magnitude cost difference); DNA methylation; Lisman's enzymatic tug-of-war of kinase and phosphatase; histone marks; a CaMKII event timer
  (Thornquist 2020); ciliate homologues of NMDA/glutamate receptors, calmodulin, cAMP, PKA, MAPK, PKC, calcineurin, methyltransferases and histone modifiers, several partial or inferred.
- Hennessey and colleagues 1979: single P. caudatum, vibration as signal paired with AC shock; responses rose before the shock; unpaired controls did not show a lasting increase [snippet: https://researchconnect.buffalo.edu/en/publications/classical-conditioning-in-paramecia/].
  The search summary found no source that this result failed; it found one later paper replicating light-shock association in P. caudatum [snippet: https://obihiro.repo.nii.ac.jp/record/4316/files/JPR_28_22-32.pdf].
  The Gershman summary and the search summary disagree on how Hennessey's work bears on Gelber; I note both. Wikipedia's Paramecium page says learning experiments "have had equivocal results", and a 2006 study of training with 6.5 V to discriminate brightness [read: https://en.wikipedia.org/wiki/Paramecium].

**Disputed.** All of it. The review is an argument from old data, by authors with a stated view, and it says itself that critics "seem to have won".

**Does not show.** A mechanism. A modern replication with a full set of controls. The 4.5-hour-to-days persistence is not in any source I opened beyond Gelber's 3 to 12 hours.

### 4.5 What the memory rungs have in common

[calc, my reading of the above, not a source's claim] In every case with a clear mechanism (methylation, lac feedback, CRISPR spacers, KaiC phosphorylation), the memory is a state of a molecule or a loop: a
modification that persists, a positive-feedback loop that holds, an inserted DNA piece, or a phase relation among oscillators. In the cases without a mechanism (Stentor, Physarum, Paramecium), only the behaviour is known.

---

## 5. Cells acting on each other

### 5.1 Quorum sensing

**Evidence.** Cells release autoinducers; at high density the concentration crosses a threshold and gene expression changes. Gram-negative bacteria use N-acyl homoserine lactones (AHLs) that bind a transcription factor;
Gram-positive use peptides acting via two-component kinases; many make AI-2 via LuxS. In Aliivibrio (Vibrio) fischeri LuxI makes AHL, LuxR turns on luciferase only when AHL is bound; light starts near 10^11 cells/ml in the squid
photophore. Nealson, Platt and Hastings (1970) first saw autoinduction; the term "quorum sensing" was introduced in 1994 by Fuqua, Winans and Greenberg; Bassler's work from 1998 to 2001 showed it is widespread;
in Vibrio autoinducers act through Qrr small RNAs on master regulators. E. coli and Salmonella do not make AHL but can sense it (Salmonella via SdiA). Quorum quenching: lactonases, furanones, inhibitors. S. aureus biofilms
can be up to 1,500 times more resistant to antibiofilm agents [read: https://en.wikipedia.org/wiki/Quorum_sensing].

**Does not show.** "Counting" cells is an inference from concentration, which also depends on volume and flow; I did not open a source arguing this (diffusion sensing) so it is [memory].

### 5.2 Pheromones and signalling between cells

Dictyostelium cAMP waves (section 2.3) are the best-opened case. Myxococcus A-factor is needed for full development; rippling waves last about 5 hours; about 100,000 cells make a fruiting body in about 24 hours, with inner
cells becoming spores [read: https://en.wikipedia.org/wiki/Myxococcus_xanthus]. The page did not mention the C-signal; I recall it as the cell-contact signal [memory].

### 5.3 Predators

- Bdellovibrio: found by Stolp and Petzold (1962); attack-phase cells swim up to about 160 micrometres a second, attach to the prey's outer membrane, cut a small hole, enter the periplasm, seal the hole and round up the
  prey into a "bdelloplast"; the life cycle takes 3 to 4 hours; burst size 3 to 6 from E. coli, up to 90 from long filamentous prey; predator about 0.3-0.5 by 0.5-1.4 micrometres [read: https://en.wikipedia.org/wiki/Bdellovibrio].
- Myxococcus: wolf-packs that concentrate secreted enzymes; they tell living from dead cells and lyse prey, and a chemoattractant (phosphatidylethanolamine) from dying prey calls in more cells; 7 micrometres long, genome about 9.1 Mb; at least 18
  fatty acids versus 3 to 5 in most Proteobacteria [read: https://en.wikipedia.org/wiki/Myxococcus_xanthus]. (Packs, note 50.)
- Dictyostelium amoebae eat bacteria; about one-third of wild collected colonies carried bacteria through the fruiting body, described by Brock and colleagues (Nature 2011) as primitive farming [read: https://en.wikipedia.org/wiki/Dictyostelium_discoideum].

### 5.4 Toxins, antibiotics, phage, and defence

- Antibiotics as warfare, bacteriocins, toxin delivery systems: [memory], no open source in this pass.
- Defence: CRISPR (above); toxin-antitoxin systems are listed among mechanisms for persisters [read: https://en.wikipedia.org/wiki/Bacterial_persistence].
- Antifungal ambruticin from Sorangium can induce sporulation in Myxococcus at soil concentrations [read: https://en.wikipedia.org/wiki/Myxococcus_xanthus]; the page did not describe Myxococcus antibiotic production.

### 5.5 Symbiosis, cross-feeding, and the first engulfment

- Riftia and its bacteria (section 1.4); eukaryote origin by archaeon plus alphaproteobacterium that became the mitochondrion; the host is thought to lie within the Asgard archaea (Promethearchaeota), which carry many eukaryote-type
  protein genes and, per a 2022 cryo-electron tomography study, an actin cytoskeleton; the last eukaryotic common ancestor is reconstructed with a nucleus, flagellum, mitochondria, sex and peroxisomes; Giardia, Trichomonas and
  Pelomyxa lack mitochondria but have reduced remnants (hydrogenosomes, mitosomes), suggesting loss; red algae near 1.2 billion years ago, possible earlier eukaryotes 1.6 to 1.8 billion years ago, the 2.7-billion-year steranes were
  later rebutted as contamination, the oldest valid biomarkers are about 800 million years old [read: https://en.wikipedia.org/wiki/Origin_of_eukaryotes, first part].
- The page, in the part the fetcher read, did not cover whether engulfment came before or after the symbiosis, nor Lane and Martin's energy argument.
- Stanley (PNAS 70:1486-1489, 1973): high diversity at any trophic level depends on cropping; single-celled algae were resource-limited until grazers appeared; the delay in evolving the first heterotroph that eats algae held diversification
  back; once the barrier broke, herbivorous and carnivorous protists arose nearly together, setting off feedback diversification among adjacent levels, and multicellular groups radiated within a few tens of millions of years [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC433525 via the search]. Nature news of 1973 judged it to account for many facts and be purely biological [snippet, same search].

**Disputed.** Whether predators drove the origin of multicellularity or followed it; the timing of the oldest eukaryotes; whether the mitochondrial partner came before or after engulfment ability. The sources I opened cover the dates and the proposal, not the argument over it.

---

## 6. Closing sections

### (a) What a cell needs and how it gets it, plainly

A cell needs four things: a source of energy, a source of building carbon and other elements, a way to keep its inside different from the outside, and a way to copy itself. The energy comes in one of a few ways: the cell burns
food, ferments it, harvests light, or oxidises a mineral such as hydrogen sulfide. In nearly all cases the energy is first turned into a one-way flow of protons across a membrane (a battery, about -170 mV in a mitochondrion), and a rotary enzyme lets the protons
flow back through to charge ATP. ATP is spent and re-made on the order of a thousand times a day in a human, and a small bacterium spends millions per second. Most of the spending in a growing bacterium goes to making proteins
(more than two-thirds of the budget), then to pumping and to moving. Matter comes in as small molecules through the membrane, or as swallowed particles in eukaryotes, or as food digested outside by released enzymes. From
sugars and a few ions the cell builds amino acids, nucleotides and fats. Every molecule has an energy price, and a cell that can get an expensive one cheaply from outside tends to lose the pathway (humans cannot make nine amino acids). Enzymes are throttled
by their own products and by ATP and ADP levels, in a fraction of a second. All the quantities above are from the sources marked; per-organism figures differ by large factors.

### (b) How chemistry alone senses, decides, moves and remembers, mechanism by mechanism

1. **Sensing by binding.** A receptor protein binds the molecule, changes shape, and changes the activity of a partner (an enzyme or a channel). Counting limit: error falls as 1/sqrt(D a c T) (Berg-Purcell); cells approach it by averaging for seconds to a minute [read: Bialek page].
2. **Comparing now with a moment ago.** E. coli: two opposing reactions at different speeds (fast receptor activity change, slow methylation) give a difference signal, and adaptation time stays similar over a thousand-fold or more of background concentration.
3. **Comparing here with there.** Larger cells: a fast local activator and a slower, cell-wide inhibitor (LEGI) give a front and a back; the cytoskeleton follows. Cells respond to about a 2% front-back difference.
4. **Amplifying and thresholding.** Cascades of modifying enzymes and cooperative binding give steep switches, Hill n of 4 to 10 and more; positive feedback gives all-or-none and hysteresis (lac); multiples multiply at most.
5. **Signalling to a motor.** CheY-P to the flagellar switch with n about 10; calcium and voltage to the ciliary beat in Paramecium, a graded all-or-none electrical event; cAMP in Euglena through light.
6. **Several inputs.** Many receptor types converge on one kinase (CheA); two-component systems number about 30 per genome, with little crosstalk in bacteria; hybrid kinases chain steps.
7. **Chance as a feature.** Intrinsic noise (under 9 minutes) and extrinsic noise (about a cell cycle) split a clone into different states; persisters, switching and bet-hedging follow.
8. **Time-keeping.** KaiC phosphorylation cycles (with ATP) hold a rhythm in a tube.
9. **Remembering.** A state in a molecule (methylation, a modified channel or receptor, a phosphorylation balance), a feedback loop that holds a state, an inserted DNA spacer, or a pattern in coupled oscillators. Persistence runs from seconds (methylation) through hours (Stentor 2-6 h; Gelber's claimed 3-12 h) to a month (Physarum dormancy, per a 2019 report) to inheritance (CRISPR).

### (c) The simplest known forms of learning, and how solid each is

| Form | Where | Solidity (my judgment from what I read) |
|---|---|---|
| Adaptation, then comparison over seconds | E. coli chemotaxis | Solid, mechanism known, measured |
| Hysteresis / all-or-none memory of an inducer | E. coli lac | Solid, a molecular loop; a memory of an inducer, not learning |
| Inherited immune memory | CRISPR | Solid, mechanism known, experimentally shown (Barrangou 2007); records events, does not generalise |
| Habituation (decline with repeats, recovery with rest) | Stentor | Reasonably supported by repeated methods papers; stimulus-strength check shown; per-cell and dishabituation evidence only partly opened; mechanism (receptor changes) is a model |
| Habituation with specificity | Physarum | One main study with large n (140, 70, 200); specificity control; follow-up on dormancy only by snippet |
| Anticipating periodic events | Physarum | Real effect but in only about 40-50% of animals; narrow windows; authors' own word "implied"; no independent replication found in what I opened |
| Pavlovian conditioning | Paramecium | Disputed: old claims, strong critics, one 2021 reanalysis arguing for, no mechanism, no modern full-control replication opened |
| Memory by DNA or histone marks as learning storage | Ciliates (proposal) | A hypothesis in the Gershman paper; not shown |

### (d) Open disputes

1. Does any single cell show true associative learning? The Gelber/Gershman case is argued, not settled; Hennessey and the Rescorla-style controls are read both ways.
2. Is Stentor's graded avoidance hierarchy (Jennings) real in the species he used? A re-test exists in a snippet that I did not open.
3. What is the mechanism of Stentor habituation: fewer channels, a changed channel, or an inactivated receptor? (The sources say not fewer channels; the 2024-26 items point to receptor inactivation; unopened.)
4. Physarum: is anticipation a stored time or a dynamic echo of oscillators, and how reproducible is it?
5. Does Berg-Purcell hold as stated; do cells reach it; do eukaryotic gradient sensors need more than receptor occupancy (data-processing inequality result)?
6. Are persisters made by chance or by a response, and is tolerance passive?
7. Are microbial rhodopsins and animal opsins related by descent; did eyespots lead to eyes?
8. Did predation drive the early eukaryotes (Stanley), did symbiosis, or did engulfment follow? Timing of the oldest eukaryotes is itself disputed.
9. How many "decisions" a cell can compute: Physarum logic gates did not scale per the Wikipedia page; the limit for chemical circuits is unknown from these sources.

---

## Could not open

- NCBI Bookshelf (Alberts, Berg/Stryer, Lodish, Cooper): bot check page. Europe PMC book page: HTTP 403.
- eLife site (error page); Europe PMC XML for Rajan 2023 (HTTP 500); the PMC link I tried for Rajan 2023 was a different paper (JoVE).
- Nature page for Bray 1995 (paywall; only abstract snippets); Bray's Wikipedia page lists works without content.
- Berg and Purcell 1977 (only the abstract through a search summary; Bialek and Setayeshgar read instead).
- Boisseau 2016 full text, Boussard 2019, Stanley 1973 full text, Hennessey 1979, Dexter and colleagues on Stentor, Tang and Marshall 2018, Nakajima 2005 itself (Wikipedia on KaiABC read), Elowitz 2002 itself, Akashi and Gojobori per-acid costs.
- Search results with forward-dated 2026 items (Stentor molecular pathways, UCSF release) were not opened.
- Not covered by any open source in this pass: contractile vacuoles, Na/K-ATPase budget, vitamin auxotrophy, phase variation, antibiotics as warfare, cross-feeding, the Black Queen idea, the origin of opsins, Lane and Martin on mitochondria and energy.
