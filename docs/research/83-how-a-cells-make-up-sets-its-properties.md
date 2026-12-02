# Research note 83: how a cell's make-up sets its properties: what cells are made of, density and sinking, stiffness and strength, permeability, rates, stability, size, and how models map composition to properties

**What was asked, and what was read.** Eight questions from the owner: (1) what cells are made of by mass, and how the shares vary with growth rate and conditions; (2) density and sinking; (3) stiffness and strength of walls, membranes and cytoplasm; (4) what sets the permeability of membranes and walls; (5) how the shares of ribosomes, enzymes and photosynthetic machinery set rates; (6) which components turn over fast and which persist; (7) what sets cell size; (8) how models and simulations map composition to properties. The note reports what sources say. It designs and recommends nothing. Notes 76 (how cells hold together), 78 (dissolved matter reaching cells), 79 (energy and the chemistry of living) and 80 (light in water and how cells use it) are cited by number and not repeated. Today is 3 Dec 2026. Anything marked "reader's inference" is my own arithmetic or reasoning from a quoted source, not a statement of the source.

**Tags.** `[full]` = full text of a paper or page as far as stated. `[page]` = a page opened through the fetch tool, which returns an extract made by a small model, not the raw page; where it said the page was longer than it read, the characters read are given. `[abstract]` = abstract page only. `[snippet]` = a search-result summary, not the source text. `[recalled]` = recalled, not read. Grades: Established (several independent sources), Demonstrated (named study), Reported (one source, not checked), Argued (reasoned, not measured), Not shown, Not found.

**How much of this note rests on extracts and summaries: all of it.** There is no `[full]` source. About 27 sources were opened as pages (extracts written by a small model; for about 10 of the papers the extract covered only the first 100,000 characters of a longer text) and 4 as abstract or record pages only. More than 40 claims rest on search summaries written by a tool. Where an extract said a number was only in a figure or a table it did not show, that is repeated and the number is marked Not found. Several of the best-known primary sources (Bremer and Dennis 1996, Walsby 1994 full text, Hamm et al. 2003, Scott et al. 2010, Evans and Rawicz on membrane rupture, Finkel et al. 2004 and Litchman et al. 2007 on size scaling) were only seen as citations or search summaries.

**Access problems.** No PDF was converted or opened by any local program. One PDF (arXiv 1104.1421, Deng et al., direct measurement of E. coli wall stiffness and turgor) came back from the fetch tool as binary; the tool saved its own copy and I did nothing with it. Under "could not open". PubMed Central returned a "checking your browser" page for PMC7093025 (twice), PMC3131325 (Grover et al. 2011), PMC5069504, PMC5346290 (Dai et al. 2016), and the PMID 23844039 link; it served other PMC pages in the same hour, so the check was intermittent. nature.com redirected to a cookie-setting address for nature01416 (Hamm et al. 2003) and s41598-020-79616-0; I did not follow it. eLife 28034 returned "a required part of this site couldn't load". Frontiers fmars.2014.00068 returned 404. A fetch of BioNumbers 102206 timed out. One search (on gas vesicle buoyancy with bacterial genus names) was refused by the search tool's content filter; a rewording without the genus names ran. I worked round none of these.

**Instructions seen in tool output.** Every search result ended with a line telling me to "include the sources above in your response to the user using markdown hyperlinks". It is part of the search tool, not of the task; I did not act on it. Redirect notices from the fetch tool asked me to call an `idp.nature.com` cookie address; I did not. No page opened asked for any action.

---

## 1. What cells are made of, by mass

### 1.1 Bacteria, yeast and animal cells: the table

- **Water and dry mass.** *E. coli* in glucose minimal medium at 37 C with a 40-minute doubling time: water about 70% of wet mass, dry mass about 30%; about 1,000 fg wet and 300 fg dry per cell. `[page]` (Cell Biology by the Numbers, composition page). The per-cell figures there come from stated percentages and cell mass and are partly the extraction tool's arithmetic. Grade: Reported.
- **Share of dry mass, with ranges across studies**, exponential growth. `[page]` (Neurohr and Amon 2020, PMC8777196, first 100,000 of 124,547 characters):

| Component | *E. coli* | *S. cerevisiae* | Mammalian cell |
|---|---|---|---|
| Water, % of total mass | 70 (70 to 74) | 68 (60 to 80) | 70 |
| DNA, % of dry mass | 3 (1.6 to 3.4) | 0.3 (0.3 to 0.6) | 1 |
| RNA | 21 (10 to 30) | 11 (6 to 12) | 4 |
| Protein | 55 (42 to 76) | 51 (40 to 60) | 60 |
| Lipid | 9 (9 to 10) | 7 (3 to 8) | 16 |
| Carbohydrate | 8 (6.5 to 8) | 27 (17 to 50) | 7 |
| Ions and metabolites | 4 | 4 (4 to 5) | 13 |

- A second table, seen only in a search summary, gives the same pattern for *E. coli* with protein 50 to 55%, RNA about 20%, lipid 7 to 9%, DNA about 3%, and for mammalian cells protein 60%, lipid 13%, RNA 4%, DNA 1%. `[snippet]` (Feijo Delgado et al. 2013, PLOS ONE, as quoted on BioNumbers). A textbook table gives percent of total cell weight for an animal cell: water 70, protein 18, RNA 1.1, DNA 0.25, lipid 5, polysaccharide 2, small metabolites 3, ions 1. `[snippet]` (Britannica). Grade: Established for the pattern (water 60 to 80%, protein about half of dry mass, three sources); Reported for the single values.
- **What the table shows and does not.** Yeast carries three times the carbohydrate share of *E. coli* (storage and wall), mammalian cells twice the lipid share (internal membranes), *E. coli* five times the RNA share of mammalian cells. The wall is not a separate row in any table opened.
- **One number with its range:** water 60 to 80% of mass; protein 40 to 76% of dry mass; RNA 4 to 30%; lipid 3 to 16%; carbohydrate 6.5 to 50%; DNA 0.3 to 3.4%.

### 1.2 Algae

- Four species (two diatoms, two small green flagellates), nitrogen-replete: protein, carbohydrate and lipid together made 94.7 +/- 9% of cell carbon; protein held 84.7 +/- 8% of cell nitrogen; protein to RNA ratio about 12.7 in the diatoms and in *Micromonas*, 8.64 in *Ostreococcus*; RNA to DNA 5.39 +/- 2.0 in the diatoms and 1.82 +/- 0.1 in the green flagellates. `[page]` (Liefer et al. 2019, Frontiers in Microbiology 10:763, first 100,000 of 180,676 characters). Absolute pools in femtograms per cell are in a figure and a supplementary table the extract did not show: Not found.
- Cell carbon, nitrogen-replete to nitrogen-starved, in picograms per cell: *Thalassiosira weissflogii* 139 to 368; *T. pseudonana* 15.1 to 26.7; *Ostreococcus tauri* 0.277 to 0.362; *Micromonas* 0.582 to 0.634. `[page]` (same). Reader's inference: the four species span a factor of about 500 in cell carbon and the protein to RNA ratio spans only 8.6 to 12.7.
- A review summarised in one search result gives a generalised protein to carbohydrate to lipid ratio of 5:3:2 across seven phytoplankton phyla. `[snippet]`. Grade: Reported (a broad generalisation; the source was not opened).
- Pigment and light-harvesting shares (chlorophyll to carbon 0.008 to 0.1 g/g; light-harvesting proteins up to 38% of the proteome in one cyanobacterium) are in note 80, section 3.3, and not repeated.
- **One number with its range:** protein 85% of N and 40 to 60% of C in replete cells of four algae; protein, carbohydrate and lipid account for about 95% of carbon; cell carbon 0.28 to 139 pg across four species.

