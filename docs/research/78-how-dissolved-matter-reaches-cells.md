# Research note 78: how dissolved matter reaches cells: one cell, a clump, a sealed space, direct channels, and how simulations join cells to a grid of dissolved substances

**What was asked, and what was read.** Five questions from the owner: what sets the rate at which a dissolved substance enters one cell in still water; how matter reaches cells inside a clump or tissue; what seals a space between cells in the simplest organisms; which organisms have direct channels between neighbouring cells; and how cell-based simulations with a grid of dissolved substances join the two. The note reports what sources say. It designs and recommends nothing. Notes 76 (adhesion and bonds) and 77 (engines on graphics cards) are not repeated. Today is 3 Dec 2026. Anything marked "reader's inference" is my own calculation or reasoning from the quoted source, not a statement of the source.

**Tags.** `[full]` = full text of the paper or page, as far as stated. `[page]` = a page opened through the fetch tool, which returns an extract made by a small model, not the raw page; where it said the page was longer than it read, the characters read are given. `[abstract]` = abstract page only. `[snippet]` = a search-result summary, not the source text. `[recalled]` = recalled, not read. Grades: Established (several independent sources), Demonstrated (named study), Reported (one source, not checked), Argued (reasoned, not measured), Not shown, Not found.

**Access problems.** Seven PDFs came back from the fetch tool as binary (Berg and Purcell 1977, Bernoff and Lindsay 2017, Peterlin et al. 2012, Pineau et al. 2023, Solari et al. 2006, an arXiv brain-metabolism paper, Flow-Lenia). The tool saved its own copy of each and I converted that copy to text locally with `pdftotext`; nothing else was downloaded. The Berg and Purcell copy is a scan with a text layer, so a few symbols are garbled in the conversion (for example pi appears as w); the equations below were checked against the surrounding words. PubMed Central (PMC) pages showed a "checking your browser" page for many fetches; I did not work round that. Europe PMC's text service worked for some PMC articles and returned HTTP 500 for others (Nicholson 2012, Short 2006 by that route, Solari 2006 by that route, the S. epidermidis cluster paper, Dayel 2011). Refused or failed and not retried: Smith and Reese 2016 (Biological Bulletin, HTTP 403), Thomas et al. 2004 (HTTP 403), the iDynoMiCS 1.2 documentation host (connection refused), the Cell Press and Springer redirect pages for Nature Communications and BMC Developmental Biology (redirect to a sign-in cookie page, not followed), NUFEB documentation pages (title only returned), Green and Kirk 1981 and Hand and Gobel 1972 (abstract only, full text behind sign-in). Many claims are therefore snippet-level; each is marked.

---

## 1. Passive uptake by one cell in still water

### 1.1 What sets the rate

Two things are in series: the water outside the cell (diffusion towards the surface) and the membrane (crossing it). Sources give the first as a law with a closed form and the second as a measured permeability coefficient in cm/s.

- **Diffusion-limited maximum for an absorbing sphere.** Berg and Purcell write the diffusion equation D times the Laplacian of c equals the rate of change of c (their Eq. 1). For a cell that is a perfect sink, "in the steady state the current J of molecules to the cell" is J = 4 pi a D c_inf (Eq. 2, a = radius, D = diffusion constant, c_inf = concentration far away). They state it is "the largest current a cell of that size, however equipped, could collect by diffusion" (their Eq. 6, J_max). In a footnote the steady solution is given as c = c_inf (1 - a/r), with c = 0 at r = a. `[full]` (text converted locally). Grade: Established (the formula is the electrostatic capacitance analogy; a textbook result; here read in the original).
- **Time to reach steady state.** "The characteristic time for a change brought about by diffusion in a region of size a is a squared over D." `[full]`. Grade: Established.
- **Absorbing patches, not a whole surface.** Berg and Purcell: "The probability that a molecule that has collided with the cell will find a receptor is Ns/(Ns + pi a), if N receptors, each with a binding site of radius s, are evenly distributed over a cell of radius a." The intake is J = 4 pi D c_inf N s a / (N s + pi a) = J_max N s / (N s + pi a) (Eq. 8). The fraction of the surface covered is N s squared over 4 a squared. `[full]`.
- **How much surface must absorb.** Their example: patch radius s = 10 angstrom (1 nm), cell radius a = 1 micrometre. "The intake is half of J_max for N = pi a / s = 3,100. The receptor patches then occupy somewhat less than 1/1,000 of the cell's surface. The distance between neighbouring patches is about 60 times the patch radius." `[full]`. A real fit to bacteriophage lambda adsorption on E. coli gave half of the maximum rate at fewer than 500 receptors, with 0.5% of the surface adsorbing (s = 52 angstrom from the fit) `[full]`. If the same patches were merged into one patch the current would fall from J_max/2 to J_max over the square root of 3,100 (their words). If placed at random rather than evenly, the current is "only slightly smaller"; a numerical test showed the difference does not exceed a few percent for N above 50 `[full]`. Grade: Demonstrated (one theoretical paper with one numerical check and one fit to data; its own equation is Eq. 8).
- **Later work.** Bernoff and Lindsay (2017) state that Berg and Purcell treated each pore as independent on an infinite plane, and that they "found the corrections to the Berg-Purcell formula that account for the enhancement of capture due to the curvature of the spherical target and the inhibition of capture due to the spatial interaction of the pores." They note "in biological systems there can be thousands of receptors whose radii are 0.1% the radius of the cell" and resolve that limit numerically to about one part in 10 to the 8th `[full]` for the abstract and introduction only (the rest of the 87,000-character conversion was searched by keyword, not read through). Grade: Demonstrated (one study; the size of the correction was not read).
- **Membrane.** Finkelstein (1976) concludes that water and small nonelectrolytes cross lipid bilayers by solubility-diffusion (a membrane that behaves "more like an oil"), and that unstirred layers matter: permeability could not be measured for three solutes on lecithin membranes because "unstirred layer corrections were too large" `[page]` (full text, with the main table garbled by character recognition). Subczynski et al. 1992 compare the measured oxygen permeability of a membrane with a water layer of the same thickness, with P_w = (oxygen diffusion coefficient) / (membrane thickness) `[page]`.
- **Reader's inference (not in a source read):** the flux across a membrane is permeability times membrane area times concentration difference, so the units cm/s times cm squared times mol per cm cubed give mol/s; the two resistances (outside water, membrane) add in series. Neither source states the series rule in these words.

Worked numbers (reader's inference from Eq. 2 and the a squared over D rule, taking D = 10 to the minus 5 cm squared per second, as in Berg and Purcell's own examples, a = 1 micrometre, c_inf = 1 micromolar with 1 M = 6 x 10 to the 20 per cm cubed from their text): J_max is about 7.5 million molecules per second; the time a squared over D is about 1 millisecond.

### 1.2 Size of the depleted zone

