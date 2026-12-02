# 63. Sex, mate choice, life history, ageing, parental care, parasites and symbionts: what the field knows

Research reading for the question: what do evolutionary biology and behavioural ecology know about how
organisms reproduce and with whom, how they split a lifetime between growth, reproduction and survival,
why they age and die, how parents invest in offspring, and how parasites, pathogens and symbionts shape
their hosts. Web only, 2 Dec 2026. This note reports what the sources say. It makes no recommendation and
no design. It does not repeat section 4 of `51-how-genes-build-bodies.md` (sex costs, offspring number
against size, horizontal transfer, epigenetic inheritance) or `58-how-evolution-works-and-is-measured.md`
(population genetics, measurement); where I touch those I add only what they lack.

**Marks.** [read: URL] means I opened the page and its text says this. The fetch tool hands back a
summary written by a small model, not the raw page, so "read" here means "the fetched page, as
summarised, says so". [snippet: URL] means I saw it only in a search-result summary. [memory] means
recalled from my own knowledge, not checked this session. [calc] is my arithmetic. Where a page looked
garbled or contradicted itself, I say so.

**Honest weight of this note.** Almost everything that opened was Wikipedia (secondary). Primary papers
that opened as text: Arendt/Reznick-group guppy paper (via Europe PMC) and the Long and Weissing 2023
care-and-choice model, the Zaman et al. 2014 Avida host-parasite paper, and McDonald et al. 2016 (yeast),
all through the Europe PMC REST text service (the `pmc.ncbi.nlm.nih.gov` pages were blocked by a browser
check; `https://www.ebi.ac.uk/europepmc/webservices/rest/PMC<id>/fullTextXML` worked for three of five
tries). Everything else is secondary or snippet. Anything a reader will stake a design on needs the
primary paper.

**Could not open.** Nature, Science and Royal Society papers behind paywalls (Rice 1996; Morran et al.
2011; Reznick 2004 Nature; Kiers 2003; Misevic et al. 2006 and the Europe PMC route for it returned HTTP
500; the Morran-adjacent PMC3402160 also returned 500); Wikipedia "Emlen-Oring model", "Myxomatosis in
Australia", "Trinidadian guppy", "Parasite manipulation of host behavior", "Teaching in animals",
"Semelparity" synonym pages and "Bet hedging" (404 on the URLs I guessed); Ray's 1991 Tierra paper (only
secondary summaries); the PDF of Reznick 2019 and the arXiv "Surprising Creativity of Digital Evolution"
(both returned as binary the reader could not parse; saved by the tool, not read); Fisher, Muller,
Hamilton, Trivers, Smith and Fretwell, Lack, Williams, Medawar originals. Smith-Fretwell, Lack, Cole,
Hamilton's local-mate-competition formula, the widowbird tail experiment, Emlen and Oring, and the guppy
numbers the brief asked for are therefore [memory] or absent. I could not find the guppy age-at-maturity
differences the brief mentioned and say so below rather than invent them.

---

## Question 1. Sex: costs, benefits, two sexes, sex ratio, determination, hermaphrodites, parthenogens

### 1.1 The costs