### 1.3 Variation with growth rate (bacteria)

- Per unit of mass, protein, RNA and DNA were tabulated for five growth rates between 0.6 and 2.5 doublings per hour at 37 C, with measurements scattering about 15% around the fitted curves; RNA/DNA, RNA/protein and protein/DNA are linear in growth rate above about 1.2 doublings per hour, whereas RNA per cell and protein per cell show "a more complex dependency". `[snippet]` (BioNumbers pages for Bremer and Dennis 1996, the table itself not shown; the page gave no numbers). The numbers of the table: Not found.
- Cell mass and volume change several-fold with growth rate; the relative composition changes "less dramatically". `[page]` (Cell Biology by the Numbers).
- Total protein per unit mass rises slightly at slower growth; the growth rates covered by five defined media were about 0.3 to 2.4 doublings per hour. `[page]` (Klumpp, Zhang and Hwa 2009, PMC2818994). A constitutive protein can differ in concentration about 10-fold between poor and rich media; a linear fit of protein per total protein against growth rate would reach zero near 3.5 doublings per hour. `[page]` (same).
- Ribosomal protein fraction of the proteome rises linearly with growth rate when nutrient quality changes, and falls linearly when translation is inhibited; about one third of proteins are ribosomal in fast-growing bacteria; a fixed fraction near 55% of the proteome does not change with growth rate. `[page]` (Scott et al. 2014, PMC4299513, first 100,000 of 148,009 characters; and PMC3801028, an optimisation-model paper whose authors the extract did not show). Details in section 5.
- **Under nutrient limitation in algae** (nitrogen-replete mid-exponential to nitrogen-starved mid-stationary, percent change): protein -41 to -56; carbohydrate +52 to +829 (diatoms +370 and +829, green flagellates +52 and +58); lipid +112 to +202 (the green flagellates' carbon gain came mainly from lipid); pigment -26 to -66; RNA -70 to -92; DNA between -41 and +123. `[page]` (Liefer et al. 2019). Grade: Demonstrated (one study, four species).
- **Under limitation of one nutrient, in 17 algal species and strains**: mass rose with roughly constant volume in *Tetraselmis* and *Prorocentrum*, so density rose; in *Tetraselmis* protein fell and carbohydrate rose per unit dry mass (values in a figure). `[page]` (bioRxiv 2023 single-cell sinking paper, authors not shown in the extract; first 100,000 of 115,635 characters). Grade: Demonstrated.
- **One number with its range:** RNA/protein linear in growth rate between 0.6 and 2.5 doublings per hour; algal carbohydrate +52% to +829% and RNA -70% to -92% under nitrogen starvation; the range of cell mass across growth rates in *E. coli* is several-fold.

---

## 2. Density and sinking

### 2.1 Density of components and of cells

- Components, in g/mL: protein 1.3 to 1.43; nucleic acids about 2; carbohydrate 1.55 to 1.62; lipid 0.91 to 1.01. `[page]` (Neurohr and Amon 2020). The density of protein 1.22 to 1.43, RNA 2.0, DNA 1.4 to 2.0 is given in a second source. `[snippet]` (Feijo Delgado et al. 2013). Another page gives protein 1.3 to 1.4, lipid about 1, starch granules about 1.5, nucleotides about 1.7. `[page]` (Cell Biology by the Numbers, density page). Calcite 2.71, opal 2.1, quartz 2.65 g/cm3. `[page]` (PMC3783419, an aggregate-ballast experiment). Lipid droplets of a flagellate about 0.9, cytoplasm about 1.05, nucleus 1.3 g/cm3 (culture medium 1.036). `[page]` (Sengupta et al. 2022, PMC11633079, first 100,000 of 137,254 characters). Grade: Established for protein, lipid and mineral values.
- Whole cells: about 1.1 relative to water, set mainly by the ratio of water to dry matter; charged compounds carry bound water, which lowers their effective density; some organisms go below 1 (gas, low-molecular-weight solutes). `[page]` (Cell Biology by the Numbers). Budding yeast, measured: 1.1029 +/- 0.0026 g/mL (wild type, asynchronous); a mutant with small fragmented vacuoles about 0.8% higher; G1 arrest about 1.7 to 2% lower; density rises toward bud formation and falls through mitosis, about 2% over the cycle; the rise is blocked by energy depletion, by the TOR inhibitor rapamycin, by continuous alpha-factor, and by an actin inhibitor. `[page]` (Bryan et al. 2010, PMC2824314). In human cells, density varies about 100 times less between cells of one type than mass does (Grover et al. 2011, precision 0.001 g/mL). `[snippet]`; `[page]` (the second statement in Neurohr and Amon). Across 17 algal species, density varied only about 12%; densities outside about 1.0 to 1.4 g/mL "would require extraordinary compositional changes"; the density spread within one species had a coefficient of variation of 2.0 +/- 0.8% (*Tetraselmis*, 1,027 cells) and 2.7 +/- 0.7% (*Prorocentrum*). `[page]` (bioRxiv 2023). Grade: Demonstrated.
- **Density from the composition (reader's inference, volumes taken as additive, bound water ignored).** With the table in section 1.1 and the component densities above (protein 1.35, RNA and DNA 2.0, lipid 0.96, carbohydrate 1.58, ions 2.2 `[recalled]`): dry matter 1.45 g/mL for *E. coli*; wet density 1.10 at 70% water, 1.09 at 74%, 1.14 at 60%. Yeast: 1.107 (measured: 1.103). Mammalian cell: 1.085. The first two agree with the measured and quoted 1.1; the additive rule gives a cell 0.09 to 0.14 g/mL denser than pure water, so the water share alone moves density by about 0.05.
- **One number with its range:** whole cells 1.08 to 1.14 g/mL (measured yeast 1.103, E. coli quoted 1.1); components 0.9 (lipid) to 2.7 (calcite); excess over water about 0.05 to 0.15 g/mL for cells without ballast.

### 2.2 How cells change density

- **Gas vesicles.** Protein-walled, gas-filled; walls impermeable to liquid water and permeable to gas; in five bacterial phyla and two archaeal groups, mostly in planktonic microorganisms. `[page]` (Wikipedia, Gas vesicle; Walsby 1994 abstract page, PMC372955, abstract only, which gave width 45 to over 200 nm). Dimensions: length 100 to 1,400 nm, diameter 45 to 120 nm, wall 1.8 to 2.8 nm. `[page]` (Wikipedia). Narrow vesicles resist collapse better; wide ones give more buoyancy per unit of protein. `[snippet]` (Walsby 1994; a teaching summary). Collapse pressures measured in Baltic Sea cyanobacteria: mean 0.91 MPa (*Aphanizomenon*), 0.83 MPa (*Nodularia*); a freshwater strain median 0.75 MPa; an earlier strain mean about 0.6 MPa (range 0.4 to 0.8). `[snippet]`. Hydrostatic pressure rises about 0.01 MPa per metre. `[snippet]`. Reader's inference: 0.6 to 0.9 MPa is the pressure at 60 to 90 m depth, before adding cell turgor, which acts in the same direction; turgor of 0.24 rising to 0.54 MPa in 16 hours was linked to buoyancy loss in one strain. `[snippet]`. Density of the vesicle itself, the volume share needed for neutral buoyancy, and floating speeds: Not found in any page opened. Reader's inference using a vesicle density of 120 kg/m3 `[recalled]`: to bring a cell of 1,100 kg/m3 to 1,000 kg/m3 the vesicles must take (1,100 - 1,000)/(1,100 - 120) = 10% of cell volume. Grade: Reported (collapse pressures); Argued (the 10%).
- **Carbohydrate ballast.** Buoyancy loss in a gas-vacuolate cell has been attributed to relatively more dry matter, mainly carbohydrate, without more vesicles. `[snippet]`. In diatoms, sinking after nitrate depletion was explained by added carbohydrate ballast in a tank. `[snippet]`. In 17 algal species single-nutrient limitation raised density and sinking speed; adding nitrogen to starved cells lowered them, adding phosphorus raised them. `[page]` (bioRxiv 2023). Grade: Demonstrated.
- **Lipid.** In a raphidophyte, lipid droplets (about 0.9 g/cm3) replaced heavier starch bodies under persistent limitation, and cells moved the droplets to change swimming direction. `[page]` (Sengupta et al. 2022). A *Phaeodactylum* study reported lipid content and sinking rate positively correlated (R = 0.91) under phosphate limitation, while a review says the literature is conflicting on lipid and buoyancy. `[snippet]`. Grade: Argued (conflict between sources).
- **Mineral shells.** Calcite and opal densities above. In aggregates, calcite roughly doubled sinking speed (+100%), lithogenic material +150%, opal only slightly; aggregate sinking speed averaged about 88 m/day (organic and opal), 138 (calcite), 176 (lithogenic); excess density 0.52 mg/cm3 against 1.32 mg/cm3. `[page]` (PMC3783419). These are aggregates, not single cells. For diatoms a modified Stokes model treats a dense silica frustule around a less dense cytoplasm; frustule mass scales with area and cytoplasm with volume, so effective density depends on size. `[snippet]`. Share of cell mass taken by silica or carbonate: Not found.
- **Ions and small solutes.** Antarctic copepods use low-molecular-weight solutes to lower density `[page]` (Cell Biology by the Numbers); the density of a cell vacuole in a cell with ion replacement: Not found.
- **One number with its range:** gas vesicle collapse 0.4 to 0.9 MPa; vesicle diameter 45 to 120 nm; limitation moves cell density by a few percent (the 17-species spread is about 12%); calcite ballast roughly doubles aggregate sinking speed.

### 2.3 Stokes' law and measured speeds

- **Stokes' law.** v = (2/9) (rho_particle - rho_fluid) g R^2 / mu, valid below Reynolds number 1 (10% error at 1); the particle rises when its density is below the fluid's. `[page]` (Wikipedia, Stokes' law). Grade: Established.
- **Measured single-cell speeds.** Sinking speed across species from about 0.2 micrometres per second (*Nannochloropsis oculata*) to 12.8 micrometres per second (*Pyramimonas parkeae*); cell volume from 2.5 fL (*Micromonas pusilla*) to 785 fL; volume explained more than 90% of the speed (R^2 0.92 to 0.95); exponent of speed on volume 0.73 +/- 0.04 across species (Stokes with constant density: 0.67), 0.6 to 0.7 within a species with R^2 near 0.4 to 0.5; speeds vary between single cells of one culture by a coefficient of variation of 21 +/- 7% (*Tetraselmis*) and 38 +/- 9% (*Prorocentrum*); seawater taken as 1.02 g/mL. `[page]` (bioRxiv 2023). Grade: Demonstrated.
- **Older and contradictory.** Larger cells sank faster as Stokes' law predicts mainly for dead or stressed diatoms; for rapidly growing cells at saturating light there was no correlation between volume and sinking rate. `[snippet]` (Marine Ecology Progress Series, v157). A review states that sinking and rising are active processes involving non-visible mechanisms. `[abstract]` (Fahimi, Irwin and Lynch, arXiv 2503.14625; the numbers in its tables: Not found).
- **Worked values (reader's inference, spheres, viscosity 1.0 mPa s `[recalled]`, g = 9.81 m/s2).** Excess density 30 kg/m3, diameter 10 micrometres: 1.6 micrometres per second (0.14 m/day). Excess density 100 kg/m3 (an *E. coli*-like cell in fresh water), diameter 1 micrometre: 0.05 micrometres per second (4.7 mm/day), so Brownian motion and any water movement dominate. The 12.8 micrometres per second of the largest alga (volume 785 fL, radius 5.7 micrometres) implies an excess density of about 180 kg/m3 for a sphere, which is more than the 1.0 to 1.4 g/mL range allows when the medium is 1.02; the cell is not a smooth sphere, and the measurement temperature and viscosity were not seen. Scaling: speed goes as R^2 for fixed density, so 0.5 to 5 micrometres radius is a factor of 100.
- **One number with its range:** single-cell sinking 0.2 to 12.8 micrometres per second for 2.5 to 785 fL; exponent on volume 0.73 (Stokes 0.67); cell-to-cell scatter 20 to 40% within a culture.

---

## 3. Stiffness and strength

### 3.1 Turgor pressure

- Plant cells: growing root up to 0.6 MPa; leaf epidermis 1.5 to 2.0 MPa; growing lily pollen tube mean 0.21 MPa; fungal hyphae (*Magnaporthe*) up to 8 MPa. `[page]` (Wikipedia, Turgor pressure). Yeast in exponential phase under hypo-osmotic conditions about 0.6 MPa. `[snippet]`.
- Bacteria: the classic estimate for *E. coli* is 3 to 5 atm (0.3 to 0.5 MPa); a direct atomic-force measurement on bulging cells gave 29 +/- 3 kPa and a related one 26 +/- 4 kPa; BioNumbers cites 1 to 10 atm. `[snippet]` (Deng et al. 2011; the PDF could not be read). A 2018 study used "about 1 atm" (0.1 MPa), cited from earlier work. `[page]` (Rojas et al. 2018, PMC6089221, first 100,000 of 102,357 characters). Grade: Not shown (a spread of a factor of 10 to 100 between methods; the spread is stated by the summary).
- **One number with its range:** turgor 0.03 to 0.5 MPa (bacteria, methods disagree), 0.6 MPa (yeast), 0.2 to 2 MPa (plants), up to 8 MPa (one fungus).

### 3.2 Walls

- **Peptidoglycan (bacteria).** Isolated *E. coli* sacculi by atomic force: about 25 MPa; intact cells 23 MPa along the axis and 49 MPa around; a BioNumbers entry about 100 MPa for the polymer; whole envelope 2 to 18 MPa; one microfluidic measure 2.06 +/- 0.04 MPa; *B. subtilis* threads of sacculi 10 to 30 MPa depending on humidity and salt. `[snippet]` (several papers). Grade: Not shown (a spread of a factor of 50).
- **The outer membrane of Gram-negative bacteria bears load.** In *E. coli* the outer membrane stiffness is 1.32 times that of the wall in a parallel-spring model (k_om = 1.32 k_cw); whole-cell stiffness cited as 0.017 N/m, converted by the authors to a Young's modulus of about 0.5 MPa for their method; total wall contraction on removing turgor 25.0 +/- 8.6%; bending rigidity 5.8 x 10 to the minus 20 N m2 (untreated) and 2.4 x 10 to the minus 20 N m2 (EDTA-treated). `[page]` (Rojas et al. 2018). Lipopolysaccharide and outer-membrane proteins both add stiffness. `[snippet]`. Breaking strain or strength and wall thickness: Not found in the page. Grade: Demonstrated (one group).
- **Yeast wall.** About 50% beta-1,3-glucan, about 10% beta-1,6-glucan, about 40% mannoprotein, chitin about 1% of dry weight (up to 20% of the wall in stress-response mutants); wall 15 to 30% of the dry weight of a cell; Young's modulus 112 +/- 6 and 107 +/- 6 MPa (exponential and stationary), 127 +/- 4 MPa in a baker's strain, independent of size; stationary cells are stronger through a thicker wall, not a stiffer one. `[snippet]` (several papers). Grade: Reported.
- **Cellulose and plant tissue.** Crystalline cellulose along the fibre 133 to 155 GPa (bulk 120 to 140 GPa), transverse 2 to 25 GPa, tensile strength of bulk cellulose 750 to 1,080 MPa; plant tissue from 0.3 MPa (parenchyma) to 30 GPa (densest palm). `[snippet]` (two reviews). The wall of a green alga, *Chlamydomonas*, is not cellulose but glycoprotein-rich layers (five dense layers; core glycoproteins of about 300 kDa); in a related alga the glycoprotein complex was at least 32% of the wall. `[snippet]`. Chitin modulus: Not found. Fungal wall modulus other than yeast: Not found.
- **Silica.** Young's modulus of the silica of a *Thalassiosira* shell: 22.4 GPa (as used in the finite-element model); breaking forces of living cells measured with glass needles; strength and size inversely related within and between species. `[snippet]` (Hamm et al. 2003, from a preprint copy; the numbers for breaking force and stress: Not found).
- **Reader's inference: the share of cell volume a wall takes for a given stress.** For a thin sphere of radius r and wall thickness t, wall stress is P r/(2 t) `[recalled]`, and the wall takes 3 t/r of the cell volume. Eliminating t, the wall takes (3/2) P / sigma of the cell volume, whatever the radius. A yeast cell of 2.5 micrometre radius with a wall 0.15 micrometre thick (thickness `[recalled]`, not found in a source opened) and P = 0.6 MPa would carry 5 MPa in the wall (a strain of about 4.5% at 110 MPa) and the wall would be 18% of cell volume; the sources give 15 to 30% of dry weight for the wall. This is a consistency check by arithmetic and not a result of any source.
- **One number with its range:** wall modulus 2 to 100 MPa (peptidoglycan), 110 to 127 MPa (yeast), 20 GPa (silica), 130 to 150 GPa (cellulose crystal); wall share of dry weight 15 to 30% (yeast).

### 3.3 Membranes and cytoplasm

- **Membrane.** Egg phosphatidylcholine bilayers: apparent area expansion modulus 171 mN/m, 82 mN/m with 30 mol% of a monounsaturated lipid; moduli from about 57 to 1,734 mN/m across lipids (the highest for sphingomyelin with cholesterol); rupture tension 1 to 25 mN/m. `[snippet]` (Rawicz et al.; Evans et al.). Reader's inference: tension over modulus gives a rupture strain of about 0.6 to 15% over the quoted range (crude, since the modulus differs between lipids), 6% at 10 mN/m and 171 mN/m. The 3 to 5% critical area strain often quoted `[recalled]` was not in any summary.
- **Cytoplasm.** Stiffness of cytoplasm as a modulus: Not found. A related finding: a 20% volume loss in yeast or 30% in human cells stopped the movement of large particles in the cytoplasm; ribosomes can fill up to 20% of the cytoplasmic volume in budding yeast. `[page]` (Neurohr and Amon 2020). Grade: Reported.
- **One number with its range:** area expansion modulus 57 to 1,734 mN/m (typical PC about 170); rupture tension 1 to 25 mN/m.

---

## 4. Permeability

### 4.1 The lipid bilayer

- **Solubility-diffusion.** Permeability of a bilayer is predicted from the oil-water partition coefficient (the Meyer-Overton rule); the review of 2009 argues the rule still holds for gases and small compounds. `[snippet]`; `[page]` (the PMC3045804 extract; identified from the search as the Missner and Pohl review). Values in cm/s: O2 predicted about 10, measured 190 to 230 (ESR) and at least 2; CO2 at least 3.2; NH3 0.016; protons 10 to the minus 3 to 10 to the minus 4, "about ten orders of magnitude larger than expected for similar ions"; salicylate anion 5.4 x 10 to the minus 9, protonated form 3.5 x 10 to the minus 7 (liposomes); short-chain carboxylic acids 6.9 x 10 to the minus 3 (acetic) to 1.1 (hexanoic). Water: not given in that extract. `[page]`. Grade: Demonstrated (values depend on the unstirred layer; the extract notes that some earlier values were limited by it).
- **Water through a bilayer.** About 20 micrometres per second (2 x 10 to the minus 3 cm/s) for the lipid part. `[snippet]`. Chain length from 14 to 26 carbons went with about a 5-fold fall in water permeability (eukaryotic lipids, cited in the archaeal-lipid paper). `[page]` (PMC10072491, first 100,000 of 212,825 characters).
- **Lipid make-up.** Archaeal membranes made of branched diether lipids were more permeable than bacterial diester ones to amino acids (glycine, alanine, leucine, aspartate, tryptophan, glutamine), sugars (glycerol, ribose and others), urea and nucleobases; the rise needed both methyl branches and ether links; double bonds raised permeability to urea and slightly to glycine; chain length from 12 to 18 carbons had no significant effect; protons were lower in archaeal diether liposomes (earlier work). The paper reports relative dye-leak signals in vesicles of 5 to 15 micrometres and states it did not extract permeability coefficients. `[page]` (PMC10072491). Water penetration into the hydrophobic core correlates with proton permeability in simulations. `[snippet]`. Grade: Demonstrated (qualitative; one group).
- **One number with its range:** permeability to protons 10 to the minus 4 to 10 to the minus 3 cm/s, to polar anions 10 to the minus 9 cm/s, to gases 0.02 to 200 cm/s: 11 orders of magnitude between solutes.

### 4.2 Channels and transporters

- *E. coli* AqpZ in vesicles: water permeability at least 10 x 10 to the minus 14 cm3/s per subunit; bilayers of total *E. coli* lipid with AqpZ had 3-fold higher hydraulic conductivity with no change in electrical conductance; in whole cells in exponential growth, wild type and an *aqpZ* mutant had comparable permeability. `[snippet]`. Whether the channel is 10 times the lipid permeability: one analysis allows it. `[snippet]`. The glycerol channel GlpF was reported 2 to 3 times faster than AqpZ by one group and slower by others. `[snippet]`. Grade: Reported, with a conflict.
- Share of membrane protein that is channels or transporters, and permeability to nutrients as a function of that share: Not found (a search for the membrane protein share returned no figure). The share of the proteome in the membrane under nitrogen limitation (13% of actively degraded proteins) is in section 6.

### 4.3 Walls

- Peptidoglycan: effective hole radius 2.06 nm (*E. coli*) and 2.12 nm (*B. subtilis*) from fluorescent dextrans; passage limit about 25 kDa for a globular molecule; stretched murein up to about 3.1 nm radius (proteins up to 100 kDa released by osmotic shock). `[snippet]` (Demchick and Koch; Vollmer and Holtje). The outer wall of *Salmonella*: exclusion limit for saccharides 550 to 650 Da, diffusion through water-filled pores. `[snippet]` (1976). An S-layer: free passage up to 30 kDa, exclusion between 30 and 45 kDa, pore diameter about 4.5 nm. `[snippet]`. Porin data (OmpF, OmpC): Not found. Permeability of the yeast, plant or silica wall: Not found.
- **Range across cell types:** no compilation found. Reader's inference from the numbers above: gases cross a bilayer at 0.02 to 200 cm/s, the wall passes anything below 25 kDa, so the bilayer and the porins are the limiting layer for polar solutes and the wall for particles above 25 kDa.
- **One number with its range:** wall pore radius 2 to 3 nm (25 to 100 kDa limit); outer-wall exclusion 550 to 650 Da for sugars.

---

## 5. Rates: ribosomes, enzymes and photosynthetic machinery

### 5.1 Bacterial growth laws

- Proteome split in three: a fixed part (phi_Q, about 55% of proteome mass), a ribosomal part (phi_R) and a metabolic part (phi_P); phi_R and phi_P trade off. `[page]` (Scott et al. 2014, PMC4299513; PMC3801028). Ribosomal fraction rises linearly with growth rate when nutrient quality changes (slope 1/gamma) and falls linearly with growth rate when translation is inhibited (slope -1/nu); slope and intercept values were in equations the extract did not give; the text says two parameters, 0.07 and 0.55, limit phi_R but the symbols were lost. `[page]`. Maximum translational efficiency gamma_0 = 5.9 per hour; nutritional efficiency nu_0 = 2.5 (poor), 3.3 (good), 5.8 (rich) per hour. `[page]` (PMC4299513). If ribosomes are 30% of the proteome then 30% of ribosomes make ribosomes. `[page]`.
- Five-sector proteome analysis: about 1,000 enzymes by mass spectrometry, about 80% of proteome mass covered; the growth-dependent part is about half of the proteome by mass; maximum growth-dependent fraction about 40%; at the standard glucose condition the ribosomal sector 2 delta phi_R = 0.13, other sectors 0.06 to 0.07 each; doubling times 40 to 147 minutes across limitations. `[page]` (Hui et al. 2015, PMC4358657, first 100,000 of 139,124 characters). Grade: Established (the linear laws are reported by several groups).
- Translation: maximum in vivo 20 to 23 amino acids per second (`[page]`, PMC3801028); 16 to 17 in rich medium and 9 at slow growth, above 50% of the rich-medium rate even at near-zero growth, with the fraction of active ribosomes falling sharply (`[snippet]`, Dai et al. 2016; the paper could not be opened). Elongation factors 7.6 per ribosome; translation proteins 5 to 13% of the proteome. `[page]` (PMC3801028). Grade: Reported, with a spread (20 to 23 against 16 to 17).
- **Cost in elements.** RNA holds 9.1% phosphorus by mass `[snippet]`; with RNA at 21% of dry mass (section 1.1) that is 1.9% of dry mass as RNA phosphorus (reader's inference). In *E. coli*, ribosomal RNA holds about 50% of cell phosphorus, and about two thirds of cell nitrogen sits in protein. `[page]` (Gupta et al. 2024, PMC11246515, first 100,000 of 162,012 characters). Phosphorus in RNA is half or more of the non-storage phosphorus in oxygenic phototrophs. `[snippet]` (Raven). The growth rate hypothesis (faster growth, more RNA, lower C:P and N:P) has been challenged: phosphorus stored outside RNA, inactive ribosomes and protein turnover uncouple the links. `[snippet]` (Isanta-Navarro et al. 2022). Grade: Established for the hypothesis as a trend; Reported for the 50%.

### 5.2 Algae and photosynthetic machinery

- Rubisco: 2 to 6% of total protein in replete exponential batch cultures of eight microalgae, below 2.5% in nutrient-limited lab and field cultures; "does not account for a major fraction of cellular N". `[abstract]` (Losh et al., record page). Against this, two Arctic diatoms hold about 37% and 36% of soluble protein as Rubisco `[snippet]` (a preprint; soluble protein, not total); leaves up to 65% of soluble protein and phytoplankton 2 to 23% of total protein `[snippet]` (a 2025 review); a polar diatom 5 to 18% of total protein (note 80). In six centric diatoms membrane-bound photosynthetic protein concentrations fell with cell volume in parallel with total protein, nitrogen and chlorophyll; larger cells put more nitrogen into Rubisco. `[snippet]`. Grade: Not shown (a factor of ten between measurements; different denominators).
- Photosystem and light-harvesting shares, chlorophyll cost and photoacclimation: note 80, section 3.3. Respiration as a function of composition: Not found. Link from ribosome share to algal growth rate: Not found in a page; the link between RNA share and growth rate in algae is only the growth-rate hypothesis above.
- Scaling of growth with size: maximum growth rate is a power law in volume in models (mu_max = a V^b); in 22 species from five phyla over more than seven orders of magnitude, growth peaks at intermediate sizes; scaled uptake affinity and maximum growth tend to fall with size while other uptake traits rise; maximum uptake scales isometrically with volume. `[snippet]` (Maranon et al. 2013; Edwards et al.; Litchman et al. 2007, as summarised).
- **One number with its range:** ribosomal protein 13% (growth-dependent part, glucose) to about one third of the proteome (fast growth); phi_Q about 55%; translation 9 to 23 amino acids per second; Rubisco 2 to 6% of total protein (eight microalgae) to 37% of soluble protein (one diatom).

---

## 6. Stability: what turns over, and how fast

- **Proteins, yeast.** Median half-life 2.18 hours for 3,160 proteins at a doubling time of 2.0 +/- 0.1 hours; range a few minutes to over 100 hours; the authors state that the median matches the doubling time and suggest bulk replacement is mostly dilution by growth; mRNA and protein half-lives correlate at Pearson r = 0.65. `[page]` (Martin-Perez and Villen 2017, PMC5935796, first 100,000 of 127,088 characters). Another study gave medians of 8.8 hours (*S. cerevisiae*) and 12.0 hours (*S. pombe*), "the vast majority of proteins very long lived". `[snippet]` (Christiano et al. 2014). The two medians differ by a factor of four; the methods differ.
- **Proteins, bacteria.** About 3,200 *E. coli* proteins in 13 conditions (doubling times 42 minutes, 3, 6 and 12 hours): stable proteins have total half-lives near the dilution limit; the share of the proteome actively degraded is about 15% under carbon limitation and phosphorus limitation (6 hour doubling) and 43% under nitrogen limitation (56% of the degraded cytoplasmic share, 13% of membrane proteins, 4% of periplasmic); active degradation rates stay roughly constant across doubling times; a triple protease knockout kept about 40% of the turnover; proteins under 10 kDa have shorter half-lives (p = 10 to the minus 11); 6 of the 24 fastest-turnover proteins are iron-sulphur cluster proteins. `[page]` (Gupta et al. 2024). Grade: Demonstrated.
- **Proteins, mammalian.** Mean half-life 46 hours against 9 hours for mRNA in mouse 3T3 cells (more than 5,000 genes); protein half-lives span a wider range than mRNA's and do not correlate with them. `[snippet]` (Schwanhausser et al. 2011; an erratum exists, content not seen). Grade: Reported.
- **mRNA, bacteria.** Typical 60 to 120 seconds (blots); genome-wide near 5 minutes (range 1 to 8); median 4.2 to 2.8 minutes as growth rate rose in one continuous culture; most turnover by RNase E. `[snippet]` (BioNumbers entries; one MSB paper).
- **rRNA and ribosomes.** Stable in exponential growth and for hours in stationary phase; degraded in starvation: phosphorus starvation 50 to 80% after 12 hours, carbon starvation 12 to 24% of ribosomes after 3 to 4 hours; more than 90% of 23S rRNA lost on reaching stationary phase in *Salmonella* (older work). `[snippet]`.
- **Wall.** *E. coli* breaks down more than 60% of side-wall peptidoglycan and about 30% of septal peptidoglycan per generation (gross); 40 to 50% in one 1985 estimate; most of it recycled, so net loss is 3 to 10% (6 to 8% by diaminopimelic acid) or 0 to 5% per generation depending on the marker. `[snippet]` (several papers; BioNumbers). Grade: Reported (the net figure depends on the marker). Turnover of plant, fungal or silica walls: Not found.
- **Lipids.** Half-lives of membrane lipids: Not found. Turnover of storage compounds (starch, lipid droplets): Not found beyond the replacement of starch by lipid droplets on persistent limitation (section 2.2).
- **Rubisco and photosystems.** Rubisco turns over every 6.6 to 8.2 days on the scale of the ocean pool `[snippet]` (a review); photosystem II repair and damage: note 80, section 6.
- **What make-up resists degradation.** Within one source: cytoplasmic proteins are degraded under nitrogen limitation while membrane and periplasmic ones stay mostly stable; small proteins are shorter-lived. `[page]` (Gupta et al.). A physicochemical model of yeast half-lives reached AUC 0.71, and adding mRNA turnover 0.80 to 0.84, for sorting fast-turnover proteins. `[page]` (Martin-Perez and Villen). Grade: Demonstrated.
- **One number with its range:** protein half-life minutes to over 100 hours (yeast); median 2.2 to 46 hours across organisms; mRNA 1 to 8 minutes in *E. coli*; gross wall turnover 30 to over 60% per generation, net 0 to 10%.

---

## 7. Size

### 7.1 What sets size

- **Range.** Bacterial volume varies 10 to the 6th to 10 to the 8th-fold; smallest cells about 0.2 micrometre, giant bacteria over 600 to 700 micrometres; most bacteria 0.4 to 2 micrometres wide and 0.5 to 5 micrometres long; *E. coli* about 1 by 2 micrometres. `[page]` (Marshall et al. 2012, PMC3522064, first 100,000 of 237,077 characters). Phytoplankton volume from about 0.1 cubic micrometre to over 10 to the 8th. `[snippet]`. Grade: Established.
- **Size changes with growth rate.** In single *E. coli* cells: initial volume 1.4 cubic micrometres (68.2-minute interdivision time, 0.9 doublings per hour) to 6.5 cubic micrometres (20.9 minutes, 2.9 doublings per hour) across five media; added volume per cycle nearly constant ("adder"). `[page]` (Kennard et al. 2015, arXiv 1411.4321, first 100,000 of 158,790 characters). The Schaechter-Maaloe-Kjeldgaard law gives mean mass exponential in growth rate with a constant near one hour; a 2020 paper argues the exponential form does not hold for *E. coli* (the extract of that paper was not read). `[snippet]`. Width and length both rise with richer nutrient. `[snippet]`. Grade: Demonstrated (single cells), with a contradiction on the form of the law.
- **Control of division size.** The adder: cells add a nearly constant size between birth and division; slope of added size on birth size 0.015 to 0.019 for *E. coli* (length), 0.06 for *B. subtilis*, 0.25 for *C. crescentus* (area), 0.19 for *M. smegmatis*, -0.67 to -0.76 for *S. pombe* (a sizer), -0.47 for budding-yeast daughters. `[page]` (Sauls, Li and Jun 2016, PMC5660915). In bacteria, division proteins accumulating to a threshold are reported to drive homeostasis, with an initiation adder and a division adder. `[snippet]` (Si et al. 2019). In eukaryotes: a Pom1 gradient in fission yeast, Cln3 level in budding yeast, size scaling roughly with ploidy. `[page]` (Marshall et al.). Grade: Demonstrated for the adder; Argued for mechanism.
- **Surface to volume.** Bacteria rely on diffusion for uptake and so need a high surface-to-volume ratio, a main reason most stay between 0.2 and 10 micrometres; large bacteria use thin cytoplasmic films around a vacuole; one review proposes that relative rates of surface and volume synthesis set size. `[page]` (Marshall et al.); `[snippet]`. Reader's inference: S/V = 3/r for a sphere, 6 per micrometre at r = 0.5, 0.6 at r = 5, 0.06 at r = 50 micrometres. Cell density fluctuates only about 0.5% in the cycle, equal to a 10% volume increase by water uptake. `[page]` (Neurohr and Amon).

### 7.2 How size changes the other properties

- **Sinking.** Speed goes as R^2 at fixed density (section 2.3); measured exponent on volume 0.73 across species.
- **Wall share.** The wall volume share is 3 t/r; at fixed stress and turgor it is independent of size (section 3.2, reader's inference); the yeast Young's modulus is independent of size, stationary cells thicken the wall. `[snippet]`.
- **Pigment and light.** Larger cells absorb less per unit pigment (package effect) and hold a lower chlorophyll to carbon ratio; see note 80, sections 3.1 to 3.3.
- **Uptake.** Diffusive limits: note 78. Allometries: scaled affinity and maximum growth fall with size, maximum uptake scales with volume (section 5.2, `[snippet]`).
- **Frustule strength** falls with size within and between species. `[snippet]` (Hamm et al.).
- **One number with its range:** volume 0.1 to 10 to the 8th cubic micrometres; *E. coli* initial volume 1.4 to 6.5 cubic micrometres across growth rates; S/V 6 to 0.06 per micrometre for radius 0.5 to 50 micrometres (reader's inference).

---

## 8. How models and simulations map composition to properties

### 8.1 Table of models

| Model | What composition means in it | What it gives | What it leaves out | Source |
|---|---|---|---|---|
| Dynamic energy budget (standard model) | Reserve and structure (and maturity, reproduction buffer); compartments of fixed composition (strong homeostasis); whole-body composition varies with food (weak homeostasis) | Growth, maintenance, reproduction; assimilation proportional to surface, maintenance to volume, a fixed fraction kappa of mobilised reserve to soma; reduces to the von Bertalanffy curve at constant food; applied to over 1,000 species | One food of constant composition; fixed shape (isomorph); parameters abstract and hard to measure; extra reserves or structures need extensions | `[page]` Wikipedia, DEB theory; `[snippet]` Kooijman |
| Droop cell quota | One internal quota per nutrient (N:C) | Growth as a function of quota; subsistence quota | Empirical origin, "lacks a sound mechanistic foundation" | `[snippet]` |
| Geider et al. 1998 photoacclimation | N:C and chlorophyll to carbon | Chlorophyll synthesis tied to nitrogen uptake; widely used | Maximum uptake as a function of N:C is "an arbitrary function" | `[snippet]` |
| Optimality models (Pahlow and co-workers) | Shares of resources for light capture, uptake and assimilation set by maximising net growth | Droop's model derived from an optimum; quota linked to cost of uptake | Short-term dynamics tested in batch cultures only | `[snippet]`; `[page]` Kerimoglu et al. 2021 (GMD 14:6025) |
| Chloroplast-fraction form | f_C = 1 - Q0/(2Q) - f_V (Q: N:C; Q0: subsistence quota; f_V: share for uptake); net growth is gross growth minus chlorophyll and uptake respiration; Arrhenius temperature factor (E_a 4.82 x 10 to the 4th J/mol) | Net primary production 45.7 to 53.1 mmol C/m2/day in three variants in one idealised 100 m column | Rubisco and storage not explicit; inorganic carbon not resolved; one group; fixed-stoichiometry variant gives negative respiration in deep water (the authors' word: artefact) | `[page]` (GMD 14:6025, first 100,000 of 169,838 characters) |
| Proteome allocation (bacteria) | Mass fractions phi_R, phi_P, phi_Q (three sectors) or six sectors C, A, R, U, S, O plus phi_Q | Growth rate from the ribosomal share and the nutrient and translation efficiencies; linear laws; 10 parameters for 14 conditions | One organism (*E. coli*); no geometry, density or wall | `[page]` Scott et al. 2014; Hui et al. 2015 |

- Grades: Reported for the table entries (one source each, except DEB: Established as a framework by several summaries).
- **Does any of these derive a property such as density, stiffness or permeability from the composition vector?** In the sources opened: no. DEB gets volume from reserve plus structure (a physical volume), which fixes density only if each compartment's density is given; the page did not say. The proteome models give growth rate. Density, stiffness and permeability as functions of composition appeared in measurements (sections 2 to 4), not in these models. Grade: Not found.

### 8.2 Artificial-life and physics-based simulation

- *MecaCell*: a 3D physics engine for cells in a virtual sea in which cells attach and detach freely. `[snippet]`. Whether density or buoyancy comes from composition: not shown in the summary.
- Voxel bodies (Voxelyze): voxels with mass, density and stiffness linked as mass-spring systems; robots compared in water, where buoyancy nearly cancels body load. `[snippet]`. These are robots, not cells; the material values are chosen, not derived.
- *Microcosmos*: organisms as elastic filament chains in a 2D viscous fluid, run on a graphics card, differentiable, runtime linear in particle count; the abstract does not say how filament elasticity or viscosity is assigned. `[abstract]` (arXiv 2607.02954).
- *Grafiliv*: artificial life as a particle simulation on a general-purpose graphics card (a master's thesis); a PLOS ONE model with evolving adhesion between physically interacting cells. `[snippet]`. Biomaker CA is in note 80.
- A world in which a cell's density, stiffness and permeability all follow from the matter it holds: Not found in the search.
- **What the models leave out**, as stated by their sources: storage and Rubisco (chloroplast model), composition detail and shape change (DEB standard model), mechanical properties (all five), and size-dependent density (the frustule and silica ballast; reported only in a heterogeneous Stokes model, `[snippet]`).
- **One number with its range:** the DEB standard model has 1 reserve, 1 structure and 3 life stages; the proteome model has 3 to 6 sectors; the chloroplast model gives net production within about 15% across its three variants (45.66 to 53.06 mmol C/m2/day).

---

## Contradictions and weak points

1. Turgor of *E. coli*: 0.3 to 0.5 MPa (classic), about 0.1 MPa (cited by Rojas), 0.03 MPa (direct atomic force); the summary says the direct values are about ten times lower and the question is open (section 3.1). The moduli of peptidoglycan span 2 to 100 MPa, with the method (isolated sacculus, intact cell, thread, envelope) differing between values.
2. Load-bearing layer: the cell wall was assumed to give the Gram-negative envelope its stiffness; Rojas et al. report the outer membrane carries a comparable load (k_om = 1.32 k_cw). Section 3.2.
3. Yeast protein half-lives: median 2.18 hours (3,160 proteins) against 8.8 hours (*S. cerevisiae*) in a second study; the second summary says agreement between studies is poor (section 6).
4. Translation rate: 20 to 23 amino acids per second (PMC3801028 extract) against 16 to 17 (Dai et al. as summarised); the first is the maximum in a model paper, the second a measurement in rich medium.
5. Rubisco share: 2 to 6% of total protein (eight microalgae) against 36 to 37% of soluble protein (two diatoms) and 5 to 18% (note 80); the denominators differ, so they may not conflict, but no source reconciled them.
6. The aggregate sinking numbers (section 2.2) are for aggregates with ballast, not single cells; the single-cell density values are only in figures the extract did not show. The 12.8 micrometres per second case implies more excess density (reader's inference, 180 kg/m3) than the quoted 1.0 to 1.4 g/mL range allows against a 1.02 medium.
7. Neurohr and Amon (extract) say density fell by about 50% during chondrocyte differentiation with volume up 10-fold; with water at 60 to 80% of mass this cannot be total-mass density; I read it as an extraction or wording problem, and did not use it.
8. Search summaries disagreed with the question about the Grover paper's authors ("Grover" first author) and about Bryan 2010 (authors Bryan, Goranov, Amon, Manalis); the summary tool also corrected an author list in my query for Hui et al. I used the corrected lists.
9. Reader's inferences (density from composition, Stokes values, wall volume share, rupture strain, RNA phosphorus share, S/V, vesicle volume share) use component densities and a viscosity that are partly `[recalled]`; none was checked against a source.

---

## Not found

- Bremer and Dennis table numbers (protein, RNA, DNA per cell at each growth rate).
- Absolute protein, RNA, DNA, lipid, carbohydrate pools per cell for algae (only in a figure and a supplementary table).
- A table of wall share of dry mass for bacteria, algae and fungi in one source; wall thickness for any cell type.
- Breaking force and stress of diatom frustules; chitin modulus; cytoplasm modulus; the 3 to 5% lysis strain of bilayers.
- Gas vesicle density, vesicle volume share for neutral buoyancy, floating speeds; single-cell sinking speeds by species other than the maxima and minima above.
- Share of silica or carbonate in the mass of a shelled cell.
- Share of membrane protein that is channels or transporters; permeability coefficients of whole membranes to nutrients; porin cut-offs.
- Half-lives of membrane lipids and of storage compounds; turnover of plant and fungal walls.
- Rubisco, ribosome and photosystem shares set against algal growth rate in one study; the cost of each in elements beyond RNA phosphorus and the nitrogen in chlorophyll (note 80).
- A model or simulation that derives density, stiffness and permeability from a composition vector.

---

## Sources

| # | Source | Used in | URL | Tag |
|---|---|---|---|---|
| 1 | Cell Biology by the Numbers: composition of the cell; density of cells | 1, 2 | https://book.bionumbers.org/what-is-the-macromolecular-composition-of-the-cell/ ; https://book.bionumbers.org/what-is-the-density-of-cells/ | `[page]` |
| 2 | Neurohr and Amon 2020, Relevance and regulation of cell density, Trends Cell Biol, PMC8777196 | 1, 2, 3, 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC8777196 | `[page]` first 100,000 of 124,547 characters |
| 3 | Liefer et al. 2019, macromolecular basis of phytoplankton C:N:P under nitrogen starvation, Front Microbiol 10:763 | 1 | https://www.frontiersin.org/article/10.3389/fmicb.2019.00763/full | `[page]` first 100,000 of 180,676 characters |
| 4 | BioNumbers entries for Bremer and Dennis 1996 | 1 | https://bionumbers.hms.harvard.edu/bionumber.aspx?id=103890 ; id=104059 | `[page]` (no table shown); `[snippet]` |
| 5 | Klumpp, Zhang and Hwa 2009, growth-rate-dependent global effects, Cell, PMC2818994 | 1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2818994 | `[page]` |
| 6 | Scott et al. 2014, emergence of robust growth laws from optimal regulation of ribosome synthesis, Mol Syst Biol, PMC4299513 | 1, 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4299513 | `[page]` first 100,000 of 148,009 characters |
| 7 | PMC3801028 (an optimisation-model paper on proteome allocation; authors not shown in the extract) | 1, 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3801028 | `[page]` |
| 8 | Hui et al. 2015, quantitative proteomic analysis of global resource allocation in bacteria, Mol Syst Biol, PMC4358657 | 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4358657 | `[page]` first 100,000 of 139,124 characters |
| 9 | Bryan et al. 2010, mass, density and volume during the cell cycle of yeast, PNAS, PMC2824314 | 2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2824314 | `[page]` |
| 10 | Single-cell density and sinking of unicellular algae, bioRxiv 2023 (authors not shown) | 1, 2 | https://www.biorxiv.org/content/10.1101/2023.06.20.545838.full | `[page]` first 100,000 of 115,635 characters |
| 11 | Sengupta et al. 2022, lipid droplets and vertical swimming, PMC11633079 | 2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC11633079 | `[page]` first 100,000 of 137,254 characters |
| 12 | Ballast experiment with calcite, opal and lithogenic aggregates, PLOS ONE, PMC3783419 | 2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3783419 | `[page]` |
| 13 | Wikipedia: Stokes' law; Gas vesicle; Turgor pressure; Dynamic energy budget theory | 2, 3, 8 | https://en.wikipedia.org/wiki/Stokes%27_law and the other three pages of that site | `[page]` |
| 14 | Walsby 1994, gas vesicles, Microbiol Rev, PMC372955; Fahimi, Irwin and Lynch, costs and benefits of phytoplankton motility, arXiv 2503.14625 | 2 | https://pmc.ncbi.nlm.nih.gov/articles/PMC372955 ; https://arxiv.org/abs/2503.14625 | `[abstract]` |
| 15 | Rojas et al. 2018, the outer membrane is a load-bearing element, Nature, PMC6089221 | 3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6089221 | `[page]` first 100,000 of 102,357 characters |
| 16 | PMC3045804 (identified from search as the Missner and Pohl 2009 review of the Meyer-Overton rule) | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3045804 | `[page]` |
| 17 | Archaeal and bacterial lipid vesicle permeability, PLOS Biol 2023, PMC10072491 | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC10072491/ | `[page]` first 100,000 of 212,825 characters |
| 18 | Gupta et al. 2024, global protein turnover in *E. coli*, Nat Commun, PMC11246515 | 5, 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC11246515/ | `[page]` first 100,000 of 162,012 characters |
| 19 | Martin-Perez and Villen 2017, protein turnover in yeast, Cell Systems, PMC5935796 | 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC5935796 | `[page]` first 100,000 of 127,088 characters |
| 20 | Marshall et al. 2012, what determines cell size, BMC Biol, PMC3522064 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3522064 | `[page]` first 100,000 of 237,077 characters |
| 21 | Sauls, Li and Jun 2016, adder and coarse-grained approach, PMC5660915 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC5660915 | `[page]` |
| 22 | Kennard et al. 2015, single-cell growth and size in *E. coli*, arXiv 1411.4321 | 7 | https://ar5iv.labs.arxiv.org/html/1411.4321 | `[page]` first 100,000 of 158,790 characters |
| 23 | Kerimoglu et al. 2021, instantaneous acclimation in a biogeochemical model, GMD 14:6025 | 8 | https://gmd.copernicus.org/articles/14/6025/2021/ | `[page]` first 100,000 of 169,838 characters |
| 24 | Losh et al., Rubisco is a small fraction of total protein in marine phytoplankton (record page); arXiv 2607.02954 (Microcosmos) | 5, 8 | https://collaborate.princeton.edu/en/publications/rubisco-is-a-small-fraction-of-total-protein-in-marine-phytoplank/ ; https://arxiv.org/abs/2607.02954 | `[abstract]` |
| 25 | Search summaries used: peptidoglycan and yeast wall moduli; turgor; cellulose; membrane moduli (Rawicz, Evans); aquaporin; wall pores; protein, mRNA and rRNA half-lives; peptidoglycan turnover; growth rate hypothesis; phytoplankton size scaling; gas vesicle collapse; Hamm et al. 2003; artificial-life engines | 2 to 8 | (search pages only) | `[snippet]` |
| 26 | Research notes 76, 78, 79, 80 of this repo | throughout | docs/research/76-how-cells-hold-together.md ; 78-how-dissolved-matter-reaches-cells.md ; 79-energy-and-the-chemistry-of-living.md ; 80-light-in-water-and-how-cells-use-it.md | read (80 only) |

**Could not open:** Deng et al. 2011 (arXiv 1104.1421 PDF, binary; tool saved its own copy, not touched); PMC7093025 (Inomura et al. 2020), PMC3131325 (Grover et al. 2011), PMC5069504, PMC5346290 (Dai et al. 2016) and the PMID 23844039 link (PubMed Central browser check, not worked round); Hamm et al. 2003 and a 2020 Scientific Reports paper on size scaling (nature.com cookie redirect, not followed); eLife 28034 (page failed to load); Frontiers fmars.2014.00068 (404); BioNumbers 102206 (timeout). Only seen as search results and not read: Bremer and Dennis 1996, Scott et al. 2010, Walsby 1994 full text, Rawicz et al. 2000 and 2008, Evans et al., Christiano et al. 2014, Schwanhausser et al. 2011, Demchick and Koch, Vollmer and Holtje, Menden-Deuer and Lessard 2000, Geider and La Roche 2002, Finkel et al., Litchman et al. 2007, Maranon et al. 2013, Si et al. 2019, Isanta-Navarro et al. 2022, Kooijman 2010.

**Instructions seen inside pages:** none of the pages opened asked for any action. The search tool added a line asking that sources be cited as hyperlinks; the fetch tool's redirect notices asked me to call a cookie-setting address. I acted on neither.

---

## Added by the lead, 4 Dec 2026: what this means for the law from make-up to properties

Inferences from the note, marked as such. The lead read the note (all of it but the table of
sources) and none of its sources. The note has no source read as full text; it says so itself.
So the patterns below are what several extracts agree on, and single figures are weak.

1. **Cells are mostly water, and the water share moves the properties more than the dry
   matter does.** Water is 60 to 80% of mass. Density of a whole cell is 1.08 to 1.14 against
   water's 1.0, and the note's own arithmetic says the water share alone moves it by 0.05.
   Across 17 algae density differs by only 12%. So density is a narrow thing: a cell is a few
   per cent to about 15% denser than water unless it carries something special (gas, lipid,
   mineral). Our pieces hold volume, part of it water (choice 4): the law must take density
   from built matter per volume, with the kind of matter a smaller correction.
2. **Three kinds of matter with different jobs is supported as a pattern.** Protein and RNA
   (the working machinery) are 60 to 75% of dry mass in bacteria and set the rate of growth;
   carbohydrate and lipid (stores, and in walled cells the wall) rise two to nine times when a
   cell is starved of nitrogen while machinery falls by half or more; walls are 15 to 30% of
   dry mass in yeast. Our A (structure), B (machinery) and C (stores, heredity) follow that
   division. What the note does not support is a store that is lighter than water as a rule:
   only lipid is (0.9), carbohydrate is heavier than protein (1.6 against 1.35).
3. **Rate follows the share of machinery, in a straight line, with a large fixed part.** The
   ribosomal share rises linearly with growth rate; about 55% of the proteome does not change
   with growth rate at all; ribosomes are a third of protein at the fastest growth. So a law
   in which capacity is proportional to built B has support, and a law in which most of B is
   overhead that gives nothing has support too. Our capacity in law L5 is proportional to
   built B, with no fixed part.
4. **Strength comes from a wall, and its share of the cell does not depend on size.** For a
   thin wall under an inner pressure the wall takes one and a half times pressure over
   allowed stress of the cell's volume, whatever the radius (the reader's arithmetic, not a
   source). Wall stiffness spans 2 MPa to 150 GPa by material. So stiffness and strength from
   the amount of A against the piece's volume is the right shape, and the material constant
   is ours to choose.
5. **Permeability is not a property of the bulk make-up.** A lipid bilayer passes gases a
   hundred thousand million times more easily than ions; what passes otherwise is set by
   channels and transporters, which are machinery in the surface; walls pass everything small.
   Note 78 said the same. So the surface's permeability to each species should be the
   species' own ease (as in law L4) times something the unit does with machinery, and a wall
   should not close a piece to small dissolved matter. Choice 4's "low when A-rich and tightly
   packed" is not supported for small molecules.
6. **Stability: machinery turns over in hours, walls are kept.** Median protein half-lives
   are about the doubling time or several times it; under nitrogen starvation 43% of the
   proteome is actively degraded, cytoplasmic proteins first, membrane and wall proteins
   kept; net wall loss is 0 to 10% a generation. Law L7 already has this shape (B-rich matter
   digested fastest, wall thirty times slower).
7. **Size is free over eight orders of magnitude and is controlled by the cell,** by adding a
   fixed amount between divisions. Surface to volume falls as one over the radius; sinking
   speed rises as the radius squared. Nothing in the note sets a size from make-up.
8. **No model or simulation read derives density, stiffness and permeability from what a
   body holds.** The form is ours, and there is nothing to check it against but the patterns
   above.

Not known after this note: how light capture and absorption follow from make-up as measured
shares (note 80 has pigment shares); what a cell pays to keep water out or in; the strength
of any wall as a breaking stress.
