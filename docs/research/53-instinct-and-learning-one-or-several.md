# 53. Instinct and learning: one material at two speeds, or several systems? (2 Dec 2026)

Web research only. Findings, not recommendations and not a design. The question tested: the lead's proposal that instinct and learning are "one inherited material at two speeds", meaning an inborn leaning from what is sensed to what is done, set by the genes at birth, then adjusted by experience in life, with how much each leaning can change itself inherited.

Source marks:
- **[read: URL]**: I opened the page and the reader returned it saying so.
- **[snippet: URL]**: seen only in a search summary; weaker.
- **[memory]**: recalled, not confirmed this session.
- **[calc]**: my arithmetic from a cited number.

A caution that applies to every "read": the fetch tool passes the page to a small model and returns its answer. "Read" means the page text was given to a reader who reported this, not that I saw each line. Several of the readers also told me what a page did NOT contain; I report those gaps.

What the project already holds and I do not repeat: the Brelands' instinctive drift and Garcia and Koelling in outline (file 10, 1.5), Dayan, Niv, Seymour and Daw's Pavlovian bias formula (file 10), Winding's larval connectome numbers and the idea that most descending neurons sit within two hops of both inborn and learned valence (file 47, 3.1), Eschbach 2020's convergence feedback (file 47, 3.2), Aso's mushroom-body output valence (47, 3.3), Zador's genomic bottleneck as a name (file 47), Daw, Niv and Dayan's habit and foresight arbitration and Collins and Cockburn's warning that the "two systems" axes are blurry (file 16, 1.7), and the devaluation, habit and incentive-learning results (file 09, section 3). Where I add to these I say so.

Pages that would not open are listed at the end. The PubMed Central site and several eLife, Nature and Springer pages blocked the reader partway through the session, so some key papers (Weber et al. 2013, Fehér et al. 2009, Robinson and Barron 2017, Dochtermann et al. 2019, Hoekstra and Robinson 2022, Mets and Brainard) are known to me only from search summaries and memory. I say which.

---

## PART 1. How genes specify behaviour

### 1.1 The size problem: Zador 2019

**Claim.** The genome cannot list the connections, so it must carry rules that generate wiring. Most animal behaviour is innate in the sense of being built into structured connectivity at birth, which lets animals learn fast. The genome has about 3 x 10^9 nucleotides, roughly 1 GB. A human brain has about 10^11 neurons and over 10^3 synapses per neuron, so about 10^14 connections. At about 37 bits per synapse that is about 3.7 x 10^15 bits, at least six orders of magnitude more than the genome holds even if it were all used for wiring. C. elegans has 302 neurons and about 7,000 synapses, wiring largely the same across individuals of an inbred strain, so it could be close to an explicit lookup table. The paper's examples of rules are a grid rule (connect to the four nearest neighbours) and the repeating cortical microcircuit. It calls the bottleneck a regulariser [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC6704116].

**Disputed or limited.** It is a perspective, not an experiment. The bit counts are approximate and may be underestimates because synaptic strength also needs bits. The reader reports that the paper itself says the specific innate wiring rules that matter have not been identified, and that "bottleneck as regulariser" is a hypothesis [read: same].

**Does NOT show.** That innate and learned behaviour share circuits. A genome too small for explicit wiring is equally consistent with innate circuits made by rules and learned circuits made by plasticity sitting in separate places. It also does not show what fraction of a brain's synapses are specified by rule versus left to activity; it gives an argument for "not all of them", nothing more.

### 1.2 Wiring is not fully specified even in the worm

