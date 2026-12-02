# Research note 76: how cells hold together

**What was asked, and what was read.** Five questions: how cells in the simplest many-celled organisms stay together; what sets when a snowflake yeast group breaks; measured mechanical figures for cell-cell adhesion; how established cell-based simulation methods represent adhesion; and whether any evolution or artificial-life simulation produced many-celled groups from particles with adhesion. This note reports what sources say. It designs and recommends nothing. Note 56 (sections 2.2 to 2.7, 3.1 to 3.2 and 6c) already holds the routes to multicellularity and the list of junction types; they are cited, not repeated.

**Tags.** `[full]` = full text (or full web page) opened, in whole or in the first part as stated. `[abstract]` = abstract or abstract page only. `[snippet]` = a search-result summary or a fetch-tool summary of a page, not the paper's text. `[memory]` = recalled, not read. Grades: Established, Demonstrated (named study), Reported (one source, not checked), Argued, Not shown, Not found.

**Access problems that shaped the note.** PubMed Central, PubMed and eLife pages returned a browser-verification or "enable cookies" page, bioRxiv returned 403 for one preprint, Nature and Springer pages redirected to a sign-in step, and compressed PDFs could not be read. None was worked around. So several primary papers (Jacobeen 2018 in Nature Physics, Dayel 2011, Fairclough 2010, PhysiCell 2018, Potyondy and Cundall 2004, the Chaste force-function comparison) are known here only by snippet, or by a different readable version (arXiv, source code). Each is labelled.

---

## 1. How cells in the simplest many-celled organisms stay together

For each organism: made at division (never separated) or by adhesion of surfaces that meet; where on the cell; what it resists.

| Organism | Attachment made | Where on the cell | Resists pulling apart / sliding / bending |
|---|---|---|---|
| Snowflake yeast (*S. cerevisiae*, ace2 loss) | At division. Daughters do not separate from the mother | The bud neck and bud scar | Pulling: yes, measured as cluster strength (section 2). Sliding and bending: Not found in what was read |
| Volvox and relatives | At division (incomplete cytokinesis leaves bridges); later an extracellular matrix in many species | Cleavage furrow (bridges); whole cell outside (matrix) | Bridges transmit force. Sliding and bending: Not found |
| Filamentous cyanobacteria | At division; the new cross-wall is shared | Septum between neighbours | Pulling: implied by shared wall. Bending: Not found |
| *Salpingoeca rosetta* | At division in rosettes and chains; also contacts of surfaces | Bridges at division plane; matrix and filopodia; membrane contacts | Not measured in what was read |
| *Dictyostelium* | By adhesion of surfaces that meet (cells start separate) | Surface adhesion proteins | Pulling only (adhesion). Not measured |
| Flocculating yeast | By adhesion of surfaces that meet | Cell-wall adhesins (Flo proteins) | Pulling only. Not measured |

**Snowflake yeast.**
- Clusters arise by successive divisions, not by aggregation: calcofluor staining (which stains bud scars) showed groups form by repeated division of component cells `[snippet: coverage of Ratcliff et al. 2012, PNAS 109:1595; paper not opened]`. Grade: Demonstrated (Ratcliff 2012; also in notes 51 and 56).
- That ACE2 loss is the cause of non-separation is stated in the brief and in the Jacobeen paper's setting; I did not read a source that states it. In Bozdag et al. the engineered mutant "ace2 clb2 cln3 gin4" is used as a base for aspect-ratio change `[full: bioRxiv 2021.08.03.454982v2, first 100,000 of 162,596 characters]`. Grade: Reported.
- Bud necks of an evolved line (PA2, transfer 600) had 2.4 times the cross-sectional area of the ancestor's (t = 5.3, df = 24, p < 0.001); bud scars had 5.8 times the 3-D volume. A gin4 deletion in the ancestor gave bud necks 1.7 times larger in cross-section (t = 2.8, df = 8, p < 0.01) `[full: Bozdag et al., as above]`. Grade: Demonstrated.
- Whether the bud-scar joint resists sliding or bending: Not found. The Jacobeen model treats the bond as a contact with a preferred attachment angle but no bending stiffness (section 2).

