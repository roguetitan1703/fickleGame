# 58. How evolution works in numbers, how change is measured, how one becomes many, and where a genetic algorithm departs from real inheritance

Research reading for the question: what are the working laws of evolution as population genetics and
quantitative genetics state them, how is evolutionary change measured, how do new species form, and
where do computer "genetic algorithms" depart from real inheritance. Web only, 2 Dec 2026. This note
reports what the sources say. It makes no recommendation and no design. It does not repeat
`docs/research/08-deep-time-scale-heredity.md` (Question 2) or `49-open-endedness-and-observing.md`.

**Marks.** [read: URL] means I opened the page and its text says this (the fetch tool returns a
summary of the page, so a figure marked read was in that summary). [snippet: URL] means I saw it only in
a search-result summary. [memory] means recalled from my own knowledge and not checked this session.
[calc] is my own arithmetic from figures given. Where a page was garbled or the page's own arithmetic
looked wrong, I say so.

**Could not open.** NCBI Bookshelf (Griffiths, "Introduction to Genetic Analysis"; a bot check blocked
it), Gingerich's own rates page at umich.edu (HTTP 403), the Grant and Grant 2006 Science PDF at
eeb.tamu.edu (404), the Nature 1993 Grant PDF (login redirect), the English Wikipedia pages for
"Haldane (unit)", "Darwin (unit)" and "Hawk-dove game" (404), Felsenstein's book, Hendry and Kinnison 1999
full text, Kashtan and Alon 2005 full text (the PMC link I guessed was a different paper), Lehman and
Stanley 2011 full text, Wagner's papers (only search summaries), Dawkins 1988 and Pigliucci 2008 (not
opened), Orr's snowball paper, Sinervo and Lively 1996 (only Wikipedia), Schluter 2000 (only the
Wikipedia summary of it), Hunt 2007 on stasis, Reznick's guppy transplant rates (the guppy page did not
carry them). Most of the finch numbers below are therefore [memory] and flagged so. Wikipedia fetches
were the main source that opened; they are secondary, so every [read] mark below means "a Wikipedia
page says so", and a reader who needs a number to stake something on should check the primary paper.

---

## Question 1. The working laws, with formulas in plain words

### 1.1 Hardy-Weinberg: what stays put when nothing happens

