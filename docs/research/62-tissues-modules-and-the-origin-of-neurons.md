# 62. Tissues, modules and the origin of neurons: how biology groups cells and wires a nervous system to a body

Research note. Web reading only. Findings, not recommendations and not a design.

**Question.** At what levels above the cell is an animal body organised; how many cell types and modules do bodies
have and what sets the number; how did neurons, muscles and sensory cells originate and diversify; how does a
nervous system wire itself to the body during development; why does division of labour among cells arise at all;
and what coarse-grained models of bodies exist in biology.

**Marks.** [read: URL] means I opened the page and it says so. [snippet: URL] means I saw only a search summary.
[memory] means recalled and not checked on a page in this session. Where a fetched page was cut at 100,000
characters I say "first part only". Numbers marked [read] are the ones the page printed; where a page contradicted
itself I say so.

**What I could not open.**
- PMC article pages (pmc.ncbi.nlm.nih.gov/articles/...) returned a robot-check page for the two I tried at first.
  The Europe PMC REST route (`ebi.ac.uk/europepmc/webservices/rest/PMCxxxx/fullTextXML`) opened for seven
  papers and returned HTTP 500 for two (PMC6089241, PMC3386884). It was the main route for full texts.
- Nature.com (Steinmetz 2012 page, Wagner, Pavlicev and Cheverud 2007 PDF) redirected to a login-cookie page.
- Arendt 2008 (NCBS-hosted PDF) returned an Anubis bot-block page. Arendt et al. 2016 ("The origin and evolution of
  cell types") and Arendt, Tosches and Marlow 2016 ("From nerve net to nerve ring, nerve cord and brain") were not
  opened; I have only search summaries and the abstract fragments, plus a related Arendt-group paper I did read.
- The arXiv review "Cell differentiation: what have we learned in 50 years?" (1907.09551) came back as compressed
  binary. A PDF of Valentine, Collins and Meyer 1994 was not found open; I have only an abstract summary.
- Not found or not opened at all: Bonner 1988 and Bell and Mooers 1997 on cell types against size; Rueffler,
  Hermisson and Wagner 2012; Michod's convex trade-off papers; Margulis and Buss; the Hamburger and
  Levi-Montalcini papers and Oppenheim's 1991 review; the Hubel and Wiesel, Katz and Shatz, Van der Loos and
  Woolsey, Constantine-Paton and Law, Catania primary papers; Wikipedia's page on functional-structural plant models
  (HTTP 404); Wikipedia's "Vertex model" page, which turned out to be the statistical-mechanics lattice model and not
  the epithelial one (so no tissue vertex-model text was read).
- Wikipedia stands in for textbooks in many places. It is weaker than the textbook, and several pages carried
  "citation needed" tags that I note where they matter.

---

## 1. Levels of organisation above the cell, and modularity

### 1.1 Tissues, germ layers, organs

- **The claim.** Animal tissues are grouped into four basic types: epithelial, connective, muscle and nervous.
  Organs are two or more tissue types grouped to a function. Epithelia come from ectoderm and endoderm (with a minor
  mesodermal contribution for the endothelium that lines vessels); connective and muscle tissue from mesoderm; nervous
  tissue from ectoderm. Plants have three tissue systems (epidermis, ground tissue, vascular tissue) and two broad
  categories (meristematic and permanent) [read: https://en.wikipedia.org/wiki/Tissue_(biology)].
- **Numbers on that page.** 4 animal tissue types; 3 muscle types (smooth, skeletal, cardiac); 8 kinds of epithelium
  listed; Bichat's 21 "elementary tissues", a number later reduced by others [read: same URL].
- **Who and how.** Histological classification from the 19th century (Bichat), later tied to the embryonic germ
  layers [read: same URL, the history is only touched on there].
- **Disputed.** The four-type scheme is a histological convention, not a natural kind: it was drawn before cell-type
  atlases, and the nervous system itself includes glia and the neural crest, which does not map onto "ectoderm gives
  nervous tissue" as cleanly as the page states [memory]. Germ layers are themselves a derived feature: sponges,
  placozoans and ctenophores are not triploblastic, and cnidarians are usually called diploblastic [memory].
- **What it does NOT show.** That tissue is the most natural level for simulation or for selection. It is a
  descriptive level; it says nothing about how many instances of a tissue exist in a body or how they are positioned.

### 1.2 Segmentation, metamerism, serial homology, tagmosis

- **The claim.** Segmentation is the division of some animal and plant body plans into a linear series of repetitive
  segments; the page says the term is hard to define precisely [read: https://en.wikipedia.org/wiki/Segmentation_(biology)].
  In chordates, segmentation forms paired somites on either side of the midline (somitogenesis). In vertebrates the
  "clock and wavefront" mechanism uses oscillating gene products (Hes family) that make travelling waves from posterior
  to anterior and a decreasing FGF gradient that defines the wavefront, where oscillations stop and a boundary forms;
  retinoic acid helps set the wavefront in mouse and chick but is not required in zebrafish [read: same URL].
- **Arthropods and annelids.** Hox genes 7, 8 and 9 correspond across arthropod groups but are shifted by up to three
  segments through heterochrony; segments bearing maxillipeds have Hox gene 7; fossil trilobites probably had three
  body regions each with a unique Hox combination [read: same URL]. The leech forms segments by "budding": teloblast
  stem cells make bands of blast cells, five teloblast lineages (N, M, O, P, Q) on each side; N and Q each contribute
  two blast cells per segment, M, O and P one; Hedgehog regulates segmentation, which suggests a common origin in the
  protostome ancestor of arthropods and annelids [read: same URL]. The millipede *Illacme plenipes* has 170 segments
  and 662 legs [read: same URL].
- **Tagmosis (grouping segments into functional units).** A search summary of arthropod reviews says: tagmosis
  reflects underlying patterns of Hox regulation, but it is not yet resolved to what extent Hox expression domains
  define segment homologies; changes in how Hox expression relates to segment formation have changed the pattern of
  tagmosis; no Hox gene is known to be expressed in or anterior to the first appendage pair of any arthropod; the
  ancestral arthropod Hox cluster most likely held ten Hox genes [snippet: search result listing PMC3386884, PMC34317,
  PMC4015684, a Springer chapter and a Frontiers review, none opened].
- **Serial homology and identity.** The textbook picture is that a segment is a repeated unit with a default
  structure, and that Hox genes (expressed in nested domains along the axis) make the repeats different by giving
  each region an identity; changing the Hox domain can turn one segment type into another (Drosophila
  *Antennapedia* and *Ultrabithorax* mutants) [memory]. I did not open a page that states this in this session.
- **Evolutionary origin.** The Wikipedia page gives two routes: "amplification" (a single-segment ancestor repeats
  itself), considered implausible there, and "parcellization" (loosely organised body systems becoming rigid
  segments), generally preferred; it does not say whether segmentation arose once or several times [read: same URL].
  The wider literature treats arthropod, annelid and vertebrate segmentation as probably independent in origin, with
  shared gene use contested [memory].
- **Disputed.** Whether Hox expression marks homologous segments across arthropods (the heterochrony of up to three
  segments says the correspondence is soft); whether the shared Hedgehog role implies a shared origin [read: same URL
  for the claim, with the page's own "suggests"].
- **What it does NOT show.** That segments are separately specified in the genome. The pages describe one genome
  running a repeat-making process plus a regional identity code; it does not give a figure for how many segment types
  a body has, or how much independent adaptation each segment carries.

### 1.3 Modules in plants and colonial animals

- **The claim.** Modular organisms have indeterminate growth: they grow by repeating genetically identical modules, so
  colony and module are hard to tell apart; a genet from a zygote can make clonal ramets. Unitary organisms have
  determinate development with set life stages [read: https://en.wikipedia.org/wiki/Modular_organism]. Examples there:
  plants, corals (animals joined by living tissue sharing a gastrovascular cavity), the Portuguese man o' war and
  other siphonophores, bryozoans, and the alga *Volvox* with unicellular subunits [read: same URL].
- **Phytomers.** The phytomer is the "functional unit of a plant", produced continually by root and shoot meristems
  through the vegetative life. Young plants make them only at apical meristems; later, secondary meristems add
  phytomers on lateral growth. The plastochron (leaf primordium initiation) can run up to about twice as fast as the
  phyllochron (leaf appearance), because many more primordia start than become leaves [read:
  https://en.wikipedia.org/wiki/Phytomer]. That page carried two "citation needed" tags and does not discuss plant
  architecture.
- **Who and how.** Descriptive botany and population biology; the "genet/ramet" terms are from clonal-plant ecology
  [memory].
- **Disputed.** Whether plants are "individuals" or populations of modules; where to draw the boundary in clonal
  colonies [read: same URL, implied by "hard to tell apart"].
- **What it does NOT show.** The page gives no quantitative data on modular organisms, and nothing on how many
  modules a typical tree carries (the figures on it were for bat colonies and honeybee nests). Plants having no fixed
  body plan is my recall, not read here [memory].

### 1.4 Modularity as an evo-devo concept

- **The claim (as recalled).** Wagner, Pavlicev and Cheverud 2007 ("The road to modularity", Nat Rev Genet 8: 921-931)
  define a module as a set of linked traits that depend on each other and are relatively independent of other
  modules. They separate variational modules (traits that vary together because they share genetic or developmental
  causes, seen as high within-module genetic covariance) from developmental or functional modules; the field of
  "morphological integration" (Olson and Miller) is the older statistical form [memory]. Confirmed from search
  summaries: the citation and volume; the "linked traits relatively independent of other modules" definition from
  Nature's evo-devo focus page; the abstract's framing of the main open problem as whether modules arise through
  natural selection or through biased mutational mechanisms [snippet: search result listing
  https://www.doi.org/10.1038/NRG2267 and nature.com/nrg/focus/evodevo]. I could not confirm from any page how the
  paper itself defines variational against developmental modules.
- **The Wikipedia page on biological modularity** [read: https://en.wikipedia.org/wiki/Modularity_(biology)]: modularity
  is the capacity to organise discrete units, can be studied from molecular networks to organisms, and carries a long
  debate (since the 1990s) about origin: Wagner argued that selection on evolutionary rates, pleiotropy, stabilising
  selection and a combination of stabilising and directional selection could create and maintain modularity; Clune and
  colleagues (2013) challenged the selection focus and showed in network models that modularity emerged when
  "connectivity costs" limited connections between nodes. That page does not mention variational against developmental
  modules, morphological integration or evolvability in its body text.
- **Why modules make bodies evolvable (argument).** If a trait set is internally coupled and externally
  decoupled, a change in one module does not break the others; this is the standard argument, from Wagner and
  Altenberg and others [memory].
- **Disputed.** Whether modularity is selected for, or arises as a by-product of connection costs or of how mutations
  are biased [read: modularity page and the abstract fragment above].
- **What it does NOT show.** That a given body's modules (the covariance modules a statistician finds) coincide with
  its developmental modules (the lineages and fields that make it) or with its anatomical parts; these are three
  separate definitions that overlap only partly [memory].

### 1.5 Body plans and phyla

- The "roughly 35 phyla" figure is recalled only [memory]. I did not open a page that states a phylum count. Of
  related claims opened: bilaterians are thought to descend from a wormlike ancestor in the Cryogenian, about 700-650
  million years ago [read: https://en.wikipedia.org/wiki/Evolution_of_nervous_systems], a statement on a page that
  itself says its sources are dated.
- **What it does NOT show.** A phylum is a taxonomic category defined by a body plan (a conserved set of axes, layers,
  segment pattern and organ systems); the count is a convention and has shifted with molecular phylogeny [memory].

---

## 2. How many cell types

### 2.1 Counts across animals

- **Valentine, Collins and Meyer 1994, Paleobiology 20: 131-142.** The paper treats the number of cell types as an
  index of anatomical complexity; its abstract places living metazoans between four cell types (placozoans) and more
  than 200 (hominids), and fits models of random change in cell-type number (Markovian, with variance growing
  linearly in time) [snippet: search summary pointing at https://resolve.cambridge.org/core/journals/paleobiology/article/morphological-complexity-increase-in-metazoans/9EE2E02A3B9E1C72A78B21A9B8A92BB0].
  A blog's transcription of the paper's chart gives about 10 for sponges, 14 for cnidarians, 51 for arthropods and 154
  for diapsids; the transcriber said the values were measured off the chart, so these are approximate [snippet:
  https://scienceblogs.com/pharyngula/2013/11/03/methinks-it-is-like-a-fox-terrier]. The same post questions the
  canonical "210 human cell types, 50 fly cell types", suggesting they became canonical without a clear measurement
  [snippet: same URL].
- **Human counts.** A Wikipedia list gives 411 types including 145 neuron types (Vickaryous and Hall 2006); a 2023
  cell-count study divided cells into about 400 types; Quake's 2021 estimate of an upper limit of about 6,000, from the
  view that about 5% have been found; the Cell Ontology holds over 2,500 classes (a metadata standard, not a count);
  adult humans have about 30-40 trillion cells (range 20-100 trillion). The page itself says no agreed definition of
  cell type exists, so no precise count is possible, and draws an analogy to estimates of human gene numbers that fell
  from about 100,000 to roughly 20,000-25,000 [read:
  https://en.wikipedia.org/wiki/List_of_distinct_cell_types_in_the_adult_human_body] (first part only).
- **Single-cell atlases.** Tabula Sapiens (Science, May 2022): nearly 500,000 cells from 24 tissues and organs, 15
  donors; the abstract says more than 400 cell types, the full text a more specific 475 using a common cell ontology;
  the 2021 preprint said nearly 400 [snippet: https://pubmed.ncbi.nlm.nih.gov/35549404/ and a bioRxiv listing]. Tabula
  Muris (Nature 2018): more than 100,000 cells from 20 mouse organs, two methods (droplet and full-length FACS); I
  did not find the mouse count; Tabula Muris Senis extended to 23 tissues [snippet:
  https://pubmed.ncbi.nlm.nih.gov/30283141/].
- **Basal animals (the one atlas I read in full).** Sebe-Pedros et al. 2018 (Nature Ecology and Evolution) profiled
  single cells of one species per lineage: sponge *Amphimedon queenslandica* (4,992 adult and 3,840 larval cells; the
  larva has at least 7 cell types; the adult atlas is dominated by choanocytes, pinacocytes and archaeocytes, with
  rarer sperm and collagen-producing cells); ctenophore *Mnemiopsis leidyi* (6,144 cells; "richer repertoire" than the
  sponge, no total given; photocytes, comb cells, several muscle types); placozoan *Trichoplax adhaerens* (4,608
  cells; 11 types: 4 abundant (fibre, lipophil, gland/digestive, epithelial; 79% of cells) plus 7 rare, six of the
  seven rare ones peptidergic; ultrastructure had described 6) [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC6040636/fullTextXML] (first part only). The paper's own cell-count
  inconsistency: 4,608 in text against 4,224 libraries in methods [read: same URL]; filtering removed 862 sponge, 785
  ctenophore and 188 placozoan cells.
- **Other counts opened.** The review of nerve nets reports Hydra with at least 11 transcriptionally distinct neuron
  types, *Nematostella* at least 18, and the acoel *Isodiametra* 10 neuronal clusters [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC13482580/fullTextXML] (first part only). *C. elegans*: 302
  neurons in the hermaphrodite and 383 in the male [read: https://en.wikipedia.org/wiki/Evolution_of_nervous_systems].
  The ctenophore *Pleurobrachia* has an estimated 10,000 neurons while early *Mnemiopsis* larvae have a few dozen
  putative neurons [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC10730927/fullTextXML].
- **What the counts show.** A rough ladder: single digits to low teens in placozoans and sponges by atlas
  (placozoan 11, sponge probably in the low tens), a few tens in cnidarians and arthropods by the older chart (14, 51),
  hundreds in vertebrates (about 150-475 depending on source). The count increases with every new method and rises
  with resolution, so the animal-to-animal ordering is more reliable than any absolute figure.
- **What it does NOT show.** That the numbers are comparable across studies. They mix histology, marker-gene
  clustering and ontology curation; a single-cell cluster is not a cell type unless a criterion is applied (see 2.3).

### 2.2 What sets the number

- **Size against cell types.** Bonner (1988) and Bell and Mooers (1997, Biol J Linn Soc) found that the number of cell
  types rises with body size (cell number), with scatter; Bonner plotted number of cell types against size across
  organisms from bacteria to vertebrates [memory]. I did not open a source and give no exponent.
- **Models of the number.** Valentine and colleagues use a random-walk (diffusion) model of cell-type number through
  time [snippet, above]. That fits an "increase by drift away from a wall at the minimum" picture rather than an
  optimum; whether it is drift or selection is not decided by the abstract I saw.
- **Regulatory capacity.** Sebe-Pedros et al. argue that cell types in placozoans and sponges can be defined by
  networks of transcription factors and proximal promoters; the sponge has 16-96 motifs per cell type, the placozoan
  29-98, and a promoter-only linear model predicts some cell-type programmes (AUC 0.76 for sponge metacell 32; 0.77 for
  placozoan metacell 42); the placozoan shows no evidence of distal enhancers; the ctenophore has weaker promoter
  specificity (6-82 motifs per cell type), H3K4me3 marking 45% of its promoters against 66% in the placozoan, and about
  1,157 distal H3K4me2-marked elements; expressed TFs: 168 sponge, 231 ctenophore, 129 placozoan; about 40% of
  ctenophore cell-type-specific genes are ctenophore-specific against about 17% for the placozoan [read: PMC6040636
  URL above]. The authors link the richer ctenophore repertoire to a more layered, distal-element regulation. It is a
  correlation across three species, not a demonstration that regulatory architecture sets the number.
- **Genome and regulation (earlier notes).** The relation between number of regulatory genes and complexity is in note
  55 and note 48; I did not repeat it.
- **Disputed.** Whether cell-type number measures anatomical complexity or just resolution of the observer; the
  placozoan counts (4 in 1994, 6 in ultrastructure, 11 in 2018) show the number is a function of method.
- **What it does NOT show.** A causal law. Nothing I read says body size causes more cell types or the reverse;
  both rise with function, and the path-dependence of neuron types (e.g. the human count of 145 neuron types inside
  the 411) means neurons can dominate the count.

### 2.3 What defines a cell type

- **The claim.** Arendt et al. 2016 (Nat Rev Genet 17: 744-757; authors Arendt, Musser, Baker, Bergman, Cepko, Erwin,
  Pavlicev, Schlosser, Widder, Laubichler, Wagner) propose an evolutionary definition: cell types are evolutionary
  units defined by common descent and their ability to evolve gene expression independently; identity depends on core
  regulatory complexes (CoRCs) of terminal-selector transcription factors, the molecular agents of cell-type-specific
  expression; sister cell types arise from a common precursor type and become distinct through changes in the CoRC,
  which lets them evolve independently; "apomeres" are cellular modules or variants of modules in incipient sister cell
  types; rod and cone photoreceptors are the standard sister-type example [snippet: search summaries of
  https://doi.org/10.1038/NRG.2016.127, heibib.ub.uni-heidelberg.de record, and arxiv.org/pdf/1907.09551 as summarised
  there]. I did not read the paper.
- **Evidence.** Photoreceptor cell types sharing CoRC components and diverging in a few members; the same logic
  elsewhere [snippet: same]. I have no numbers.
- **Disputed.** Whether "cell type" can be defined by expression clusters alone (the atlas practice) or needs a
  lineage and evolutionary criterion. The Wikipedia list page gives no agreed definition and notes no
  industry-wide standard [read: https://en.wikipedia.org/wiki/List_of_distinct_cell_types_in_the_adult_human_body].
- **What it does NOT show.** That a cell type is a stable attractor in the dynamical-systems sense (a view described in
  other literature [memory]); the CoRC picture is about identity encoded in regulators, not about the dynamics that
  hold the state.

---

## 3. Origin of the main functional cell types

### 3.1 Division of labour: the model of cell-type origin

- **The claim.** Arendt 2008 ("The evolution of cell types in animals: emerging principles from molecular studies",
  Nat Rev Genet 9: 868-882) proposes that new cell types arise when an ancestral multifunctional cell splits into
  sister cell types that each keep part of the functions, by a division of labour [memory; the page was blocked
  and I did not read it]. The same logic is applied by an Arendt-group paper that I did read, below.
- **Read evidence (related paper).** A paper from the Arendt group, "Gastric pouches and the mucociliary sole: setting
  the stage for nervous system evolution" (PMC4650134), says an initial nerve net may have evolved via division of
  labour from mechanosensory-contractile cells in the lateral body wall, specifically that the first neurons "arose by
  division of labour from mechanosensory-contractile ectochoanocytes" (the outer cells of a hypothetical gastraea);
  the idea follows Kleinenberg and Mackie; segregation of sensory-integrative mechanosensory cells from contractile
  epidermal cells may be the first step; sponge contraction waves may be "forerunners" of nervous activity; the nerve
  net first controlled body-wall contraction, probably local and wide "avoidance" responses to mechanical stimuli;
  longitudinal muscle fibres innervated by an ectodermal net form a "neuromuscular orthogon"; the initial function
  may have been to coordinate primitive amoeba-like locomotion while grazing algal mats [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4650134/fullTextXML] (first part only).
- **Evidence cited there.** Contractile ectodermal fibres occur in sponges, cnidarians, ctenophores and many
  bilaterians; mechanosensory cells with kinocilium and stereocilia are widespread; atonal and achaete-scute bHLH
  factors specify distinct sensory cell sets across metazoans; in the cerianthid *Cerianthus* the nerve net is purely
  ectodermal; cnidarian sensory neurons and ganglion cells cannot be cleanly separated, which fits the model; glutamate
  appears the main excitatory nerve-net transmitter and GABA an inhibitor [read: same URL].
- **Disputed (as the paper states it).** The scenario is hypothetical; the authors say they are "very far from
  certainty"; sponges and placozoans lack a nerve net, and whether that is ancestral simplicity or secondary loss is
  unresolved; the placement of ctenophores is uncertain, so "Neuralia" (cnidarians, ctenophores, bilaterians; Nielsen)
  is unsettled; ciliary-cone cells are not described in sponges; primary cilia may have evolved more than once;
  testing it needs molecular profiling of cnidarian and ctenophore nerve-net cell types [read: same URL].
- **What it does NOT show.** That the ancestor existed as drawn. It is a reconstruction from comparative anatomy, and
  the paper offers no direct test.

### 3.2 Neurons: one origin or several

- **Arendt, Tosches and Marlow 2016** (Nat Rev Neurosci 17: 61-72): complex nervous systems' origin is unresolved;
  comparative neurodevelopment in cnidarians and bilaterians suggests the process began with distinct integration
  centres at opposite ends of an initial nerve net; expansion, integration and fusion of these centres gave the
  bilaterian nerve cord and brain [snippet: https://www.nature.com/articles/nrn.2015.15 and heibib record]. Not read.
  A 2008 PMC review by Arendt and colleagues notes that some cnidarian medusae have a nerve ring around the manubrium
  as well as a diffuse net, which shows some centralisation [snippet: search summary].
- **Moroz's independent-origin claim (2023 opinion piece, Frontiers).** Ctenophores are sister to all other animals;
  Moroz argues their neurons, synapses and neural toolkit evolved convergently and are not homologous to cnidarian or
  bilaterian neurons; he defines neurons functionally (synaptically coupled, polarised, secretory, heterogeneous cells
  at the top of behavioural hierarchies supporting learning). Evidence he cites: a reduced set of canonical bilaterian
  neurogenic and synaptic genes in ctenophores; no sign that studied ctenophores (*Pleurobrachia*, *Mnemiopsis*) make
  acetylcholine, monoamines or histamine, and pharmacology with those transmitters shows no clear behavioural effect;
  candidate transmitters glutamate, glycine, nitric oxide and possibly catecholamines; dozens of ctenophore-specific
  neuropeptides with no detected homologue outside the group; ctenophore-specific synapse ultrastructure; and
  syncytial nets (5 of 33 reconstructed *Mnemiopsis* larval neurons form a syncytium with fused membranes; syncytial
  neuroids are reported in at least six phyla, so it is not unique) [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC10730927/fullTextXML].
- **Disputed (Moroz's own list).** Whether syncytial organisation is ancestral or derived; most ctenophore
  transmitters are unidentified; how electrical signals pass narrow neurite bridges (about 50-60 nm) is unexplained;
  3D data come from small larvae; the ctenophore-sister placement itself remains contested, since he cites a 2023
  paper saying the data do not rule it out [read: same URL]. The piece is a single-author opinion article in a
  partisan debate, and I did not read the opposing papers.
- **Nerve-net review (Jokura and Jékely 2026).** Nerve nets are not random meshes: they depart from a random-graph
  null in neuron distribution, cell-type diversity, projection and connectivity; neurites follow muscle fibres,
  mesenteries or cilia. Hydra has at least 11 neuron types and its endodermal net of one small polyp has 20 neurons in
  at least five morphological types; *Nematostella* has at least 18; Hydra's endodermal net has no synapses, with
  neurons joined by "neuronal handshakes" with immediate neighbours; in *Mnemiopsis* the aboral net has three syncytial
  neurons. The review says nervous systems evolved in the stem lineages of both Cnidaria and Bilateria and calls
  whether ctenophores did so independently "unresolved"; centralisation may have arisen repeatedly by condensation of
  peripheral nets; diffuse nerve nets in hemichordates, acoels and xenacoelomorphs may be derived rather than
  ancestral; a minimal excitable-sheet model with only local connectivity reproduced the Clytia RFamide net activity
  patterns [read: PMC13482580 URL above] (first part only). This is a recent review (2026) and so reflects the current
  state of the debate; I did not read its second half.
- **Wikipedia on the same question.** The origin of neurons "is still disputed", mainly over whether ctenophores or
  sponges diverged first; simple nerve nets in acoels and cnidarians are thought ancestral for Planulozoa;
  cephalisation and nerve cords evolved several times in bilaterians, with molecular data suggesting nerve cords
  evolved independently in protostomes and deuterostomes [read: https://en.wikipedia.org/wiki/Evolution_of_nervous_systems].
  The page says SMIM20 and NUCB2 (neuropeptide precursors) show deep homology across many lineages, and that sponge
  calcium waves are not synaptic transmission. Some claims on it are weakly sourced.
- **What it does NOT show.** That neurons have or lack a single origin. Both Moroz and the nerve-net review accept
  that the ctenophore question is open; the field is not sure.

### 3.3 Pre-neural signalling: proteins before neurons, and what the first neuron did

- **Sakarya et al. 2007 (PLOS ONE)** looked at 36 post-synaptic gene families in the sponge *Amphimedon*: most have
  sponge homologues, including scaffolds Homer, Shank and PICK1; missing in the sponge: the Shaker-type K+ channel,
  neuroligin and all ionotropic glutamate receptors (the cnidarian *Nematostella* has at least 11 iGluRs against 18 in
  humans); several metabotropic glutamate receptors exist but cannot be sorted into bilaterian groups. The authors
  argue a "complex protein scaffold was present at the origin of animals, perhaps predating nervous systems", with
  nervous systems adding mainly new binding partners, mostly transmembrane receptors. In larvae, dlg, Homer, GRIP, CRIPT
  and GKAP are all expressed in flask cells; no other larval cell type was seen expressing all five. The authors say
  the sponge flask cell may be an evolutionary intermediate toward neurons or a relic of a nerve cell that lost its
  receptor genes [read: https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0000506].
- **What it does NOT show (as the paper says).** Only mRNA was measured ("more definitive evidence will require
  immunocytochemical protein localization"); sponges show no morphological synapse or clear post-synaptic density;
  some structural results are from homology models; absent genes may be losses; the sponge's position was debated [read:
  same URL].
- **Sebe-Pedros et al. 2018.** No ctenophore metacell showed a distinct neuronal signature; synaptic and ion-channel
  genes are spread across cell types, which the authors read as possible convergence with cnidarian and bilaterian
  neurons; placozoan peptidergic cells lack neuronal gene co-expression, so the authors conclude they are not synaptic
  neurons [read: PMC6040636 URL]. Caveat in the paper: one species per lineage.
- **Jekely, Godfrey-Smith and Keijzer 2021 ("Reafference and the origin of the self", PMC7934971).** The paper argues
  that reafferent sensing, sensing the consequences of one's own action, was present before nervous systems; once a
  unit can both sense and act, reafference is "almost inevitable". Two types: translocational (gravity, flow) and
  deformational (stretch, proprioception). Corollary discharge (a circuit that tracks the animal's own action) is not
  required and is treated as later. The "body-self" is organisation combining motility, reafferent sensing and body
  form that lets an animal act as one unit; nervous systems are part of it, not its centre. Pre-neural coordination:
  sponges contract their canal system using a hydrostatic skeleton apparently without nerves or true muscle; placozoans
  change shape by fast epithelial contraction; mechanical forces can signal, with stretch-sensitive channels such as
  Piezo as possible cell-autonomous stretch sensors. Evidence: placozoans lacking crystal cells cannot move against
  gravity on a tilted plane; fish lateral-line afferent firing drops during fictive swimming; fly visual cells are
  suppressed in voluntary turns [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC7934971/fullTextXML] (first
  part only). The paper itself says evidence for proprioception in non-bilaterians is "at best fragmentary" and that
  the framework is conceptual. It does not present a single hypothesis for the origin of nervous systems, and the
  skin-brain thesis of Keijzer appears there only as a reference.
- **Nerve-net review view of the order.** "Wiring-first" (Mackie's neuroid conduction, Keijzer's skin-brain thesis,
  ciliary-control models) against "chemical-first" (diffusible peptides and monoamines coordinating tissues before
  synapses); the review suggests the two are not exclusive: diffusible signals may tune global state while short-range
  coupling handles local propagation [read: PMC13482580 URL]. In Hydra's endoderm no vesicle clustering at target cells
  was found, suggesting neuroendocrine-like diffusion to epitheliomuscular cells [read: same URL].
- **What this does NOT show.** That the first neuron was a sensory-motor cell, a peptide-secreting cell or a
  conducting epithelial cell; the three readings are all live, and the Arendt reading (mechanosensory-contractile)
  and the chemical-first reading (secretory) are not tested against each other in anything I opened.

### 3.4 Muscle

- **Steinmetz et al. 2012 (Nature 487: 231-234).** Claim: striated muscles in cnidarians and bilaterians evolved
  independently, by modification of a shared ancient contractile apparatus. Evidence: 47 muscle components compared
  across 22 fully sequenced genomes; no single protein is uniquely shared by cnidarians and bilaterians; troponin
  (TnI, TnC, TnT) is absent from cnidarians *Nematostella*, *Acropora*, *Hydra*, the ctenophore *Mnemiopsis*, the
  placozoan *Trichoplax*, and the *Clytia* medusa transcriptome; the immunoglobulin/fibronectin-III super-repeats
  typical of giant titin were found in no predicted non-bilaterian protein; the striated-type and non-muscle myosin
  heavy chain paralogues (*myhc-st*, *myhc-nm*) split before muscle cells arose; cnidarians express *myhc-st* mainly in
  fast-contracting muscles, including the striated ring muscles of the *Clytia* velum and subumbrella; of Z-disc
  proteins, 13 of 28 vertebrate and 2 of 8 *Drosophila* ones are lineage-unique, and only four orthologue groups
  (alpha-actinin, MLP, Ldb3/Zasp, titin) are shared by both [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC3398149/fullTextXML] (first part only).
- **How.** Genome mining, phylogenetics and expression analysis in sponges (*Tethya*, *Amphimedon*) and cnidarians
  (*Nematostella*, *Clytia*) [read: same URL].
- **Disputed / caveats the paper itself lists.** *myhc-st* expression is not sufficient for striation (it also appears
  in *Nematostella*'s smooth retractor muscles); only two cnidarians were examined for expression; absence claims rest on
  BLAST searches, so gaps may be incomplete data; ctenophore *Euplokamis* striation is included by inference; sponge
  expression data are limited; the paper's method says 46 proteins and results say 47 [read: same URL]. The paper
  proposes the correlation between *myhc-st* and striation reflects functional constraints on filament organisation
  and contraction speed.
- **Where this leaves it.** The core contractile apparatus predates animals; striated muscle fibres look convergent
  [read: same URL]. Whether *smooth* and striated muscle in bilaterians come from a single muscle cell ancestor was
  not in what I read.
- **What it does NOT show.** That muscle as a cell type has several origins; the paper is about striation, and the
  Arendt reading of mechanosensory-contractile ancestors puts one contractile-epithelial origin under both.

### 3.5 Sensory cells, choanocytes, epithelia

- **Collar cells.** Sponge choanocytes ("collar cells") have a central flagellum with a microvillar collar and
  closely resemble choanoflagellates, the closest single-celled relatives of animals; molecular phylogeny makes
  choanoflagellates and metazoans sister groups; some choanoflagellates live in small colonies. The relation between the
  two cell types is debated, a 2014 paper by Mah, Christensen-Dalsgaard and Leys examining the "assumption of homology"
  of the collar-flagellar systems [read: https://en.wikipedia.org/wiki/Collar_cell]. The page does not describe a named
  "collar cell hypothesis".
- **Mechanosensory cells.** From the Arendt-group paper: mechanosensory cells with kinocilium and stereocilia are
  widespread across metazoans; atonal and achaete-scute are shared specifiers of sensory cell sets [read: PMC4650134
  URL]. Sensory-motor cells that both sense and act are the Arendt-group's proposed ancestral state of the nerve-net
  cell (sensory-integrative cells split from contractile ones) [read: same URL]; Hydra and cnidarian sensory neurons
  and ganglion cells are not cleanly separable [read: same URL].
- **Epithelia as the first tissue.** That epithelia are the first animal tissue (sheets of cells with junctions and
  polarity) is recalled [memory]. The placozoan, a body that is mostly an epithelium that changes shape by fast
  contraction and moves by ciliary gliding, is in the Jekely paper [read: PMC7934971 URL].
- **What it does NOT show.** That choanocytes are an ancestral animal cell rather than a sponge-specific form.

---

## 4. How the nervous system wires itself to the body

### 4.1 Guidance cues and chemoaffinity

- **The claim.** Growth cones follow molecular cues. Cue families: netrins (attract or repel through DCC and UNC-5),
  slits (generally repel through Robo), ephrins (surface ligands for Eph receptors, attractive or repulsive),
  semaphorins (mostly repellents through plexin and neuropilin), and adhesion molecules (IgSF-CAMs, cadherins); also
  morphogens (BMP, Wnt, Hedgehog, FGF), matrix molecules, growth factors and transmitters [read:
  https://en.wikipedia.org/wiki/Axon_guidance].
- **Sperry.** Roger Sperry proposed that molecular tags distributed in gradients across neural tissue guide topographic
  mapping; the tags are now understood as ligand-receptor pairs, ephrins and Ephs the best understood. In the
  retinotectal map, retinal Eph levels are graded (low anterior, high posterior) and tectal ephrins graded oppositely;
  low-Eph axons from the anterior retina reach the posterior tectum, high-Eph posterior axons stop more anteriorly
  [read: same URL]. Chick tectal tissue purification led to Eph and ephrin identification; 1996 zebrafish screens found
  retinal axon guidance mutants, many uncharacterised [read: same URL].
- **Disputed / unexplained.** How receptor signalling pathways combine to one growth decision is "less understood";
  the same cue can have opposite effects on different growth cones (receptor switching, coincidence-detecting
  complexes, crosstalk); the guiding role of pioneer axons is debated [read: same URL]. The page does not give a
  count of cue families.
- **What it does NOT show.** That cues alone give the whole map. Sperry's gradient model is about a fixed target
  position; the next sections show the map adjusting to the body that actually grows.

### 4.2 Neurotrophic survival: numbers matched to target

- **The claim (recalled).** Hamburger and Levi-Montalcini (1949 and after) showed in chick embryos that removing a limb
  bud reduces the number of surviving motor and sensory neurons on that side, and adding a supernumerary limb
  increases it (Hollyday and Hamburger 1976 and others); neurons are overproduced and about half of motor neurons die
  during a window of normal development; survival depends on target-derived trophic factors, of which nerve growth
  factor (NGF) was the first found, and neurons compete for limited supply [memory]. Oppenheim 1991 is the usual
  review [memory]. I opened nothing that states the "about half" number.
- **Read (what the page says).** NGF supports growth, survival and differentiation of developing neurons; acts through
  the high-affinity receptor TrkA; sympathetic and sensory neurons undergo apoptosis without it; its discovery was by
  Levi-Montalcini and Stanley Cohen in the 1950s and was recognised with the 1986 Nobel Prize [read:
  https://en.wikipedia.org/wiki/Nerve_growth_factor and https://en.wikipedia.org/wiki/Neurotrophic_factors]. Neither
  page covers the chick limb-bud experiments or the proportion that die; Hamburger appears there only in the references.
- **Disputed.** Not given; later work shows that not all neuron populations depend on target-derived factors, and
  that survival also depends on afferent input and activity [memory].
- **What it does NOT show.** That survival matching is sufficient for correct connections. It matches numbers, not
  identity or position.

### 4.3 Activity-dependent refinement

- **Hubel and Wiesel.** In kittens, monocular deprivation degrades ocular dominance columns and the open eye takes
  over more cortical cells; the "critical period" is now often called a "sensitive period"; blocking both eyes
  desegregates the columns, and closing, removing or silencing one eye shrinks that eye's columns [read:
  https://en.wikipedia.org/wiki/Ocular_dominance_column]. The columns form before birth, so any activity-dependent
  mechanism would use intrinsic activity (spontaneous retinal waves or LGN activity) instead of sensory experience;
  disrupting retinal waves alters the pattern; the page says there is no consensus and that chemotaxis models are an
  alternative [read: same URL]. Shatz and Stryker's cat study (1978) is cited there. Katz and Shatz's work on
  spontaneous activity is [memory]; the page names retinal waves but not Katz.
- **Whisker barrels.** Each barrel in layer IV of rodent somatosensory cortex corresponds to one whisker; the map is
  somatotopic and the whiskers dominate the map despite being a small part of the body; the posteromedial barrel
  subfield has 5 rows (A to E) of 4-7 whiskers, with four "straddler" whiskers. Woolsey and Van der Loos (1970)
  proposed "one barrel represents one vibrissa". Lesioning the afferent (trigeminal nerve) alters barrel structure;
  milder deprivation (plucking, trimming) reshapes the cortical map in adults without altering barrel structure; in
  neonatal rats plucking gives a long-lasting enlargement of the spared whisker's layer-4 representation; layer-4
  plasticity drops sharply if deprivation starts after postnatal day 4, layer 2/3 stays plastic into adulthood;
  deprived-whisker responses weaken first and spared-whisker responses then strengthen; proposed mechanisms include
  loss of inhibition, LTP- and LTD-like changes (spike-timing window of about 0-15 ms) and structural remodelling
  [read: https://en.wikipedia.org/wiki/Barrel_cortex]. A search summary adds that, in newborn rats and mice, cauterising
  one row of follicles makes that row's cortical area fuse and shrink and neighbouring barrels expand [snippet:
  search result referencing PMC3671918 and others]. The "extra whisker gives extra barrel" result (Van der Loos and
  Woolsey 1973) is recalled [memory]: the 1973 paper is described in the summary as testing whether signals derived from
  the whiskers inform barrel development, and the lesion direction (loss gives loss) is confirmed; the extra-whisker
  direction was not confirmed on a page.
- **Disputed.** The role of spontaneous activity against molecular cues in column formation [read: ocular dominance
  page]; which plasticity mechanisms apply in which layer and age [read: barrel cortex page].
- **What it does NOT show.** That the cortical map is blank at the start; the barrel map is laid down on a
  prepattern and refined by the periphery.

### 4.4 The periphery shapes the map: star-nosed mole, three-eyed frog, rewired ferrets

- **Star-nosed mole.** 22 fleshy rays ring the nostrils; about 25,000 Eimer's organs cover the star; roughly 106,000 to
  117,000 myelinated fibres innervate it; the star is about six times more sensitive than the human hand (about
  17,000 receptors); roughly 52% of the mole's somatosensory cortex is devoted to the nose, which the page says is
  about 10% of body size; each hemisphere has 11 stripes for the opposite star; the 11th ray pair (the "fovea") is
  over-represented in cortex relative to size, tracking behaviour (where it touches objects of interest, as a primate
  fovea does) more than anatomy [read: https://en.wikipedia.org/wiki/Star-nosed_mole] (first part only; the page's
  decision-time figures of 8 ms and 25 ms conflict, the 8 ms one uncited). Catania is the main researcher there.
- **Three-eyed frog.** Constantine-Paton and Law (Science 202: 639-641, 1978) implanted a third eye primordium in
  frog embryos; the two eyes' projections to the dually innervated tectum form periodic, mutually exclusive
  eye-specific bands, like ocular dominance stripes of mammals; later work (Law and Constantine-Paton 1981; Reh and
  Constantine-Paton 1985) found the same [snippet: search summaries, the abstract was not found]. I did not read the
  paper and have no sample size.
- **Cross-modal rewiring (Sur's ferrets).** von Melchner, Pallas and Sur (Nature 404: 871-876, 2000): ferrets with
  retinal projections redirected to the auditory thalamus can use that pathway for vision; light in the part of the
  visual field seen only through the rewired path produced responses as to visual stimuli; grating discrimination
  occurs but at lower acuity than the normal path; Sharma, Angelucci and Sur (2000): visually responsive neurons in
  rewired primary auditory cortex form orientation modules, with horizontal connections patchy and periodic but less
  orderly than normal; Roe et al. (1990 map of visual cortex induced in primary auditory cortex; 1992 larger receptive
  fields and poorer visual responsivity in rewired A1 than in normal V1) [snippet: search summaries of
  https://www.doi.org/10.1038/35009102, courses.washington.edu/devneuro/week8pdfs/sur2.pdf and PMC6575717].
- **Cross-modal plasticity in humans.** Auditory cortex of deaf people is redirected toward vision and somatosensation;
  visual regions process click echoes in some blind echolocators (2010 and 2011 fMRI); effects may also run the other
  way (weaker audio localisation in some blind subjects); the page says sample sizes are missing for several studies
  and no agreed framework exists [read: https://en.wikipedia.org/wiki/Neuroplasticity] (first part only).
- **Phantom limb and remapping.** Phantom sensation in 60-80% of amputees; Ramachandran's early-1990s remapping
  proposal; Flor and colleagues 1995 reported remapping only in patients with phantom pain; Moseley and Brugger 2009:
  four of seven arm amputees using imagery performed impossible phantom movements; the mechanism is marked "citation
  needed" on the page [read: same URL]. The Wikipedia page said nothing on Sur's ferrets or supernumerary limbs.
- **Supernumerary limbs being innervated.** Recalled: in amphibians and chick, an extra limb is innervated by extra
  neurons and nerves grow into it (Hollyday and Hamburger; Constantine-Paton-style work on the tectum); not read this
  session [memory].
- **Disputed.** Whether rewiring gives "true" visual function or approximate (the acuity deficit is in the abstract);
  whether the phantom remapping story holds (the page itself flags it).
- **What it does NOT show.** Unlimited flexibility: the rewired visual map is coarser; the third-eye bands are crude;
  and the barrel plasticity is time-limited.

### 4.5 Neural crest and what this means for a changed body

- **Neural crest.** A migratory source of peripheral neurons, glia and other tissues from the dorsal neural tube
  [memory]. Not opened.
- **What the reads together support.** Wiring has three layers that I read: (i) molecular cues and gradients make a
  coarse map (axon guidance page); (ii) neuron numbers are matched to targets by competition for a limited trophic
  supply (NGF page, memory for numbers); (iii) activity and the periphery refine and size the map (barrels, ocular
  dominance, the star-nosed mole's cortex, the three-eyed frog's bands). The cortex has more space for the body part
  that supplies more or better input and that matters for behaviour (star-nosed mole page: allocation tracks behaviour
  more than body size).
- **What it implies for how a changed body can get a matching nervous system without genetic change.** (Observation,
  not design.) Lesion and implant experiments (extra eye, removed whisker follicles, rewired thalamus) show that the
  mapped area adjusts to the input supplied, within an age window (barrel layer 4 after P4; ocular dominance
  sensitive period). They do not show that arbitrary new body parts get controlled sensibly; the three-eyed frog's
  bands show the representation adjusts, not that the animal then uses the third eye well; the ferret result gives
  coarser vision.
- **What this does NOT show.** That the mapping works for a part with no sensory or motor correlation to the rest;
  the cases above change numbers, position and modality of inputs while keeping the same kinds of cells and cues.

---

## 5. Why division of labour arises

### 5.1 The theory

- **Ispolatov, Ackermann and Doebeli 2012 (Proc R Soc B 279: 1768-1776; arXiv 1111.4597).** Each cell makes two
  metabolites x and y at rates it chooses; benefit is B = xy (both needed); cost is
  C = c x^3 exp(y^2) + c y^3 exp(x^2) (cost rises slowly for one product and much faster for both: an "inefficiency
  penalty"); a single cell peaks at x = y; in a two-cell aggregate with exchange, the single-cell optimum on the
  diagonal can become a saddle point and two off-diagonal peaks appear, one cell making mostly x and the other mostly
  y, arising from each cell regulating itself without coordination; the key condition is a negative mixed second
  derivative at the optimum (anti-synergy); division of labour appears only for a range of c (for c = 1/25, single-cell
  maximum about 0.866 and aggregate maximum 625/432, about 1.45); for larger c the diagonal maximum survives; aggregation
  (stickiness) can then be selected, if its fitness cost M(sigma) is less than the gain; simulation parameters
  k+ = 10, k- = 1, delta = 1, M(sigma) = 1 - sigma/10 [read: https://ar5iv.labs.arxiv.org/html/1111.4597]. Framed
  generally in the abstract as new higher fitness maxima when the dimension of phenotype space grows [snippet:
  search summary].
- **Caveats the paper gives.** Proof of principle with two cells, equal sharing and symmetric costs; the cost form
  has no direct empirical basis; results need time-scale separation and weak noise; untested (proposed tests:
  cyanobacteria in continuous light with no fixed nitrogen; yeast clustering is seen but its link to metabolic
  incompatibility is unknown) [read: same URL].
- **Cooper and West 2018 (Nat Ecol Evol 2: 1161-1167).** A model of division of labour over a cooperative behaviour:
  division of labour is usually, but not always, favoured by high efficiency benefits of specialisation and low
  within-group conflict; natural selection favours extreme specialisation; division can create mutual dependence and so
  drive major transitions; Oxford's summary says it can arise "bottom-up" from benefits to specialising individuals
  [snippet: search summaries of https://www.nature.com/articles/s41559-018-0564-9 and an Oxford page; paywalled, not
  opened].
- **Cooper, Frost, Liu and West 2021 (eLife).** Groups of clonal cells start at the uniform cooperation level z*; a
  mutant has helpers (high investment) and reproductives (low). Three pathways: (1) accelerating returns on
  investment (the classic route); (2) between-individual differences (e.g. in a branching group, cells with three
  neighbours tend to become reproductives and those with two neighbours helpers; any variation in neighbour number can
  produce this); (3) reciprocal specialisation (a synergistic group-level benefit when helpers and reproductives
  specialise together). Conditions: uniform-neighbour groups with diminishing returns favour division when lambda mu > d
  (d neighbours; mu how easily the group splits into two classes of neighbouring cells; lambda the share of the public
  good given to neighbours); filament (d = 2) with linear returns: lambda > 1/2; well-mixed group with linear returns:
  lambda > (n-1)/n; random role assignment without coordination: with diminishing returns, division cannot evolve in
  any structure tested [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8789276/fullTextXML] (first part
  only). The paper notes that Michod (2006), Ispolatov et al. (2012) and Cooper and West (2018) suggested accelerating
  returns are needed, and that Yanni et al. (2020) found topological constraints favour division with diminishing
  returns; it says its well-mixed result is in "direct contradiction" to Yanni et al., the difference being whether
  lambda is allowed above (n-1)/n [read: same URL].
- **Caveats the paper gives.** Analysis uses small local changes in cooperation; between-individual differences need
  pre-existing variation, less likely in clonal groups except where microenvironments differ; coordination of roles
  must exist before or with division when returns do not accelerate, and its origin is unresolved; the visible text
  did not cover relatedness [read: same URL].
- **Other model papers found.** A Europe PMC search gave "Evolution of irreversible somatic differentiation" (Gao, Park,
  Traulsen, Pichugin 2021), "Asymmetry, division of labour and the evolution of ageing" (Pen and Flatt 2021) and
  "Enforced specialization fosters mutual cheating and not division of labour in the bacterium *Pseudomonas aeruginosa*"
  (Mridha and Kümmerli 2022) [snippet: Europe PMC search listing, not opened]. A Rueffler, Hermisson and Wagner 2012
  hit did not come up; Rueffler's convexity argument (trade-offs where the combined cost of two tasks is concave in the
  loss of performance favour specialists) is recalled only [memory].
- **Michod's convex trade-off, Margulis and Buss, the flagellation constraint (a cell cannot both beat a flagellum
  and divide because the same centriole is used).** All recalled, none opened [memory].
- **Disputed.** Whether accelerating returns (a convex trade-off) are necessary [read: Cooper 2021 text against the
  earlier papers it names]; whether clones need pre-existing variation [read: same]; the relative weight of
  efficiency against conflict [snippet: Cooper and West].
- **What it does NOT show.** That any particular animal cell-type split is the outcome of these conditions; the
  models have two roles and one payoff function, and the animal examples (nerve and muscle) have no measured trade-off
  curve in anything I opened.

### 5.2 Experiments and natural cases

- **Heterocysts.** In filamentous cyanobacteria, a single heterocyst develops about every 9-15 cells in a
  one-dimensional pattern with roughly constant spacing as cells divide; in symbiosis with plants up to 60% of cells can
  become heterocysts; low nitrogen starts differentiation through NtcA, and fixed nitrogen (ammonium, nitrate)
  suppresses it; heterocysts fix nitrogen while vegetative cells photosynthesise; heterocysts lack water-splitting PSII,
  so vegetative cells supply carbohydrate (thought to be sucrose); oxygen inactivates nitrogenase, so the heterocyst
  builds a microanaerobic interior with extra wall layers including a glycolipid barrier, degraded PSII and
  oxygen-scavenging proteins; once formed it "cannot revert"; NtcA regulates hetR (essential), which activates patS and
  hepA; PatS inhibits differentiation in neighbours; hetN is needed to maintain heterocysts [read:
  https://en.wikipedia.org/wiki/Heterocyst]. The page does not quantify the cost.
- **Volvox.** Mature colonies have hundreds to tens of thousands of cells in two types: many flagellate somatic cells
  and fewer germ cells (gonidia); somatic cells do not reproduce; the single-cell to undifferentiated multicellular
  transition took about 35 million years, and ancestors formed colonies at least 200 million years ago [read:
  https://en.wikipedia.org/wiki/Volvox]. The page does not mention the *regA* gene or the flagellation constraint, which
  I recall as the account of germ-soma split in *Volvox* [memory].
- **Not opened:** Bacillus biofilm differentiation, synthetic yeast division of labour, *Pseudomonas* enforced
  specialisation results beyond the title above [memory / snippet].
- **Germ against soma, reproductive division of labour first.** Recalled (Weismann; Michod; Buss) [memory]; note 56
  covers the multicellular transitions and the Maynard Smith and Szathmary list of transitions, so I did not repeat.
- **What it does NOT show.** That heterocyst-style irreversible differentiation is typical; the page gives no cost
  measurement.

---

## 6. Coarse-grained models of bodies

- **Cellular Potts model.** Each cell is a subset of lattice sites sharing one cell ID; the original Graner and Glazier
  Hamiltonian has an adhesion term (a coefficient J summed over neighbouring site pairs, counted only at boundaries
  between different cells including cell-medium; lower J means more sticking) and a volume term (lambda times the
  squared difference of volume from target); applications listed: cell sorting, tissue morphogenesis (convergent
  extension, elongation, invagination), tumour growth and invasion, collective migration, pattern formation,
  angiogenesis, stem cell dynamics, cell competition, drug therapy modelling; some extensions are partly or wholly
  off-lattice; it can represent parts of a cell or regions of fluid; the original covered two cell types [read:
  https://en.wikipedia.org/wiki/Cellular_Potts_model]. The page gives no scale (number of cells or lattice size) and no
  limitations section.
- **Excitable-sheet nerve-net model.** A minimal excitable-sheet model with only local connectivity reproduced the
  activity patterns of the Clytia RFamide nerve net [read: PMC13482580 URL]; this is a model of a tissue-level net in
  which neurons are nodes joined locally, not a model of every cell's chemistry.
- **Vertex and cell-centre tissue models, reaction-diffusion (Turing) on tissues, L-systems, functional-structural
  plant models (organs as units), CompuCell3D and "virtual tissue" frameworks.** Recalled; I could not read a page
  on any of them. The Wikipedia FSPM page gave HTTP 404 and the vertex-model page was about the physics lattice model,
  not epithelia [memory].
- **The clock-and-wavefront segmentation model** (oscillator plus decreasing gradient) is a coarse-grained
  description of the vertebrate somite process in two ingredients [read: segmentation page]; it treats cells as
  oscillators in a field and not as individuals.
- **Phytomer and plastochron.** A growth description in which the unit is the phytomer, produced at a rate set by the
  plastochron, is the unit used in plant modelling [read: phytomer page for the definition; the use in models is
  recalled].
- **What this does NOT show.** Where, for any of these, the cell count or unit count at which the coarse-graining
  stops matching a fine model; I found no page stating that.

---

## 7. Summary against the seven questions

**(a) The levels at which bodies are organised and which carries most variation.** Cell, tissue (four animal
types) [read: Tissue page], organ (two or more tissues grouped to a function) [read: same], repeated segment and
group of segments (tagma) [read: segmentation page; snippet for tagmosis], whole body plan (phylum, count not
verified). Modules are defined in at least three non-identical ways (variational, developmental, functional)
[snippet for the 2007 paper; memory]. I did not find a page that says which level carries most of the variation
evolution acts on. What the reads support: segments repeat and are differentiated by a regional identity code (Hox,
with heterochrony of up to three segments between arthropod groups) [read], plants add phytomers by meristems with no
fixed number [read], and cell-type counts differ by an order of magnitude between a placozoan (11 by atlas) and a
vertebrate (about 150-475) [read; snippet]. So variation is visible at both cell-type repertoire and
segment/module identity; whether one dominates is not shown.

**(b) How many kinds of unit and what sets the number.** Placozoan 11 (atlas) [read]; sponge low tens, cnidarian
about 14, arthropod about 51, diapsid about 154 on the 1994 chart (approximate) [snippet]; human 411 (with 145
neuron types), about 400, 475, up to about 6,000 estimated [read; snippet]. No agreed definition of cell type. What is
known about what sets it: it rises with body size with scatter [memory only]; a random-walk model fits through time
[snippet]; richer regulation (distal elements, expanded homeobox and zinc-finger TF families) accompanies the richer
ctenophore repertoire [read, three species only]. No source I opened shows a cause.

**(c) How neurons, muscle and sensory cells arose and how sure the field is.** The leading mechanism in the reads is
division of labour from a multifunctional cell: first neurons from mechanosensory-contractile cells (Arendt group,
hypothetical, authors "very far from certainty") [read]. Synaptic scaffold proteins predate neurons (sponge has most
of 36 post-synaptic families; flask cells co-express five; mRNA only) [read]. Ctenophore neurons may be independent
(Moroz, opinion; most ctenophore transmitters unknown) [read]; the recent review says nerve nets arose in the
cnidarian and bilaterian stems and that the ctenophore question is unresolved [read]. Centralisation (nerve cord,
brain) probably arose several times in bilaterians [read: Wikipedia, "molecular data suggest"]. Reafferent sensing
predates nervous systems, with sponge and placozoan body contraction working without neurons [read]. Striated muscle
is very likely convergent between cnidarians and bilaterians (47 components, 22 genomes, no shared lineage-unique
protein) while the contractile core is older than animals [read]. Sensory cells: mechanosensory cells with cilia and
shared bHLH specifiers are widespread [read]; choanocyte-to-choanoflagellate homology is debated [read]. Sureness:
high for muscle convergence at the level of striation; low for neuron number of origins; low for which function the
first neuron served.

**(d) How a nervous system comes to match a body it was not specified for.** By three layers that I read:
molecular gradients (ephrin and Eph give coarse topographic maps; netrin, slit, semaphorin steer axons) [read]; target-
matched neuron numbers via limited trophic supply (NGF; the half-die figure is memory only) [read for NGF, memory
for numbers]; and activity-dependent refinement and cortical allocation that follows input and behaviour (barrels
adjust to follicle loss within a window after P4; ocular dominance columns follow eye input; the star-nosed mole gives
about 52% of somatosensory cortex to a nose that is about 10% of its body; the third-eye bands form in the frog tectum;
ferrets use auditory cortex for coarse vision) [read; snippet for frog and ferret]. These show matching within limits
and an age window; they do not show matching for a part with no learnable relation to the rest. Supernumerary limb
innervation is recalled only.

**(e) Conditions under which division of labour is favoured.** From theory I read: high efficiency gain from
specialisation with an inefficiency penalty on doing both (the trade-off that makes the single-cell optimum a saddle)
[read: Ispolatov]; low within-group conflict and extreme specialisation (snippet: Cooper and West); accelerating
returns, or differences between cells (e.g. neighbour number), or reciprocal specialisation, and, for diminishing
returns, a group in which sharing exceeds a threshold (lambda above about 1/2 in a filament, above (n-1)/n in a
mixed group) or in which roles can be set with coordination [read: Cooper 2021]. Natural cases: heterocysts (nitrogen
fixation incompatible with oxygen-producing photosynthesis, one cell in 9-15) [read], *Volvox* germ against soma
[read: part]. The flagellation constraint and Michod's convexity are recalled only.

**(f) Coarse-grained body models and what they keep.** Cellular Potts: one lattice domain per cell with adhesion and
volume terms; it keeps cell identity, adhesion types, and shape within a target volume [read]. Excitable-sheet net:
local connectivity only, enough for a cnidarian net's activity pattern [read]. Clock-and-wavefront: oscillators plus a
gradient, enough for somites [read]. Phytomer-based plant growth: unit is the module [read for definition]. Vertex,
reaction-diffusion and FSPM: not read.

**(g) Open disputes.** Number of origins of neurons and the sister position of ctenophores [read]; whether a nerve
net is ancestral or derived in hemichordates and acoels [read]; whether the first neuron was sensory-contractile,
secretory or electrically coupled [read]; whether modularity is selected for or follows from connection costs and
mutational bias [read]; whether Hox expression marks homologous segments across arthropods [snippet]; whether
division of labour needs accelerating returns [read: Cooper 2021 against earlier models]; what a cell type is (no
agreed definition) [read]; whether column formation in cortex is activity-driven or chemotactic [read]; whether choanocyte
and choanoflagellate collar systems are homologous [read].

---

## What I could not open (recap)

Full texts of Arendt 2008; Arendt et al. 2016; Arendt, Tosches and Marlow 2016; Wagner, Pavlicev and Cheverud 2007;
Valentine et al. 1994; Cooper and West 2018; Tabula Sapiens and Tabula Muris; Rueffler et al. 2012; Michod; Bonner;
Bell and Mooers; Hamburger and Levi-Montalcini; Oppenheim 1991; Hubel and Wiesel; Katz and Shatz; Van der Loos and
Woolsey 1973; Constantine-Paton and Law 1978; Catania; Sur lab papers (only summaries); Hox and tagmosis reviews
(PMC3386884, 500 error); an epithelial vertex-model source; any FSPM, L-system or Cellular Potts primary source; any
source on Bacillus biofilms, synthetic yeast and regA; the second halves of the Europe PMC texts cut at 100,000
characters (Steinmetz, Sebe-Pedros, Arendt-group gastric pouches, Jokura and Jekely, Cooper 2021, Jekely 2021).