- **Claim.** A sexual female pays a "two-fold cost" against an asexual mutant female, if males contribute
  only genes. In a population of 100 split 50:50, only the 50 females bear young: 50 offspring per
  generation against 100 for an all-asexual population of the same size. Maynard Smith described it
  mathematically. [read: https://en.wikipedia.org/wiki/Evolution_of_sexual_reproduction]
- **Where it does not apply.** The page notes the figure assumes males give only genes; species with equal
  gametes (isogamy) avoid this particular cost. [read: same page] Species with male parental care also
  reduce it (see Question 5) [memory].
- **Other costs** (finding a mate, breaking up good gene combinations, disease transmission in mating) are
  standard but the page I opened gave no numbers for them. They were covered in note 51 section 4.1; I do
  not repeat them.
- **What it does not show.** The cost is a bookkeeping argument about one asexual mutant arising in a sexual
  population. It says nothing by itself about whether sex is worth it.

### 1.2 The measured benefits, and how well each stands

The page-level summary of the field is that there are several families of explanation and none is accepted
as the single answer. [read: https://en.wikipedia.org/wiki/Evolution_of_sexual_reproduction] Taken one at a
time:

**(i) Muller's ratchet (mutation accumulation in the absence of recombination).**
- Claim: in an asexual population genomes are inherited as indivisible blocks, so once the least-mutated
  class carries a new deleterious mutation it is unlikely to come back; load accumulates. Recombination can
  rebuild a less-loaded genome from parts of two parents. The ratchet turns faster in smaller populations
  (more drift), setting a limit on asexual genome size, and small populations can enter "mutational
  meltdown". [read: https://en.wikipedia.org/wiki/Muller%27s_ratchet]
- Evidence: the page says laboratory experiments confirmed the ratchet, and extinction under strong drift,
  without recombination in RNA viruses (Chao 1990), a DNA microbe (Andersson and Hughes 1996) and yeast
  mutational meltdown (Zeyl et al. 2001). [read: same page] The details the brief asked for (phi6 bacteriophage,
  Salmonella) did not appear in the page; I recall Chao's phage was phi6 and Muller's ratchet in Salmonella
  was Andersson and Hughes [memory].
- Natural cases: mitochondrial and chloroplast genomes do not recombine and would suffer the ratchet if they
  were not so small; non-recombining Y regions should too, except for multi-copy sequences with internal
  gene conversion. The page warns that fast evolution of non-recombining sequences is not conclusively the
  ratchet (loss of template repair is an alternative). [read: same page]
- Counter-cases: bdelloid rotifers appear asexual for about 40 million years but carry foreign genes from
  horizontal transfer; the all-female fish Poecilia formosa has persisted about 500,000 generations,
  attributed to its hybrid origin (heterozygosity, introgression). [read: same page]
- Does not show: that the ratchet is the main or the only reason sex evolved. The page says so itself.

**(ii) Fisher-Muller and Hill-Robertson (sex lets separate beneficial mutations be combined, and removes
interference between linked selected sites).**
- Claim: if beneficial mutation A arises in one lineage and B in another, an asexual population must wait for B
  to arise inside an A lineage; with recombination AB can be assembled directly. Hill and Robertson (1966)
  gave the finite-population version (linked selected sites slow each other, "interference"); Felsenstein
  (1974) showed the two are mathematically the same model as Fisher (1930) and Muller (1932). The effect is
  often confused with clonal interference, which is competition between separate lineages.
  [read: https://en.wikipedia.org/wiki/Hill%E2%80%93Robertson_effect]
- Evidence on that page is theoretical; it names recent work finding a correlation between recombination
  rate and fixation of the preferred haplotype in graph-structured populations (Whigham and Spencer 2021)
  and immediate fitness consequences (Crouch 2017). [read: same page] Note the page flagged one wrong
  reference (Muller 1932 pointed to an unrelated paper).
- Experimental support, from the lab:
  - Chlamydomonas reinhardtii (Colegrave 2002, Nature 420: 664): facultatively sexual alga; sexual
    populations adapted faster to new growth media, the effect being marked in large populations and weak in
    small ones; the paper's reading is that sex lifts the "speed limit" set by clonal interference in large
    populations. [snippet: https://ideas.repec.org/a/nat/nature/v420y2002i6916d10.1038_nature01191.html]
  - Yeast (Goddard, Godfray and Burt 2005, Nature 434: 636): strains engineered to differ only in capacity
    for sex; sex raised the rate of adaptation to a new harsh environment and had no measurable effect in a
    benign one. A 2012 follow-up (Gray and Goddard) reports the advantage vanishes without directional
    selection. [snippet: https://ideas.repec.org/a/nat/nature/v434y2005i7033d10.1038_nature03405.html]
  - Yeast at sequence level (McDonald, Rice and Desai 2016, Nature 531: 233). Design: six sexual populations
    (each an a-type and an alpha-type haploid lineage) against 12 asexual lines, about 10 generations per
    day, effective size about 10^5, a sexual cycle every 90 generations, about 1,000 generations in all
    (11 cycles), 17 C. Sexual populations adapted faster (clone fitness P < 0.001). Of mutations that rose to
    fixation: asexual 143 of 183 segregating (78%), sexual 27 of 167 (16%). By class: nonsynonymous 79%
    against 22%; synonymous 74% against 0 of 22; intergenic 78% against 11%. In asexual lines mutations of all
    classes fixed at similar rates (hitchhiking: neutral and even harmful mutations rode along with a
    beneficial one), and some significantly deleterious mutations fixed; none fixed in sexual lines.
    One MET2 mutation was deleterious in the ancestor and beneficial in an evolved background (sign
    epistasis). [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4855304/fullTextXML]
    Limits stated there: SNPs and small indels only, mutations below about 10% frequency unresolved at 40x
    coverage, only four sexual and four asexual populations sequenced, haploid yeast (a commentator notes most
    sexual species are diploid).
- What it does not show: that this is why sex arose, or why it is kept in a natural population with
  outcrossing as rare as in wild yeast (next).

**(iii) Red Queen (parasites keep favouring rare genotypes).**
- Snails (Potamopyrgus antipodarum, New Zealand; Lively, Dybdahl, Jokela et al.): in mixed sexual-asexual
  populations, common clones became more susceptible to the sterilising trematode Microphallus and some
  declined or vanished while sexual snails stayed steadier. [read: https://en.wikipedia.org/wiki/Red_Queen_hypothesis]
  Further, snails are more susceptible to their local parasite than a foreign one; the frequency of sexual
  forms correlates positively with Microphallus prevalence among lakes and among sites within one lake;
  a stream survey found the male-frequency/infection relationship geographically widespread.
  [snippet: https://pubmed.ncbi.nlm.nih.gov/19441961/ and the search at
  https://pmc.ncbi.nlm.nih.gov/articles/PMC5014691] One re-analysis argues parasites plus mutation
  accumulation in clones together, not parasites alone, may maintain sex. [snippet: same search]
- Worms (Morran, Schmidt, Gelarden, Parrish, Lively 2011, Science 333: 216): C. elegans with the bacterium
  Serratia marcescens; more than 70 evolution experiments in the page's account; obligately selfing
  populations were rapidly driven to extinction by the coevolving pathogen while outcrossing ones persisted;
  in mixed-mating populations coevolution selected for significantly more outcrossing. Caveat the page
  gives: in nature C. elegans selfs and outcrosses at roughly 1%. [read:
  https://en.wikipedia.org/wiki/Red_Queen_hypothesis] I did not get the paper's own outcrossing percentages
  (Dryad data set doi:10.5061/dryad.c0q0h holds them) [snippet: search for Morran 2011].
- Against: a parthenogenetic gecko study (1995) found more mites on the sexual than the asexual geckos, the
  opposite of the prediction; a plant review found no genetic study fitting the assumptions; Otto and
  Nuismer (2004) found species interactions typically select against sex; the page also argues wild yeast
  (outcrossing about once per 50,000 divisions in a genomic estimate, mating often between close relatives)
  fits sex for DNA repair better than sex for variation. [read: same page]
- Does not show: that the snail pattern is caused by parasites rather than by clone age, ploidy or habitat;
  that 1% outcrossing worms are maintained by this force in the field.

**(iv) Kondrashov's deterministic mutation hypothesis.** Needs deleterious mutation rate above 1 per genome
per generation and synergistic epistasis. Reported rates on the page: 0.0027 (S. cerevisiae), 0.0030
(Neurospora crassa), 0.036 (C. elegans per sexual generation). Criticised for needing high rates and strong
epistasis with little evidence of the latter. [read: https://en.wikipedia.org/wiki/Evolution_of_sexual_reproduction]
Ilan Eshel's speed-of-evolution account is called not widely accepted there.

**(v) DNA repair.** Recombinational repair is the alternative the yeast outcrossing estimate favours (above).

### 1.3 Anisogamy and why there are two sexes

- Claim: Parker, Baker and Smith (1972) modelled an isogamous ancestor with external fertilisation, a
  trade-off between gamete number and size under a fixed resource budget, and zygote survival rising with
  zygote size; selection on individuals is disruptive and splits gametes into a small, many-numbered type
  (sperm) and a large, few type (eggs). [read: https://en.wikipedia.org/wiki/Anisogamy] Earlier models
  (Kalmus 1932) used population-level selection, now regarded as problematic.
- Evidence: some comparative support; it cannot separate gamete competition from gamete limitation because
  their predictions are alike; some study taxa may not fit the assumptions; no fossil record. [read: same]
- Disputed: gamete limitation alone can drive divergence; competition and limitation lie on a continuum;
  Yasui (2022) "inflated isogamy" says one sex cheats by shrinking its gametes. [read: same]
- Does not show: that disruptive selection is the historical route; nothing about the link to
  multicellularity.

### 1.4 Sex ratio

- Fisher's principle: each sex supplies half the genes of future generations, so total reproductive value
  of males equals females'; a sex that is cheaper to make is overproduced until parental spending is equal.
  With equal costs this is 1:1, an evolutionarily stable strategy (Hamilton 1967 version; Maynard Smith and
  Price 1973). Non-1:1 ("extraordinary") ratios arise when assumptions break, e.g. sex change and
  environmental sex determination (Charnov and Bull 1989). [read: https://en.wikipedia.org/wiki/Fisher%27s_principle]
- Local mate competition (Hamilton 1967): the page I opened says the classical prediction is that the sex
  ratio becomes less female-biased as more foundress mothers contribute to a patch (sons compete with a wider
  pool of males), and that Sclerodermus wasps keep extreme female bias even in large groups, possibly because
  dominant foundresses suppress subordinates' sons (Lehtonen et al. 2023). It gave no formula or fig-wasp
  numbers. [read: https://en.wikipedia.org/wiki/Local_mate_competition] From memory: with n unrelated
  foundresses the predicted proportion of sons is about (n-1)/(2n) for outbred diploids, so one foundress
  gives a very female-biased brood and large n tends to 1/2; Herre's fig wasps and Nasonia fit
  qualitatively [memory].
- Haplodiploid social insects: sisters share r = 0.75, mothers 0.5, brothers 0.25; workers favour 3:1
  female-to-male, queens 1:1; the page says workers are expected to win but Bombus terrestris queens can
  enforce 1:1. [read: https://en.wikipedia.org/wiki/Parent%E2%80%93offspring_conflict]
- Does not show: any single mechanism for how parents "count" the ratio.

### 1.5 Sex determination and its turnover

- Systems: XY (humans, most mammals, Drosophila; mammalian male development triggered by SRY); ZW (birds,
  some reptiles and insects); haplodiploidy (ants, bees, wasps: unfertilised eggs become haploid males);
  temperature-dependent (alligators, some turtles, tuatara; no known birds). [read:
  https://en.wikipedia.org/wiki/Sex-determination_system]
- Census (Tree of Sex database, as of 2023, as the page tabulates): vertebrates XY 722, XO 15, ZW 480, ZO 3,
  other 254; insects XY 4,415, XO 1,857, ZW 37, ZO 25, other 156; angiosperms XY 23, ZW 1, other 19.
  [read: same page]
- Turnover: sex chromosomes can vanish or autosomes can take over. The page lists Japanese wrinkled frogs
  with XY and ZW populations (hypothesised two XY-to-ZW transitions); three European tree frog species with
  homomorphic sex chromosomes held for at least 5.4 million years (the "fountain of youth" idea that
  sex-reversed individuals keep recombination); platyfish and sharptooth catfish with both systems in one
  population; medaka with a Y that still exchanges genes with the X; Chinook salmon XY females producing YY
  sons; XO evolving from XY in about 2 million years; Y degeneration in about 5 strata in humans. Turnover is
  unlikely when the Y is degenerate and dosage-compensated (humans). [read: same page] The page marks the origin
  of temperature-dependent determination and the frog transition mechanism as open.
- Does not show: why turnover is fast in some clades and absent in others (mammals, birds); the page lists no
  settled cause.

### 1.6 Hermaphroditism and parthenogenesis

- Hermaphroditism: the page I fetched on sex determination did not cover it; a note on sex allocation
  (Charnov) is [memory] only: hermaphrodites split resources between male and female function, and the
  male-gain-curve shape predicts when separate sexes or sequential sex change pay. I did not read a source.
- Parthenogenesis distribution: about 10% of fern species and about 1% of flowering plants; more than 80
  all-female reptile, amphibian and fish species, mostly lizards; among 765 haplodiploid arthropod cases
  frequencies run 0 to 38% by genus. Types: apomixis (mitosis, clones) and automixis (meiosis then restored
  diploidy; central fusion keeps heterozygosity, terminal fusion yields near-homozygotes); some authors count
  automixis as sexual, so the line is disputed. Whiptail Aspidoscelis neomexicanus is a polyploid hybrid of two
  sexual species; Komodo dragons are facultative parthenogens; aphids switch between parthenogenesis and a
  sexual generation; gynogenetic Ambystoma salamanders persisted over a million years. "Dead end" claims are
  countered by Lynch and Gabriel (1983): parthenogens may reach a variation equilibrium within a few hundred
  generations. Invasive parthenogens need no mates and can spread potentially twice as fast. [read:
  https://en.wikipedia.org/wiki/Parthenogenesis]
- Does not show: that parthenogens are always doomed, nor that those that last are not special cases (hybrid
  origin, horizontal transfer).

---

## Question 2. Sexual selection and mating systems

### 2.1 Darwin to Bateman to Trivers

- Bateman (1948), Drosophila melanogaster: six series with 215 males and 215 females in total, three to five
  flies per sex per trial, three to four days, flies one to six days old; mating inferred from offspring
  carrying markers from both parents, not counted; male success rose with mates to about three then fell in
  sets one to four, rose steadily in sets five and six while female success plateaued after one mate.
  [read: https://en.wikipedia.org/wiki/Bateman%27s_principle]
- Critics: Snyder and Gowaty (2007) found sampling bias, arithmetic errors and selective presentation;
  Gowaty, Kim and Anderson (2012-13) repeated it closely and reported offspring from some strain combinations
  did not reach adulthood, so unmated counts were inflated, and found no evidence of sexual selection;
  Tang-Martinez (2012) wants it treated as an unproven hypothesis. Defenders: a meta-analysis (Janicke et al.
  2016) found stronger male sexual selection across animals; Collet et al. (2014) found failed matings
  omitted can overstate Bateman gradients; chance and time available for mating are alternative explanations
  (Sutherland; Hubbell and Johnson; Gowaty and Hubbell 2005). [read: same page]
- Trivers (1972): parental investment is investment in an offspring that raises its survival at the cost of the
  parent's ability to invest in others; the sex that invests more is choosier, the other competes. Males
  invest more in pipefish, Mormon crickets, poison-arrow frogs, and in these males are the choosier sex (the
  page cites a figure that chosen females had about 60% more eggs than rejected, but marks the claim as needing
  a citation); crested auklets share care and both sexes are ornamented. Kokko and Jennions argue the
  past-investment premise commits the sunk-cost fallacy and that more investment does not automatically
  predict more competition. [read: https://en.wikipedia.org/wiki/Parental_investment]
- Does not show: that sex roles are fixed by gamete size. Long and Weissing (below, 5.3) found in a model that
  parental roles can precede and then cause mating-trait differences.

### 2.2 Female-choice models

- Fisherian runaway: preference and trait become genetically linked and drive each other until counter-
  selection or physical limits check it; Lande and O'Donald gave conditions. [read:
  https://en.wikipedia.org/wiki/Sexual_selection]
- Good genes / handicap: Zahavi (1975): costly traits are reliable because only high-quality males can pay;
  Grafen (1990) gave the game-theoretic version (a signal is reliable if its marginal cost is lower for
  higher-quality signallers), described as a rediscovery of Spence's 1973 job-market model. Critics: Maynard
  Smith early; Getty says Grafen's proof needs additive costs and benefits; cheap-talk models give honest
  signals without costs; Penn and Szamado (2019) said there was still no empirical evidence for selection
  favouring wasteful traits; a review found weak support for the immunocompetence handicap; Hamilton and Zuk's
  parasite-resistance idea is the "bright male" hypothesis. [read: https://en.wikipedia.org/wiki/Handicap_principle]
- Evidence on sexual-selection page: Petrie (1994) found peacock success depended on train size and colour and
  offspring of elaborate males grew and survived better; a ten-year flour beetle experiment found sexual
  selection protected an inbred population from extinction; the page gave no widowbird tail numbers (Andersson's
  tail-lengthening experiment is [memory]). [read: https://en.wikipedia.org/wiki/Sexual_selection]
- Sensory bias: the pages I opened did not cover it [memory only].
- Does not show: which of runaway, good genes or direct benefits dominates in a given species; the handicap
  principle is described as unconfirmed.

### 2.3 Male competition, sperm competition

- Mechanisms: mate guarding, copulatory plugs, toxic seminal fluid proteins in Drosophila that reduce female
  remating, sperm partitioning, prolonged copulation; offensive removal (black-winged damselfly penis scrubbing
  reported to remove 90 to 100% of rival sperm; dunnock females pecking out sperm by the male); cooperative sperm
  "trains" in wood mice. Testis size follows mating system: gorilla (mostly monogamous) below human below
  bonobo; chimpanzee large. Disputed: "killer sperm" (1996) mostly not confirmed; sperm hook morphology links
  mixed; the Drosophila seminal fluid claim of killing rival sperm was contested (it protects other males'
  sperm). [read: https://en.wikipedia.org/wiki/Sperm_competition]
- Emlen and Oring (1977): the page 404'd. From memory, mating systems follow from how defensible resources or
  mates are, which sets the potential for polygamy, with the operational sex ratio as the proximate driver
  [memory].

### 2.4 Sexual conflict

- Claim: a male trait that raises his success but harms the female selects for female resistance, which
  selects for stronger male traits (perpetual antagonistic cycle; chase-away selection). Water-strider cases:
  Aquarius najas copulation reported lasting a total of 3 months; Gerris lateralis 4 to 7 minutes; females slow
  about 20% when carrying a male. [read: https://en.wikipedia.org/wiki/Sexual_conflict] Some researchers treat
  conflict as a subset of sexual selection, others as distinct.
- Rice (1996, Nature 381: 232): females were prevented from responding to selection (a male-limited genome),
  so evolution occurred in males only; "supermales" remated females more often when rivals were present, and
  their female partners died sooner across generations, attributed to toxic seminal fluid. The press release
  says about 30 generations. Rice argued antagonistic coevolution may drive speciation. The method (hemiclonal
  analysis) is from this paper. [snippet: https://news.ucsc.edu/1996/05/females-and-males-may-continually-coevolve-in-an-antagonistic-dance-according-to-study-on-fruit-flies/;
  the Rice page itself did not open] Holland and Rice (1999) later showed removing sexual selection reverses
  the antagonism and removes a reproductive load. [snippet: same search]
- Does not show: how general it is outside Drosophila; the page for the generation count must be confirmed from
  the paper.

### 2.5 Speciation, extinction, assortative mating

- Sexual selection can drive divergence (genitalia, cichlid colour); preference tends to produce assortative
  mating; the Irish elk is no longer thought a clear example of extinction by sexual-selection excess. [read:
  https://en.wikipedia.org/wiki/Sexual_selection] Extinction: across 1,030 bird species neither
  dimorphism nor dichromatism predicted extinction risk, but threatened species had larger testes
  (post-mating selection) (Morrow and Pitcher); a Lake Victoria cichlid model shows speciation or extinction
  depending on sexual selection strength (van Doorn et al.); a review concluded effects can be promoting or
  inhibitory. [snippet: search for Kokko and Brooks / Maan and Seehausen; page PMC1689370 was in the list, not
  opened]
- Does not show: a general rule linking sexual selection to speciation rate or extinction.

---

## Question 3. Life history

### 3.1 Trade-offs with evidence

- Reproduction against survival: a 2009 burying beetle study found beetles spending most on current
  reproduction lived shortest with fewest breeding events; older beetles bred bigger broods (terminal
  investment); collared flycatchers with larger broods had less ornament (Gustafsson et al. 1995); higher
  predation risk often means less investment in breeding. [read: https://en.wikipedia.org/wiki/Life_history_theory]
  The page gave no numbers for offspring size against number or growth against longevity.
- Offspring size against number (Smith and Fretwell 1974): a model giving an optimum offspring size set by the
  fitness-against-investment curve; brood size (Lack 1947) set by the number the parents can raise. Not on any
  page I opened [memory]; note 51 section 4.2 covers the simple form.
- Cole's paradox: a switch from annual to perennial adds to growth rate by the same amount as adding one
  individual to the average litter (Cole 1954: iteroparous 3 per year against semelparous 4); Charnov and
  Schaffer (1973) resolved it with realistic juvenile and adult mortality (cost of semelparity becomes plausible),
  Young (1981) generalised. Demographic (higher adult mortality) models have strongest support; bet-hedging
  models lack empirical support; in anadromous salmonids the costly migration may favour semelparity. [read:
  https://en.wikipedia.org/wiki/Semelparity_and_iteroparity]
- Range of lives the page lists: Pacific salmon (thousands of eggs, then die); Lobelia telekii (decades growing,
  one flowering); periodical cicadas (17 years as larvae); sparrows (several chicks a year, live a few years);
  wandering albatross (first breeds about age 10, breeds every other year, 40-year lifespan). [read:
  https://en.wikipedia.org/wiki/Life_history_theory]
- Rose and Charlesworth fly experiments: unstable environments favoured shorter lifespan and higher fecundity.
  [read: same page]

### 3.2 Guppies (Reznick, Endler, Arendt)

- Transplant: guppies moved from high-predation to low-predation sites in Trinidad evolved parts of the
  low-predation life history in as few as 4 years; a slower-paced life history evolved in under 10 years
  (about 20 generations); Aripo transplant assayed at 11 years; El Cedro at 4, 7 and 13 years; different traits
  evolve at different rates; growth rate fell after 13 years but only on high food. [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/pmid/15705560 as reported in the search summary]
- **Gap.** The brief asked for the age-at-maturity numbers; neither the guppy page (404) nor the PDF (binary)
  gave them. My memory is that high-predation guppies mature earlier and at smaller size and produce more,
  smaller young per litter, which is the direction, but I cannot give figures [memory].
- Design of the senescence paper that opened: second-generation lab-born fish from high- and low-predation
  sites in two drainages (Yarra and Oropuche), 30 sibships per locality, sisters on high or low food, 240 fish
  of which 226 analysed; high-predation fish matured earlier; median post-reproductive lifespan 6.4% of total
  lifespan (mean 13.6%, range 0 to 76%). [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC1318473/fullTextXML]

### 3.3 r and K, the fast-slow axis

- Definitions: r is the maximal growth rate in the logistic dN/dt = rN(1 - N/K); K the carrying capacity;
  r-selection many offspring, early maturity, unstable environments; K-selection fewer, competitive, long-lived,
  heavy care. Criticised by Stearns (1977), Parry (1981), Templeton and Johnson (1982: K-selected Drosophila
  mercatorum produced more r-type traits); Reznick et al. (2002) argued the density-dependence focus was
  replaced by age-specific mortality with age-structured models (Leslie matrix; variable density lottery);
  Stearns (1992): BIOSIS citations fell from an average 42 per year (1977-82) to 16 per year (1984-89); fast-slow
  recasts it as a continuum of discount rates; trees and sea turtles mix traits. [read:
  https://en.wikipedia.org/wiki/R/K_selection_theory]

### 3.4 Bet-hedging, dormancy, dispersal, metamorphosis

- The bet-hedging page 404'd. Cohen (1966) seed dormancy and the geometric-mean-fitness argument, bacterial
  persisters, dispersal as a life-history trait and complex life cycles are [memory]; I read no source on them
  this session. The semelparity page says bet-hedging explanations for semelparity lack empirical support (above).

---

## Question 4. Ageing and death

### 4.1 The three theories

- Medawar (1952): the force of selection falls with age because few wild animals survive long; late-acting
  harmful mutations accumulate (mutation accumulation). [read: https://en.wikipedia.org/wiki/Evolution_of_ageing]
- Williams (1957): antagonistic pleiotropy, genes good early and bad late are selected. The page says it is
  accepted largely by default, not well verified; Rose's long-lived Drosophila laid more eggs, contrary to a
  trade-off, which Rose suggests may be an artefact. [read: same page]
- Kirkwood (1977): disposable soma, finite resources split among metabolism, reproduction and repair.
  Evidence on the page: growth signalling (IGF-1 suppresses FOXO), small dog breeds live longer than large,
  Laron syndrome, early-breeding red squirrels shorter lived, a fly mutation impairing eggs removing the
  lifespan difference between early and late lines; naked mole-rat repair. Against: caloric restriction extends
  life without clearly raising fitness; reproductive naked mole-rats live longer than non-reproductive ones;
  no cellular mechanism linking reproduction and ageing; women outlive men; many studies use females for
  reproduction and males for growth. [read: https://en.wikipedia.org/wiki/Disposable_soma_theory_of_aging]
- Does not show: that any one of the three is the cause in a particular species; they are not exclusive.

### 4.2 Extrinsic mortality and lifespan

- Austad (1993, J. Zool. 229: 695): Virginia opossums on Sapelo Island (a population with a 4,000 to 5,000-year
  history of reduced predation per the abstract, but 9,000 years in a 1990 news article) against a mainland
  control; island females in their second reproductive year did not show the drop in pouch-young growth rate
  seen on the mainland; island animals aged more slowly by tail-tendon collagen. Summaries disagree on litter
  size (smaller vs larger at age two), so use the paper. [snippet:
  https://academic.oup.com/evolut/article/47/3/877/6869851 list; the abstract text is in the search
  summary]
- Reznick et al. (2004, Nature 431: 1095): guppy populations differing in predation did not differ in onset of
  senescence in mortality or reproduction but did in swimming performance: a "mosaic". [snippet:
  https://www.nature.com/articles/nature02936] The paper that opened (Reznick-group, PLoS Biol 2005) found
  high-predation fish had lower mortality and longer median lifespan, "contrary to expectation", longer
  reproductive lifespan but no difference in post-reproductive lifespan, clear reproductive senescence and
  extended post-reproductive lifespans (60% of females beyond the 90th percentile of their interbrood interval;
  predation effect P = 0.71; the full model P = 0.10). [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC1318473/fullTextXML]
- Does not show: that extrinsic mortality does not matter; lab conditions, food and density can reverse which
  mortality is "extrinsic".

### 4.3 Negligible senescence

The page lists: rougheye rockfish 205 years (otolith rings), Aldabra tortoise 255, lobsters 100+ ("presumed"),
Hydra and planarians "biologically immortal", naked mole-rat with no rise of mortality with age (Ruby et al.
2018) but possibly a time-stretching artefact, Greenland shark 400 (estimate), ocean quahog 507 years;
turtles once thought non-senescent show decreasing fitness with age in field data (Warner et al. 2016); "no
mortality increase" may just mean the species outlives the study. [read: https://en.wikipedia.org/wiki/Negligible_senescence]

### 4.4 Scaling of lifespan with size and metabolic rate

- Speakman (2005): the rate-of-living view lost favour; birds and bats live longer than non-flying homeotherms of
  similar size despite high metabolic rates; after correcting for mass and phylogeny, basal metabolic rate does
  not correlate with longevity in eutherians or birds, with a power caveat for birds. [snippet:
  https://en.wikipedia.org/wiki/Rate-of-living_theory and search results] Kirkwood's page adds that larger
  dog breeds die younger though large species usually live longer; the life-history page says critics note
  larger species often live longer. [read: both pages above]

### 4.5 Programmed death

- Weismann (1889) said ageing makes room; Skulachev, Goldsmith, Yang (altruistic ageing modelled under low
  migration) and Lenart and Vasku (2016) argue for adaptive ageing; the page says the debate is open but
  non-programmed views are the mainstream default. [read: https://en.wikipedia.org/wiki/Evolution_of_ageing]
- The strong case is semelparity: Antechinus males die after one mating season; unmated captives survive 2 to 3
  years; mated males show fur loss, testicular degeneration, high free corticosteroids, ulcers and abscesses;
  the northern quoll dies without the same endocrine changes, so no single mechanism. [read:
  https://en.wikipedia.org/wiki/Semelparity_and_iteroparity] Octopus and squid are named as semelparous without
  detail.
- Does not show: that death after reproduction is programmed rather than the endpoint of a trade-off.

---

## Question 5. Parental care, family conflict, brood parasitism, helpers, maternal effects, teaching

### 5.1 Forms and costs of care

- Care can be biparental, maternal or paternal. Costs: injury, lost mating, longer inter-litter gaps; male king
  penguins fast and may abandon eggs; mouthbrooding cichlid mothers starve while caring. [read:
  https://en.wikipedia.org/wiki/Parental_investment] Which sex cares is not predicted by gamete size alone
  (Question 2).

### 5.2 Parent-offspring conflict and siblings

- Trivers (1974): parents are equally related to all offspring and should equalise investment; offspring
  value themselves at r = 1 and siblings at r <= 1/2, so they seek more than the parent intends; Hamilton's rule
  limits the demand. Evidence: weaning conflict in baboons (early-rejected infants spend less time in contact)
  and macaques, egg-feeding frogs, siblicide in birds (blue-footed boobies lay heavier second eggs and build
  steeper nests), cannibal tadpoles of Zimmerman's poison frog seeking transport. Haig (1993): fetal genes
  extract more than the mother's optimum; placental hormones reduce maternal insulin sensitivity. About 30% of
  human conceptions do not reach full term. [read: https://en.wikipedia.org/wiki/Parent%E2%80%93offspring_conflict]
  The plant siblicide claim is flagged unsupported there.
- Does not show: that each conflict case is adaptive conflict rather than parental failure; the page lists
  alternatives in plants.

### 5.3 Care and mate choice in a simulation (Long and Weissing 2023)

- Model details are in 7.5 below.

### 5.4 Brood parasitism

- Egg mimicry is "a nearly universal adaptation" in specialist avian brood parasites; cuckoo egg shells are
  thicker (ratios 1.02:0.87 and 1.04:0.81 for parasites of great reed warblers); hosts avoid by nest site,
  early incubation, defence, or eject eggs by recognition of pattern or number. Cost of ejection to hosts:
  in a cowbird and prothonotary warbler study 56% of egg-ejecting nests were predated against 6% for non-
  ejecting, 85% of rebuilt nests destroyed, hosts that ejected raised 60% fewer young (the "mafia" idea; an
  alternative is that destruction prompts rebuilding). [read: https://en.wikipedia.org/wiki/Brood_parasitism]
- Lag against equilibrium: most hosts show intermediate rejection rates, read as evolutionary lag; Davies
  (1999) argued for a mixture; one follow-up reported rejection of non-mimetic model eggs falling from about 75%
  of nests in 1985-86 to 25% in 1997. [snippet:
  https://www.internationalornithology.org/PROCEEDINGS_Durban/Plenary/Plenary08/Plenary08.htm and search] The
  Davies and Brooke 1989 pages did not open; the search gives only the direction (reed warbler, meadow pipit,
  pied wagtail discriminated against unlike model eggs; dunnock, which is not mimicked, did not).
- Does not show: how female cuckoos choose hosts; the page says the mechanism is unclear and the number of origins
  of the habit controversial.

### 5.5 Cooperative breeding

- About 8% of bird species breed cooperatively; under 1% of mammals, with fourteen evolutionary transitions.
  Explanations: ecological constraints and uncertain environments (older overcrowding view largely replaced);
  benefits of staying (inheritance of territory, huddling); kin selection (chestnut-crowned babblers,
  Neolamprologus pulcher), group augmentation, reciprocity. Meerkat helping does not track relatedness of the
  litter; cause versus consequence of low adult mortality and small clutches is unresolved; Hrdy's human claim
  flagged contested. [read: https://en.wikipedia.org/wiki/Cooperative_breeding] No helper-benefit numbers on
  the page.

### 5.6 Maternal effects and non-genetic inheritance

- Examples: red squirrel mothers at high density produce faster-growing young that survive winter better
  (Dantzer et al. 2013); the seed beetle Stator limbatus egg size plastic by host plant (Fox et al. 1997);
  insect cues to dormancy or winged young; urchin larvae phenotypes by maternal and larval nutrition. Adaptive
  maternal effects need heterogeneous environments, a mother who can predict the offspring's and a phenotype
  shift that raises fitness; mechanisms often unknown; human epigenetic work mostly rodent and epidemiology
  and the Dutch famine data did not link methylation to birth weight. [read:
  https://en.wikipedia.org/wiki/Maternal_effect] The page had no Daphnia or snowshoe-hare numbers and one
  citation may be mismatched.

### 5.7 Teaching

- The page did not open. Caro and Hauser (1992) criterion (cost to teacher, learner learns faster) and the
  Temnothorax tandem-running ant and meerkat cases are [memory].

---

## Question 6. Parasites, pathogens and symbionts

### 6.1 Virulence

- The trade-off hypothesis: the older view that pathogens should evolve toward harmlessness is not general;
  virulence balances costs and benefits, e.g. malaria in rodents and chickens shows transmission against host
  mortality trade-off; Ewald links waterborne and vector-borne transmission to higher virulence; the "short-
  sighted evolution" idea (within-host reproduction raises harm); coincidental virulence (tetanus). The page says
  there is little direct evidence virulence declines over time and no general law. [read:
  https://en.wikipedia.org/wiki/Evolution_of_virulence]
- Myxoma virus in Australia: released 1950, one strain of the South American Sylvilagus virus; grade I virus
  case fatality about 100% with mean survival 13 days or less; grade III viruses with fatality 70 to 90% in
  unselected laboratory rabbits came to predominate; between 1951 and 1980 most isolates were grade III
  (fatality 60 to 95%, survival 17 to 28 days); rabbit resistance rose rapidly, plateaued about ten years, then
  rose again with introduced European rabbit fleas as vectors; a Brecon strain killed all but one of 96
  laboratory rabbits (99%). [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC5584459 and the other results
  returned by the myxoma search] The 99.8% figure and a clean "1950s resistance" figure from the brief did not
  appear; I did not open any of those papers.
- What it shows: intermediate virulence arose together with resistance in the rabbit. What it does not show:
  that pathogens generally settle at an optimum; the data are one virus, one host.

### 6.2 Resistance, MHC and mate choice

- MHC: balancing selection (frequency-dependent, heterozygote advantage); human class I and II allele counts in
  the IMGT database: 19,031 and 7,183 (about 6,000 HLA-A, 7,200 HLA-B, 5,800 HLA-C); the page's transplant
  section quotes much lower figures. Mate choice: male mice choosing females of a different MHC (Yamazaki 1976);
  fish (Boehm and Zufall 2006); human T-shirt study (Wedekind 1995) with most women preferring dissimilar MHC
  and a reversal on oral contraceptives; a 2005 follow-up with 58 subjects; Derti et al. (2010) found no MHC-
  dependent mating in HapMap; Chaix et al. (2008) controversial; pregnancy-loss link rests on "some data".
  No study shows how far odour preference determines mate choice. [read:
  https://en.wikipedia.org/wiki/Major_histocompatibility_complex]
- Resistance versus tolerance: not on any page I read [memory].

### 6.3 Manipulation of hosts, and how solid each case is

- Toxoplasma gondii: infected rats lose aversion to cat odour (Berdoy et al. 2000: preferred the cat-odour area
  over a rabbit-scent area); infected mice show lower general anxiety and more exploration, less general
  predator fear (Boillat et al. 2020); dopamine and epigenetic changes in the medial amygdala (Hari Dass and
  Vyas 2014) are proposed; the parasite carries two genes for a dopamine-synthesis enzyme. Human claims
  (cat-odour attractiveness changes, a link to schizophrenia) are weak: a 2016 study found no significant
  schizophrenia link and the page calls the human brain evidence preliminary; effect sizes are small (one
  reaction-time result explains under 10% of variance). The page gave no rodent effect sizes. [read:
  https://en.wikipedia.org/wiki/Toxoplasma_gondii]
- Ophiocordyceps (zombie ants): infection to death 4 to 10 days; ants clamp a leaf vein at about 25 to 26 cm
  height and 94 to 95% humidity, 20 to 30 C; death grips synchronised at solar noon in a Thai study; dead
  ants clustered at 20 to 30 per square metre; only about 6.5% of fruiting bodies produce viable spores because
  of hyperparasites; fossil death-grip scars from Messel about 48 million years old; the grip is linked to
  mandibular-muscle atrophy with fungal cells in the muscle and beside the brain; candidate compounds are not
  established; host specificity is a hypothesis. The brief said "no brain invasion" per Fredericksen 2017; the
  page does not say that, so I cannot confirm it. [read: https://en.wikipedia.org/wiki/Ophiocordyceps_unilateralis]
- Hairworms (Nematomorpha): Biron et al. proteomics found differential expression of proteins tied to neuro-
  genesis, circadian rhythm and neurotransmitter activity in the head of manipulated Nemobius crickets
  infected with Paragordius, and the parasite produces Wnt-family molecules; a 2005 study of the grasshopper
  Meconema thalassinum infected by Spinochordodes found a mix of direct and indirect chemical manipulation;
  a 2011 study found hairworm infection induces directed responses to light that mostly recover after the
  worm emerges. The brief's "Spinochordodes in crickets" pairing was a mix-up in the search results. [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC1559948 and the hairworm search]
- Solidity ranking from what I read: behavioural change reported in all three; a molecular route is only
  partly tested in each; whether the change raises parasite fitness more than it is a side effect of illness is
  the standing dispute (the pages did not settle it).

### 6.4 Microbiome and holobiont

- Hologenome claim: a share of microbiome genes passes with the host's, so the holobiont could be a unit of
  selection; critics (Douglas and Werren 2016; Moran and Sloan 2015; Egan et al. 2020) say the concept
  ignores antagonism, and holobiont-level selection would need a maintained transgenerational association of
  specific host and symbiont genotypes. Phylosymbiosis (microbiome composition tracks host phylogeny) is shown
  in wasps and corals but does not show co-adaptation. A seed-microbiome "up to 95% inherited" figure comes from
  one study and the page's wording was garbled. [read: https://en.wikipedia.org/wiki/Holobiont]
- Wolbachia: cytoplasmic incompatibility, male killing, feminisation, induction of parthenogenesis (Trichogramma);
  more than 16% of neotropical insect species carry it, 25 to 70% estimated potential hosts; California
  Drosophila simulans strains captured in 1988 had a fecundity deficit since replaced by an advantage; releases
  of wMel mosquitoes in Townsville (2014) were followed by no reported dengue for four years and a Yogyakarta
  randomised trial reported a 77% fall in dengue cases; effects depend on strain and virus (wAlbB raised West
  Nile infection in Culex tarsalis). [read: https://en.wikipedia.org/wiki/Wolbachia] This is the clearest case
  of a symbiont that alters its host's sex and mating compatibility.

### 6.5 Organelles, mutualism, horizontal transfer

- Endosymbiosis: mitochondria from Alphaproteobacteria (merger about 2.2 billion years ago on the page's box),
  plastids from cyanobacteria (about 1.6 billion); acritarchs of about 1.631 Gya require the mitochondrial
  acquisition earlier; evidence includes own circular DNA, 70S ribosomes, binary fission, cardiolipin; the human
  mitochondrial genome is about 16 kb with 37 genes; the Paulinella chromatophore encodes 867 proteins against
  about 3,300 genes in free-living Synechococcus; Margulis's flagella-from-spirochaete idea has little
  acceptance; the host's identity (archaeon, details) and the origin of the nucleus remain unsettled. [read:
  https://en.wikipedia.org/wiki/Symbiogenesis]
- Mutualism stability: Sachs and Simms (2006) give four routes to loss (partner turns parasite, leaves, goes
  extinct, replaced); plant lineages in nutrient-rich settings dropped mycorrhizae many times. [read:
  https://en.wikipedia.org/wiki/Mutualism_(biology)] The page had no partner-choice or sanctions content. Kiers
  et al. (2003, Nature 425: 78): soybeans penalise rhizobia that fail to fix nitrogen in nodules, tested with
  an N2-free Ar:O2 atmosphere, with reduced oxygen supply to nodules as a possible mechanism; sanctions have been
  detected so far mainly in soybean determinate nodules and yellow bush lupin; the 50% figure the brief
  suggested did not appear. [snippet: https://www.nature.com/articles/nature01931] Cleaner fish: the page named
  cleaning gobies only; the cleaner-wrasse partner-choice results are [memory].
- Horizontal gene transfer outline: transformation (at least 67 prokaryote species do it naturally),
  transduction, conjugation, gene transfer agents, transposons; HGT is the main route of antibiotic resistance
  spread; eukaryotic cases: bdelloid rotifers (about 8% bacterial-origin genes claimed), pea aphid fungal
  carotenoid genes (torulene); disputes: the tardigrade 17.5% figure was contamination, the sea slug Elysia
  case is considered an artefact, about 100 of 20,000 human genes proposed as HGT-derived is challenged. [read:
  https://en.wikipedia.org/wiki/Horizontal_gene_transfer]

### 6.6 Parasites as drivers of diversity

- From the pages read: parasites maintain MHC allele diversity through frequency-dependent selection (6.2); they
  may maintain sex (1.2 iii); in Avida they raised host complexity (7.2). The page-level statement that
  parasites drive diversification in general is [memory] and I did not find a quantified source this session.

---

## Question 7. Simulations that included any of these

### 7.1 Tierra

- Ray's Tierra produced, without a written parasite: short programs that replicate only by running code in
  longer hosts (parasites that shrank their genomes); hosts immune to parasites; parasites circumventing
  immunity; "hyper-parasites" that subvert parasites and drive them extinct; social cooperating aggregations;
  then "hyper-hyper-parasite" cheaters. Ray framed this as support for adaptation to other organisms being the
  main force in diversification. In the absence of parasites hyper-parasites dominate and the community is
  uniform. [snippet: search for Tierra parasites; sources included
  https://web.stanford.edu/class/sts129/Alife/html/Tierra.htm and https://arxiv.org/pdf/2312.17540, none of
  which I opened]
- Limits: the Wikipedia page on Tierra says fitness is endogenous and does not mention these stages; it says
  open-ended evolution has not been realised, Evita (Bedau et al. 1997) found Tierra-like systems lack natural
  open-ended signatures, and Standish saw no complexity growth. [read:
  https://en.wikipedia.org/wiki/Tierra_(computer_simulation)] I could not confirm how often the parasite
  sequence happened across runs.

### 7.2 Avida host-parasite (Zaman et al. 2014, PLoS Biology 12: e1002023)

- Set-up: hosts earn CPU by performing logic functions; parasites infect hosts that share at least one function and
  take 80% of the host's CPU cycles; complexity is the minimum NAND count of a function (from 1 for NOT and NAND
  to 5 for EQU); all populations started from an ancestor that performs only NOT; no reward for building blocks;
  50 replicates of 500,000 updates per treatment; 400 parasites introduced at update 2,000.
- Results: coevolution gave much higher host complexity (P << 0.001); EQU evolved in 17 of 50 coevolved runs and
  0 of 50 without parasites; cured hosts lost complexity but stayed above the no-parasite level; parasites
  evolved into generalists (often 4 to 5 functions) while most hosts stayed specialists; hosts evolved
  "function-switching" point mutations more than 10-fold more often; host lineages coalesced early (median most
  recent common ancestor at 3% of elapsed time against 70% without parasites); parasites went extinct in 12 of 50
  runs. Frozen parasites and replayed parasites gave less than coevolved ones, so the feedback itself mattered.
  The authors reject a simple escalating arms race as sufficient and favour negative frequency-dependent
  selection. [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4267771/fullTextXML]
- What was written in: parasites and their 80% CPU theft were scripted. What emerged: complexity, the
  generalist/specialist split, and evolvability of the host genome. Limits stated: one instruction set, one
  complexity measure, endpoint-genotype analysis only.

### 7.3 Avida sex

- Misevic, Ofria and Lenski (2006, Proc R Soc B 273: 457): sexual reproduction reshapes genetic architecture;
  sites for different functions overlapped less and were more tightly clustered (more modular), and the strength
  of epistasis was weaker in sexual than asexual organisms though still alleviating in both; a later chapter of
  Misevic's thesis reports sex can evolve de novo and outcompete asexuality under changing environments; a
  Caltech summary says high mutation rates can drive an asexual organism to become sexual. [snippet:
  https://d.lib.msu.edu/etd/34067/FULL_TEXT/download and the search results]. The full text did not open
  (HTTP 500), so whether recombination was imposed as the reproduction mode in the architecture study and what
  evolved in the "de novo" study I could not confirm.

### 7.4 Digital-evolution anecdotes

- The arXiv collection "The Surprising Creativity of Digital Evolution" (1803.03453) returned as unreadable
  binary; I could not extract its relevant cases.

### 7.5 Parental care and mate choice (Long and Weissing 2023, Nature Communications)

- Individual-based model extending Kokko and Jennions. Evolvable: each individual's care duration, T_f and T_m,
  inherited Mendelian-style with rare small mutations; in the sexual-selection variant female preference p and
  male ornament s. Fixed: uniparental optimum B = 20, synergy sigma, pre-mating period. Offspring survival
  = (T_tot)^2 / (T_tot^2 + B^2). About 2,000 females and 2,000 males; life expectancy 1,000 time units; runs
  exceeded 10,000 generations; the sex-role differentiation run took about 1,600 generations; the pre-mating
  test used 100 replicates of 100,000 generations.
- Results: with no synergy populations never reached egalitarian care but ended at strongly female-biased (about
  17.5 and 2.5) or male-biased care, equal probability from an egalitarian start; with sigma = 0.20 care became
  egalitarian (about 5 each) but polymorphic; with sigma = 2.0 it reached the analytic equilibrium. Under the
  Fisherian model male-biased care kept female preference near zero (random mating); female-biased care came with
  choosy females and elaborate male ornaments; "in all transitions examined parental care changed first and mating
  traits followed" (the authors call this tentative). Long runs switched repeatedly between care patterns with no
  external change. [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC10603145/fullTextXML]
  The page was cut off partway through Fig. 7.
- Other individual-based models seen in a search (not opened): male split between care and ornamentation where
  female choice evolves and ornament-preference coevolution nearly erases the direct benefits of care (Groningen
  abstract); a demogenetic agent-based model of sexual selection and genome architecture (Chevalier et al. 2022).
  [snippet: https://research.rug.nl/en/activities/sexual-selection-driven-by-direct-benefits-leads-to-the-erosion-o/
  and https://hal.inrae.fr/hal-03554487/document]
- I found no source where the reproduction mode itself (asexual against sexual) was an evolvable trait in an
  open world apart from the Misevic de novo result above; searches returned none. Absence from search is not
  proof of absence.

---

## Closing seven lists

### (a) What sex and mate choice do that asexual copying does not, strongest evidence

1. Recombination removes interference between linked selected sites (Hill-Robertson / Fisher-Muller; clonal
   interference). Strongest: McDonald et al. 2016 yeast, 27 of 167 mutations fixed in sexual lines (16%)
   against 143 of 183 (78%) asexual; no deleterious mutation fixed in sexual lines, some in asexual; the
   synonymous class 0 of 22 against 20 of 27. [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4855304/fullTextXML]
   Colegrave 2002 (alga, large populations only) and Goddard 2005 (yeast, harsh environment only).
   [snippet]
2. A ratchet stops: sexual lineages shed load; asexual small populations accumulate it. Lab evidence in viruses,
   a bacterium, yeast. [read: Muller's ratchet page]
3. Sex keeps pace with coevolving parasites: selfers went extinct, outcrossers persisted (Morran et al. 2011);
   snail clones that were common became infected more. Counter-evidence is real (gecko, plants, wild yeast).
   [read: Red Queen page]
4. Mate choice creates a second selective force: runaway, good genes, handicap, direct benefits. None of these
   is shown to dominate; the handicap principle is unconfirmed. [read: Handicap page] In one simulation choosy
   females and ornaments appeared only after care roles had diverged. [read: Long and Weissing]
5. Sexual selection can also create conflict: Rice 1996 with males evolving while females were held fixed.
   [snippet]

### (b) The life-history trade-offs every organism faces, with numbers

- Reproduction against survival (burying beetles, flycatchers, squirrels); size against number of offspring
  (no numbers read); growth against repair (dog size, IGF-1). Pacific salmon (die after one spawn) against
  albatross (first breeding about 10, lifespan 40). Cole's 3 against 4 offspring. Guppies moved to low predation
  evolve slower life histories in under 10 years (about 20 generations). Reznick-group guppies:
  median post-reproductive lifespan 6.4% of lifespan. Earlier maturity in high-predation fish.
  [read/snippet as marked above]

### (c) Why organisms age and what sets lifespan

- Weak selection on late effects (Medawar), early-late trade-offs (Williams), repair against reproduction
  (Kirkwood). The three are supported mostly by correlations; antagonistic pleiotropy is accepted largely by
  default. Extrinsic mortality predicts slower ageing in Sapelo opossums but not clearly in guppies (a mosaic;
  lower mortality in high-predation fish). Metabolic rate does not explain lifespan after body mass and
  phylogeny are controlled; birds and bats are long-lived. Programmed death is argued for semelparous
  Antechinus and unproven elsewhere. Negligible senescence is claimed in a handful of species, with weak ages.

### (d) What parental care and family conflict add

- Care changes who pays the cost of offspring and so which sex competes. Parent-offspring conflict adds a
  force from inside the family (weaning, siblicide, fetal resource extraction; imprinted genes). Cooperative
  breeding adds helpers in roughly 8% of birds and under 1% of mammals. Brood parasitism adds an arms race
  with lag (rejection rates fell from about 75% to 25% in one reed-warbler follow-up). Maternal effects
  carry environmental information across a generation. Teaching has no source read.

### (e) What parasites and symbionts do to hosts and to diversity

- Parasites keep selecting for rare host genotypes (MHC alleles in the tens of thousands in humans; snails;
  Avida hosts complexity), can force hosts to outcross (Morran), manipulate behaviour in at least three
  well-known cases (strength of evidence graded in 6.3), and set virulence by trade-offs (myxoma: grade I about
  100% fatal, grade III 70 to 90%, the rabbit gained resistance). Symbionts change the host's sex ratio and
  mating compatibility (Wolbachia), make up organelles (mitochondria about 2.2 Gya on the page), and are held
  to account by host sanctions in soybeans. Horizontal transfer moves genes between lineages without sex (HGT is
  the main antibiotic-resistance route).

### (f) Which of these arose unscripted in a simulation and which never have, from what I found

- Unscripted: parasites, host immunity, hyper-parasites, cheaters (Tierra, secondary reports only);
  higher host complexity and a generalist-parasite and specialist-host split (Avida, with the parasite's CPU theft
  scripted); sex evolving de novo (Avida, thesis summary only); care roles and mate choice diverging from a
  symmetric start (Long and Weissing, but with care duration, preference and ornament as pre-given heritable
  traits and fixed survival function); modular genome from recombination (Avida).
- Not found in any source I read: an open-ended world where reproduction mode, mate choice, parental care and
  ageing all evolved together; lifespan or senescence evolving unscripted; a symbiosis becoming an organelle;
  parasites that manipulate hosts. Absence from my searches is not proof.

### (g) Open disputes

- Why sex persists: Red Queen against mutation accumulation against repair, with wild yeast and C. elegans
  outcrossing rates (about 1 in 50,000 divisions; about 1%) clashing with variation-based accounts.
- Whether Bateman gradients are real (replication failure against meta-analysis).
- Whether costly signals are needed for honesty (cheap talk; "no empirical evidence" claim of 2019).
- Whether sexual selection raises or lowers speciation and extinction.
- Whether antagonistic pleiotropy is verified; whether caloric restriction contradicts disposable soma;
  whether extrinsic mortality raises ageing rate (opossums yes, guppies a mosaic).
- Whether programmed death exists outside semelparous species.
- Whether the holobiont is a unit of selection.
- Whether parasite manipulation is adaptation or by-product; whether human Toxoplasma effects exist.
- Whether any virulence law exists; each system needs its own analysis.
- Whether Tierra-like systems show open-ended evolution (Bedau 1997 and Standish say not).
- Whether primary-source numbers I could only reach as secondary or snippet marks will hold.