- Witvliet et al. 2021 reconstructed whole brains of eight isogenic C. elegans at different larval and adult stages. Brain geometry stays stable from birth to adulthood; chemical synapse wiring changes on top of it; connections between individuals differ "substantially"; the authors classed connections as stable, developmentally dynamic or variable. Gap junctions were not included. The search summary did not give the proportions [snippet: https://pmc.ncbi.nlm.nih.gov/articles/8756380; and https://samuel.physics.harvard.edu/publications/connectomes-across-development-reveal-principles-brain-maturation].
- So in the animal with the most nearly fixed wiring, individuals of one genome still differ in a share of connections. I could not obtain the share.
- The fly mushroom body is the opposite case. Each Kenyon cell draws on a small set of projection neurons that "cannot be assigned" to a group by any biological characteristic; sampling looks random, with some projection neurons over-represented; theory says random sampling helps separate odours. By contrast the lateral horn is "invariant circuitry" thought to support innate behaviour, and Frechter et al. 2019 found lateral horn neurons are better odour categorisers than projection neurons, "likely" through stereotyped pooling of related inputs [snippet: search summary naming Caron et al. 2013, Frechter et al. 2019 eLife and Dolan et al. 2019 eLife; pages https://pmc.ncbi.nlm.nih.gov/articles/PMC4148081, https://elifesciences.org/articles/44590].

**What this says plainly.** Specification is not an on/off property of a whole animal. In one brain, one region is wired by dense rule (lateral horn) and a neighbouring region by loose rule plus plasticity (mushroom body). That is evidence about where the specification is dense, not about whether inborn and learned share a material (see Part 3).

### 1.3 Worm: one amino acid, npr-1

De Bono and Bargmann 1998: two NPR-1 neuropeptide receptor forms differing at one residue occur in wild isolates; 215F only in social (aggregating) strains, 215V only in solitary strains. A 215V transgene made a social wild strain feed solitarily; deleting npr-1 makes worms aggregate, so the valine receptor normally suppresses aggregation. A 2003 paper found FMRFamide-related peptides (flp-18, flp-21) are the ligands and that the dominant 215V form likely arose from an ancestral 215F gene. A review notes the lab strain N2 carries a lab-derived npr-1 variant, possibly fixed by selection against aggregation during culture [snippet: search summary naming https://pubmed.ncbi.nlm.nih.gov/14555955/ and https://www.nature.com/articles/nature01169; I did not open the 1998 paper].

**What it shows.** A single coding change in a receptor can switch a whole behaviour (group versus solitary feeding and the oxygen and food response linked to it [memory]). The change is in a gain on an existing sensory-to-action route, not in new wiring.

**Does NOT show.** That the receptor is where "the instinct" is stored. It is a switch in the gain of the sensing circuit. Feeding choice in worms is also modifiable by experience (worms learn to avoid pathogens [memory]), so npr-1 says nothing about learning.

### 1.4 Fly: the foraging gene (rover and sitter)

The gene "for" encodes a cGMP-dependent protein kinase (PKG). Larvae with the rover allele have longer foraging paths on yeast paste than larvae homozygous for the sitter allele; rovers have higher PKG activity; losing expression reduces path length. Sokolowski, Pereira and Hughes 1997 linked density-dependent selection to shifts in the sitter allele; Fitzpatrick et al. 2007 reported the polymorphism may be kept by negative frequency-dependent selection during larval competition, an effect that disappears at high resources [snippet: search summary naming https://pmc.ncbi.nlm.nih.gov/articles/PMC23828, https://pmc.ncbi.nlm.nih.gov/articles/PMC46650, https://rowe.eeb.utoronto.ca/wp-content/blogs.dir/8/files/sites/5/2012/10/Fitzpatrick-et-al-2007-Nature.pdf; no natural allele frequency number came back].

From memory [memory]: "for" also affects learning and memory in adult flies (sitters and rovers differ in some memory forms), and the honeybee "for" ortholog's expression rises as workers move from nursing to foraging. I did not confirm either this session.

**What it shows.** A gene in a signalling pathway (PKG) can set how far a larva roams, and is kept in the wild by selection. A single locus that tunes a behavioural parameter exists.

**Does NOT show.** That PKG is the "instinct". The same gene affects a behaviour and, by my memory, learning, which would favour a shared-molecular-machinery reading, but I have not confirmed it.

### 1.5 Mouse: burrow architecture (Weber, Peterson and Hoekstra 2013)

Oldfield mice (Peromyscus polionotus) dig long burrows with an escape tunnel; deer mice (P. maniculatus) dig short ones without. F1 hybrids build complex burrows, so the alleles are largely dominant; tunnel length segregates in the second generation as a complex trait with at least three independent regions; presence of an escape tunnel maps to a single locus; the two traits segregate independently, which the authors read as separate behavioural "modules" [snippet: search summary of https://www.nature.com/articles/nature11816 and https://hoekstra.oeb.harvard.edu/publications/discrete-genetic-modules-are-responsible-complex-burrow-evolution-peromyscus; I could not open the paper (Nature redirected, the Harvard page returned 403, the Reed PDF came back unreadable)]. A press summary says four regions on separate chromosomes [snippet: https://www.nationalgeographic.com/science/article/genetics-burrowing]; I treat that as secondary.

From memory [memory]: the species were reared in the lab, and burrowing was shown with naive animals, which is why it counts as innate; the trait was not mapped to a gene in the 2013 paper. A later Hoekstra-lab paper tied the parental nest-building difference to vasopressin (Bendesky et al. 2017) [memory].

**What it shows.** A complex species-typical act (digging a tunnel of a set length plus an escape tunnel) is carried by a small number of genomic regions, each controlling a separable part of the act, and inherited in a roughly Mendelian way between species.

**Does NOT show.** What the genes do in the brain, whether burrowing can be changed by experience, or which cells hold the "tunnel length" setting. It says the act is genetically modular; it says nothing about the circuit.

### 1.6 Voles: pair bonding and the vasopressin receptor

- Prairie voles pair bond: males keep contact with a mate, huddle, groom and share the nest. In male prairie voles the vasopressin receptor gene has a longer segment than in the montane vole [read: https://en.wikipedia.org/wiki/Prairie_vole]. The page does not name V1aR and says only that much work is needed to ask how far vole results apply to other species.
- Lim et al. 2004 (Nature 429:754): a viral vector raised V1aR expression in the ventral forebrain of meadow voles, a promiscuous species; the treated animals spent more side-by-side time with a partner, and the authors say the preference was not general sociality. Prairie and pine voles have an expanded repeating microsatellite DNA in the 5' regulatory region of the gene while the coding sequence is over 99% conserved across vole species [snippet: search summary naming https://www.nature.com/articles/nature02539.pdf, https://pmc.ncbi.nlm.nih.gov/articles/PMC6762997; I did not open the paper].
- From memory [memory]: later work found knockouts and microsatellite effects less clean than the first claim, and that pair bonding in prairie voles is a learned partner preference formed during mating; oxytocin and dopamine also matter. Mark as untested here.

**What it shows.** A change in the amount of one receptor in one region can move a social behaviour toward the bonded form; the genes change expression, not coding.

**Does NOT show.** That the receptor holds the "inborn leaning". Pair bonding is a learned attachment to an individual, so the voles show the genes acting on the machinery of learning (what gets bonded) rather than on a fixed action. This is a case where the genetic setting and the learned content use the same circuit, but the evidence is that the receptor sets how strongly learning sticks, not that it stores a leaning.

### 1.7 Fruitless and courtship

- The fruitless gene has at least four promoters and alternative splicing; females that produce the male splice product behave as males; males without it do not court and are infertile; about 2,000 brain neurons express it; "fruitless expression is sufficient to instruct sexually dimorphic connectivity" (the page's phrase); mutations can disrupt each step of courtship, some alleles change sexual preference. It "has no obvious mammalian homolog" and the page says it controls hundreds of other genes [read: https://en.wikipedia.org/wiki/Fruitless_(gene)].
- Demir and Dickson 2005: masculinising or feminising the FruM neurons in the other sex was largely enough to produce male courtship, so the neurons are sufficient as well as necessary [snippet: https://pubmed.ncbi.nlm.nih.gov/15959468/].
- Caveats: a 2021 eLife paper argues fruitless changes the kind of courtship a male shows over his life, not just on and off; a 2007 PNAS study found different sub-groups of FruM neurons control sexually dimorphic aggression, with some lines showing male courtship but female aggression in a switched female [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7861613, https://pmc.ncbi.nlm.nih.gov/articles/PMC2148331].
- From memory [memory]: male flies also learn in courtship (rejection by a mated female suppresses later courtship, a form of courtship conditioning) and this uses the mushroom body. Not checked.

**What it shows.** The cleanest case of genes specifying behaviour through wiring: a transcription factor decides which cells exist and how they connect, in a set of about 2,000 neurons; a whole behaviour pattern follows.

**Does NOT show.** That courtship cannot be changed. It specifies a circuit's existence and sex; if courtship conditioning is correct, the same animal also changes it by experience, probably through a different region.

### 1.8 Honeybee hygienic behaviour

Rothenbuhler 1964 proposed two genes, one for uncapping cells with dead brood and one for removing the dead pupa. Lapidge et al. 2002 instead found a pattern involving about seven loci. Oxley, Spivak and Oldroyd 2010 found three loci affecting the chance a worker is hygienic at all, two affecting uncapping only and one affecting removal only (one review summarises as six quantitative trait loci); a reviewer notes the 2002 and 2010 studies cannot be directly compared because the genetic maps differ. Spötter et al. 2016 ran an association study on 122 case and 122 control colonies with a 44,000-SNP array for a Varroa-specific defence; Gempe et al. 2016 found 501 genes expressed differently in the brains of hygienic versus non-hygienic workers in one comparison and 342 in another [snippet: search summary naming https://pmc.ncbi.nlm.nih.gov/articles/PMC4885239, https://academic.oup.com/jhered/article-pdf/107/3/220/19576200/esw005.pdf, https://link.springer.com/doi/10.1007/s00114-002-0371-6, https://pmc.ncbi.nlm.nih.gov/articles/PMC6447389; none opened].

**What it shows.** The textbook "two gene" case fell apart on a bigger sample: the behaviour is split into stages, but each stage has several small-effect loci and a whole-brain expression footprint. It is also a threshold behaviour: "task thresholds" is the title of a six-QTL paper [snippet: the bib-bvb catalogue record in the same search], meaning the genes set how easily a worker responds, not whether she can.

**Does NOT show.** What the loci do. And the behaviour works through a threshold, which is a gain-like setting, again not a stored response.

### 1.9 How heritable is behaviour in general

- Dochtermann and colleagues 2019 (Journal of Heredity): a meta-analysis found an average behavioural heritability of 0.235, similar to physiological and life-history traits; no effect of phylogeny; repeatability sets an upper bound for heritability. One translated abstract says migration behaviour had the strongest heritability, which I did not confirm in English. Dochtermann, Schwab and Sih 2015 argue heritability of behaviour is often moderate to low but that of "personality" is much higher [snippet: search summary naming https://hal.inrae.fr/hal-03955422v1/file/Dochtermann_etal_JoH_2019.pdf; the PDF returned an access-denied page]. The figure 0.235 is from the search summary only.
- Hoekstra and Robinson 2022 (PNAS 119:e2122154119) review burrowing in deer mice and honey bee division of labour; they note that behavioural transcriptomics does not necessarily address inherited differences [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9335337; not opened].

**What it shows.** A fifth to a quarter of the variation in behaviour between individuals tracks genes on average; the rest is environment (including learning) and noise. The variation is wide across behaviours.

**Does NOT show.** What the other 76% is made of, or whether the heritable part is "instinct". Heritability describes variation in a population, not how much of one animal's behaviour is built in. A trait with heritability 0.2 can still be wholly dependent on a genetic mechanism in every individual.

### 1.10 Part 1 in one paragraph

Across worm, fly, bee and mouse, the known cases of a gene affecting behaviour fall into three kinds: (i) the gene changes a gain or threshold in an existing route (npr-1, foraging PKG, hygienic thresholds, V1aR expression); (ii) the gene fixes which cells exist and how they connect (fruitless); (iii) many small-effect regions together shape a complex act (burrows, hygiene). In none of the cases I could open is a behaviour stored as a table of "this input gives that act". The inherited thing is an architecture plus settings.

---

## PART 2. Evidence for separate systems

### 2.1 Pavlovian, habitual and goal-directed control as distinct circuits

Dolan and Dayan 2013 [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC3807793; first 100,000 of about 183,000 characters]:
- Rodent work ties a dorsomedial striatal circuit to goal-directed control and a dorsolateral circuit to habits. Dorsolateral lesions preserve goal-directed behaviour; dorsomedial lesions give early habits; control shifts from dorsomedial toward dorsolateral with training.
- Prelimbic cortex lesions abolish sensitivity to outcome devaluation and contingency degradation; infralimbic inactivation affects expression of habits; selective infralimbic lesions leave goal sensitivity intact while selective prelimbic lesions remove it. The authors read this as a double dissociation.
- Pavlovian: specific Pavlovian-instrumental transfer looks model-based and general transfer model-free; the amygdala is implicated; instant Pavlovian revaluation occurs in decorticate animals, which suggests it does not depend on ventromedial prefrontal cortex.
- Systems are described as operating in parallel and competing, with cooperation also proposed (model-based processes may train model-free values by replay). Dopamine is implicated in both.
- Disputed: how control is allocated when the systems disagree; whether ventral striatal prediction errors are model-free only; Simon and Daw's spatial task put model-based values in the putamen, which conflicts with the usual split; whether rat infralimbic cortex has a primate homolog; whether Pavlovian and instrumental model-based predictions are the same thing [read: same].

**What it shows.** In rats, lesions to different regions remove different kinds of control, so "goal-directed" and "habit" are carried by at least partly different tissue. A Pavlovian valuing process survives removal of the cortex.

**Does NOT show.** That Pavlovian responses are the "inborn" system and the others the "learned" one. All three are learned with experience in the lab results above (devaluation, overtraining are learned effects). The innate part of the Pavlovian system, what the unconditioned responses are, is a separate matter. Also file 16 already records Collins and Cockburn's point that two axes oversimplify, and I add only that Dolan and Dayan themselves list unresolved arbitration and unresolved anatomy.

### 2.2 Innate defence circuits versus learned fear

- Evans et al. 2018 (Nature): escape probability and vigour scale with threat saliency; deep medial superior colliculus neurons track threat saliency and predict escape; dorsal periaqueductal grey glutamatergic neurons encode the decision to escape and its vigour [snippet: https://link.springer.com/article/10.1038/s41586-018-0244-6; author names not in the summary, attribution is my inference].
- Yilmaz and Meister 2013: an overhead expanding dark disc reliably produced escape or freezing in mice; the probability of each depended on stimulus parameters; a black looming disc was more effective than related displays. The authors call it innate; the summary did not state "no learning" and I did not confirm it [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC3809337].
- A 2018 Nature Communications paper reports parvalbumin colliculus neurons drive the escape versus freeze split, with separate pathways for each [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC5964329].
- Watson et al. 2016 (J Neurosci): 17 male rats, single units and field potentials in dorsal and ventral PAG, with neck EMG. Innate fear (cat odour) drove dorsal PAG units more than ventral (z about 2.7 versus 0.9). For a conditioned tone, the field response fell about 40% from early to late extinction. In late extinction 57% of dorsal units (16 of 28) and 41% of ventral units (9 of 22) were still excited ("extinction resistant"). Ventral PAG bursts lasted about 1 to 2 seconds while freezing lasted at least 18 seconds, so other structures keep the freeze going. Correlational only; no lesions or stimulation; only males; innate fear was always tested after conditioning [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC5157112].
- A summary says the dorsal and ventral PAG are embedded in separate networks, coordinating innate and conditioned freezing respectively [snippet: the same search, describing Watson et al.]. The paper I read (the same one) reports the data above; its own claim is cautious, and I read it as "partly different tissue", not a clean split.

**What it shows.** There is a sub-cortical route (colliculus to periaqueductal grey) that produces escape and freeze to innate cues without cortex, and learned fear (amygdala route, from file 47 section 2.3 and memory) uses the same final output tissue, the periaqueductal grey, with graded overlap between its dorsal and ventral parts. File 47 holds the defence ladder; here the new point is that the same output region is shared.

**Does NOT show.** That innate and learned fear are carried by physically separate cells. Watson's data shows overlapping populations with a bias, in a correlational design. Whether the same PAG cell can be driven by both an innate cue and a learned tone I did not find.

### 2.3 Fixed action patterns

- A fixed action pattern is a stereotyped, species-typical sequence set off by a sign stimulus, produced by an innate releasing mechanism and run to completion once released; Lorenz gave six traits (stereotyped, complex, species-characteristic, released, triggered, independent of experience). The greylag goose rolls a displaced egg with the underside of the bill and keeps the motion going after the egg is taken away; it also retrieves golf balls and oversized models. Male sticklebacks attack crude models with a red underside. Gull chicks peck a red mark; exaggerated sign stimuli are supernormal. Four exceptions are listed: lower threshold after a long gap, vacuum activity (ring doves courting a hand), displacement behaviour, and graded responses [read: https://en.wikipedia.org/wiki/Fixed_action_pattern]. The page says nothing of modern criticisms; I note from memory [memory] that the "runs to completion" and "independent of experience" parts have both been softened since (the pattern is often stopped or adjusted by feedback, and the response to the stimulus is often refined by experience). Not checked this session.
- Tinbergen and Perdeck's herring gull chick results, and Hailman on laughing gulls, rest on colour cardboard models; Hailman 1962 counted pecks at coloured models by method of Tinbergen and Perdeck [snippet: https://sora.unm.edu/sites/default/files/journals/auk/v079n01/p0089-p0098.pdf].

**What it shows.** Some actions are triggered by a narrow part of the input, run as a unit and can be set off by a model that beats the real thing. That is as clear a case of "inborn leaning from sensed to done" as exists.

**Does NOT show.** That such a sequence is unchangeable; that it uses its own tissue; or any circuit. Ethology gave a behavioural description, not the circuit.

### 2.4 Instinctive drift and preparedness

- Breland and Breland: over half the chickens trained to stand on a platform developed unplanned scratching or pecking; raccoons trained to deposit coins dipped and rubbed them, which the page links to food washing; pigs dropped, pushed and flung coins, like rooting; a basketball task did not produce the drift. The Brelands called it a failure of conditioning theory; the page frames it as the innate response overriding the learned one [read: https://en.wikipedia.org/wiki/Instinctive_drift]. The page gives no Pavlovian reading; file 10 already holds Dayan et al.'s Pavlovian-bias account.
- Taste aversion: Garcia's irradiation experiments (rats later avoided sweetened water after one pairing); learning with long delays; poor learning to a light-and-noise cue; common vampire bats do not learn taste aversions, a possible fit to a blood-only diet; many scientists doubted it as it conflicted with the "any stimulus can be paired with any other" view; the page says results were replicated and that stimulus matters [read: https://en.wikipedia.org/wiki/Conditioned_taste_aversion]. It gave no hours and did not discuss birds. From memory [memory]: quail learned aversions via sight where rats learned via taste (Wilcoxon et al. 1971), which fits "what is easy to learn depends on the species' diet and senses".
- Seligman's preparedness, and Ohman and Mineka 2001's evolved fear module: learned fear of snakes and angry faces resists extinction while fear of flowers or happy faces extinguishes fast; the main alternative is Davey's expectancy bias account; reviews of Seligman's predictions found mixed support [snippet: search summary naming https://en.wikipedia.org/wiki/Preparedness_(learning), https://pmc.ncbi.nlm.nih.gov/articles/PMC2757724; I did not open them; the first Wikipedia address I tried returned not found].

**What it shows.** Which associations form easily, and which actions the training bends toward, depend on the species' inherited tendencies, not only on reward timing. Learning is not equally easy for all stimulus-act pairs.

**Does NOT show.** That "learning is a separate faculty with innate content stacked on top", or the reverse. The same facts fit one plastic circuit with unequal starting weights, or two systems with a bias term. The data are behavioural. Preparedness in humans is contested.

### 2.5 Imprinting and sensitive periods

- Lorenz: incubator-hatched geese imprinted on the first suitable moving stimulus within about 13 to 16 hours after hatching. The page gives no period for ducklings or chicks, does not describe the innate predisposition, and says nothing on reversibility. Sexual imprinting: male zebra finches appear to prefer mates resembling the female who reared them [read: https://en.wikipedia.org/wiki/Imprinting_(psychology)].
- Song sparrow type work (Marler): white-crowned sparrows have a sensitive period for song acquisition roughly day 10 to 50 after hatching, an inborn predisposition to learn their own species' song, and birds deafened after exposure to normal song but before about day 150 fail to develop melodic song; single phrases and even reversed song drew vocal responses as strongly as normal song from fledglings [snippet: search summary naming https://web.stanford.edu/group/stanfordbirds/text/essays/Vocal_Development.html and https://pmc.ncbi.nlm.nih.gov/articles/PMC34308]. Zebra finches are close-ended learners (limited to the first year); canaries are open-ended; birds raised away from adult males still sing "isolate song", which resembles wild song but is less complex and different [read: https://en.wikipedia.org/wiki/Bird_vocalization]. The page did not mention Marler's phrase "instinct to learn".

**What it shows.** What is inherited is (i) a readiness (to follow a moving thing, to attend to conspecific song), and (ii) a time window in which experience writes in. After the window the content is hard to change in close-ended learners. This is an inherited setting of when plasticity is high.

**Does NOT show.** That the window closes by a mechanism common to all learning; the same animal learns other things throughout life.

### 2.6 What the separate-systems side amounts to

Where the evidence for separate systems is strongest (lesions that remove goal-directed but not habit control; colliculus-PAG escape without cortex), it concerns different kinds of control, and in rodents the dissociations are about learned control types, not about "innate" versus "learned". The evidence for the innate half being a physically separate system is mostly behavioural description (fixed action patterns, preparedness) with the circuits of only a few cases known (looming escape, defence ladder).

---

## PART 3. Evidence for a shared substrate

### 3.1 Fly larva: learned and innate valence meet on the same cells

Eschbach et al. 2021 (eLife 10:e62567), electron microscopy of the Drosophila larva [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC8616581; first 100,000 of about 319,000 characters]:
- They reconstructed all 24 mushroom body output neurons (MBONs, which carry learned valence) in both hemispheres, 167 homologous pairs of second-order neurons downstream (MB2ONs), and 22 pairs of lateral horn neurons (LHNs, innate) downstream of the projection neurons for the attractive odour ethyl acetate.
- 44 MB2ONs get both lateral horn and mushroom body input ("convergence neurons"). Of 66 MB2O types receiving convergent MBON input, 13 integrate MBONs of the same valence and 27 of opposite valence; in 18 of those 27, one valence excites and the other inhibits. A predicted positive-valence subtype (N = 10) gets excitation from positive-valence MBONs and inhibition from negative ones. Of MB2ONs, 40 feed back directly onto modulatory neurons and 58 by two steps.
- Behaviour: the lateral horn pathway excites these neurons in naive larvae; the mushroom body adds excitatory and inhibitory input; the authors propose learning shifts the excitation-inhibition balance on these cells and so changes turning. Calcium imaging of MBON-m1 and CN-33 supports this; pairing ethyl acetate with optogenetic punishment reversed approach to avoidance.
- Limits as stated: no driver lines for most LHNs and convergence neurons, so only two of the roughly ten predicted positive-valence convergence neurons were tested; neurotransmitters of LHNs unknown so the predicted signs are unverified; wide variation between larvae; silencing MBON-m1 did not significantly impair navigation, possibly through redundancy with about ten similar types; some functional links may be indirect [read: same].

**What it shows.** Learning in this animal does not overwrite the innate pathway. It acts by shifting the balance of an added input on neurons that already receive the innate input. The innate route is still present and acts alone in naive larvae. This is the strongest case I found for "same output neurons, two inputs", and it fits the lead's picture in the narrow sense that learning is a modulation of weights on an inborn route's targets.

**Does NOT show.** Weights onto the same output cells is not weights on the same connections. The innate input (lateral horn) and the learned input (mushroom body) arrive over different synapses on the same cell, and the learned one is carried by a structure that exists for learning. The "two speeds" are in two sets of synapses, not one adjustable synapse set; the modifiable one has no inborn leaning built in at the Kenyon cell stage (Part 1.2: random sampling). Also, only larvae and one odour class; the authors could test two of about ten cell types.

File 47 3.2 already holds Eschbach 2020 and Winding's two-hop number; the new content here is the counts of same-valence and opposite-valence convergence and the excitation-inhibition sign pattern.

### 3.2 Adult fly: mushroom body gating of innate behaviour

From file 47 3.3 (the 2024 review of the mushroom body as a state integrator): it "argues against a strict split between memory and instinct", since the mushroom body also regulates innate behaviours (odour and cold avoidance) according to need, and the lateral horn works with it under hunger; authors say the mechanisms of state-dependent change "remain largely elusive" and one imaging study suggests walking drives dopamine cells, which would challenge a pure valence reading. I add nothing beyond the note except to flag that this is a review's reading, not a test.

### 3.3 Birdsong: inborn template, learned content, and what converges

- Fehér et al. 2009 (Nature 459:564): zebra finches reared in isolation sing atypical song; in tutor-pupil chains and in an isolated semi-natural colony, juveniles copied isolate tutors but altered features, the changes accumulated, and song evolved toward wild type in 3 to 4 generations; new syllable types appeared in the colony with females present and not in one-to-one tutoring. The authors model song culture as a multigenerational phenotype partly encoded genetically [snippet: search summary naming https://repository.cshl.edu/id/eprint/25834/ and https://academicworks.cuny.edu/cc_pubs/193; the paper itself would not open].
- Diez and MacDougall-Shackleton 2020: lineages founded with wild-type, isolate or other-species song converged on wild-type features "within two generations", suggesting experience-independent biases act even without wild-type song [snippet: https://ir.lib.uwo.ca/brainpub/1138].
- Fehér et al. 2017 (Phil Trans B): isolate birds' syllables cluster slowly and never reach wild-type category sharpness by day 120, lagging self-tutored and wild-type birds by about 10 days; 12 self-tutored, 12 isolate and 8 wild-type birds from 12 brother pairs; self-tutored birds were closer to wild-type but some features (amplitude, entropy) stayed nearer isolates. The paper does not measure generations to wild type [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC5124078].
- Mets and Brainard 2017/2018 (PNAS 115:421): Bengalese finches tutored with a synthetic medium-tempo song sang tempos spread widely and tied to their fathers' tempos though they had never heard the fathers; heritability depended strongly on the quality of experience; an eLife 2019 follow-up reports "synergistic" gene by experience interaction [snippet: search summary naming https://pmc.ncbi.nlm.nih.gov/articles/PMC5777042 and https://elifesciences.org/articles/47216; neither opened].

**What it shows.** The gene-set bias and the copied content act together on one output (the song), and the bias is measurable: isolate song drifts toward the species pattern over generations of copying, and the size of genetic effect on a song feature depends on tutoring. That is evidence that a heritable leaning is expressed through the learning process, not beside it, and that the "how much experience can change it" setting differs by feature.

**Does NOT show.** That one circuit is both template and learner. Where the inborn bias sits in the brain is not stated in any source I read. The "3 to 4 generations" figure is from a search summary only; and Diez and MacDougall-Shackleton say two generations in a different design. The two do not agree on the number and both rest on small, lab-founded lineages.

### 3.4 Robinson and Barron 2017: instincts as learned responses made inborn

A Science Perspective (vol. 356, pp. 26-27). The proposal: instincts may evolve from learning and share cellular and molecular mechanisms with it; epigenetic inheritance is the candidate route; selection could act on the epigenetic mechanisms. The summary says the authors concede that no mechanism converting epigenetic marks to DNA changes is known. Tierney proposed in 1986 that instincts evolve from behavioural plasticity, but it was not widely accepted, partly for lack of a mechanism; one reviewer called promoting it before data existed irresponsible and another said the core ideas were old [snippet: search summary naming https://lab.igb.illinois.edu/robinson/sites/lab.igb.illinois.edu.robinson/files/inline-files/EpiInstinct.pdf, https://phys.org/news/2017-04-biology-professors-instincts-evolved.html and https://the-scientist.com/notebook/the-evolutionary-roots-of-instinct-31217; the PDF address returned a redirect and then not found, so I did not read it].

**What it shows.** That the question the lead asks is a live, published hypothesis with a proposer, a named lineage (Tierney, Waddington), and critics. It is a hypothesis piece, not a data paper.

**Does NOT show.** Anything about the lead's two-speeds claim being true. It claims "same mechanisms", at the cell and molecule level, and gives no case where the inborn version was shown to run on the same circuit as the learned precursor.

### 3.5 Genetic assimilation and the Baldwin effect

- Waddington 1942: ether on Drosophila embryos gave a second thorax in some; flies with wing-like halteres were bred for about 20 generations and the trait then appeared without ether. 1953: heat shock gave the cross-veinless phenotype in about 40% before selection; after several generations of selection it appeared without heat. Dobzhansky and Mayr read it as selection of standing variants (a threshold model); Waddington did not reject the threshold reading, calling it a "told to the children" version. Fanti et al. 2017 sequencing found the wing phenotypes came from new mutations (small deletions and transposable element insertions mobilised by heat). George Williams argued assimilation costs the earlier adaptive plasticity, a net loss; a 2023 transcriptomic analysis found assimilation of gene expression in environmental adaptation to be rare. The page lists no animal Baldwin-effect examples, and says the Baldwin effect may increase plasticity and shift the mean while assimilation decreases plasticity without changing the mean [read: https://en.wikipedia.org/wiki/Genetic_assimilation].

**What it shows.** In flies a trait first induced by environment can become inborn under selection in tens of generations. That is a morphological trait, not a behaviour.

**Does NOT show.** Any behaviour becoming an instinct that way in a real animal. I found no behavioural case with the mechanism known. The note that assimilation lowers plasticity is a direct contrast to the lead's claim that "how much each leaning can change is itself inherited": in the assimilation case, the amount of change is what is lost, which is consistent with the lead's claim (plasticity is inherited and can be selected away) but says nothing about being set per pathway.

### 3.6 What the shared-substrate side amounts to

The best evidence is (a) larval convergence of innate and learned valence on the same output cells, (b) the song bias acting through copying, (c) hypothesis pieces on instincts descending from learned responses. None shows one synapse set carrying both at different speeds. All show shared outputs and shared genes acting on both.

---

## PART 4. How fixed is "fixed"

### 4.1 Even a reflex is modifiable: Aplysia gill withdrawal

- Gill and siphon withdrawal retracts the siphon and gill; a touch to the siphon excites sensory neurons that release glutamate onto gill motor neurons. Habituation (repeated touch weakens the reflex) is best explained by presynaptic depression at that synapse, though Glanzman's later work argues long-term habituation also depends on postsynaptic glutamate receptors; a tail shock activates serotonin interneurons acting on the sensory neuron terminals, raising cAMP and PKA and glutamate release (sensitisation); other loci are involved in dishabituation. The nervous system is about 10,000 neurons by one source [snippet: search summary naming https://pmc.ncbi.nlm.nih.gov/articles/PMC6782414, https://opentext.uoregon.edu/neurobiology/chapter/molecular-mechanisms-of-memory-aplysia-2/; the reader found the Wikipedia article gave about 20,000 neurons and no quantified habituation, so the two counts differ and I did not reconcile them [read: https://en.wikipedia.org/wiki/Aplysia]].
- From memory [memory]: long-term habituation reduces, and long-term sensitisation increases, the number of sensory neuron terminals, by tens of percent (Bailey and Chen). Not confirmed.

**What it shows.** An inborn reflex with a known three-cell core is plastic at one identified synapse, both directions, by two routes (depress with repeated use; strengthen with a danger signal). This is the plainest evidence that the "inborn" connection and the "learned" change sit at the same synapse. It is also the one real case I found of "a leaning that exists at birth, then is changed by experience" at a named connection.

**Does NOT show.** That all instincts work this way. It is a simple protective reflex in a snail; the bar for "same synapse" there is easier than for a sequence like egg rolling. Whether the amount of plasticity at the synapse is itself inherited is not tested in what I read.

### 4.2 Maturation versus learning: gull chick pecking

Hailman's 1967 monograph "The Ontogeny of an Instinct" covers pecking in laughing gull chicks; the catalogue record is all the search returned. A thesis on lesser black-backed gulls notes chick pecking is innate begging and that responses were swiftly adjusted with experience [snippet: https://sora.unm.edu/node/21066, https://orca.cardiff.ac.uk/55898/1/U584437.pdf; no source stated Hailman's conclusion]. My recollection [memory], unchecked, is that Hailman found pecking accuracy improves partly by maturation of the motor system and partly by learning (which targets are rewarded), and that the "innate" part is not fully fixed at hatching. I rely on this only as a pointer.

**What it shows.** Not enough from the sources I opened to draw a conclusion.

### 4.3 Individual differences in instincts

The heritability average of 0.235 (1.9) applies. Hygienic thresholds (1.8), rover and sitter path length (1.4) and tempo in Bengalese finch song (3.3) are all cases of heritable variation in how strongly an inborn behaviour is expressed. In the finches the heritable component depended on tutoring quality.

---

## PART 5. Which behaviours cannot be changed by learning at all

I did not find a source that lists them, and I found no clean case where learning was tested and failed to change an innate act while the act stayed fully functional. What I found, graded:

- **Evidence of bounded change, not zero change.** Sensitive periods close (white-crowned sparrow sensitive period about day 10 to 50; zebra finch song limited to the first year; Lorenz's geese 13 to 16 hours). After the window the content resists change. These are windows of low plasticity, and the same animal can learn other things.
- **Evidence the response is released regardless of cost.** Egg rolling continues after the egg is removed; cuckoo chicks eject eggs; ring doves court a hand (vacuum activity) [read: fixed action pattern page]. These show the motor sequence runs without feedback on its result, in the animals described. They do not show that the trigger threshold cannot shift (the page itself lists a reduced threshold after a long gap).
- **Evidence that training bends toward the instinct.** Instinctive drift (chickens, raccoons, pigs). Learning here fails to override the innate act for the trained task. It is a failure to train away a response, shown in three species with only the chicken figure ("over half") given.
- **Persistence of fear responses.** In Watson's rats, 57% of dorsal PAG cells still responded to the tone in late extinction; Ohman and Mineka's snake fear resists extinction. Extinction is not erasure, so these do not show unchangeability either.

**Reading.** On the evidence I found, "cannot be changed by learning at all" is mostly a strong word for "changed little within a lifetime under the tested conditions". The Aplysia case shows even the simplest reflex is plastic. What looks fixed is better described by three things: a closing window, a narrow trigger, and a motor pattern that runs open-loop once started.

---

## END MATTER

### (a) Evidence for one shared substrate

1. Larval fly: learned (mushroom body) and innate (lateral horn) valence converge on the same second-order cells; learning acts as a shift in excitatory and inhibitory balance there; 44 convergence cells, 27 of 66 types mixing opposite valences [read: PMC8616581].
2. Aplysia: the inborn gill reflex's own sensory-motor synapse is depressed or strengthened by experience, through presynaptic changes in glutamate release [snippet: PMC6782414]. Same synapse, two directions.
3. Songbirds: the inherited bias is expressed through copying and its effect size depends on tutoring (Mets and Brainard); isolate song drifts toward species song across copying generations [snippet].
4. Single genes (npr-1, for, V1aR) that change a gain or threshold in an existing route, which fits "settings on a shared route" [snippet and read mix, Part 1].
5. A published hypothesis (Robinson and Barron 2017) that instincts evolve from learned responses and share their cell and molecule mechanisms [snippet], plus Waddington's flies for the morphological analogue [read].
6. A review's statement that the mushroom body does not support a strict memory versus instinct split [read via file 47].

### (b) Evidence for separate systems

1. Rats: lesions of dorsomedial striatum, dorsolateral striatum, prelimbic and infralimbic cortex remove different control types; Pavlovian revaluation survives decortication [read: PMC3807793]. These are different learned controllers, not inborn versus learned.
2. Escape and freeze to looming and to cat odour run through colliculus and periaqueductal grey without being learned; the dorsal and ventral PAG show a partial split between innate and conditioned responses [read: PMC5157112; snippet for the colliculus papers].
3. Fly lateral horn is stereotyped and the mushroom body is random-sampled and plastic: two regions with different rules of construction [snippet: Caron 2013, Frechter 2019].
4. Fixed action patterns run to completion with the stimulus gone [read: Wikipedia], and instinctive drift defeats training [read: Wikipedia]; both are behavioural, not circuit evidence.
5. Preparedness and conditioned taste aversion: learning is selectively easy [read and snippet].

### (c) My reading of the lead's claim, part by part

**Supported (some evidence, with limits).**
- "An inborn leaning from sensed to done, set by the genes at birth": supported in the weak sense that genes set routes and gains (fruitless wiring; npr-1 gain; PKG path length; hygienic thresholds; V1aR expression; burrow modules). Not supported if read as "a table of input to act".
- "Then adjusted by experience during life": supported at the larval fly's convergence cells (learning shifts a balance on cells that also take the innate input) and at the Aplysia reflex synapse.
- "How much each leaning can change being itself inherited": supported in a general sense. Sensitive-period timing, the plasticity of a reflex and the dependence of heritability on tutoring all vary by species and feature, and heritability of behaviour averages about 0.24 in the snippet I saw. The assimilation experiments show the amount of plasticity can itself be selected (in flies, for a morphological trait). No case shows an inherited per-pathway learning rate.

**Contradicted or strained.**
- "One material": in the fly the innate and learned inputs are different synapse sets, built by different rules (stereotyped lateral horn; random-sampled Kenyon cells), joined on shared output cells. The substrate is shared at the output, separate at the input. That is not one material at two speeds. In rodents, the learned controllers are anatomically separable, so "the learning" is not one thing.
- "Set by the genes at birth, then adjusted": in the song case the bias and the learned content are not sequential; the bias keeps acting during copying (Mets and Brainard; isolate lineages). The picture of a start value then an update is too simple there.
- "Instincts can be pushed to anything by enough training": instinctive drift and preparedness show learning is unequal in ease by stimulus and act, and some behaviour re-emerges in training.

**Untested in what I read.**
- Whether any vertebrate instinct runs on the same cells and synapses that later learning changes (the Aplysia case is the only synapse-level example, and it is a reflex in a snail).
- Whether the learning rate of one pathway is inherited separately from another pathway's (no source tested this).
- Whether instincts evolve from learned responses by the route the lead states (Baldwin or assimilation in behaviour, with a known mechanism); the only worked mechanism is for morphology.
- The proportion of the connectome specified versus activity-dependent; I only found the worm's variable fraction exists, not its size.
- What the 76% of behavioural variance not heritable is made of.

### (d) What genes specify when a behaviour is inherited

From the cases I could open or see summarised:
1. **Which cells exist and how they are wired by rule** (fruitless: about 2,000 neurons, sex-specific connectivity; lateral horn stereotypy; worm wiring mostly stable across isogenic animals but not all of it).
2. **Gains and thresholds on existing routes** (npr-1 receptor form; PKG activity; receptor amounts in one region; hygienic task thresholds).
3. **Receptor and transmitter amounts that set how strongly learning sticks** (V1aR in pair bonding; dopamine and serotonin routes that mediate Aplysia's plasticity).
4. **Timing**: the opening and closing of sensitive periods, and the readiness to attend to certain inputs (conspecific song, a moving object).
5. **Modules**: a complex act split into separately inherited parts (burrow length and escape tunnel; uncapping and removal).
6. **Not specified**: a connection-by-connection table (Zador's size argument; Witvliet's individual differences; the random Kenyon-cell wiring), nor a sequence of acts as such. The one hard number on the inherited share of variation is about 0.24 on average [snippet].

A plain statement for the project: genes specify an architecture, a set of gains and a schedule for plasticity. What looks like "an instinct" is the behaviour of that architecture at birth. What looks like "learning" is the same architecture's plastic parts. The evidence I read supports "shared output stage, shared molecules, partly separate input and construction", and does not support "one material at two speeds" as a statement about a single set of connections.

---

### What I could not open or only partly opened

- Weber, Peterson and Hoekstra 2013 (Nature redirected to a login; the Harvard lab page returned 403; the Reed PDF was unreadable). Facts from search summaries only.
- Fehér et al. 2009 (Springer redirected to a login). Facts from search summaries only.
- Robinson and Barron 2017 (the lab PDF address redirected, and the new address returned not found). Facts from search summaries.
- Dochtermann et al. 2019 (PDF gave an access-denied page). The 0.235 mean is from a search summary.
- Hoekstra and Robinson 2022 (403).
- Mets and Brainard (eLife 47216 failed to load; PMC5777042 not opened).
- Dolan et al. 2019 and Frechter et al. 2019 (eLife failed to load); Caron et al. 2013 not opened.
- de Bono and Bargmann 1998, Lim et al. 2004, Sokolowski et al. 1997, Fitzpatrick et al. 2007, Demir and Dickson 2005, Oxley et al. 2010, Lapidge et al. 2002, Spötter et al. 2016, Gempe et al. 2016, Evans et al. 2018, Yilmaz and Meister 2013: search summaries only.
- Tovote et al. reviews: only the citation surfaced.
- Witvliet et al. 2021: search summary only; the fraction of variable connections not found.
- Hailman 1967 and any source stating his conclusion; Marler's own papers; Garcia and Koelling 1966 and the bird and quail results; Seligman 1970 and Cook and Mineka; Bailey and Chen; Bendesky 2017; Ben-Shahar 2002: not opened.
- The PubMed Central bot check blocked the fruitless 2014 review (PMC4677784) partway through; the Wikipedia pages used (fixed action pattern, imprinting, genetic assimilation, bird vocalization, instinctive drift, Aplysia, prairie vole, fruitless, taste aversion) are secondary and some gave little detail (the Aplysia, prairie vole and bird song pages lacked what I asked for). The "Preparedness (psychology)" address returned not found and the "Foraging (gene)" address returned not found.