- Berg and Purcell's steady profile c = c_inf (1 - a/r) puts the concentration at half the far value at r = 2a (reader's inference from their formula). `[full]`.
- A modelling paper on phytoplankton (PMC10966674, via Europe PMC) quotes Siegel's definition: the region in which a cell depletes nutrients to below 80% of the far concentration, "five times the cell diameter regardless of cell size". It says the equations are images in its text and could not be read `[page]` (about 2,000 words seen). Grade: Reported (a definition and a number from a modelling source).
- Jackson (J Exp Biol, cited in a search summary): a marine bacterium of radius 0.25 micrometre has a depleted zone, to half the background, of radius 0.5 micrometre, about 238 times its volume. `[snippet]`. Grade: Reported.
- Measured, not modelled: a pH boundary layer around one large alga grew from 18 +/- 4 to 122 +/- 17 micrometres when seawater pH fell from 8.00 to 7.78 `[snippet]`. Direct measurements of a nutrient-depleted zone around a single micrometre-sized cell: Not found. Grade: Not found.
- Flow: a cell of 10 micrometres gains almost nothing from sinking; 50 micrometres gains 30 to 40% (one model, via the search summary); over 20 micrometres needed for over 50% `[snippet]`. Berg and Purcell: "The adsorption rate for molecules of moderate size cannot be significantly enhanced by motion of the cell or by stirring" `[full]` (abstract).

### 1.3 Measured permeability coefficients

All values below are for membranes; units converted to cm/s by me where the source used micrometres per second (1 micrometre per second = 10 to the minus 4 cm/s).

| Solute | Value | Membrane and conditions | Read as |
|---|---|---|---|
| Na+ | 10 to the minus 12 cm/s (lower end of a 10-order range) | lipid bilayer, figure caption in a textbook chapter | `[page]` |
| Na+ | about 2.1 x 10 to the minus 13 cm/s | egg lecithin vesicles, 25 C | `[snippet]` |
| Glucose | 2.4 x 10 to the minus 10 cm/s | synthetic lipid bilayer, 25 C | `[page]` (table with no citation) |
| Glucose | about 0.3 x 10 to the minus 10 (vesicles) and 1.1 x 10 to the minus 10 cm/s (planar), egg lecithin, 25 C; an early upper limit of 10 to the minus 8 was revised down by two orders | bilayers | `[snippet]` |
| Glucose | 2.0 x 10 to the minus 4 cm/s | human red blood cell (with a transporter) | `[page]` |
| Mannitol | 4.4 x 10 to the minus 11 cm/s | synthetic bilayer | `[page]` |
| Acetamide | 1.65 x 10 to the minus 4 cm/s | lecithin bilayer (Finkelstein 1976, footnote 4) | `[page]` |
| Urea | 0.013 +/- 0.001 micrometre/s = 1.3 x 10 to the minus 6 cm/s | POPC giant vesicles, from osmotic swelling | `[full]` (arXiv, converted locally) |
| Glycerol | 0.0053 to 0.019 micrometre/s = 5 x 10 to the minus 7 to 2 x 10 to the minus 6 cm/s, rising with concentration (0.1 to 0.2 M) | POPC giant vesicles | `[full]` |
| Ethylene glycol | 0.046 to 0.10 micrometre/s = 5 x 10 to the minus 6 to 10 to the minus 5 cm/s | POPC giant vesicles | `[full]` |
| Water | 0.2 x 10 to the minus 2 cm/s (upper end of the range) | lipid bilayer, textbook caption | `[page]` |
| Water, urea, others | Water's Pd is about 3 times (lecithin) to 10 times (with cholesterol) the value predicted by the oil model; urea about 5 times below average; absolute values vary more than 100-fold between tightest and loosest membranes | Finkelstein 1976 | `[page]` |
| CO2 | about 1 cm/s ("certainly > 0.16 and probably around 1") for cholesterol-free bilayers; 0.15 cm/s red cells; about 0.01 cm/s membranes with 40% cholesterol; about 0.001 cm/s apical colon membrane; 0.00016 cm/s bladder | Endeward et al. 2014 | `[page]` (first two thirds, 100,000 of 241,631 characters) |
| CO2 | 0.35 and 3.2 cm/s in two other studies | bilayers | `[snippet]` |
| O2 | 42.0 cm/s at 37 C (7.2 at 10 C; 21.1 at 20 C); a water layer of the same thickness: 93.5 cm/s at 37 C | Chinese hamster ovary plasma membrane, spin-label method | `[page]` (full article body; reference list cut) |
| O2 | 4.1 cm/s (predicted, not measured) | phospholipid membrane | `[page]` (Endeward, Table 1) |
| Cl- / HCO3- | 10 to the minus 4 to 10 to the minus 3 cm/s | red cell (through a protein) | `[page]` |