**Volvox.**
- Bridges form in every cleavage furrow when cytokinesis stays incomplete; in Volvox the bridge system links all cells of the embryo (Green, Viamontes and Kirk 1981, J Cell Biol) `[snippet: search summary]`. Embryonic cells lack adherens junctions and adhere through bridges, which also transmit force (a kinesin in the bridges appears to supply the main force for inversion) `[snippet]`. Grade: Reported.
- In most smaller volvocaceans and about half of Volvox species the bridges disappear after inversion and a newly made extracellular matrix holds the organism together; three Volvox lineages independently kept bridges into adulthood `[snippet]`. Incomplete cytokinesis is placed in the common ancestor of Volvocaceae and Goniaceae (Herron and Michod 2008) and is the first of Kirk's twelve steps `[snippet]`. Grade: Reported (two secondary summaries agree; none opened in full).

**Filamentous cyanobacteria.**
- The outer membrane runs continuously along the filament and does not enter the septum; septal peptidoglycan is shared between neighbours, so sacculi spanning several cells can be isolated `[snippet: search summary of PMC reviews incl. PMC6463045]`. Septal junctions are protein tubes through nanopores in the septal peptidoglycan; figures of 80 to 150 nanopores, each about 20 nm wide, are given for *Nostoc punctiforme* and *Anabaena* PCC 7120 `[snippet]`. Grade: Established that the wall is shared (several reviews in the snippet agree); the pore counts are Reported.
- Mechanical flexibility of the filament and how the septum resists bending: Not found.

**Choanoflagellate rosettes (*S. rosetta*).**
- Colonies form by cell division, with sister cells remaining stably attached (Fairclough, Dayel and King 2010) `[snippet]`. Cells are held by intercellular bridges, extracellular matrix and filopodia `[full: Naumann and Burkhardt 2019, Front Cell Dev Biol 7:231, first 100,000 of 121,720 characters, quoting its introduction; Dayel 2011 seen as snippet]`.
- Naumann and Burkhardt report plasma-membrane contacts between colonial cells, seen in serial-section electron micrographs, "around 100 nm length on a section" up to ">500 nm"; the number of membrane contacts rises with colony size like bridges, filopodial contacts do not. The paper gives no bridge dimensions and no mechanical data `[full, as above]`. Grade: Demonstrated for the contacts; bridges and matrix Reported.
- Whether these colonies resist sliding or bending: Not found.

**Aggregating forms.**
- *Dictyostelium*: the contact site A glycoprotein (gp80, csA) mediates EDTA-resistant adhesion at the aggregation stage; binding is homophilic (beads coated with gp80 bind cells; soluble gp80 blocks reassociation); the cell-binding region lies in residues 123 to 173 `[snippet: PMC2114711, PMC2115339]`. Deleting csA removes EDTA-stable contacts, yet no difference in aggregation timing was seen under usual lab conditions `[snippet: Ponte et al. 1998, PMC21343]`. TgrB1 and TgrC1 are a ligand-receptor pair; a matching allele pair is necessary and sufficient for attractive self-recognition by differential adhesion (Hirose 2011; Gruenheit 2017) `[snippet]`. Grade: Demonstrated (named studies, abstracts or summaries).
- Flocculating yeast: Flo1, Flo5, Flo9 (less Flo10) are cell-wall adhesins; the Flo1 N-terminal lectin domain binds mannose chains, adhesion is calcium-dependent and inhibited by mannose; a 2015 study argues glycan-glycan interactions add to lectin-glycan binding (Brückner and Mösch; Chalmers record) `[snippet]`. Grade: Established that Flo lectins mediate it; the glycan-glycan part is Argued from one study.
- Neither was shown here to resist sliding or bending. Note 56 holds the cheating and clonality side.

**What the table shows.** Of the six, four are made at division and two (Dictyostelium, flocculating yeast) by surfaces that meet. In the four made at division, the joint is a shared wall or bridge, not a surface contact. No source read here measured resistance to sliding or bending for any of them.