- **Claim.** If mating is random and nothing else acts, allele frequencies do not change from
  generation to generation, and genotype frequencies settle into p², 2pq, q² after one generation of
  random mating [read: https://en.wikipedia.org/wiki/Hardy%E2%80%93Weinberg_principle].
- **Formula in plain words.** If allele A has frequency p and allele a has frequency q = 1 − p, then
  the share of AA is p times p, the share of Aa is two times p times q, the share of aa is q times q.
  A recessive condition seen in 1 birth in 10,000 means q = 0.01 and carriers are about 2q = 2% of
  people, about 1 in 50 [calc]. The page's rule: carrier frequency is about twice the square root of
  the birth frequency [read: same URL]. (The page's own worked example of 12,500 affected babies and
  "1 in 125" did not add up under its stated q; treat the example as unreliable, the rule as sound.)
- **Assumptions the page lists (seven).** Diploid, sexual, non-overlapping generations, random mating,
  infinite population, equal allele frequencies in the sexes, no migration, mutation or selection
  [read: same URL].
- **What it is for.** It is a null model. A departure from the proportions points to inbreeding,
  selection, migration or drift (or a genotyping error) [read: same URL].
- **What it does not show.** It does not say the population is "balanced" or healthy. It says
  nothing about how fast things change once a force acts. It says frequencies sit still, which is why
  the rest of this note is about forces.

### 1.2 Selection: how fast a favoured variant spreads

- **Selection coefficient.** The page defines s as 1 minus relative fitness W of a genotype: if AA has
  W = 1 and Aa has W = 0.8, then s = 0.2 for Aa [read: https://en.wikipedia.org/wiki/Selection_coefficient].
- **How fast it spreads (standard result, [memory]).** For a variant that gives a fixed advantage s per
  generation and acts like a haploid, the odds p/(1 − p) of the variant against the old form grow by
  a factor of about (1 + s) each generation. In plain words: the log of the odds rises by about s per
  generation, so a variant at 1 in 1,000 with s = 0.01 needs roughly
  ln(1000)/0.01 ≈ 690 generations to reach even odds and about as long again to take over [calc from
  the memory formula]. A variant with s = 0.1 needs about a tenth of that [calc]. Time scales as
  1/s and only logarithmically with the starting frequency.
- **A measured case.** The lactase-persistence allele in a Scandinavian population has an estimated
  s of 0.09 to 0.19 and rose from rare to common in under 9,000 years after farming began
  [read: https://en.wikipedia.org/wiki/Selection_coefficient].
- **What it does not show.** The simple formula assumes s is constant. In real populations s depends
  on frequency, on the environment and on which other genes are present (sections 1.7, 4.2).

### 1.3 Mutation-selection balance: why harmful variants never quite go

- **Claim.** New harmful mutations arrive at rate μ per generation and selection removes them at a
  rate set by s. The two cancel at an equilibrium frequency.
- **Formula in plain words.** For a harmful allele that shows its harm even in one copy, the
  equilibrium frequency is about μ divided by s. For a fully recessive harmful allele it is about the
  square root of μ divided by s. The Wikipedia page gives q ≈ μ/(hs) for partial dominance with
  dominance coefficient h, and for the fully recessive case its text says q = μ/s, which is an error:
  homozygote frequency is q², so q = √(μ/s) [read:
  https://en.wikipedia.org/wiki/Mutation%E2%80%93selection_balance, the page's own error flagged by
  the reader tool].
- **Numbers.** Haemophilia (X-linked): male prevalence 4 to 17 per 100,000, fertility ratio 0.1 to
  0.25, giving an estimated mutation rate of about 1 to 5 per 100,000 per generation (the divisor of 3
  comes from X-linkage) [read: same URL].
- **Why it matters.** It shows that populations carry a standing load of harmful variants, bigger for
  recessives, because rare recessives hide in carriers. The numbers also show how rare each harmful
  allele is, μ/s being small.
- **What it does not show.** The page gives no definition of "mutation load" and the diffusion form is
  unreliable at very low frequency [read: same URL].

### 1.4 Drift and effective population size: why small populations lose variation

- **Claim.** In a finite population, allele frequencies wander by chance each generation. With nothing
  else acting, an allele's chance of eventually fixing equals its present frequency
  [read: https://en.wikipedia.org/wiki/Genetic_drift].
- **Formulas in plain words.**
  - Variation across replicate populations grows as pq times (1 − e^(−t/2Ne)). The gap between
    populations opens over a time of order 2Ne generations [read: same URL].
  - Each generation, a randomly mating population loses about 1/(2Ne) of its heterozygosity: a
    fraction (1 − 1/(2Ne)) remains [read: https://en.wikipedia.org/wiki/Effective_population_size, the
    page implies this through its inbreeding recurrence; I state it in my own words].
  - A neutral new mutation that eventually fixes takes about 4Ne generations to do so
    [read: https://en.wikipedia.org/wiki/Genetic_drift; also https://en.wikipedia.org/wiki/Fixation_(population_genetics)].
  - A brand-new neutral mutation starts at 1/(2N), so its fixation chance is 1/(2N), and since 2N
    copies mutate at rate μ the substitution rate is μ, independent of N
    [read: https://en.wikipedia.org/wiki/Fixation_(population_genetics)].
  - Drift beats selection when s is below about 1/Ne [read: https://en.wikipedia.org/wiki/Genetic_drift].
- **Effective size Ne.** It is the size of an ideal population with the same drift as the real one.
  - Over time it is the harmonic mean, pulled toward the smallest generation. The page's example:
    N = 10, 100, 50, 80, 20, 500 has an arithmetic mean of 126.7 but Ne of about 30.8.
  - With unequal sexes: Ne = 4NmNf / (Nm + Nf). 80 males and 20 females (N = 100) give Ne = 64.
  - Variance in offspring number matters: with Poisson variation Ne is about N; if every parent
    leaves exactly the same number, Ne = 2N. (The page's formula for this was garbled; the two end
    points are reliable.)
  - Typical ratios: a survey of 192 ratios in 102 mostly wild species ranged from 10⁻⁶ (Pacific
    oysters) to 0.994 (humans), mean 0.34, and about 0.10 to 0.11 after adjusting for fluctuation,
    family-size variance and sex ratio. A Drosophila experiment: census 16, Ne = 11.5
    [all read: https://en.wikipedia.org/wiki/Effective_population_size].
  - Diversity-based estimate: pairwise nucleotide diversity is 4μNe [read: same URL].
- **Examples.** Illinois prairie chickens fell from about 100 million birds in 1900 to about 50 in the
  1990s and lost most of their genetic diversity. Amish Ellis-van Creveld syndrome began with two
  founders carrying the recessive in 1744 [read: https://en.wikipedia.org/wiki/Genetic_drift].
- **Wright's reason it matters.** Small populations lose variation and can fix mildly harmful
  variants; this is the basis of the nearly neutral theory (1.9) and of Wright's shifting balance (1.8).
- **What it does not show.** A small census does not always mean small Ne, and the reverse. It also
  does not say drift is "random in effect": the law applies to variants whose effect on fitness is
  smaller than 1/Ne, and says nothing about those with bigger effects.

### 1.5 Will a new favourable mutation survive? Haldane's 2s

- **Claim.** A new beneficial mutation, even a good one, is usually lost by chance while still rare.
- **Formula in plain words.** Haldane (1927), treating each carrier's offspring as a Poisson count with
  mean 1 + s, found the survival chance π solves 1 − π = e^(−(1+s)π), which for small s is
  about 2s [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2607448 and the search results at
  arXiv 2503.21403]. The Fixation page gives the general form 2s divided by the variance in offspring
  number [read: https://en.wikipedia.org/wiki/Fixation_(population_genetics)].
- **Numbers.** A mutation with a 1% advantage (s = 0.01) survives with probability about 2%. About 98%
  of such mutations vanish. For Kimura's version with finite Ne, the harmful case is
  P = (1 − e^(−2s)) / (1 − e^(−4Ne·s)) and when 2Ne·s is much less than 1 it is about 1/(2Ne), the
  neutral value [read: same Fixation page].
- **A related point on rate.** Haldane reckoned about 300 generations per substitution would be the
  most a mammal lineage could afford by selection, which led Kimura to argue most substitutions are
  neutral (1.9) [read: https://en.wikipedia.org/wiki/Neutral_theory_of_molecular_evolution].
- **Disputed.** A bioRxiv paper noted in the same search argues that 2s is often read as a fixation
  probability, while Haldane's quantity is survival in a branching process; they differ depending on
  how "establishment" is defined [snippet: bioRxiv link in the Haldane search result]. Population growth
  also changes it: growing populations favour beneficial alleles more [read: Fixation page].
- **What it does not show.** The Poisson assumption is a choice. Real variance in offspring number
  changes the 2s factor, as the 2s/σ² form shows.

### 1.6 Fisher's fundamental theorem

- **Claim (1930).** "The rate of increase in fitness of any organism at any time is equal to its
  genetic variance in fitness at that time." Price (1972) showed it correct but giving only the part of
  the change due to selection through gene frequencies, not the total
  [read: https://en.wikipedia.org/wiki/Fisher%27s_fundamental_theorem_of_natural_selection].
- **In plain words.** Mean fitness rises each generation by an amount set by the additive genetic
  variance in fitness. No variance, no selection response. More variance, faster rise.
- **Disputed.** For decades it was misread as "mean fitness always rises"; models show it does not.
  Fisher and Wright's feud over adaptive landscapes fed the misreading. Tests are rare; Bolnick (2007)
  made one in a natural population [read: same URL].
- **What it does not show.** That fitness always increases (the environment, mutation, drift and
  frequency dependence can all lower it); the total change; the cost of the change.

### 1.7 The breeder's equation and heritability

- **Claim and formula.** R = h²S. The response R in the next generation's mean equals narrow-sense
  heritability h² times the selection differential S, the gap between the selected parents' mean and
  the whole parent generation's mean [read: https://en.wikipedia.org/wiki/Breeder%27s_equation].
- **Heritability.** h² = additive genetic variance divided by total phenotypic variance. Realised h² is
  R/S in a selection experiment, or the slope of offspring on the mean of both parents
  [read: same URL].
- **Worked number.** Parents average 100 kernels per ear, selected parents 120, h² = 0.5, so the
  offspring average 110 [read: same URL].
- **Caveats from the page.** h² belongs to one population in one environment and changes with
  environment, migration or inbreeding; it describes variation among individuals, not how much of one
  individual's trait is genetic; estimates assume additivity [read: same URL].
- **Multi-trait form.** Lande's equation, response = G·β, where G is the matrix of genetic variances and
  covariances and β the selection gradient (the slope of fitness on traits), is the multi-trait
  version [memory]. Its message: genetic correlations between traits can push the response away from
  the direction selection favours [memory].
- **What it does not show.** It predicts one generation; over many generations h², G and S all
  change. It cannot say where variation came from.

### 1.8 The Price equation

- **Claim and formula.** The change in the population mean of a trait z in one generation is
  (1/w̄) times the covariance of fitness and trait, plus (1/w̄) times the average of fitness times the
  change within each lineage. In words: change equals selection (the covariance) plus transmission
  (everything that makes offspring differ from parents: mutation bias, drift, meiotic drive, group
  structure) [read: https://en.wikipedia.org/wiki/Price_equation].
- **Special case.** If offspring equal parents, the change is the covariance of relative fitness with
  the trait (Robertson-Price identity). The page says the equation yields the breeder's equation,
  Fisher's theorem and, in continuous time, the replicator equation [read: same URL].
- **Warning cases from the page.** A stable mean does not show evolution has stopped (its example:
  types 1, 2, 3 with fitness 1, 4, 1: mean stays 2, covariance zero, yet type 2 is increasing).
  The equation is a bookkeeping identity, not a dynamical model: forecasting needs the genetic model to
  supply the extra terms. The second term lumps all non-selection causes [read: same URL].
- **A link to GAs.** Altenberg (1995) showed Holland's schema theorem is a special case of the Price
  equation [read: https://en.wikipedia.org/wiki/Holland%27s_schema_theorem].
- **What it does not show.** Cause. The covariance is "selection" only in the descriptive sense that
  fitter things left more offspring; it cannot separate selection on the trait from selection on
  something correlated with it.

### 1.9 Wright's adaptive landscape and shifting balance, against Fisher

- **Claim (Wright 1932).** Plot fitness against gene combinations; a population is a cloud on a
  landscape with several peaks. Selection alone moves it uphill to the nearest peak and strands it. In
  a species made of small partly isolated groups, drift can carry one group across a valley, selection
  then lifts it up the higher peak, and migration spreads the better combination. Three phases:
  drift, selection, spread [read: https://en.wikipedia.org/wiki/Shifting_balance_theory].
- **Fisher's view (reported).** Large populations with plenty of variation are enough; the peak is
  approached by many small steps. The Wikipedia pages I read did not state Fisher's objections;
  what I say here is [memory].
- **Evidence and dispute.** "Little empirical evidence exists" for shifting balance as an important
  force (Coyne, Barton and Turelli) [read: https://en.wikipedia.org/wiki/Shifting_balance_theory].
  The landscape picture itself is disputed: three-dimensional pictures mislead in high dimensions;
  it is unclear whether peaks are truly separated by valleys or joined by long neutral ridges; the
  landscape moves with the environment (a "seascape"); a paper asks "the end of the adaptive landscape
  metaphor?" Experimental work shows small sets of pathways can be mapped (Poelwijk et al. 2007) and
  environmental change can bridge valleys (Steinberg and Ostermeier 2016) [read:
  https://en.wikipedia.org/wiki/Adaptive_landscape].
- **What it does not show.** That valleys are common or that populations are structured as Wright
  assumed.

### 1.10 The neutral and nearly neutral theories

- **Kimura's claim (1968).** Most molecular differences between species are neutral. Neutral mutations
  arrive at rate μ in each of 2N copies and each fixes with probability 1/(2N); the factors cancel and
  the substitution rate equals the mutation rate, whatever the population size. This gives a clock
  (which predated the theory) [read: https://en.wikipedia.org/wiki/Neutral_theory_of_molecular_evolution].
- **Ohta's nearly neutral theory.** Slightly harmful mutations behave as neutral in small populations
  (s below about 1/Ne) and are removed in large ones; so clock rate depends on population size and
  generation time [read: same URL; Ne threshold from Genetic drift page].
- **Evidence.** Positive selection is more efficient in species with large Ne (chimpanzee, human,
  domesticates); the ratio of changing to silent substitutions between species exceeds that within
  species, as expected if slightly harmful variants accumulate; substitutions accumulate roughly
  linearly. About 95% of de novo mutations assumed neutral. Hemoglobin's surface evolves almost ten
  times faster than its interior [read: same URL].
- **Disputes.** The neutralist-selectionist debate peaked in the 1970s and 1980s. The "paradox of
  variation" (diversity varies much less than census size) is called one of the strongest arguments
  against neutrality; widespread selective sweeps are cited against it; tests that claim to find
  positive selection have been criticised for false positives [read: same URL].
- **What it does not show.** It says nothing about evolution of form. It claims neutrality for
  molecular differences, not for the traits that natural selection shaped.

### 1.11 Summary of Question 1 laws as quantities

| Quantity | Meaning | Sets |
|---|---|---|
| s | advantage per generation | how fast a variant spreads (time about 1/s) |
| Ne | effective size | how much drift; drift wins if s < 1/Ne |
| μ | mutation rate | supply of variants; neutral substitution rate |
| h² (or G) | additive share of variance | response to selection |
| S (or β) | selection differential | how hard parents are culled |
| V_A(fitness) | additive variance in fitness | rate of fitness rise (Fisher) |
| 2s | survival of a new mutation | most good mutations are lost |

---

## Question 2. Measuring the rate of change

### 2.1 Darwins and haldanes

- **Darwin.** One darwin is a change of a trait by a factor of e (about 2.718, the natural-log base)
  per million years. Haldane proposed the unit in 1949 [read:
  https://en.wikipedia.org/wiki/Rate_of_evolution]. Plain form: change in the natural logarithm of the
  trait per million years. Haldane's own figure for horse tooth length: about 40 millidarwins, over
  intervals of 5 to 14 million years [read: same URL; snippet: search result on Hendry and Kinnison].
- **Haldane (the unit).** Standard deviations of change per generation (the trait is measured in
  units of the trait's own spread, and time in generations). Hendry and Kinnison (1999) argue the
  darwin has theoretical shortcomings (it depends on the dimension of the measurement; haldanes do not)
  and recommend haldanes; the two are correlated, not the same [snippet:
  search results on Hendry and Kinnison 1999, Evolution 53].
- **Typical values.** Gingerich's reviews: phenotypic change commonly on the order of 0.1 to 0.3
  standard deviations per generation in studies of contemporary change [snippet: search summary of the
  review; its attribution to Gingerich was vague, so treat the range as approximate]. The distribution
  of contemporary rates (Kinnison and Hendry 2001, 47 articles) is roughly log-normal: many slow rates,
  few fast [snippet: same search].
- **Why measured rates fall as the interval grows.** Gingerich (1983) found rates decline as the
  measurement interval lengthens, so rates from different intervals cannot be compared without scaling
  [read: https://en.wikipedia.org/wiki/Rate_of_evolution]. The usual reading ([memory]): over long
  intervals, direction reverses, so net change averages out; the fossil record also shows long stasis;
  and fast change in the lab or the field reflects short bursts that do not persist. This explanation is
  my recall, not stated in the pages I read.
- **What it does not show.** A rate over a short interval, projected forward, gives an absurd answer;
  a rate over a long interval hides how fast change was at any moment. Neither tells you whether the
  change was selection or drift (see 2.7).

### 2.2 Daphne Major finches: the worked case

Most numbers here are [memory]; the pages that opened carried few.

- **What the pages say.** Only 24 mm of rain in the 1977 wet season; small-beaked birds could not
  crack the large, tough seeds left and died; survivors had measurably larger beaks. Mortality was
  size-selective and more than 80% of medium ground finches died [read: Grant page for 24 mm and the
  direction; snippet for 80%: search result summarising a source on the drought]. The 1982-83 El Nino
  brought about eight months of rain instead of two, shifting seed supply to many small soft seeds;
  in the next drought small beaks were favoured [read:
  https://en.wikipedia.org/wiki/Peter_and_Rosemary_Grant]. The Grants' 2006 Science paper says the
  response to selection was "the strongest recorded in 33 years of study and close to the value
  predicted from the high heritability of beak size" and that selection differentials for *G. fortis*
  were uniformly negative for both sexes (toward smaller beaks) [snippet: Science 2006 result in the
  search].
- **Numbers from memory (not verified).** The population of *G. fortis* fell from about 1,200 in 1976
  to about 180 in 1978 [memory; this search found no source, and the search result said so]. Survivors'
  beak depth exceeded the mean by about 0.7 standard deviations or about 0.5 mm; heritability of beak
  depth around 0.7 to 0.9; response in the offspring cohort of 1978 about 0.4 to 0.5 mm, consistent
  with R = h²S [memory]. A table in a search result gave heritability 0.91 for body weight in 1976-77
  and falling values in later periods, but the search could not confirm a beak-depth heritability
  [snippet: search result on Boag and Grant]. The two readers should treat the above beak numbers as
  recalled approximations.
- **The reversal.** The 1983 El Nino and the following years favoured small beaks and the mean moved
  back [read: Grant page for direction]; a hybrid lineage began in the early 1980s from a large
  immigrant male and has bred within itself for about thirty years, with genome work linking it to the
  Espanola cactus finch [read: same Grant page; also https://en.wikipedia.org/wiki/Hybrid_speciation].
- **What it shows.** A one-generation response of the size R = h²S predicts. Selection acts hard when
  the environment shifts, and can reverse direction within a decade.
- **What it does not show.** A trend. Fifteen years of back-and-forth is not progress; the net
  change over time is what the Gingerich scaling hides (2.1).

### 2.3 Endler's guppies

- **What the page says.** Endler (1980): under heavy predation, wild and laboratory guppies evolved
  duller males with fewer and smaller spots. High-predation populations mature earlier, breed earlier
  and have more, smaller offspring per litter; wild females first breed at 10 to 20 weeks, males mature
  in 7 weeks or less. Magurran and colleagues (1992) moved shoaling guppies to predator-free sites
  and shoaling declined [read: https://en.wikipedia.org/wiki/Guppy].
- **What I could not get.** Reznick's transplant experiments with measured rates in darwins and
  haldanes. From memory, they changed life-history traits over roughly 4 to 11 years, and the rates
  came out high in darwins compared with fossil rates [memory; not verified].
- **What it shows.** Predictable direction: predation level sets colour and life history. Easy
  field experiment with replicates.
- **What it does not show.** The long-run rate.

### 2.4 Lenski's long experiment

- **What the page says.** Twelve *E. coli* populations, daily 1% transfer giving about 6.64
  generations per day, frozen samples every 500 generations; past 80,000 generations by August 2024.
  Fitness rose quickly and then more slowly; by about 20,000 generations populations grew about 70%
  faster than the ancestor. Wiser et al. (2013) compared 40,000- and 50,000-generation samples and a
  power-law model fitted much better than the hyperbolic ones used earlier; a power law has no upper
  limit; a 2015 study over 1,100 assays through 60,000 generations fitted the same model [read:
  https://en.wikipedia.org/wiki/E._coli_long-term_evolution_experiment].
- **Other numbers.** 10 to 20 beneficial mutations fixed per population in the first 20,000
  generations and fewer than 100 point mutations in total; six of twelve populations became mutators
  (broken DNA repair); aerobic citrate use appeared in one population around generation 31,500 to
  33,127 via a 2,933 bp duplication putting a transporter gene under an aerobically active promoter,
  in three stages (potentiation, actualisation, refinement); re-evolution tests found 19 independent
  cases from clones taken after 20,000 generations, at about one mutation per trillion cell divisions
  in later clones [read: same URL].
- **What it shows.** Under a constant environment, fitness gains slow but, on the best-fitting
  model, do not stop. A rare event may need an earlier "enabling" mutation (so history matters).
- **What it does not show.** A true limit: a power law fitted to 60,000 generations is a fit, not a law,
  and the page says the model "suggests" unbounded gain.

### 2.5 Stasis and punctuated equilibrium

- **Claim (Eldredge and Gould 1972).** Species change little for most of their existence; most change
  comes in rare, geologically fast splitting events [read:
  https://en.wikipedia.org/wiki/Punctuated_equilibrium].
- **Numbers.** Supporters put punctuations at roughly 50,000 to 100,000 years. A meta-analysis of 58
  studies found 71% of species showed stasis and 63% showed punctuated patterns (the two overlap) [read:
  same URL]. The fern *Osmunda claytoniana* shows stasis for at least 180 million years [read: same URL].
- **Disputes.** Dawkins: gaps may be migration, and the theory a "minor gloss"; Simpson and Wright:
  multi-tempo evolution relabelled; the mechanism of stasis is unresolved; Gould's early homeostasis
  explanation was rejected [read: same URL]. From memory, Hunt (2007) found that most fossil trait
  series fit an unbiased random walk or stasis better than directional change [memory]; the page did
  not carry it.
- **What it does not show.** That change is jumpy at the generation scale; punctuations are fast on
  geological scales, not single-generation leaps [read: same URL].

---

## Question 3. How one becomes many

### 3.1 Species concepts

[memory] The biological species concept (Mayr): groups that actually or potentially interbreed and are
reproductively isolated from others. Problems: it does not apply to asexuals or to fossils; hybridising
species exist. The ring-species literature shows interbreeding is not transitive (A breeds with B, B
with C, A not with C) [read: https://en.wikipedia.org/wiki/Ring_species]. Wikipedia's Speciation page:
reproductive isolation is widely agreed to be "the critical factor" [read:
https://en.wikipedia.org/wiki/Speciation]. I did not open a page that surveys the dozens of concepts.

### 3.2 The four geographic modes and their best cases

- **Allopatric.** A barrier splits a population; Darwin's finches are the classic case [read:
  https://en.wikipedia.org/wiki/Speciation].
- **Peripatric.** A small peripheral population is cut off; founder effects and drift play a part
  [read: same URL].
- **Parapatric.** Partly separated populations meet at contact zones; selection against hybrids pushes
  them apart; the page gives Caucasian rock lizards (*Darevskia*) [read: same URL]. Coyne and Orr
  argue ring species are better models of parapatric than of Mayr's allopatric speciation [read:
  https://en.wikipedia.org/wiki/Ring_species].
- **Sympatric.**
  - Apple maggot *Rhagoletis pomonella*: the apple-feeding race arose from the hawthorn race after
    apples reached North America, about 1800 to 1850; apple flies emerge earlier than hawthorn flies;
    mating is assortative because flies find fruit and mates by odour; the page calls it "a possible
    example of an early step"; the two races still produce viable offspring in the lab [read:
    https://en.wikipedia.org/wiki/Rhagoletis_pomonella and
    https://en.wikipedia.org/wiki/Sympatric_speciation]. The apple race may have driven new races in
    its parasites [read: same].
  - Nicaraguan crater-lake cichlids: nine described species and dozens undescribed; a 2015 study saw
    ongoing speciation in a crater-lake population [read: Sympatric speciation page]. From memory, the
    Cameroon crater lake Barombi Mbo cichlids are the cleanest case [memory; page did not carry it].
  - A palm pair on a single island on different soil pH [read: same page; the island (Lord Howe) is
    from my memory].
  - Medium ground finch on Santa Cruz: two ideal beak sizes, intermediates selected against; beak
    traits may affect song and so act as "magic traits" [read: same page].
  - Mayr argued that gene flow prevents sympatric speciation; the view is now widely disputed;
    researchers disagree on how to define sympatry and how common it is [read: same page].
- **What the cases do not show.** None shows a full, final new species formed under complete gene flow.
  The page itself hedges "possible".

### 3.3 Reproductive isolation and Dobzhansky-Muller incompatibilities

- **Claim.** Two isolated populations accumulate different mutations. When they meet, alleles that have
  never been together in one body can fail to work together. Example: ancestral aabb splits; one lineage
  fixes A, the other fixes B; hybrids AaBb carry A and B together for the first time. Selection removes
  harmful combinations within each population, but cannot act on combinations never yet tried, so the
  problem stays hidden until hybridisation [read:
  https://en.wikipedia.org/wiki/Bateson%E2%80%93Dobzhansky%E2%80%93Muller_model]. Bateson 1909,
  Dobzhansky 1934, Muller later; Orr and Gavrilets elaborated [read: same].
- **Numbers.** The page has none. From memory: Orr's "snowball" result says the number of
  incompatibilities grows faster than linearly with divergence time, about as the square of it
  [memory]; Haldane's rule says the heterogametic sex is the sterile or dead one in hybrids [memory].
- **Reinforcement.** Selection against hybrids can strengthen premating isolation (the Wallace effect)
  [read: https://en.wikipedia.org/wiki/Speciation].
- **What it shows.** Isolation can arise as a by-product, with no selection to isolate; it works
  with drift or with adaptation to different environments.
- **What it does not show.** How common each route is in nature.

### 3.4 How long does speciation take?

- Three-spined sticklebacks diverged into freshwater populations over roughly 10,000 generations; in a
  laboratory Drosophila experiment, populations split by habitat preference became reproductively
  isolated after 35 generations [read: https://en.wikipedia.org/wiki/Speciation]. Polyploidy can
  produce instant isolation (more common in plants) [read: same]. Punctuations of about 50,000 to
  100,000 years are the fossil-record figure [read: Punctuated equilibrium page]. Debate: phyletic
  gradualism against punctuated equilibrium [read: Speciation page].
- **What it does not show.** One rate. The range runs from tens of generations (lab, polyploid) to
  millions of years.

### 3.5 Adaptive radiation and ecological opportunity

- **Claim (Schluter 2000).** A radiation shows four things: recent common ancestry, a trait-environment
  link, a fitness advantage of the traits, and a burst of speciation. Triggers: ecological opportunity,
  meaning loss of competitors or predators, a key innovation, or arrival in a new place [read:
  https://en.wikipedia.org/wiki/Adaptive_radiation]. In the page's account, population size grows,
  stabilising selection weakens, and competition promotes divergence.
- **Cases with numbers.** Darwin's finches: about 15 species from one ancestor that arrived perhaps 3
  million years ago. African cichlids: about 2,000 species; Tanganyika about 200; Malawi up to 1,000;
  Victoria once 500 or more, many lost after the Nile perch was introduced. Caribbean *Anolis*: over
  400 species; each Greater Antilles island evolved the same six ecomorphs independently (convergence).
  Hawaiian honeycreepers: more than 50 species before Polynesian settlement, 17 survive; silverswords 28
  species, up to about 6 million years old; lobelioids over 125 species [all read: same URL].
- **What it does not show.** Why some groups radiate and similar ones do not (the page names "key
  innovation" without a test of it).

### 3.6 Character displacement

- **Claim.** Where two similar species live together, they diverge in the trait they compete over.
  Lack: *G. fortis* and *G. fuliginosa* differ in beak size where they coexist and are intermediate and
  alike where each lives alone. Grants: a *G. fortis* population diverged from *G. magnirostris* in a
  year of low food. Sticklebacks in post-glacial western Canadian lakes: lakes with two species hold a
  limnetic and a benthic form with different size, shape and gill rakers, with selection against
  hybrids; one-species lakes hold an intermediate fish. Reproductive character displacement: Okinawa
  *Satsuma* snails differ in penis length where they overlap [all read:
  https://en.wikipedia.org/wiki/Character_displacement].
- **Criticisms.** In the late 1970s and early 1980s critics found early examples unconvincing (poor
  statistics, poorly justified characters) and thought it rare; a six-criteria framework followed and a
  single study rarely meets all six [read: same URL].
- **What it does not show.** That competition caused the difference rather than chance or habitat.

### 3.7 Sexual selection

I did not open a source on sexual selection and speciation. From memory: divergence of female preferences
and male signals can isolate populations quickly; cichlid colour and female choice are the usual case
[memory]. The Sympatric speciation page mentions female mate choice and male-male competition in African
Great Lakes cichlids [read: https://en.wikipedia.org/wiki/Sympatric_speciation] without numbers.

### 3.8 Hybridisation

- Hybrid speciation was once thought very rare. DNA work in the 1990s showed it is "somewhat common",
  especially in plants; in animals it is mostly homoploid (no change in chromosome number) and not very
  common. Cases: *Heliconius* butterflies (conclusion criticised), sunflowers (hybrid species show
  transgressive traits), the Daphne Major "Big Bird" lineage (described 2017, likely from an Espanola
  cactus finch male and a medium ground finch female in the early 1980s), the golden-crowned manakin
  (about 180,000 years ago), the Columbian mammoth (more than 420,000 years ago) [read:
  https://en.wikipedia.org/wiki/Hybrid_speciation]. Mariana mallard also thought to be hybrid [read:
  Speciation page].
- **What it does not show.** A percentage of species that are hybrid; the page gives none.

### 3.9 Ring species and their critics

Greenish warbler (Ticehurst 1938), Ensatina (Stebbins 1940s), Larus gulls (Dwight 1925). The gull case is
disputed ("the herring gull complex is not a ring species", 2004); Coyne judges Ensatina wrongly
classified; it is unclear any case has gene flow end to end. What rings show: speciation can be gradual
across neighbours; interbreeding is not transitive; Dawkins: space shows what time usually hides [read:
https://en.wikipedia.org/wiki/Ring_species].

---

## Question 4. Evolving together

### 4.1 Red Queen and arms races

- **Van Valen 1973.** The "law of constant extinction": a taxon's chance of extinction does not depend on
  how long it has existed. His proposed reason, the Red Queen idea: species compete in a zero-sum game,
  so each gain by one lowers others; every lineage must keep adapting to hold its place [read:
  https://en.wikipedia.org/wiki/Red_Queen_hypothesis]. The paper appeared in his own journal after he
  withdrew it over page charges [read: same].
- **Evidence.** High speciation rates often go with high extinction rates. In snails, clonal
  populations became more vulnerable to parasites over time and some disappeared while sexual ones were
  stable. A 2011 *C. elegans* and bacterial parasite experiment: self-fertilising populations went extinct,
  sexual ones kept pace [read: same].
- **Disputes.** Van Valen's own paper was about macroevolution, not sex; yeast outcrosses very rarely;
  *C. elegans* outcrosses about 1% in nature; a gecko study found sexual species had more mites, the
  opposite of the prediction; a plant disease-resistance review found no clear example; competing
  ideas: the "court jester" (physical environment drives diversity) and "Black Queen" (gene loss in
  communities) [read: same].
- **What it does not show.** That sex exists because of parasites; the page says species interactions
  usually select against sex in one analysis.

### 4.2 Frequency-dependent selection

- **Negative (rare type advantage).** Fitness falls as a type gets common: plant self-incompatibility
  alleles, honey-bee sex alleles, MHC variants, side-blotched lizard morphs [read:
  https://en.wikipedia.org/wiki/Frequency-dependent_selection]. This is a form of balancing selection.
  **Positive.** Warning colours and Muellerian mimicry: advantage grows with commonness [read: same].
- **Side-blotched lizards.** Three male morphs: orange (aggressive, large territories, many females),
  yellow (sneakers, mate when the orange male is away), blue (guards one or two females, beats yellow,
  loses to orange). Each beats one rival and loses to another, a rock-paper-scissors cycle. Sinervo and
  Lively (1996) modelled it; a 2012 study found two alleles, O and B, give three morphs, with orange
  males being OO and yellow males able to change to blue but not back [read:
  https://en.wikipedia.org/wiki/Side-blotched_lizard]. From memory, field data show morph frequencies
  rising and falling over a cycle of about 4 to 5 years [memory; the page gave none].
- **What it does not show.** Numbers in these pages are absent.

### 4.3 Evolutionary game theory and the ESS

- **Definition.** A strategy S is an ESS if for every alternative T, either S does better against S
  than T does against S, or they tie and S does better against T than T does against T [read:
  https://en.wikipedia.org/wiki/Evolutionarily_stable_strategy]. Every ESS is a Nash equilibrium but
  not the reverse [read: same URL].
- **Hawk-dove.** The page I opened carried none of the hawk-dove numbers; the following is
  [memory]. Contest over a resource worth V; fighting costs C; hawks always escalate, doves display
  and retreat. If C is greater than V, no pure strategy is stable and the population settles at a
  fraction V/C of hawks. With V = 2 and C = 4, half the population plays hawk [calc from memory formula].
  If C is below V, always-hawk is the ESS.
- **What it does not show.** That a population "reaches" the ESS (cycles are possible, as in the lizards);
  that behaviour is a single choice rather than a conditional rule.

### 4.4 Kin selection and reciprocity

- **Hamilton's rule (1964).** A gene for helping spreads when r × B is greater than C: relatedness times
  benefit to the recipient exceeds the cost to the actor, benefit and cost counted in offspring.
  Relatedness: siblings about 0.5, nephews 0.25, cousins 0.125 in an outbred diploid population [read:
  https://en.wikipedia.org/wiki/Kin_selection].
- **Evidence.** A 2014 review found predictions held across many social behaviours; red squirrels
  adopted related orphans only when rB > C [read: same URL].
- **Disputes.** Nowak, Tarnita and Wilson (2010) called inclusive fitness a limited domain and an
  "unnecessary detour"; over a hundred researchers rebutted in 2011. The page says the rule is presumed
  to hold for eusocial insects but "has never been demonstrated empirically" there [read: same URL].
- **Reciprocity** [memory]: helping can persist between non-kin if the same pair meets repeatedly (Trivers
  1971; Axelrod's repeated prisoner's dilemma). I did not open a page on it.
- **What it does not show.** Kin recognition is not needed; shared upbringing and familiarity can serve
  [read: same URL].

### 4.5 Life-history trade-offs

I did not read a general page. From the guppy case: high-predation guppies mature in 7 weeks (males) or
10 to 20 weeks (females) and have more, smaller offspring; low-predation guppies grow slower and
live longer by one measure; in the 2006 study, high-predation females' mortality rose at 6 months
against 16 months for low-predation females [read: https://en.wikipedia.org/wiki/Guppy]. These show a
trade between early breeding and later survival, which is a result of the environment's mortality.

---

## Question 5. Genetic algorithms against real genetics

### 5.1 Holland's algorithm, schema theorem, and criticisms

- **The algorithm.** Selection of fitter candidates, crossover (recombination), mutation; population of
  hundreds or thousands; elitism carries the best forward unchanged [read:
  https://en.wikipedia.org/wiki/Genetic_algorithm].
- **Schema theorem.** The expected number of strings matching a schema (a pattern of fixed and wild-card
  positions) in the next generation is at least its current count times the schema's fitness over the
  population average, times one minus the chance crossover or mutation breaks it; short, low-order schemata
  are less often broken. Assumes infinite population [read:
  https://en.wikipedia.org/wiki/Holland%27s_schema_theorem].
- **Criticisms.** It is an inequality and ignores schema members created by mutation or recombination
  of non-members; its disruption estimate is pessimistic; with finite populations, sampling error can
  carry the GA toward schemata with no advantage; because it holds for every problem, it cannot tell
  which problems a GA solves well, so it does not explain the GA's power; Altenberg showed it is a
  special case of the Price equation [read: same URL].
- **Building block hypothesis.** GAs work by finding and recombining short, low-order, high-fitness
  schemata; "no consensus on its validity" [read: Genetic algorithm page].
- **Other limits listed.** Costly fitness evaluation; poor scaling with number of changeable elements;
  convergence on local optima; unclear stopping rules; trouble with pass/fail fitness (no gradient);
  trouble with changing data because populations converge early; the No Free Lunch theorem; population
  drift when mutation is too low, premature convergence with too much recombination [read: same URL].
  The page lists remedies: niche penalties, hypermutation, random immigrants, speciation heuristics.

### 5.2 What a plain GA leaves out, and what each addition did

My summary line first: the reading below is built from search summaries and Wikipedia pages, not from the
primary papers. The sign of several effects is disputed.

- **No explicit fitness function in nature.** Real fitness is survival and offspring, produced by the
  organism's whole interaction with its world and by other organisms. Lehman and Stanley (2011) argued
  objective functions can mislead search through deception and proposed rewarding behavioural novelty
  alone. Their main experiment is a deceptive maze; novelty search reached solutions in significantly
  fewer evaluations than the objective, and also did better in biped walking; they note many points in
  the search space map to one behaviour, so novelty is often feasible; a blend of objective and novelty
  worked better than either in later work [snippet: search results,
  https://www.cs.swarthmore.edu/~meeden/cs81/f17/papers/lehman_ecj11.pdf; I did not open the PDF].
- **Neutral variation and neutral networks.** Wagner and collaborators argue robustness creates
  genotype networks (large connected sets of genotypes with one phenotype) that make new phenotypes
  reachable; genotype robustness and evolvability are antagonistic at the level of one sequence, while
  population-level processes matter more; in regulatory-network models, robustness may slow short-term
  innovation but long-term innovation needs the connected networks it creates. In EA work, evidence is
  mixed: Ebner and colleagues argue neutral-network extent shapes connectedness of the search space and
  so evolvability; Smith, Husbands and O'Shea found neutral drift can carry a search past a local
  optimum but found no evidence that evolvability itself changes during neutral epochs [snippet:
  search results on Wagner 2008 and Smith et al. ECAL 2001; neither opened].
- **Variable-length genomes, duplication.** The Lenski citrate event (a 2,933 bp duplication putting a
  transporter under a new promoter) is a real case of duplication giving a new function [read: LTEE
  page]. I did not open a source on variable-length genomes in GAs; from memory, NEAT and related
  methods grow networks by adding nodes and links [memory; not read]. Wikipedia's GA page says only
  that nature may sum steps from both parents and that inversion can reorder steps [read: Genetic
  algorithm page].
- **Indirect encodings and development.** Not opened. See `docs/research/51-how-genes-build-bodies.md`
  and `52-artificial-bodies-from-building-blocks.md`.
- **Diploidy, dominance, linkage.** Real recessive variants hide in carriers, which is why
  mutation-selection balance keeps them at about √(μ/s) rather than μ/s [read: Mutation-selection
  balance page]; a haploid GA has no such store. I did not open a source on what adding diploidy does
  to GA performance. Linkage maps and recombination hot spots: not opened.
- **Pleiotropy, epistasis, modularity.** If pleiotropy is confined to functional modules, a mutation
  affects fewer traits and adaptation is less constrained [read:
  https://en.wikipedia.org/wiki/Evolvability]. Kashtan and Alon (2005): networks evolved under goals
  that switch among combinations of shared sub-goals became modular and reused motifs; fixed goals
  gave highly optimal but non-modular systems; a later analytical study found varying goals can speed
  evolution a great deal; Friedlander, Mayo, Tlusty and Alon (2013) found product-rule mutations give
  modularity without changing goals and sum-rule mutations generally do not [snippet: search results,
  PNAS; full text not opened].
- **Evolvability itself.** Wagner defines it as heritable variation selection can act on, or the ability
  to acquire new survival-enhancing functions. Pigliucci sorts definitions by timescale. The page notes
  that the idea of evolvability as an adaptation is "often rejected": short-term selection for low
  variation can outweigh long-term benefit; counterpoints are hitchhiking mutator alleles under low
  recombination and models in which modularity brings evolvability. Robustness with recombination can
  store cryptic variation [read: https://en.wikipedia.org/wiki/Evolvability]. Dawkins 1988 and
  Pigliucci 2008 were not opened.
- **Sexual selection, spatial structure, coevolving environment.** For spatial structure: character
  displacement, ring species and sympatric races are spatial products (sections 3.2, 3.6, 3.9). For
  coevolution: the Red Queen results (4.1) and lizards (4.2). A GA with a fixed objective has no
  counterpart. I did not read an artificial-life paper that added these one at a time and measured the
  change; the comparison here is by analogy.

---

## End summary

### (a) The handful of quantities that govern how fast and how far a population can change

1. **s**, the advantage per generation: time to spread is about 1/s [calc]; a new mutation survives with
   probability about 2s [snippet: PMC2607448; read for the general form].
2. **Ne**, effective size: drift loses about 1/(2Ne) of heterozygosity per generation; neutral
   fixation takes about 4Ne; drift beats selection if s < 1/Ne [read: Genetic drift page]. Ne is usually
   about a tenth of the census [read: Effective population size page].
3. **μ**, mutation rate: supply of variants and the neutral substitution rate [read: Fixation page].
4. **h² (or G)**: how much of the variation can be passed on; R = h²S [read: Breeder's equation page].
5. **Additive variance in fitness**: Fisher's rate; zero variance means no selection response [read:
   Fisher page].
6. **Environmental change rate**: the finches' reversal and Lenski's constant environment show that
   when the target moves, the response reverses; when it stays, gains slow [read: Grant and LTEE pages].

### (b) How to measure change and tell selection from drift

- Measure change per generation in standard deviations (haldanes), so units and time scales compare
  [snippet: Hendry and Kinnison]. Compare rates only at similar intervals; rates fall as the interval
  grows [read: Rate of evolution page].
- Selection shows as a covariance between trait and fitness (the Price first term) with the response
  close to h²S: the finch response of 2006 was "close to the value predicted" [snippet: Grant 2006].
  Drift shows as changes that do not match the prediction, that differ randomly among replicate
  populations, and that grow with 1/Ne [read: Genetic drift page].
- Evidence for selection over drift: replicate populations moving the same way (guppies, sticklebacks,
  Anolis ecomorphs, the independent Cit+ re-evolution in Lenski's clones), direction that reverses
  with the environment (finches), and a predicted size of response.
- Warning: a stable mean does not prove no evolution (Price example) [read: Price page]; fitted
  power laws are fits, not limits [read: LTEE page].

### (c) What makes one population split into kinds

Divergent selection or isolated drift, plus a barrier that ends or cuts gene flow: geographic distance;
host or food shift with assortative mating (Rhagoletis, finch beak and song); disruptive selection on a
trait that also affects mating; incompatibilities that arise by alternative fixation (Dobzhansky-Muller);
polyploidy or hybridisation, which can isolate at once [read: Speciation, Bateson-Dobzhansky-Muller,
Sympatric speciation, Hybrid speciation pages]. Reinforcement can finish it. Ecological opportunity
(empty niches, lost competitors) raises the rate [read: Adaptive radiation page]. Time needed ranges
from tens of generations in the lab to about 10,000 generations for sticklebacks to 50,000 to 100,000
years in the fossil record [read: Speciation, Punctuated equilibrium pages].

### (d) What real inheritance has that a plain genetic algorithm lacks, and what each missing piece is known to do

| Missing piece | What is known |
|---|---|
| Neutral variation, genotype networks | Allows drift across the landscape and reaching new phenotypes; sign of the effect on evolvability disputed [snippet] |
| Diploidy and dominance | Stores recessive variants at about √(μ/s) [read] |
| Recombination | Lets cryptic variation be stored under robustness [read: Evolvability] |
| Modularity under changing goals | Modular networks and faster adaptation [snippet: Kashtan and Alon] |
| Duplication and variable length | Citrate use in Lenski clones [read]; effect in GAs not read |
| Objective-free search | Novelty search beat objectives on deceptive tasks [snippet] |
| Coevolving enemies, frequency dependence | Cycles, rare-type advantage, constant extinction risk (Red Queen) [read] |
| Spatial structure | Character displacement, ring species, local races [read] |
| Sexual selection | Not read |
| Gene regulation and development | Not read here; see notes 51 and 52 |

### (e) Open disputes

- How much molecular change is neutral, and what the "paradox of variation" implies [read].
- Whether Wright's shifting balance ever matters; the landscape metaphor itself [read].
- Whether Fisher's theorem is empirically testable [read].
- Whether Haldane's 2s is survival or fixation, and what offspring-variance to assume [snippet].
- Stasis: how common, its cause, and whether punctuation is more than relabelled multi-tempo change
  [read].
- Whether sympatric speciation is common; whether any ring species is real [read].
- How often hybridisation makes species in animals [read].
- Whether the Red Queen explains sex [read].
- Whether kin selection, or multilevel selection, is the better account [read].
- Whether the building-block hypothesis and the schema theorem explain GA power [read].
- Whether evolvability can be selected for, or only arises as a by-product [read].
- Whether Lenski's fitness curve is a power law with no limit [read].

*Not verified and to be checked before use:* the finch population counts and beak figures; Reznick's
guppy rates; the hawk-dove arithmetic; the Orr snowball rule; Lande's equation; Hunt 2007 on stasis; any
claim about sexual selection and speciation.