**Range.** From Na+ near 10 to the minus 12 or minus 13 cm/s to CO2 near 1 cm/s and oxygen 42 cm/s, a span of about 13 orders of magnitude for bilayers (reader's inference from the rows; the textbook caption gives 10 orders from Na+ to water). Small gases cross about as fast as a water layer of the same thickness (oxygen: half, at 37 C). Charged ions are the slowest by far. Sugars are about 10 to the minus 10 in a pure bilayer and 10 to the minus 4 with a transporter: six orders. Grade: Established that the span is very large (several independent sources); Demonstrated for each single value.

---

## 2. Matter reaching cells inside a clump or tissue

### 2.1 Effective diffusion coefficient as a fraction of the value in water

| System | Reported fraction D_e / D_water | Solute | Read as |
|---|---|---|---|
| Biofilms (Stewart 2003 commentary) | range about 0.2 to 0.8, mean about 0.4; suggested working values 0.6 for light gases (O2, N2O, CO2, CH4) and 0.25 for most organic solutes | various | `[page]` (full page, 8,000 to 9,000 words) |
| Same | 0.57 O2 in Pseudomonas aeruginosa biofilm; 0.70 chloride in mixed biofilm; 0.5 hydrogen peroxide; 0.2 chlorhexidine in dental plaque; 0.25 a fluorescent probe | | `[page]` |
| S. epidermidis cell clusters | rhodamine B about 11%, fluorescein about 32% of the water value | | `[snippet]` |
| Brain tissue (Nicholson and co-workers) | tortuosity about 1.6, extracellular volume fraction about 0.2; "a small molecule has an effective diffusion coefficient about 2.56 times smaller than in free solution" (so about 0.39; the ratio is the square of tortuosity) | small ions such as tetramethylammonium | `[full]` (arXiv paper 2211.02182, converted locally; it cites the experimental papers, which were not opened) |
| Same | geometric tortuosity 1.4 to 1.5 in a random space-filling obstacle model; Monte Carlo models with dead-end spaces "could reach, and even substantially exceed, the experimental value of 1.6 at an ECS volume fraction of 0.2" | | `[full]` (as cited in that paper) |
| Snowflake yeast cluster (model parameters) | cluster value 17.1 square micrometres per second against 2,000 in the medium; combined as D_eff = packing fraction x D_cluster + (1 - packing fraction) x D_medium | oxygen | `[full]` (bioRxiv preprint, converted locally) |
| Tumour spheroids and tissue | IgG diffusion reported as a ratio to free solution, with no difference between spheroids and tumours; 2 MDa dextran diffusion rose after enzymes that digest matrix, 150 kDa dextran did not; nanoprobes up to 10 nm radius moved unobstructed in matrix regardless of spheroid type | dextrans, IgG, nanoparticles | `[snippet]` |

What the sources say causes the reduction. Stewart: "microbial cells, extracellular polymers, abiotic particles, trapped gas bubbles", and it depends on biomass density and the solute's properties `[page]`. The same commentary's wider review distinguishes the diffusion coefficient in the water volume from the effective diffusive permeability for the whole biofilm volume, which differ by about the porosity (via a search summary) `[snippet]`. Brain tissue: volume taken by cells (obstruction), geometry of the narrow clefts (tortuosity), and dead-end spaces `[full]` through the cited modelling.

Small against large solutes. The one biofilm source read separates only gases (0.6) from most organic solutes (0.25) and gives no size classes `[page]`. The cluster fluorescent-probe numbers (about 11% for rhodamine B, about 32% for fluorescein) and the dextran result above point the same way, but I did not read their primary papers. Grade: Established that the reduction is moderate (a half to a fifth) for small solutes in biofilms and tissue (several sources); Reported for large solutes.

The yeast cluster value (0.0086 of water, my division of 17.1 by 2,000) is a model parameter cited from another paper; it is a different quantity from the biofilm and brain figures, which are whole-volume averages (reader's inference). I did not open the source it cites.

### 2.2 Depth at which oxygen or nutrient runs out

- **Tumour spheroids.** Grimes et al. 2014 (DLD1 colorectal spheroids, nine spheroids to 17 days, 360 measurements each): the diffusion limit, the radius at which the central oxygen partial pressure reaches zero, is 232 +/- 22 micrometres in the abstract (233 +/- 22 in the Results), and "does not depend on spheroid size". The oxygen diffusion coefficient was "assumed to be close to that of water" at 2 x 10 to the minus 9 square metres per second, not measured. Oxygen consumption rate 7.29 +/- 1.4 x 10 to the minus 7 cubic metres per kilogram per second. Outer oxygen 100 mmHg. Literature values cited: 100 to 200 micrometres `[page]` (first 100,000 of 110,872 characters; the equations are images). Grade: Demonstrated (one cell line).
- **Biofilms.** Pseudomonas aeruginosa: oxygen-limited protein synthesis confined to about the top 30 micrometres, oxygen penetrating about 50 micrometres (Xu et al. 1998); about 50 micrometres into colony biofilms 210 micrometres thick (Walters et al. 2003); a growth zone of 16 to 38 micrometres matching the microelectrode profile (Abdul Rani 2007); about 77 micrometres calculated (Stewart teaching text) `[snippet]` (all four). Grade: Reported, with agreement across four search-summary items; none opened.
- **Snowflake yeast.** Model: oxygen enters from outside a cluster of average radius 17 micrometres (standard deviation 3), cells are more densely packed near the core, local packing fraction at most 0.673; the share of cells with enough oxygen to grow is computed from the model. "In this system, respiration consumes oxygen faster than it can diffuse into the media, resulting in a mean partial pressure of oxygen at about 26% of present atmospheric levels." `[full]` (preprint, not peer reviewed; the figure with the computed share was not readable in the text conversion). Grade: Argued (model with parameters from earlier papers).
- **Volvocine algae.** Short et al. 2006: diffusive uptake grows linearly with colony radius while the nutrient current needed "grows quadratically"; they put the radius at which the two are equal, the "bottleneck radius", at about 50 to 200 micrometres for phosphate or oxygen, "comparable to Pleodorina" at the low end and to the smallest germ-soma Volvox at the high end. Colonies hold about 1,000 (V. carteri) to 50,000 (V. barberi) cells; V. gigas reaches about 1 mm radius; measured Peclet numbers near V. carteri are 100 to 300 `[page]` (full article, figures not readable). Solari et al. 2006 give the same Peclet idea (Pe = 2UR/D much greater than 1) `[full]` (converted locally). Grade: Demonstrated (measured flow) and Argued (the bottleneck radius).

### 2.3 Measured cost to inner cells of being in a simple cluster

- Volvox carteri (Solari et al. 2006): gonidia (reproductive cells) grew 12.92 +/- 0.90 micrometres in diameter in 7 hours in normal colonies. Permanently deflagellated colonies in still medium grew 4.31 +/- 1.89 micrometres less (after correcting for the inhibitor), and "the negative effect disappeared" when the medium was mixed by bubbling; "permanently deflagellated colonies grew as well as normal flagellated colonies when the medium was artificially mixed". Gonidia freed from broken colonies grew 3.28 +/- 0.61 micrometres less than gonidia in normal colonies `[full]` (converted locally). This measures the cost of missing flow, not the cost of an inner position. Grade: Demonstrated (one species, one growth variable).
- Snowflake yeast: the preprint reports that large size "reduces the potential for resources to diffuse into the cluster interior" and that growth of interior cells is limited by oxygen. In their medium glucose is "approximately 4 orders of magnitude higher concentration than oxygen" `[full]`. A direct measurement of the growth rate of interior against outer cells: Not found. Search summaries of Bozdag et al. 2021 (Nature Communications) report that anaerobic populations evolved large clusters (about 450,000 cells after 600 days) while aerobic ones did not, and that earlier clusters stopped at 300 to 400 cells `[snippet]`. Grade: Reported.
- Spheroids and biofilms: the inner cells are in a hypoxic or dead core (section 2.2), but a per-cell growth cost against depth was not found in the sources opened. Grade: Not found.

---

## 3. What seals a space

Short answer from the sources read: sealing was tested in only a few of the organisms asked about. Where it was measured, it was a property of the contacts between cells; adhesion alone did not seal in the one case where both were tested (Placozoa), and in sponges a seal was reported without the usual sealing proteins.

| Organism | Structure said to stop passage between cells | Measured leak or tracer | Read as |
|---|---|---|---|
| Freshwater sponge (Spongilla cultures; Adams, Goss and Leys 2010) | Not identified. Desmosomes and septate-like junctions exist in sponges but few of the genes for conventional septate junctions are present; cadherins and catenins are in the sponge genome; "as far as it is known there are no aqueous junctions (e.g. gap junctions)"; membranes in tight contact with regions of fusion near the apical contacts; cell membranes "separated by a small 15 nm intercellular gap" | transepithelial resistance (TER) above 300 and up to 5,500 ohm cm squared; means 1,932.5 (gemmule-derived, n = 22) and 1,098.5 (aggregate-derived, n = 33); transepithelial potential about -3 mV; 3H-inulin (5 kDa, 1.5 nm) excluded, only 0.8% passed in 3 h in the highest-resistance culture; cultures under 500 ohm cm squared let inulin accumulate on the far side; ruthenium red (859) excluded from the clefts; the sealing "is not calcium dependent" (EGTA and EDTA did not lower resistance more than control) | `[page]` (whole article body, figures not seen) |
| Same | The paper states "sealing and adhesion may therefore occur in the absence of classical occluding and adherens molecules or junctions"; its abstract says the Amphimedon genome "lacks the classical occluding genes" (neurexin IV, occludins, claudins) | | `[page]` |
| Placozoa (Trichoplax; Smith and Reese 2016) | Adherens junction only: "neither tight, septate, nor gap junctions are evident, leaving only the adherens junction to control the permeability of the epithelium" | small dextrans (under 4 kDa) "move easily between the cells"; larger ones enter slowly, except with reduced calcium; later paper: molecules under 10 kDa diffuse freely | `[snippet]` (paper returned 403) |
| Cnidaria (Hydra; Hand and Gobel 1972) | Septate junctions: each septum a single row of hexagons with sides 50 to 60 angstrom (about 5 to 6 nm), attached to the membranes at 80 to 100 angstrom intervals; conclusion that the junction "may possess some barrier properties" | lanthanum hydroxide and ruthenium red used as tracers; the penetration result and the cleft width were not in the abstract | `[abstract]` |
| Hydra transepithelial resistance or paracellular tracer flux | Not found | | Not found |
| Volvox and relatives | Cytoplasmic bridges link cells in the embryo (section 4); after inversion in most smaller volvocaceans and about half of Volvox species the bridges disappear and a new extracellular matrix "takes over the role of holding the organism together" (a review, via search summary). A sealing structure: Not found | | `[snippet]` |
| Choanoflagellate colonies (Salpingoeca rosetta; Dayel et al. 2011) | Cells in rosettes and chains are joined by "a combination of intercellular bridges, extracellular matrix, and filopodia" (a search summary of the paper); a sealed lumen or tracer test: Not found | | `[snippet]` |
| Mouse embryo at compaction | Tight junctions: ZO-1 first appears at compaction of the 8-cell embryo; the trophectoderm tight junction "seal regulates the leakage of blastocoel fluid"; blocking the Na+/K+ pump raised the share of embryos accumulating 4 kDa and 40 kDa FITC-dextran in the blastocoel; ZO-1 assembly depends on cell adhesion and actin (inhibiting adhesion at the 8-cell stage delayed ZO-1 appearance), "a secondary event" | tracer entry, as above; resistance values: Not found | `[snippet]` (several abstracts) |
| Plants | Casparian strip, a ring of lignin in the endodermis (made without suberin in Arabidopsis); it "forms a supracellular network between cells within the layer, sealing the extracellular space"; propidium iodide, an apoplastic tracer, is blocked from the inner layers once the strip appears. Cell walls hold cells together | propidium iodide only; no size cut-off verified | `[snippet]` |

**Is sealing separate from adhesion?** In Placozoa, adhesion (adherens junctions) alone gives a partial barrier: small molecules pass, larger ones slowly (`[snippet]`). In sponges the authors argue the seal is calcium-independent and not made of the classical adherens or occluding molecules, "a hypothesis" (`[page]`). In the mouse embryo, tight junction assembly depends on prior adhesion (`[snippet]`). Plants: the sealing structure (Casparian strip) is distinct from the wall that adheres cells (`[snippet]`). Grade: Reported for each; four organisms, one source each, none opened in full except the sponge paper. Not shown for volvocine algae, choanoflagellates, cnidarians (no sealing measurement found).

**Width of the cleft between adhering, unsealed cells.** Sponge cultures: 15 nm between membranes (`[page]`, citing earlier work). Adherens junction in rat intestinal epithelium: about 200 angstrom (20 nm), "maintained throughout the junction" (an image caption from an old micrograph series, `[snippet]`). Desmosome: intermembrane space 20 to 25 nm; tight junction: "11 to 15 nm wide" in a review, with no statement whether it is cleft or the fused membranes (`[snippet]`, doubtful). A source for the gap-junction gap of 2 to 4 nm: Not found. Whether dissolved matter passes along such a cleft: yes in Placozoa (under 4 kDa easily, `[snippet]`), and in sponge cultures below about 500 ohm cm squared inulin passes (`[page]`). Grade: Reported.

**Leak of sealed against unsealed layers.** Sponge TER 300 to 5,500 ohm cm squared (Spongilla cultures) against "typically a resistance of 500 to 1500 ohm cm squared is associated with a tight epithelium" and a freshwater fish gill up to 40,000 ohm cm squared (both quoted in the sponge paper, `[page]`). Resistance in the sponge culture fell to about 30% of its first value over 10 minutes. The mouse trophectoderm figure is a tracer count, not a resistance. Grade: Demonstrated for the sponge numbers; the vertebrate values are quoted second-hand.

---

## 4. Direct passage between touching cells

| Organism or structure | Channel | Size of molecule that passes | Read as |
|---|---|---|---|
| Volvox embryo (Green and Kirk 1981) | Cytoplasmic bridges from incomplete cytokinesis: "hundreds form in each division cycle"; a regular 500 nm spacing between bridges within bands; existing bridges are divided between daughter cells; total number per embryo rises while the number per cell falls from the fourth cleavage; bridge diameter, role, adult persistence and passage of material not in the abstract. A companion paper reports bridges arise where vesicles along the furrow fail to fuse | not found | `[abstract]` (and `[snippet]` for the companion) |
| Volvox adult | Bridges persist in three Volvox lineages that evolved this independently; in most smaller volvocaceans and about half of Volvox species they disappear after inversion | not found | `[snippet]` |
| Choanoflagellate colonies (S. rosetta) | Intercellular bridges, "fine"; they connect some but not all neighbours; septins act at the nascent bridge; disrupting septins gives large multinucleate cells | not found | `[snippet]` |
| Plants | Plasmodesmata. The classic 1 kDa limit from microinjection is said to be misleading (injection may close the channels); the limit is "typically at least 27 kDa (the size of GFP), and can often be larger"; 27 to 81 kDa with GFP multimers; one source about 70 kDa, funnel type up to 120 kDa; the term "cut-off" is argued to be misleading since "clear cutoffs ... are rarely observed" | up to at least 27 kDa | `[snippet]` (several reviews) |
| Gap junctions (animals) | Connexin channels. Traditional rule: passes molecules up to about 1 kDa; another review cites about 0.6 kDa and a limit of 12 to 15 angstrom; the limit depends on the connexin, with charge selectivity as well as size | about 0.6 to 1 kDa | `[snippet]` |
| Sponges | No gap junctions known (above, `[page]`) | not applicable | `[page]` |
| Placozoa | No gap junctions (above); matter passes between cells in the fluid cleft (under 4 to 10 kDa) | under about 4 to 10 kDa between cells | `[snippet]` |
| Hydra | Septate and gap junctions both described in the 1972 title; a 1980 electrophysiological study reported no gap-junction coupling (via search summary) | not found | `[abstract]`, `[snippet]` |
| Fungal hyphae | Septal pores. Opening 41 +/- 1.5 nm in Zymoseptoria tritici, plugged by a Woronin body of 128.5 +/- 3.6 nm; in Aspergillus niger open septa "reduced the mobility rate of PA-GFP about 500 times" and no streaming was seen through closed septa; a review: the pores let through inorganic ions and small water-soluble organic molecules; basidiomycete cap 450 to 600 nm with openings of about 100 nm | PA-GFP (27 kDa) passes slowly | `[snippet]` |

Which pass matter only through the fluid between cells: Placozoa (small solutes), and sponges as far as the sources read show (TER and tracer, section 3). Grade: Reported for each row; a measured size cut-off for volvocine or choanoflagellate bridges: Not found.

---

## 5. How simulations join separate cells to a grid of dissolved substances

Rows (a) to (e) are the five questions. "No" for obstruction means the source reads as cells being only sources and sinks; it does not mean the authors tested it.

### 5.1 PhysiCell and BioFVM

- **(a) Do cells obstruct diffusion?** No rule found. BioFVM's equation: d(rho)/dt = D Laplacian(rho) - lambda rho + S(rho* - rho) - U rho + sum over cells k of 1_k(x) [S_k (rho_k* - rho) - U_k rho], where 1_k is 1 inside cell k and 0 otherwise, W_k is the cell volume, D is a diffusion coefficient common to the whole domain (not changed by cells). The text does not state that cells occupy volume or obstruct diffusion `[page]` (Ghaffarizadeh et al. 2016, via Europe PMC; main text, supplement not seen; equations read from MathML). The source file for the grid reports no volume-exclusion code `[page]` (BioFVM_microenvironment.cpp, whole file).
- **(b) How is uptake or secretion applied?** To the single voxel that contains the cell: `(*pS)(current_voxel_index) += temp1; ... /= temp2; ... += temp_export2`. The header comment gives the model dp/dt = S (T - p) - U p, discretised as p(n+1) = (p(n) + temp1)/temp2. With coupling factor f = dt x V_cell / V_voxel: temp1 = f x S x T; temp2 = 1 + f x (S + U). Net export rates are added as dt x export / V_voxel. The code carries the comment "needs a fix" next to the coupling factor `[page]` (BioFVM_basic_agent.cpp, whole file). Diffusion itself uses first-order implicit operator splitting, locally one-dimensional (LOD) solves with the Thomas algorithm, finite volumes, zero-flux outer boundary; cell and bulk source terms by backwards Euler `[page]`.
- **(c) Do cells displace water?** No. The grid holds a density in every voxel, including voxels with cells; cell volume enters only as the factor V_cell / V_voxel in (b) `[page]` (reader's inference from the same code).
- **(d) Exact conservation?** Not stated in the paper `[page]` and not in the grid source `[page]`. The agent code does subtract the extracellular change from the cell's `internalized_substrates` when tracking is on (the extracellular change is "total_extracellular_substrate_change"), but the net-export term is subtracted from internal stores separately `[page]`. BioFVM-B (arXiv 2602.05017) says finite difference methods "do not inherently conserve mass" in contrast to finite volume, but gives no conservation statement for itself `[page]` (full text). Dirichlet voxels are overwritten with set values, with no comment on conservation `[page]`. Grade: Not shown.
- **(e) Negative concentration.** No clamp or "negative" in the grid file `[page]`. The implicit update has a positive denominator when the rates are non-negative, and the numerator is non-negative when densities and saturation densities are; so the update keeps a non-negative density non-negative (reader's inference from the formula). The export term is added after the division and is not tied to the density in the voxel (reader's inference), so it can drive a voxel below zero. The paper says the scheme is stable even for large time steps and does not address positivity `[page]`.

### 5.2 iDynoMiCS (versions 1 and 2.0)

- **(a)** iDynoMiCS 2.0: Fickian diffusion on 2D or 3D grids, d(S_s)/dt = div(omega_s grad S_s) + q_s, where omega_s(x) is the local diffusivity, so a spatially varying diffusivity is possible; boundaries solid, fixed concentration, periodic, or joined to a well-mixed compartment; solutes use a pseudo steady-state assumption. A statement that biomass or matrix lowers local diffusivity was not found in the text seen `[page]` (PMC10947719, first 100,000 of 225,693 characters). iDynoMiCS 1 Solver_multigrid: the diffusivity field and the boundary-layer field are loaded from the domain (`_diffusivity.setFinest(myDomain.getDiffusivity())`, `_bLayer.setFinest(myDomain.getBoundaryLayer())`); the file itself does not set biofilm against bulk values `[page]`. One later model's appendix lists `biofilmDiffusivity` as a multiplier on the water diffusivity (0.8), `boundaryLayer` 13 micrometres and a 2 micrometre solute grid; it says its baseline values came from the iDynoMiCS tutorial and some were changed `[snippet]`.
- **(b)** iDynoMiCS 2.0: per-reaction production q_{i,j} = N_{i,j} r_j; the agent-to-grid mapping was not in the text seen `[page]`. iDynoMiCS 1: biomass is put on the grid first (`fitAgentMassOnGrid`) and each reaction is applied per multigrid level and order; bulk is updated through boundary objects ("solute change rates in fg per litre per hour") `[page]` (source).
- **(c)** Not stated in the sources seen.
- **(d)** iDynoMiCS 2.0: "Mass is conserved and thus the mass balance of any 'element' in the model system should be closed." `[page]`. No conservation check in the iDynoMiCS 1 file read `[page]`. Grade: Reported as a principle; not shown as a test.
- **(e)** iDynoMiCS 2.0: not addressed in the text seen `[page]`. iDynoMiCS 1: after interpolating up a level, `_solute[iSolute].truncateConcToZero(order)` sets negative values to zero `[page]`. Setting negatives to zero adds mass (reader's inference: a negative value replaced by zero raises the total).
- Lardon et al. 2011 (the iDynoMiCS 1 paper): not opened.

### 5.3 NUFEB

- **(a)** Substrates on a Marker-And-Cell grid; "Nutrient transport is described using the diffusion-advection-reaction equation"; forward Euler in time, central finite differences in space; biofilm porosity is named as a cause of advection; the article states no reduced diffusivity for biomass `[page]` (PMC6932830, first 100,000 of 163,322 characters). The code does have one: with `dcflag == 2` grid cells with biomass get the diffusion coefficient times a fixed ratio (`dcratio`); with `dcflag == 1` a density-dependent power-law formula; the default is a constant `[page]` (fix_bio_kinetics_diffusion.cpp, whole file); the function that sets it "is defined here but is not called in this file".
- **(b)** "The rate of nutrient consumption (or reaction rate) is calculated at each voxel" `[page]`. In code, for each regular cell: `res = jX + jY + jZ + nur_grid; nus_grid = nus_prev + res x diff_dt`, where the flux terms are second differences and nur_grid is the uptake rate from the kinetics `[page]`.
- **(c)** Not stated.
- **(d)** The bulk liquid balance is labelled "Mass balance in bulk liquid" (inflow, outflow and the total consumption in the biofilm volume); oxygen, CO2, Na and Cl are excluded from it ("kept constant by aeration"); cell division conserves the mass of the two daughters; "the file contains no explicit global mass-conservation check" (the tool's reading of the source) `[page]`.
- **(e)** Values at or below zero are replaced by a floor, `nugrid = MIN_NUS`, in `diffusion()` and `closed_system_scaleup()`; a negative bulk value is clamped to `MIN_NUS` in `compute_bulk()` `[page]`. The article does not describe this `[page]`. The tool noted two code lines that "look suspicious" (a single Dirichlet value shared by all nutrients; periodic offsets); I did not check these.

### 5.4 CompuCell3D

- **(a)** DiffusionSolverFE supports "cell type dependent diffusion/decay coefficients"; one can "override this specification for regions occupied by certain cell types" with `<DiffusionCoefficient CellType="...">`; the example sets a coefficient to 0.0 in one cell type, but the page does not say this blocks diffusion. `<DoNotDiffuseTo>` appears only in the FlexibleDiffusionSolver material `[page]` (reference manual 4.3.0; the "latest" page returned 404).
- **(b)** Secretion is declared per cell type under `<SecretionData>`; the solver "secretes substance gradually so that there is equal amount of secretion before each call of the diffusion", unless `<DoNotScaleSecretion/>` restores the older all-at-once behaviour; which pixels receive it is not stated on that page. In the Secretion plugin functions are named by place (inside the cell, at the boundary, outside the boundary, centre of mass) and need pixel tracking. Uptake: "when available concentration is greater than max_amount, then max_amount is subtracted from current_concentration"; otherwise "we subtract relative_uptake times current_concentration", called as `uptake*(cell, max_amount, relative_uptake)` `[page]`. The manual advises against the Secretion plugin together with DiffusionSolverFE in version 3.6.2 `[snippet]`.
- **(c)** The per-cell-type coefficient override implies the field exists on cell pixels; the page does not say so outright `[page]`.
- **(d)** Not described for the solver itself. The "Fluctuation Compensator" add-on "imposes total mass conservation in all cellular domains and the medium" over spin flips `[page]`. The Secretion page makes no conservation statement `[page]`.
- **(e)** Not mentioned for DiffusionSolverFE; negative values are discussed only for the steady-state solver, where secretion is entered as a negative constant `[page]`.

### 5.5 Morpheus

- Morpheus integrates cell-based models (Cellular Potts) with reaction-diffusion systems and "automatically integrates these models by appropriately mapping data between spatial models"; "This can be used to couple cellular behavior to morphogen concentrations in the extracellular environment." Obstruction, the mapping rule, conservation, negative values and boundaries are not covered in the main text; they point to the supplement, which was not available `[page]` (PMC3998129, main text only). The user documentation: Not found. Grade for (a) to (e): Not found.

### 5.6 Chaste

- Cell-based Chaste couples a PDE to cells with `CellwiseSourceEllipticPde`: u_xx + u_yy + a(x,y) u + b(x,y) = 0 style equation with diffusion 1.0; a(x,y) = -0.03 where a live cell is located and 0 where a cell died of oxygen deprivation; b = 0; finite elements solved with PETSc; Dirichlet boundary value 1.0 on the outer boundary; each cell stores the local concentration in `CellData` and its cell-cycle model reads it `[page]` (spheroid tutorial, full page). In the tutorial the tool saw nothing on cell volume, obstruction, conservation or negative concentration `[page]`. The averaged-source variant, and the 2013 paper's coupling, were not opened. Grade for (c), (d), (e): Not found.

### 5.7 BacSim and individual-based biofilm models

- BacSim (Kreft et al. 1998, Microbiology 144): an extension of Gecko on the Swarm toolkit; later descriptions give "a simple two-dimensional lattice model for substrate diffusion", alternating diffusion and growth steps, and cells kept at a minimum distance apart; BacSim "is no longer developed or supported" and iDynoMiCS replaced it `[snippet]`. Uptake formula, conservation and negative handling: Not found (paper not opened).

### 5.8 Artificial life with both particles and diffusing chemicals

- No system with discrete particles and a diffusing chemical field with stated uptake and secretion, and a conservation statement, was found in the searches `[snippet]`.
- Flow-Lenia (Plantec et al. 2022) is a continuous cellular automaton with no particle component. "The sum of activations across all cells and for each channel is constant over time"; matter moves along a flow by "reintegration tracking", "a semi-Lagrangian grid based algorithm" that "conserves the total mass by adding up masses going on a same cell" `[full]` (converted locally, one section read).
- Field Life (arXiv 2611.32844, abstract only): a cellular automaton where each channel is a colour and mass moves towards higher attraction "in a way that conserves mass"; it is not particle-based `[abstract]`.
- Araudia: protocells and a chemostat; discrete protocell types with copy counts, nutrients as chemostat feeds, no spatial diffusion; the page states no mass conservation, only that no ecology can be a "perpetual motion machine" `[page]`.

### 5.9 Summary table

| System | (a) cells obstruct diffusion | (b) application to grid | (c) water displaced | (d) conservation stated | (e) negative values |
|---|---|---|---|---|---|
| PhysiCell/BioFVM | no rule found | voxel with the cell centre; implicit p = (p + dt f S T)/(1 + dt f (S+U)), f = V_cell/V_voxel | no | not stated | no clamp; implicit part stays non-negative (inference) |
| iDynoMiCS 2.0 | local diffusivity allowed; no biomass rule seen | mapping not seen | not seen | "mass is conserved" principle | not seen |
| iDynoMiCS 1 | field from domain | mass fitted to grid, reactions per level | not seen | none in file | truncated to zero |
| NUFEB | code: fixed fraction or density formula in grid cells with biomass; article: none | per voxel, explicit Euler | not stated | bulk balance only | floor value MIN_NUS |
| CompuCell3D | per-cell-type coefficient | per-type secretion; uptake max or relative | implied no | only with Fluctuation Compensator | not stated |
| Morpheus | not found | not found | not found | not found | not found |
| Chaste | not found | per-cell linear sink -0.03 at live cell | not found | not found | not found |
| BacSim | not found | not found | not found | not found | not found |
| Flow-Lenia (grid only) | not applicable | not applicable | not applicable | sum per channel constant; by construction | not applicable |

---

## Contradictions and inconsistencies between sources

1. **Oxygen permeability of a membrane.** Measured 42 cm/s at 37 C for a hamster ovary plasma membrane (Subczynski 1992) against 4.1 cm/s predicted for a phospholipid membrane from the CO2 value (Endeward 2014 Table 1): a factor of about 10. The 4.1 is marked there as predicted, not measured.
2. **CO2 permeability of bilayers.** 0.35 cm/s and 3.2 cm/s in two studies against "around 1 cm/s" as the best guess (`[snippet]` and `[page]`); the authors say measurements vary and that an unstirred layer matters.
3. **Biofilm D_e / D_water.** Range 0.2 to 0.8 with mean 0.4 and working values 0.25 (organics), 0.6 (gases) `[page]`, against about 11% to 32% for two dyes in S. epidermidis clusters `[snippet]`: the dye values sit below the stated range's mean and, for rhodamine B, below its bottom.
4. **Snowflake yeast cluster diffusivity.** 17.1 against 2,000 square micrometres per second, a ratio of 0.0086, against 0.4 to 0.6 for biofilms. The yeast number is a model parameter from a citation I did not open; the quantities may not be the same (reader's inference).
5. **Inconsistencies inside single sources.** Adams et al. 2010: the standard error of the aggregate-derived TER is 671.5 in the Results and 116.9 in a figure legend. Grimes et al. 2014: the diffusion limit is 232 +/- 22 micrometres in the abstract and 233 +/- 22 in the Results. Both are small.
6. **Placozoa small-molecule limit.** Under 4 kDa move easily (Smith and Reese 2016 abstract, via search summary) against under 10 kDa freely (a 2021 paper quoting it) `[snippet]`.
7. **Plasmodesmata limit.** About 1 kDa (classic) against at least 27 kDa and up to 70 to 120 kDa for some types (reviews quoted in a search summary). The reviews say the first is an artefact of injection.
8. **Tight junction width.** One review gives 11 to 15 nm for tight junctions, a width that overlaps the sponge gap of 15 nm and the adherens gap of 20 nm; it does not say what is measured.
9. **Berg and Purcell half-maximum numbers.** The text gives N = pi a / s = 3,100 for s = 10 angstrom and a = 1 micrometre and "somewhat less than 1/1,000" of the surface; the fraction from the formula N s squared over 4 a squared is about 7.8 x 10 to the minus 4 (reader's inference), consistent. The phage fit gives 0.5% of the surface at half maximum (s = 52 angstrom, a = 0.8 micrometre): larger because s is larger.

---

## Not found / could not open

- Direct measurement of a nutrient-depleted zone around a single micrometre-sized cell.
- Water, glycerol and glucose permeability values from one table with their original citations for a single bilayer type (Finkelstein 1976's Table I came through character recognition garbled; the Missner and Pohl papers were not available in open full text).
- A per-cell growth-rate measurement against depth in a snowflake-yeast cluster, spheroid or biofilm.
- Fractions of the free diffusion coefficient for large solutes in spheroids and biofilms from primary papers (only search summaries).
- Hydra, cnidarian, Volvox or choanoflagellate transepithelial resistance or tracer measurements of sealing.
- Gap size of gap junctions (2 to 4 nm) from a source.
- The diameter, role and permeability of Volvox cytoplasmic bridges (the 1981 papers: abstract only).
- Size cut-off for molecules through choanoflagellate or Volvox bridges.
- Documentation for Morpheus's coupling of cells to diffusing fields; the supplement to the Morpheus paper; Lardon et al. 2011; Kreft et al. 1998; Chaste's averaged-source variant.
- Any artificial-life system with both discrete particles and a diffusing chemical field that states how uptake is applied and whether the total is conserved.
- NUFEB manual page for its diffusion command (title only returned); iDynoMiCS 1.2 documentation (connection refused).
- Could not open: Smith and Reese 2016 (403), Thomas et al. 2004 (403), Nature Communications 2021 (redirect, not followed), BMC Developmental Biology 2016 (redirect, not followed), PMC pages blocked by a browser check (Stewart's S. epidermidis cluster paper, Nicholson 2012, Short 2006 and Solari 2006 on PMC itself).

---

## Sources, with how each was read

| # | Source | Used for | URL | Read |
|---|---|---|---|---|
| 1 | Berg and Purcell 1977, Physics of chemoreception, Biophys J 20:193 | 1.1, 1.2 | https://www.damtp.cam.ac.uk/user/gold/pdfs/teaching/old_literature/BergPurcell1977.pdf (abstract also at https://pmc.ncbi.nlm.nih.gov/articles/PMC1473391) | `[full]` converted locally |
| 2 | Bernoff and Lindsay 2017, arXiv 1707.04779 | 1.1 | https://arxiv.org/pdf/1707.04779 | abstract and introduction read; rest keyword-searched |
| 3 | Finkelstein 1976, J Gen Physiol 68:127 | 1.1, 1.3 | https://rupress.org/jgp/article/68/2/127/26771/ (abstract) and PMC2228420 via Europe PMC | `[abstract]` and `[page]` |
| 4 | Peterlin et al. 2012, arXiv 1205.4268 | 1.3 | https://arxiv.org/pdf/1205.4268 | `[full]` converted locally |
| 5 | Subczynski et al. 1992, oxygen permeability of CHO plasma membrane | 1.3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2229127 (via Europe PMC) | `[page]` |
| 6 | Endeward et al. 2014, How does CO2 permeate cell membranes, Front Physiol | 1.3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3884148 (via Europe PMC) | `[page]` first 100,000 of 241,631 characters |
| 7 | Stillwell, Membrane Transport, in An Introduction to Biological Membranes (2016) | 1.3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC7182109 (via Europe PMC) | `[page]` first 100,000 of 135,942 characters |
| 8 | Glucose and mannitol permeability table (St. John's University teaching page) | 1.3 | https://employees.csbsju.edu/hjakubowski/classes/ch331/transkinetics/tablepermeabilityglc.htm | `[page]`; no citation given on the page |
| 9 | BioNumbers entries (glucose, sugars, Na+ in lecithin vesicles) | 1.3 | https://bionumbers.hms.harvard.edu/bionumber.aspx?id=110810 and others | `[snippet]` |
| 10 | Siegel sphere of influence; phytoplankton (PMC10966674) | 1.2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC10966674 (via Europe PMC) | `[page]` |
| 11 | Jackson (depleted zone), Ploug et al. 1999 (Phaeocystis), a pH boundary layer study | 1.2 | https://pure.mpg.de/pubman/item/item_3154121_1/component/file_3166857/Ploug_et_al-1999-Limnology_and_Oceanography.pdf and others | `[snippet]` |
| 12 | Stewart 2003, Diffusion in biofilms, J Bacteriol | 2.1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC148055 | `[page]` whole page |
| 13 | S. epidermidis cluster diffusion paper | 2.1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC547266 | `[snippet]` |
| 14 | Brain metabolism model, arXiv 2211.02182 (cites Nicholson and co-workers) | 2.1 | https://arxiv.org/pdf/2211.02182 | `[full]` converted locally (background section) |
| 15 | Pineau et al. 2023 preprint, snowflake yeast (bioRxiv 2023.01.19.524803) | 2.1, 2.2, 2.3 | https://www.biorxiv.org/content/10.1101/2023.01.19.524803v1.full.pdf | `[full]` converted locally (preprint) |
| 16 | Bozdag et al. 2021, Nat Commun; Georgia Tech news item; National Geographic item | 2.3 | https://www.biorxiv.org/content/10.1101/2021.08.03.454982v2.full.pdf and others | `[snippet]` |
| 17 | Grimes et al. 2014, J R Soc Interface 11:20131124 | 2.2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3899881 (via Europe PMC) | `[page]` first 100,000 of 110,872 characters |
| 18 | P. aeruginosa biofilm oxygen studies (Xu 1998, Walters 2003, Abdul Rani 2007, Stewart text) | 2.2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC1913414 and others | `[snippet]` |
| 19 | Short et al. 2006, Flows driven by flagella of multicellular organisms enhance long-range molecular transport, PNAS | 2.2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC1482491 | `[page]` (full article) |
| 20 | Solari et al. 2006, PNAS | 2.2, 2.3 | https://vip.ext.unb.ca/papers/CristianPNAS.pdf | `[full]` converted locally |
| 21 | Dextran and IgG in spheroids (Eikenes and others; Nanoscale 2020) | 2.1 | https://ar.iiarjournals.org/content/30/2/359 and others | `[snippet]` |
| 22 | Adams, Goss and Leys 2010, PLoS ONE 5:e15040 | 3, 4 | https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0015040 | `[page]` (whole article body) |
| 23 | Smith and Reese 2016, Biol Bull 231:216 | 3, 4 | https://www.journals.uchicago.edu/doi/10.1086/691069 | `[snippet]`; page returned 403 |
| 24 | Hand and Gobel 1972, J Cell Biol 52:397 | 3, 4 | https://rupress.org/jcb/article-pdf/52/2/397/1070320/397.pdf | `[abstract]` |
| 25 | Green and Kirk 1981; Green, Viamontes and Kirk 1981, J Cell Biol 91:743, 756 | 3, 4 | https://rupress.org/jcb/article/91/3/743/19589/ and https://rupress.org/jcb/article/91/3/756/19597/ | `[abstract]`; reviews of bridge persistence `[snippet]` |
| 26 | Dayel et al. 2011, S. rosetta, Dev Biol; later choanoflagellate bridge papers | 3, 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3156392 | `[snippet]` |
| 27 | Mouse blastocyst tight junction papers (ZO-1, ZO-2, JAM-1, ouabain and dextran) | 3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2924801 and others | `[snippet]` |
| 28 | Casparian strip (Naseer et al. 2012 PNAS and others) | 3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3382560 | `[snippet]` |
| 29 | Epithelial junction cleft width (electron micrograph captions, a Frontiers review) | 3 | https://fibroblast.crbs.ucsd.edu/images/7621 and https://www.frontiersin.org/articles/10.3389/fcell.2022.819534/full | `[snippet]` |
| 30 | Plasmodesmata size exclusion limit reviews | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6963776 and others | `[snippet]` |
| 31 | Gap junction permeability reviews (Weber et al. and others) | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC1304503 and others | `[snippet]` |
| 32 | Fungal septal pore studies (Zymoseptoria, Aspergillus) | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4357997 and others | `[snippet]` |
| 33 | Ghaffarizadeh et al. 2016, BioFVM, Bioinformatics | 5.1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4824128 (via Europe PMC); bioRxiv version https://www.biorxiv.org/content/10.1101/035709v1.full-text had equations as images | `[page]` |
| 34 | PhysiCell BioFVM_basic_agent.cpp and BioFVM_microenvironment.cpp | 5.1 | https://raw.githubusercontent.com/MathCancer/PhysiCell/master/BioFVM/BioFVM_basic_agent.cpp and BioFVM_microenvironment.cpp | `[page]` each, whole file (as read by the fetch tool's extract) |
| 35 | BioFVM-B, arXiv 2602.05017 | 5.1 | https://arxiv.org/html/2602.05017v1 | `[page]` |
| 36 | iDynoMiCS 2.0 paper (Is it selfish to be filamentous in biofilms?) | 5.2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC10947719 (via Europe PMC) | `[page]` first 100,000 of 225,693 characters |
| 37 | iDynoMiCS source Solver_multigrid.java and DiffusionSolver.java | 5.2 | https://raw.githubusercontent.com/kreft/iDynoMiCS/master/src/simulator/diffusionSolver/Solver_multigrid.java | `[page]` whole file each |
| 38 | Appendix of a 2026 S. epidermidis cluster detachment paper (biofilmDiffusivity 0.8) | 5.2 | https://arxiv.org/pdf/2605.15364 | `[snippet]` |
| 39 | NUFEB paper (Li et al. 2019) | 5.3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6932830 (via Europe PMC) | `[page]` first 100,000 of 163,322 characters |
| 40 | NUFEB source fix_bio_kinetics_diffusion.cpp | 5.3 | https://raw.githubusercontent.com/nufeb/NUFEB/master/src/USER-NUFEB/fix_bio_kinetics_diffusion.cpp | `[page]` whole file |
| 41 | CompuCell3D reference manual 4.3.0 (PDE solvers; Secretion plugin) | 5.4 | https://compucell3dreferencemanual.readthedocs.io/en/4.3.0/pde_solvers_section.html and https://compucell3dreferencemanual.readthedocs.io/en/latest/secretion.html | `[page]` |
| 42 | Starruss et al. 2014, Morpheus, Bioinformatics | 5.5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3998129 (via Europe PMC) | `[page]` main text |
| 43 | Chaste tumour spheroid tutorial | 5.6 | https://chaste.github.io/docs/user-tutorials/runningtumourspheroidsimulations | `[page]` whole page |
| 44 | BacSim and Kreft lab pages | 5.7 | https://www.birmingham.ac.uk/research/centres-institutes/kreft-lab/colonies | `[snippet]` |
| 45 | Flow-Lenia, arXiv 2212.07906 | 5.8 | https://arxiv.org/pdf/2212.07906 | `[full]` converted locally (one section read) |
| 46 | Field Life, arXiv 2611.32844 | 5.8 | https://arxiv.org/abs/2611.32844 | `[abstract]` |
| 47 | Araudia documentation | 5.8 | https://araudia.readthedocs.io/en/latest/_sources/demos.rst.txt | `[page]` |

---

## Added by the lead, 3 Dec 2026: what this means for law L4

Inferences from the note, marked as such. The lead has read the note in full and none of its
sources.

1. **The way through a body and the permeability of a cell's surface are separate things.**
   Bodies of cells stay open to what spreads at 0.2 to 0.8 of the rate in water whatever the
   cells' own surfaces let through; a seal is a further structure at the contacts, and adhesion
   alone does not make one (Placozoa, snippet only). Law L4 as first written tied the two
   together and was changed before anything was built: a piece now has a number of its own for
   the passage it leaves.
2. **Leakage is not how most substances enter a cell.** Permeabilities span thirteen orders by
   substance and a transporter raises a sugar's by six. So each species gets an ease of passing
   a surface, and the unit's own transport, a later law, matters more than this one for feeding.
3. **Very little surface needs to absorb.** Half the greatest possible intake with under a
   thousandth of the surface. A bearing on what transport should cost, when that is priced.
4. **A scale for the constants.** Oxygen runs out ten to twenty cells deep in the bodies
   measured. When the constants of the chemistry are set, the depth at which a body's inside
   starves should come out of that order, or the reason it does not should be stated.
5. **One route to large bodies does not exist in this world:** flow made by the organism, which
   is how the largest volvocine colonies are fed. Choice 3 left out flow computed from the
   water's own motion. Recorded as a limit, not changed here.
6. **Not pushing the water aside has precedent** in every simulation read. Exact conservation
   and never going negative by construction have none among them; three set negative amounts to
   zero or a floor.
7. **Direct channels between cells come from division that was never completed.** That supports
   leaving direct passage between pools until division is written.
8. **How the reader read the PDFs.** Seven PDFs came back from the fetch tool as binary; the
   reader converted the tool's own saved copies to text with a program already on this PC. The
   lead's order said not to download files. Nothing was fetched by any other means, but Om is
   told, since the line between the two is his to draw.