---

## 2. What sets when a snowflake yeast group breaks

**The measured mechanism.** Jacobeen et al. 2018 (Nature Physics 14:286-290, "Cellular packing, mechanical stress and the evolution of multicellularity"): clusters fracture because growth by crowding builds internal stress until intercellular bonds fail; the branching geometry means that breaking a single bond is enough to fracture a cluster; fractures tend to occur deep in the interior. Over seven weeks (about 291 generations) of daily selection for large size, cluster radius rose 1.7-fold, through more elongated cells, lower packing fraction and slower stress build-up `[snippet: search summaries; the paper's page was blocked (PMC) or redirected to sign-in (Nature)]`. Grade: Demonstrated (Jacobeen 2018), read at snippet level.

**Numbers, from the readable companion.** Jacobeen et al., "Geometry, packing, and evolutionary paths to increased multicellular size", Phys Rev E 97:050401, arXiv 1802.03615 `[full: arXiv html]`:
- Cells in the model are overlapping ellipsoids (spheroids). The aspect ratio alpha ran from 1.0 to 2.0 in steps of 0.1; the daughter attachment angle theta from 30 to 90 degrees in steps of 12 degrees; the optimum was 54 degrees; validation used 45 degrees with up to 10% variance.
- Bonds are "modeled as overlapping, not bending". Pairwise energy is u_ij = (d - r_i - r_j)^2 with d the centre distance and r the equatorial radii. Internal stress is the total deformation energy U; a cluster fractures when U exceeds a threshold U_c, a stand-in for ultimate bond strength (U_c from 1.0 to 2.0).
- A 0.1 rise in alpha adds on average about 13 times more cells than a 0.1 rise in U_c (about 59 times at alpha = 1.0; always at least 2.5 times).
- Simulated and experimental packing fractions agree within 5% for four strains (slope 0.998, r^2 = 0.94). Measured sizes: 2128 cells at week 1 and 1961 at week 8 (sample sizes, not cluster sizes). No cell count at fracture and no radius is given in the text read.
- The text cites about 100 pN to break mammalian intercellular bonds, and says growth forces could reach about 10 micronewtons on a bud scar of about 3 micrometres, from pressures near 1 MPa. These are cited estimates, not measurements on snowflake yeast; "experimentally measured bond strength: not reported for snowflake yeast" (the fetch tool's wording).
- From the search summary of the Nature Physics paper (garbled text, pairing inferred): mean aspect ratio 1.23 and 1.33 and cluster volume fraction 0.31 and 0.22, before and after evolution; volumes about 8.5e4 and 4.0e5 cubic micrometres `[snippet]`. Grade: Reported.

**What changed in evolved larger clusters** (Bozdag et al., Nature 2023, here the bioRxiv version `[full, first 100,000 characters]`):
- 600 daily transfers (about 3,000 generations). Mean cluster radius rose from 16 to 434 micrometres (about 2e4-fold in volume); cells per cluster from about 100 to about 450,000.
- Mean cell aspect ratio rose from about 1.2 to about 2.7. In the early range (aspect ratio 1 to 2.3) cluster size fit y = 41.1x - 27.8 (r^2 = 0.72); the fit fails beyond about 2.5. Packing fraction fell with aspect ratio in simulation but diverged from the prediction in evolved lines beyond about 2.
- Ancestral clusters fracture at stresses as low as 240 Pa, toughness as low as 8.9 J/m^3, linear stress-strain (r^2 = 0.97). Macroscopic evolved clusters withstood at least about 7 MPa and had toughness above 0.6 MJ/m^3; the paper states more than 10^4-fold toughness increase.
- Entanglement: in sampled sub-volumes the largest entangled component held 93% +/- 2% of connected components.
- Single-cell stiffness was 0.018 against 0.019 N/m in the text and 0.019 against 0.020 in an extended-data legend. The two disagree. Neither is a cell-cell bond strength.
- Day et al. (Phys Rev X 2024, arXiv 2306.08070): grown branches were hard or impossible to separate by moving rigid parts; entanglement depends more on growth time than geometry `[abstract]`. The arXiv page gave no numbers. Grade: Demonstrated; one summary relays that entanglement lets clusters hold together after many bonds break (a review, snippet).
- A 2025 preprint (bioRxiv 2025.04.23.650085) models snowflake yeast as a network (cells as nodes, mother-daughter links as edges) fragmenting under stress `[snippet]`. Grade: Reported.

**Disagreement or gap.** No source read gives the absolute size at fracture of an ancestral cluster in cells or micrometres. The 16 micrometre figure is the starting mean radius in the Nature experiment, not a fracture size. The 100 pN and 10 micronewton figures are order-of-magnitude estimates cited by the authors.

---

## 3. Measured mechanical figures for cell-cell adhesion

- **Detachment force of a cell pair.** Sens and co-authors (Eur Phys J E 2024; arXiv 2312.13918) give theory: F = (1/2) pi gamma r_H cos^2(theta_c) with gamma the cortical tension and r_H the radius of the contact. With gamma = 1 mN/m and r_H of a few micrometres they obtain "on the order of 10 nN" for slow pulling, "consistent with some measurements" they cite, and "of the order of 100 nN, as noted in other experiments", which they attribute to a large viscous part. No cell types are named for those measurements `[full: arXiv html; no new data in it]`. Grade: Argued (theory) with Reported measurements.
- **Dual pipette aspiration (S180 murine sarcoma doublets; Chu et al.).** The review (PMC6400824) reports the normalised separation force F_s/(pi R w) averaging about 1.75, between JKR (3/2) and DMT (2) and above the adhesive-droplet value (1). The fetch tool computed roughly 14 nN from the review's R of about 5 micrometres and w of 0.5 nN/micrometre; that figure is the tool's calculation, not the review's statement, and was not checked `[snippet]`. The same snippet lists cortical tension 0.9 nN/micrometre (Engl et al.) and active tension 0.2 to 0.41 nN/micrometre for HeLa, L929 and chick fibroblasts. Grade: Reported.
- **Single bonds and cell-on-surface force.** Single E-cadherin bonds are in the piconewton range; AFM resolves forces above 5 pN up to several nN; one study found a force of about 180 pN between primordial germ cells and a cadherin-coated surface, almost the same as with E-cadherin knocked down `[snippet: PMC3968077 and related results]`. Dissolution of an E-cadherin contact was reported to be by sequential unbinding of individual receptors, not sudden rupture of clusters, which suggests total separation force grows with the number of engaged bonds `[snippet]`. Grade: Reported.
- **Peeling against pulling straight.** For cells: Not found. The Sens paper analyses pulling only and does not use the word peeling; the dual-pipette review does not discuss peeling. Sens et al. report that for the same cells the detachment force is always smaller when a pipette rather than a plate holds the cell (dependence on set-up, not on peel angle) `[snippet and full html]`. An older micropipette study on depletion-induced adhesion analysed separation as peeling `[snippet: core.ac.uk; no comparison seen]`. The result that peeling needs less force than a straight pull comes from the mechanics of adhesive contact in general and is `[memory]` here, not read for cells.
- **Cell type warning.** None of the figures above is for yeast, volvocine or choanoflagellate cells. Yeast flocculation strength "varies by many orders of magnitude" `[snippet]`; no number found.

---

## 4. How established simulation methods represent adhesion

| Method | State per contact | Force law | Resists sliding or rolling | Breaking |
|---|---|---|---|---|
| Overlapping spheres (Chaste) | None: neighbours found by distance | Spring-like, function of centre distance; compared with Hertz and JKR forms `[snippet]` | Only through normal forces; no tangential term seen | None: force goes to zero beyond a cutoff |
| PhysiCell | None in the pair force; neighbour list rebuilt by distance | Repulsion (1 - d/R)^2 for d < R; adhesion (1 - d/S)^2 for d < S, subtracted from repulsion `[full: source code]` | Not in the pair force | None: adhesion is zero for d >= S |
| Subcellular element (Newman 2005) | None: pairwise distance only | Morse-type pair potential between elements | No tangential term | Elements move out of range |
| Bonded particle (Potyondy and Cundall 2004) | A bond (stiffnesses, strengths, attachment geometry) | Force and moment through the bond | Yes (bond carries shear and moment) | Bond fails past a strength |
| JKR contact theory | One contact radius from load and work of adhesion | Normal force with an adhesive tail | Not in the theory | Pull-off at a critical force |

**Overlapping-sphere and centre-based models.**
- Centre-based models track cell midpoints and apply pairwise spring-like forces. The two connectivity variants are overlapping spheres and Voronoi tessellation; software defaults differ. A 2020 comparison (Bull Math Biol, doi 10.1007/s11538-020-00810-2) compares force functions of Chaste, PhysiCell and MecaGen; Osborne et al. 2009 compared a linear spring, Hertz and JKR forces under compression, tension and shear `[snippet: search summaries; the paper redirected to sign-in]`. The cubic-spline force of Chaste and its exact cutoff: Not found (recalled, not read). Grade: Reported.
- PhysiCell, from source code (master branch of the public repository, `core/PhysiCell_cell.cpp`, first 100,000 of 121,464 characters) `[full]`: `add_potentials` sums a repulsion term (1 - d/R)^2 for d < R (R = sum of radii) with a coefficient from the geometric mean of the two cells' repulsion strengths, and an adhesion term (1 - d/S)^2 for d < S (S = sum of each radius times a relative maximum adhesion distance) with coefficient sqrt(A_ij A_ji). Net scalar is repulsion minus adhesion, applied along the line of centres. No bond state is stored in that function. The state object also has `attached_cells` and `spring_attachments` containers, released on division and death; the excerpt does not show where they are filled. Defaults (search snippet, release notes of 1.3.1): maximum adhesion distance 1.25 radii; equilibrium distance about 1.9 radius (the two figures were not checked against the code). The 2018 paper was not opened. Grade: Demonstrated for the code read.
- Both are stateless functions of distance, except for PhysiCell's optional attachment containers.

**Subcellular element model.** Newman 2005 (arXiv q-bio/0504028, "Modeling multi-cellular systems using sub-cellular elements") `[full: ar5iv html]`: each cell is M elements (20 elements and 128 cells in the example); pair potential V(r) = U0 exp(-r/xi1) - V0 exp(-r/xi2); intracellular example (U0, V0, xi1, xi2) = (0.25, 0.1, 0.12, 0.36), intercellular (0.25, 0.05, 0.12, 0.24); noise 0.001, time step 0.1. Intracellular adhesion is set stronger than intercellular to hold the cell together. No stored bonds; a grid is used only to find neighbours. Shear and sliding resistance are not addressed. Grade: Demonstrated. A 2014 extension reads the elements as coarse-grained cytoskeleton, and a later table lists spring terms for E-cadherin adhesion `[snippet]`.

**Bonded-particle model.** Potyondy and Cundall 2004 (Int J Rock Mech Min Sci 41:1329-1364) `[snippet only: full text not opened]`: microproperties are stiffness and strength of particles and of bonds; damage is broken bonds that coalesce into fractures; a contact starts bonded and cohesive and becomes a frictional unbonded contact after the bond breaks; the parallel bond is the more elaborate model; the authors reported limited success matching Lac du Bonnet granite, and circular particles gave a very low ratio of compressive to tensile strength; later flat-joint models were made to address that `[snippet]`. That the parallel bond carries force and moment, with normal and shear stiffness per unit area, and breaks when the largest normal stress (force over area plus moment times radius over second moment of area) or the shear stress exceeds its strength: `[memory]`, not read. Grade: Reported (state kept: yes, a bond; resists sliding: yes, by shear stiffness, per the snippet's mention of shear stiffness; breaking: by strength limits).

**JKR theory.** Johnson, Kendall and Roberts 1971 generalised Hertz contact to include adhesion; valid for axisymmetric contact and when the range of adhesion is much shorter than other lengths in the contact; approach shows a jump into contact and separation a jump out at a tensile pull-off force, giving hysteresis `[snippet: several summaries]`. With work of adhesion w, effective radius R and load control, the pull-off force is (3/2) pi w R and the contact radius obeys a^3 = (R/K)(P + 3 pi w R + sqrt(6 pi w R P + (3 pi w R)^2)) `[memory]`; the search summary agreed with the pull-off form but said the equation was not in its sources. No sliding or rolling resistance in the theory as summarised. Cell relevance: the dual-pipette review reports S180 pull-off "consistent with JKR" and not with the adhesive-droplet law (section 3). Grade: Established (theory); applicability to cells Demonstrated in one cell type.

**Which keep a bond.** Stateless functions of distance: overlapping spheres (Chaste), PhysiCell's pair force, subcellular elements, JKR as a contact law (the contact exists while the surfaces touch). Keep a bond: bonded-particle models; the Box2D joints and springs in section 5; PhysiCell has attachment containers of unread purpose.

---

## 5. Evolution and artificial-life simulations with adhesion between particles

| Study | Adhesion representation | Evolved or designer-written |
|---|---|---|
| Duran-Nebreda and Solé 2014 | Springs between repelling particles; bond formed at division | Bond rule written by authors; attachment probability evolves |
| Cope 2023 | Box2D joints between rigid discs | Joint rule written; receptor presence and placement evolve |
| Hogeweg 2000 | Cellular Potts contact energies from evolved gene network | Evolved (bitstring and network); contact-energy form written |
| Colizzi, Vroomans and Merks 2020 | Cellular Potts; receptor-ligand bitstring | Adhesion evolves; the model form is written |
| Kaneko and colleagues | "Non-preferential adhesion between close cells" | Designer-set, no evolution |
| Solé and Valverde (CHIMERA) | Attachment probabilities | Evolved rates |

- **Duran-Nebreda and Solé 2014** (arXiv 1404.0196) `[full: ar5iv html]`: attached cells are linked by "simple but physically meaningful spring-like interactions", repelling particles joined by springs, in a NetLogo model built on the yeast settling experiment. A cell above mass threshold M_c = 80 with fewer than 4 spring-connected neighbours divides; the daughter stays attached with probability p, else leaves. Aggregates have at most 4 neighbours per cell (k_n = 4). A bond breaks only when a cell dies (its springs vanish) or a daughter leaves. p is the only evolving parameter; daughters inherit it with a flat change of plus or minus 0.05. Selection by gravitational sedimentation raised mean aggregate size (30 replicates); mean p was 0.25 at transfer 100 and 0.75 at transfer 150. Death-rate against size was nonlinear; of 2e4 apoptotic cells 90.55% were in the inner quarter. The authors wrote the spring model, the rule and the mutation scheme. Grade: Demonstrated. No bending resistance is described; it is a springs-only model.
- **Cope 2023** (arXiv 2305.12249, "Real-time evolution of multicellularity with artificial gene regulation") `[full: ar5iv html]`: Box2D engine. A joint "restricts movements to keep the joint anchors" a set distance apart and keeps joined cells at "roughly consistent relative angles" (the paper does not call this bending resistance). A joint forms on contact only if both cells carry an adhesion receptor, anchored at the closest points; one receptor per cell binds. How bonds break is not described. Receptors are built by evolved gene-network signals, so their number and place evolve; the contact-and-joint rule is written. In one 3-day run only 2-cell structures appeared for the first 250 generations; then sizes rose, largest 12 cells; receptor frequency rose sharply near generation 260. Grade: Demonstrated (one run). Whether groups were clonal: Not found.
- **Hogeweg 2000** and **Kaneko** and **CHIMERA**, from Solé's review (arXiv 1403.3217) `[full: ar5iv html; quotes only]`: Hogeweg's gene network gives "different adhesion among cells"; Kaneko's cells have "non-preferential adhesion between close cells" and the model works "even when there is no selection at work"; CHIMERA adhesion rates start at zero and evolve, "especially in relation to the physical substrate". The review's Box 1 differential-adhesion lattice model has its adhesion matrix set by the modeller. The review does not mention Knoester or Hanczyc. Grade: Reported (secondary).
- **Colizzi, Vroomans and Merks 2020** (eLife 9:e56349) `[snippet: search summaries; page failed to load]`: Cellular Potts model; adhesion between two cells mediated by receptors and ligands represented by a bitstring (after Hogeweg); cells search for resources by chemotaxis in a shallow noisy gradient and can evolve adhesion in a periodically changing environment; groups evolve when seasons are long enough; unicellular dispersal evolves when they are short. Grade: Reported.
- **Common features.** The contact law itself was written by the designers in every study read; what evolved was whether, how much or where cells adhere. In the two particle (non-lattice) studies the bond is either formed at division (Duran-Nebreda) or at contact between receptor-bearing cells (Cope). None of the particle studies reported a test of resistance to sliding or bending.
- **Not read:** Sims 1994 (named in the review, adhesion not discussed there), Hogeweg 2000 itself, Knoester and others.

---

## What was not found

- Resistance to sliding and to bending of the cell-cell joint for any organism in question 1 (bud scar, septum, bridge, matrix, adhesin contact).
- The size at fracture, in cells or micrometres, of an ancestral snowflake cluster, and a direct measurement of a snowflake bud-scar bond force.
- A numerical force for separating two cells of any single-celled or colonial microbe (yeast, Dictyostelium, choanoflagellate, volvocine).
- Bridge dimensions in *S. rosetta*; the full text of Dayel 2011 and Fairclough 2010.
- A comparison of peeling against straight pulling for cell pairs.
- Primary text for Potyondy and Cundall 2004 (the force, moment and strength equations are recalled).
- Chaste's cubic-spline force and cutoff; the PhysiCell 2018 paper text (the code was read instead); where PhysiCell's attachment containers are filled.
- Whether groups in Cope 2023 were clonal; Cope's rule for breaking bonds.
- The 5.8-fold and 2.4-fold bud-scar and neck figures were read in the first part of the preprint only; the second part (62,596 characters) was not read.

## Sources, with how each was read

1. Bozdag et al., "De novo evolution of macroscopic multicellularity" (bioRxiv 2021.08.03.454982v2; published Nature 2023): full text, first 100,000 of 162,596 characters, through the fetch tool.
2. Jacobeen et al., arXiv 1802.03615 / Phys Rev E 97:050401: full html through the fetch tool.
3. Jacobeen et al. 2018, Nature Physics 14:286 (PMC6853058; nature.com): not opened (verification page, sign-in redirect); snippet of search summaries only.
4. Day et al., arXiv 2306.08070: abstract page only.
5. 2025 bioRxiv preprint 2025.04.23.650085: snippet.
6. Ratcliff et al. 2012 PNAS (PMC3277146 and press coverage): snippet.
7. Naumann and Burkhardt 2019, Front Cell Dev Biol 7:231: full html, first 100,000 of 121,720 characters. Dayel 2011, Fairclough 2010 and 2013: snippet.
8. Volvox sources (Green, Viamontes and Kirk 1981; Herron and Michod 2008; BMC Dev Biol 2016; Springer chapter): snippet.
9. Cyanobacterial septal junction reviews (PMC6463045 and others): snippet.
10. Dictyostelium csA and Tgr papers (PMC2114711, PMC2115339, PMC21343, PMID 21700835, 29038229): snippet. Flo1 (Chalmers record; PMC entries): snippet.
11. Sens et al., arXiv 2312.13918: full html. Dual-pipette review PMC6400824: fetch-tool summary of the page (one fetch); PMC3968077 and AFM sources: snippet.
12. Chaste force-function paper (Bull Math Biol 2020; PMC7538447): snippet only (verification page; sign-in redirect). PhysiCell: source file `core/PhysiCell_cell.cpp` on GitHub, first 100,000 of 121,464 characters, through the fetch tool; PhysiCell paper (PMC5841829): not opened; release-note figures by snippet.
13. Newman 2005, arXiv q-bio/0504028: full html (ar5iv); abstract page also read. Later SEM papers: snippet.
14. Potyondy and Cundall 2004: snippet (PDFs could not be read).
15. JKR 1971 and reviews (Barber course notes, Clarkson handout, arXiv 1810.04455): snippet; formulas from memory.
16. Duran-Nebreda and Solé 2014, arXiv 1404.0196: full html (ar5iv). Cope 2023, arXiv 2305.12249: full html (ar5iv); abstract page also read. Solé review, arXiv 1403.3217: full html (ar5iv). Colizzi et al. 2020 (eLife; PMC7652420): snippet (page failed).

---

## Added by the lead, 2 Dec 2026: Jacobeen et al. 2018 read in full text

The reader could not open this paper and had it by snippet only. The lead opened it on PubMed
Central (PMC6853058) in the browser and read the main text, the methods on fracture and the
description of the model. What the paper itself says, with its figures:

- **How the cells are joined.** A single mutation in ACE2 "prevents cell separation after budding
  division". The joint is a circular chitin bond of "relatively invariant diameter", which sets
  the least spacing of the two cells. A daughter is attached at a place on its parent: in the
  paper's model the first daughter is at the pole opposite the parent's own attachment with
  probability 80%, otherwise at a set angle; measured angle of attachment 42.4 degrees, standard
  deviation 10, N = 20, the same in week 1 and week 8. Grade: Demonstrated.
- **What breaks a cluster.** The force applied at fracture "remained relatively constant across
  both genotypes and all cluster sizes" (week 1 against week 8: t = −0.55, P = 0.60). "Breaking a
  single bond is sufficient to fracture a cluster." Bonds "fail when the force required to
  further strain them exceeds their ultimate strength". Bond strength did not change with
  selection (bond size by confocal measurement, their supplementary figure 3a). Grade:
  Demonstrated.
- **Where the load comes from.** The energy needed to fracture a cluster falls about linearly as
  the cluster grows (overall r² = 0.9) and reaches zero at a size within one standard deviation
  of the size at which clusters fracture by themselves. The smaller piece after fracture has 61%
  and 62% of the radius before it, so fracture is deep inside. After fracture the two pieces
  together take 94% of the volume before (P = 0.010 and 0.005): crowded branches had been held
  bent and straighten when released. Grade: Demonstrated.
- **How larger size evolved.** Radius at fracture rose 1.7 ± 0.4 times in eight weeks (about 330
  generations); settling 28% faster. Not by stronger bonds: by more elongated cells, with the
  volume fraction of cells in a cluster falling from 0.32 ± 0.04 to 0.22 ± 0.03 (t = 8.3,
  P = 6 × 10⁻¹⁰). Twenty and sixteen fracture events were analysed. Grade: Demonstrated.
- **Still not found there:** a measured force for one bond in newtons (forces are given
  normalised); a measured stiffness of the joint against bending. That branches straighten after
  fracture shows the joint is elastic in bending; how stiff is not given.

**The lead's reading, for the law of adhesion (not yet written).** These are inferences from the
above and from sections 1, 4 and 5, and are marked as such:

1. The commonest joint in the simplest bodies is made at division and sits at one place on each
   cell. A law in which pieces attract each other by distance alone, with nothing stored, cannot
   say where on a piece the joint is. A bond that records its place on each of the two pieces
   can. Of the methods in section 4, only bonded-particle models keep such a bond.
2. A bond has a strength of its own, the same whatever the size of the body, and a body can part
   when one bond fails. So breaking is decided bond by bond, by the force on that bond.
3. The load that breaks bonds can come from growth alone: pieces added inside a body push on
   their neighbours (law L2) and the push is carried by the bonds. Nothing extra is needed for
   bodies to have a largest size and to reproduce by parting.
4. Larger size evolved through the shape of the cell, not the strength of the bond. Our pieces
   are discs and cannot change shape. That route is closed in our world as specified; it is a
   known limit and belongs in the list of our hand.
5. One law has to serve both kinds of joining found in section 1: two pieces that were never
   apart (daughters at division) and two surfaces that meet. A bond formed wherever two adhesive
   surfaces are in contact does both, since daughters are in contact when they are made.
