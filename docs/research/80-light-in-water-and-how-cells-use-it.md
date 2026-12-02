# Research note 80: light in water and how cells use it: absorption and scattering by depth and waveband, the sun's angle and the surface, what one cell absorbs and scatters, shading in dense arrangements, the light-response curve and photodamage, direction sensing without eyes, and how simulations compute light

**What was asked, and what was read.** Eight questions from the owner: (1) light going down through water; (2) the sun's angle and the surface; (3) how much light one cell takes; (4) how much light cells scatter, and in which directions; (5) shading in colonies, biofilms, mats, sediments and tissues; (6) rate of photosynthesis against light, photoinhibition, and the fate of unused light; (7) telling where light comes from without eyes; (8) how simulations compute light. The note reports what sources say. It designs and recommends nothing. Note 60 (community ecology and energy flow) and note 79 (energy and the chemistry of living: 8 to 10 photons per CO2, the loss cascade, ceilings of 4.6% for C3 and 6% for C4) are cited by number and not repeated. Note 78 (dissolved matter reaching cells) is not repeated. Today is 3 Dec 2026. Anything marked "reader's inference" is my own arithmetic or reasoning from a quoted source, not a statement of the source.

**Tags.** `[full]` = full text of a paper or page as far as stated. `[page]` = a page opened through the fetch tool, which returns an extract made by a small model, not the raw page; where it said the page was longer than it read, the characters read are given. `[abstract]` = abstract page only. `[snippet]` = a search-result summary, not the source text. `[recalled]` = recalled, not read. Grades: Established (several independent sources), Demonstrated (named study), Reported (one source, not checked), Argued (reasoned, not measured), Not shown, Not found.

**How much of this note rests on extracts and summaries: all of it.** There is no `[full]` source. About 45 sources were opened as pages (extracts written by a small model; for about 20 of the papers the extract covered only the first 100,000 characters of a longer text) and 2 as abstract pages only. About 12 further claims rest on search summaries written by a tool. Where an extract said a number was only in a figure, that is repeated and the number is marked Not found. Two numbers in the tables below were computed by the extraction tool, not read from the page; they are named where they occur.

**Access problems.** No PDF was converted or opened by any local program. Two PDFs came back from the fetch tool as binary (Lin et al. 2016, "Photon fate", on how much absorbed sunlight phytoplankton use; the Crytek slides on Light Propagation Volumes); the tool saved its own copy and I did nothing with those copies. Both are under "could not open". Europe PMC's text service returned HTTP 500 for PMC3061097, PMC7771895 (Microcystis backscattering), PMC39937 (rate constant of photoinhibition), PMC22178 (Symbiodinium PSII damage), PMC98958 (Prochlorococcus review) and PMC4817679 (coral single-cell light gradients), at two tries for the last two. Refused or not followed: Wikipedia "Diffuse attenuation coefficient" (404), Wikipedia "Photosynthesis-irradiance curve" (404), PeerJ (403), one author's host with a certificate mismatch (bornhofen.perso.cyu.fr). I did not work round any of these.

---

## 1. Light going down through water

### 1.1 Pure water

- **Absorption.** Minimum 0.0044 +/- 0.0006 per metre at 418 nm (integrating-cavity measurement, Pope and Fry 1997; companion photothermal paper 0.0062 +/- 0.0006 per metre at 420 nm and 25 C). `[page]` (OMLC record, whole extract; a search summary adds the companion value `[snippet]`). The values are pure absorption without scattering. `[page]` (Wikipedia, Electromagnetic absorption by water). At 700 nm the absorption of water is 0.65 per metre, so about 0.001 of the surface light reaches 10 m; in clear water red light is fully removed after about 5 m. `[page]` (Ocean Optics Web Book, "K functions" and "Absorption Overview"). Values at other wavelengths are in figures only: Not found as text in any page opened. Grade: Established for the blue minimum and red strong absorption (three sources); the exact 400 to 700 nm table: Not found.
- **Temperature and salinity.** Absorption depends on temperature (largest effect near 740 and 800 nm) far more than on salinity; scattering depends most on salinity (about 30% rise across ocean salinities), then temperature (about 4% between 0 and 26 C), then pressure (about 1.3% per 100 bar). `[page]` (Web Book, "Water"). Grade: Reported.
- **Scattering.** Volume scattering at 90 degrees, 546 nm: 0.869 x 10 to the minus 4 per metre per steradian, within a few percent of the often-cited measured 0.83 (Morel 1974); depolarization ratio 0.039. `[page]` (Web Book, "Physics of Scattering" and "Water"). The total scattering coefficient is not given as text on any page opened. Reader's inference, using a formula I recall `[recalled]` (b = 8 pi/3 x beta(90) x (2 + delta)/(1 + delta)): b is about 1.4 x 10 to the minus 3 per metre at 546 nm, about a third of the absorption minimum above and under 0.3% of the absorption at 700 nm. Pure seawater scatters 30% more than pure fresh water. `[snippet]`. Pure sea water has a backscatter fraction of 0.5 (symmetric scattering). `[page]` (Web Book, Fournier-Forand page). Grade: Reported for 0.869 x 10 to the minus 4; Argued for the total.
- **One number with its range (pure water):** absorption 0.0044 per metre (418 nm) to 0.65 per metre (700 nm); scattering about 0.0014 per metre at 546 nm (reader's inference).

### 1.2 Natural waters: attenuation, depth of 1% light, and the share from absorption and scattering

- **Definitions.** The diffuse attenuation coefficient Kd is the negative depth derivative of the natural log of the downwelling irradiance (per metre); its inverse is the penetration depth; about 90% of backscattered sunlight comes from within one penetration depth. The beam attenuation c is a + b. Mean free path is 1/c. `[page]` (Web Book, "Brief Definitions"). Grade: Established (definitions).
- **First-order relation.** Kd is about a + bb x (mean cosine) and the bounds are a <= Kd x mean cosine <= c; Kd is "absorption-like" and in most waters bb is much smaller than a. `[page]` (Web Book, "Absorption Overview" and "K functions"). The overview page also writes Kd as about a x cos(theta of the refracted sun); the K-functions page writes Kd as about a divided by the mean cosine. The two forms differ in the direction of the sun-angle effect. Reader's inference: a path through water is longer by 1/cos at a low sun, so the second form is the one that agrees with that; the first may be an extraction error. Grade: Reported, with a disagreement between two pages of one source.
- **Scattering raises Kd above a.** In a worked example the Web Book compares a highly scattering water (a = 0.2, b = 0.8 per metre; single-scattering albedo 0.8) with a highly absorbing one (a = 0.8, b = 0.2). The asymptotic Kd is 0.3082 per metre for the first and 0.8681 per metre for the second. `[page]` (K functions). Reader's inference: Kd/a is about 1.5 when b is four times a, and about 1.1 when b is a quarter of a. Kd approaches its asymptote within 0.2% by 30 m in the scattering case, and much more slowly in the absorbing case. Near the surface Kd is not constant, and some K functions are negative in the top few metres (radiance increases with depth there). `[page]`. Grade: Demonstrated (a radiative-transfer calculation shown on the page; one source).
- **Kd(PAR) by water type.** Kpar (per metre), median and range: NOMAD open and coastal mix 0.077 (0.005 to 0.825); East China Sea 0.167 (0.058 to 0.342); Chesapeake Bay 0.670 (0.403 to 0.792); Ariake Bay 0.427 (0.284 to 2.176); Bohai Sea 0.582 (0.238 to 2.175). A satellite climatology gives open-ocean basin centres below 0.03 per metre in the blue and below 0.06 for Kpar, and coastal values often above 1.0. `[page]` (PMC4471105, first 100,000 of 154,287 characters). A temperate-sea study measured near-coastal Kd(PAR) 0.2 to 0.5 per metre with a euphotic depth of 9 to 23 m, and offshore 0.07 to 0.17 per metre with 26 to 63 m; the euphotic depth is taken as 4.6 divided by Kd(PAR). `[page]` (PMC8496463, first 100,000 of 270,908 characters). Grade: Established across three independent datasets.
- **Depth of 1% light.** The euphotic depth is the depth of 1% of surface light; around 200 m in the open ocean; a few centimetres in highly turbid eutrophic lakes. `[page]` (Wikipedia, Photic zone, first 100,000 of 110,021 characters). Same page: 45% of surface energy remains at 1 m, 16% at 10 m, 1% at 100 m, in clear ocean; red is absorbed in the upper 10 m, orange by 40 m, yellow before 100 m, blue and green go deepest. Reader's inference: 4.6 divided by Kd gives about 66 m at Kd 0.07 and about 9 m at Kd 0.5, in agreement with the temperate-sea study; the "200 m" and "1% at 100 m" of the Wikipedia page disagree with each other and I read them as figures for different water. Kd(PAR) itself changes with depth by almost a factor of three over the euphotic zone, because the red is removed first. `[snippet]`. Grade: Reported (Wikipedia; unsourced figures) for the depths; Established for the 4.6/Kd rule.
- **Lakes.** All Upper Midwest lakes with CDOM absorption at 440 nm above 8 per metre had a Secchi depth of 2.0 m or less even with little chlorophyll; the euphotic depth is about 1 to 10 times the Secchi depth. `[snippet]`. Grade: Reported.
- **Absorption and scattering in a coupled model.** A three-stream model with explicit phytoplankton, detritus and CDOM found that scattering matters less than absorption for attenuation but is central to surface reflectance; CDOM matters most at short wavelengths and in productive waters, water itself in oligotrophic gyres. `[abstract]` (Dutkiewicz et al. 2015). Grade: Demonstrated.
- **One number with its range:** Kd(PAR) 0.03 to 0.06 per metre (open ocean) to 0.2 to 0.7 per metre (coastal) to over 1 per metre (turbid coast); depth of 1% light about 4.6/Kd, from 1 to 2 m (turbid) through 9 to 23 m (near-coastal) to 100 to 200 m (clear ocean). Absorption sets Kd in most waters; scattering raises Kd by 10 to 50% in the two worked cases.

### 1.3 What dissolved organic matter and particles add

- **CDOM:** absorption falls exponentially with wavelength, slope S about 0.012 to 0.022 per nanometre (humic marine about 0.01, fulvic terrestrial about 0.02; Pacific refractory 0.02, labile 0.011). **Non-algal particles including detritus:** slope 0.006 to 0.013 per nanometre, flatter than CDOM. Phytoplankton: chlorophyll peaks near 440 nm and 675 nm; carotenoids a broad blue-green peak; phycobilins yellow to orange. `[page]` (Web Book, "Absorption by Oceanic Constituents" and "Phytoplankton"). Grade: Established.
- **Ranges at 490 nm in one coastal dataset (per metre):** phytoplankton 0.0008 to 1.2488; suspended sediment 0.0001 to 0.4718; CDOM 0.0001 to 1.4818. `[page]` (PMC4471105). Particulate backscattering in Australian inland waters mostly 0.007 to 1 per metre at 555 nm, up to 4.76 diluted. `[page]` (PMC9364088, whole extract). Light moves from the blue-green band (400 to 500 nm) in open water to the green (500 to 550 nm) in coastal water. `[snippet]`. Grade: Reported.
- **One number with its range:** CDOM slope 0.012 to 0.022 per nanometre; a(490) of any one constituent 0.0001 to 1.5 per metre across coastal and inland waters.

### 1.4 The share of absorbed light that becomes heat

- Only light absorbed by water molecules heats water directly; light absorbed by pigments goes to chemistry, fluorescence or heat. `[page]` (Web Book, "Absorption Overview").
- In a model of a coral, 96% of absorbed light becomes heat and 4% goes to photosynthesis. `[page]` (Taylor Parkins et al. 2021, PMC8437025, first 100,000 of 169,282 characters). In measured phototrophic biofilms, heat is 96.0 to 97.8% of incident energy at 200 to 1,000 micromoles per square metre per second; in a coral sediment 62.6 to 69.8%; up to 99.5% of absorbed energy in one case. `[page]` (Lichtenberg et al. 2017, PMC5368174, first 100,000 of 176,332 characters). Note 79 gives the ceiling for the share kept as biomass (4.6 to 6% of sunlight). The global-ocean share of absorbed light used by phytoplankton (Lin et al. 2016): could not open.
- Grade: Demonstrated for the biofilm and coral numbers (one group's measurements); Not found for the open-ocean share.
- **One number with its range:** heat is 63 to 99.5% of absorbed energy in phototrophic communities; the water itself turns 100% of what it absorbs into heat (reader's inference from the Web Book statement).

---

## 2. The sun's angle and the surface

### 2.1 Reflection and refraction at the surface

- Refractive index of near-surface seawater 1.33 to 1.35 (Web Book uses 1.34); the index varies by less than 3% across extreme temperature, salinity and pressure. `[page]` (Web Book, "Water" and "The Level Sea Surface"). Transmittance at normal incidence about 0.979 (reflectance 2.1 to 2.6%). `[page]`.
- By angle of incidence from air, with n = 1.34: reflectance about 0.021 at 0 degrees, 0.022 at 30, 0.061 at 60, 0.35 at 80, 0.90 at 89 degrees. `[page]` (Web Book, "The Level Sea Surface"). **These five reflectances were computed by the extraction tool from the page's Fresnel equation, not stated on the page.** Grade: Argued (the tool's own calculation of a standard formula; the 0-degree value is on the page).
- **Refraction limit.** The refracted angle is arcsin(sin(angle in air)/1.34); 40 degrees in air is about 28 degrees in water. For light from the sky the largest refracted angle is the critical angle, arcsin(1/1.34), about 48.3 degrees; Snell's window gives the whole sky in a cone about 96 degrees wide (97 degrees in the Wikipedia statement). `[page]` (Web Book "K functions" and "The Level Sea Surface"; Wikipedia, Snell's window). Grade: Established.
- Surface transmission of direct sun about 0.97 for sun zenith angle under 45 degrees; of a uniform clear sky about 0.94. `[page]` (Web Book, "K functions"). Wind (0 against 15 m/s) changed Kd very little in a Monte Carlo test (sun at 40 degrees, c = 1 per metre). `[page]`. Grade: Reported.

### 2.2 Path length and Kd through a day

- Reader's inference from the numbers above: the path in water per unit depth is 1/cos(refracted angle): 1.00 at the zenith, 1.13 at 40 degrees in air, 1.31 at 60 degrees, and at most 1.50 at 48.3 degrees (sun at the horizon, ignoring the loss by reflection, 90% at 89 degrees).
- Kd is only weakly dependent on sun position: moving the sun from 40 degrees to the zenith left the irradiance K functions almost unchanged. The normalisation by Gordon is valid for sun zenith angles up to 50 degrees; larger angles or overcast need a correction for surface waves. `[page]` (Web Book, "K functions"). Grade: Demonstrated (a calculation on the page).
- Clear-sky visible-band irradiance at sea level, watts per square metre (400 to 700 nm): 500 sun at zenith, 250 at 60 degrees, 175 hazy at 60 degrees, 125 heavy overcast at zenith, 50 hazy near the horizon, 10 overcast near the horizon; 522 above the atmosphere (38.2% of 1,367 in the 400 to 700 nm band). `[page]` (Web Book, "Light from the Sun"). Reader's inference: a sun at 60 degrees zenith halves the light before any water, and the reflection loss is under 7% at that angle.

### 2.3 The diffuse share

- The fraction of direct sun in the light entering the water is f = t(sun) Ed(sun) / [t(sun) Ed(sun) + t(sky) Ed(sky)]. Gordon's factor is written on the page as Do = f cos(refracted angle) + 1.197 (1 - f), "essentially 1/mean cosine"; Do equals 1 only for zenith sun on a level surface under a black sky. `[page]` (Web Book, "K functions"). Reader's inference: the form with 1/cos (as I recall from Gordon) agrees with "essentially 1/mean cosine"; the page's text shows cos, probably an extraction error. For a uniform sky the factor 1.197 means a mean cosine of about 0.84.
- The fraction f itself by sun height, and the share of diffuse light under water in clear and in turbid water: no number in any source opened (the page gives totals by sky condition only). In the highly scattering case the K function approaches its asymptote in about 30 m; at that depth the light field no longer depends on the sun (the page states that the asymptotic K depends only on the optical properties). Grade: Not found for numbers; Demonstrated for the asymptote.
- **One number with its range:** reflection loss 2 to 6% for the sun up to 60 degrees from the zenith, 35% at 80 degrees; refracted angle at most 48.3 degrees; path factor 1.0 to 1.5; Kd changes little (the page says almost unchanged) between a 40-degree and a zenith sun.

---

## 3. How much light one cell takes

### 3.1 Absorption by a single cell

- A single Synechocystis cell, about 3 micrometres across, absorbs at most about 20% of the photons crossing it, at the peak of absorption. `[page]` (Schuergers et al. 2016, PMC4758948, first 100,000 of 169,180 characters). Grade: Reported (one source; the number as stated by the paper).
- Phytoplankton absorption inside the cell is typically 10 to the 4th to 10 to the 5th per metre in the visible; a worked cell of 4 micrometres radius with 4 x 10 to the 5th per metre gives an absorption optical thickness of 3.2 across the radius. `[page]` (Web Book, "Physics of Scattering"). Intracellular chlorophyll a runs 0.5 to 6 kilograms per cubic metre in healthy cultures (modelled to 8); unpackaged chlorophyll-specific absorption 0.027 square metres per milligram at 675 nm. `[page]` (Lain et al. 2023, PMC10290707, first 100,000 of 128,764 characters). Reader's inference: 0.027 x (5 x 10 to the 5th to 6 x 10 to the 6th milligrams per cubic metre) = 1.4 x 10 to the 4th to 1.6 x 10 to the 5th per metre at the red peak, which agrees with the Web Book range. A ray through the centre then absorbs 1 - exp(-aD): for a 1 micrometre cell about 1% to 15%; for 10 micrometres about 13% to 80% (upper bound, at the peak only; away from the peaks it is lower).
- Cell sizes: Prochlorococcus 0.4 to 0.9 micrometres, Synechococcus 0.4 to 1.8, pelagophytes 1 to 4, prasinophytes 2 to 5, diatoms 6 to 48, raphidophytes 12 to 60 (the effective diameters used in one model). `[page]` (PMC10290707). Phytoplankton overall 0.2 to over 1,000 micrometres. `[page]` (Web Book, "Phytoplankton"). The share of light crossing a bacteria-sized (under 1 micrometre) cell that it absorbs: Not found as a measured number; the reader's inference above is the only value.
- **One number with its range:** a single cell of 3 micrometres absorbs at most about 20% at the peak (measured); the arithmetic range for cells of 1 to 10 micrometres is 1% to 80% at the chlorophyll peak.

### 3.2 The package effect

- The package effect is the gap between the absorption of a suspension of particles in which pigment is unevenly distributed and a solution of the same pigment amount; it grows with cell size and intracellular pigment and flattens the specific absorption spectrum (Duysens 1956, Kirk, Morel and Bricaud 1981, as cited). `[page]` (Web Book, "Phytoplankton" and glossary; PMC10290707 says absorption efficiency falls as cell size rises at constant pigment density). Grade: Established.
- Measured: the ratio of whole-cell to disrupted-cell absorption ranged from about 0.5 at the blue chlorophyll peak to 1.0 at the minimum near 600 nm. `[snippet]` (a Springer paper; the title and authors were not shown). Chlorophyll-specific absorption varies by almost an order of magnitude across natural populations and falls as chlorophyll rises, because picoplankton (under 2 micrometres) dominate where chlorophyll is low and microplankton (over 20 micrometres) where it is high. `[snippet]` (Bricaud et al. 1995, 2004, as summarised). Grade: Reported. Numbers for a given cell size: Not found as text.

### 3.3 Pigment content, its cost, and acclimation

- Chlorophyll to carbon ratio: below 0.01 to above 0.1 grams per gram in cultures (C:Chl 10 to over 100) `[snippet]`; 3 to over 50 milligrams per gram under light and nitrogen limitation `[snippet]`. Cultures can reach C:Chl above 300; ocean values about 25 to 70; the maximum Chl:C of 0.05 (microplankton), 0.02 (nano) and 0.008 (pico) correspond to minimum C:Chl of 20, 50 and 125. `[page]` (Frontiers in Marine Science 2017, article 283, whole extract). Grade: Established (three sources).
- Cost in nitrogen: chlorophyll a carries 4 nitrogen atoms per 55 carbons (C:N:P of 55:4:0 in Table 1 of Inomura et al.) `[page]` (PMC7093025, first 100,000 of 376,581 characters). Reader's inference, with the molar mass of chlorophyll a (about 893 grams per mole) recalled: nitrogen is about 6% of chlorophyll mass, so chlorophyll itself holds about 0.06 grams of nitrogen per gram at Chl:C of 1 gram per gram, that is 0.0006 grams per gram of carbon at Chl:C 0.01 and 0.006 at 0.1; against about 0.18 grams of nitrogen per gram of carbon for Redfield-type cells (note 60), that is 0.4% to 3.4% of cell nitrogen in the pigment molecule alone. The proteins that hold the pigment cost far more: light-harvesting proteins are up to 38% of the proteome of Synechococcus WH7803. `[page]` (PMC7093025, citing Christie-Oleza et al. 2017). Thylakoid membranes are about 30% lipid (same page). Rubisco is 5 to 18% of total protein in a polar diatom, peaking near 50 micromoles per square metre per second. `[page]` (Lacour et al. 2022, PMC9488821, first 100,000 of 169,045 characters). The cost of biosynthesis is a parameter in the models (grams of carbon per gram of nitrogen) with no value given in the text opened. Grade: Reported for 38%; Argued for the 0.4 to 3.4%.
- Photoacclimation with light: a polar diatom grown at 10 to 400 micromoles per square metre per second (at least 10 generations) lowered Chl a:C about 3.5-fold over that range; the growth saturation irradiance KE was 35 (5 C) and 19 (0 C); the chlorophyll-specific absorption did not differ with temperature. `[page]` (PMC9488821). Grade: Demonstrated.
- Speed: acclimation timescales are "of the order of hours to days" (citing Geider 1986, Raven and Geider 2003), about 1 day in the models that assume balanced growth; in some cases acclimation is slower than the mixing of the surface layer. `[page]` (Frontiers in Marine Science 2017). The polar diatom paper reports no time course (cultures were sampled at steady state). Grade: Reported.
- **One number with its range:** Chl:C 0.008 to 0.1 grams per gram (a factor of 12); light-harvesting proteins up to 38% of the proteome; acclimation in hours to days.

---

## 4. How much light cells scatter, and in which directions

- **Scattering against absorption.** Phytoplankton scattering coefficients are "relatively low compared with other oceanic particles" except coccolithophores; a plankton cell has a relative refractive index of about 1.03 against water; chloroplast real index 1.10 and cytoplasm 1.02 in a layered cell model. `[page]` (Web Book, "Phytoplankton" and "Physics of Scattering"; PMC10290707). Cytoplasm of Chlamydomonas: index about 1.47 against water 1.33 (relative 1.1); scattering lengths in cytoplasm comparable to or larger than the cell size. `[page]` (Yang et al., "Algal optics", PMC7619488, first 100,000 of 206,704 characters). Numbers for the ratio of scattering to absorption efficiency by cell size: Not found as text (only in figures).
- **Backscattering ratio.** Particles in the ocean mostly have a backscatter fraction between 0.001 (very large phytoplankton) and 0.1 (very small mineral particles); the Petzold average-particle fit is 0.0183; table points 0.0001, 0.001, 0.01, 0.1, 0.4. `[page]` (Web Book, Fournier-Forand page). Measured and modelled bulk backscattering ratio (backscattering over beam attenuation) of a particle population 1.27 +/- 0.30% in situ and 1.27 +/- 0.09% in a coated-sphere model (N = 125); homogeneous spheres in Mie theory underestimate backscattering; coat thickness 4 to 15% of radius, coat index 1.12 to 1.20, core index 1.022 to 1.042; submicron particles produce under 20% (model) to under 40% (measured) of backscattering. `[page]` (Organelli et al. 2018, PMC6303329, first 100,000 of 202,953 characters). Grade: Demonstrated (one paper; natural particle populations, not single cells).
- **Forward peak.** Oceanic phase-function shape is controlled by the Junge slope (typically 3 to 5) and index. `[page]` (Web Book). A scattering matrix of a hydrogel with algal aggregates: anisotropy factor g = 0.99 and scattering coefficient 1,000 per centimetre at 930 nm (aggregates 0.45 mm thick); tissue layers of coral g = 0.34 (epidermis) to 0.98 (gastrodermis). `[page]` (PMC11161743, PMC8437025). Single-cell asymmetry factors for bacteria and algae: Not found. Mineral particles: only the backscatter-fraction range above (about 0.1 for the smallest); no asymmetry factor.
- **How much goes sideways or back.** Reader's inference from a backscatter fraction of 1 to 2% for a mixed particle population and 0.1% to 10% for the range above: 90 to 99.9% of scattered light stays within the forward hemisphere, and most of that within a small angle (as g = 0.99 implies for the aggregates). The share sent to the sides (90 degrees) alone: Not found.
- **One number with its range:** backscatter fraction 0.001 (large phytoplankton) to 0.1 (small mineral particles), 1.3% for a measured population; g about 0.9 to 0.99 for cell aggregates and tissue.

---

## 5. Shading in dense arrangements

- **Biofilm.** Normalised scalar irradiance approaches zero at about 200 micrometres in a biofilm; typical thickness limits 200 to 300 micrometres. `[page]` (Chua et al. 2024, PMC11161743, first 100,000 of 138,352 characters). Measured photic zone 0.4 to 1.2 mm under diffuse light and 0.2 to 0.9 mm under collimated light; attenuation coefficient of the top layer 9.52 per millimetre (diffuse) and 10.54 (collimated). `[page]` (Lichtenberg et al. 2017). Reader's inference: an e-fold distance of about 100 micrometres. Reflectance of the biofilm 1.7 to 1.8% of incident PAR. Grade: Demonstrated (two groups).
- **Coral sediment.** Photic zone 1.5 to 3 mm (diffuse) and 2 to 3.5 mm (collimated); attenuation 1.18 per millimetre, about ten times less than the biofilm top layer; reflectance 28 to 30%; exponential attenuation begins below about 0.5 to 0.7 mm. `[page]` (Lichtenberg et al. 2017). Reader's inference: e-fold about 0.85 mm. Grade: Demonstrated.
- **Light just under a surface above the incoming light.** In a coral, scalar irradiance in the tissue surface reached about 180% of the incident PAR (250% for near-infrared); upper tissue layers (0 to 100 micrometres) up to about 200%; a subsurface maximum 50 to 100 micrometres down. `[page]` (Wangpraseurt et al. 2012, PMC3427877, whole extract). In an algal hydrogel with 90% scatterer coverage the peak scalar irradiance was about twice the incident value, and scatterer coverage over 70% caused photoinhibition in the upper region. `[page]` (PMC11161743). In biofilms, scalar irradiance "increases at or just below the surface", with no factor given. `[page]` (Lichtenberg et al.). Grade: Demonstrated (coral, hydrogel).
- **Decline inward.** Coenosarc tissue (about 400 micrometres thick): PAR fell from about 132% to 74% of incident over 400 micrometres; polyp tissue (about 1,100 micrometres): from about 176% to 16%; only about 10% of incident PAR remained near the skeleton; PAR fell by about one order of magnitude from surface to skeleton; photosynthesis peaked near 300 micrometres. `[page]` (PMC3427877). Reader's inference: an inner cell at 1 mm receives about 1/10 to 1/17 of the light of an outermost cell (16% against 176% is 1/11; 10% against 180% is 1/18).
- **Self-shading in a colony.** Incident light differs by up to 95% between exposed and shaded parts of branching corals (cited from the literature); the top and shaded base of a coral differ about six-fold in scalar irradiance; base symbiont cells are half the volume of top cells (285 against 584 cubic micrometres) and hold 3.2 times more starch by relative volume. `[page]` (Catacora-Grundy et al. 2026, PMC12904281, whole extract). The gradient between outer and inner cells of one colony: not quantified in that paper. Inner against outer cell of a spherical colony such as Volvox, or of an aggregate of free-living cells: Not found.
- **Model values for a coral.** Absorption (per centimetre): oral gastrodermis 75.95, aboral gastrodermis 30.1, skeleton 0.01, mucus and epidermis 0.0036; scattering 126 (epidermis), 150 (mesoglea), 34 (skeleton); tissue 0.85 to 1.7 mm thick; Monte Carlo in 3D. `[page]` (PMC8437025). The hydrogel aggregate: absorption (PAR) 180 +/- 20 per centimetre. `[page]` (PMC11161743).
- **One number with its range:** light reaches 0.2 to 1.2 mm in biofilms and 1.5 to 3.5 mm in sediment with coral-like grains; scalar irradiance just under the surface 1.8 to 2 times the incident; inner cell 1/10 to 1/18 of outer cell at 1 mm in coral tissue.

---

## 6. Rate of photosynthesis against light

### 6.1 The light-response curve

- **Parameters.** In a temperate-sea study the relative light-saturation index Ek was 201 micromoles of quanta per square metre per second at 440 nm and rose by 1.39 per nanometre to 625 nm; the electron-transport maximum was about 527 electrons per PSII per second with no significant trend; the absolute initial slope 0.57 and PSII Fv/Fm 0.61; sigma(II) 6 falling to 2 square nanometres. The study does not report Pmax. `[page]` (Michel-Rodriguez et al. 2021, PMC8496463, first 100,000 of 270,908 characters). Units of the initial slope are as given in the extract (electrons per quantum). Grade: Reported (one assemblage).
- **Saturating irradiance, other cases.** Biofilm Ek about 50 micromoles per square metre per second; coral sediment about 110 (collimated) to 300 (diffuse). `[page]` (Lichtenberg et al. 2017). Polar diatom: carbon-fixation Ek 58 +/- 17 (5 C) and 31 +/- 4 (0 C) at growth irradiances of 10 to 400. `[page]` (PMC9488821). The initial slope decreased with growth irradiance; the maximum carbon-specific rate did not rise with growth irradiance. Range across cases: Ek 31 to 300 micromoles per square metre per second. Grade: Demonstrated for each; Not found as a compiled range across all organisms.
- **Maximum rate.** Energy conservation maximum 18.1% of absorbed energy (coral sediment, about 100 micromoles) and 14.7% (biofilm, 50); light-limited maximum 26.2% (coral sediment), 9 to 16% (biofilm); the photosynthesis share of incident energy fell from 6.7 to 9.3% at 200 micromoles to 2.0 to 2.1% at 1,000 in coral sediment, and from 1.9 to 2.3% to 0.5 to 0.6% in biofilm. `[page]` (Lichtenberg et al. 2017). Reader's inference: when light rises fivefold past saturation the share used falls to about a third to a quarter (coral) and one third to a quarter (biofilm), and the rest is heat. Note 79 gives the theoretical ceilings in sunlight-to-biomass terms. Grade: Demonstrated.
- Primary-reaction efficiency: PSII 45 +/- 10% and PSI 80 +/- 15% on microsecond scales; PSI about 40% on longer scales. `[page]` (Roach and Krieger-Liszkay 2014, PMC4030316, first 100,000 of 218,121 characters). Grade: Reported.

### 6.2 Photoinhibition and photodamage

- **What is damaged.** The D1 protein of the PSII reaction centre; repair is by degradation and synthesis of D1; PSII repair is efficient so that net loss of activity shows only at high light; PSI has no efficient repair cycle. `[page]` (Roach and Krieger-Liszkay; Wikipedia, Photoinhibition). Grade: Established.
- **How fast.** The quantum yield of damage is about 10 to the minus 8 to 10 to the minus 7: one PSII complex is damaged per 10 to 100 million photons intercepted, independent of intensity, so the rate constant of photoinhibition is proportional to light intensity; some measurements suggest dim light damages PSII more efficiently. `[page]` (Wikipedia, Photoinhibition). The half-time of D1 turnover and a numerical repair rate: not given in the pages opened. Reader's inference, using the sigma(II) of 6 square nanometres above (the value at 440 nm for one assemblage) and 1,000 micromoles of photons per square metre per second: about 3,600 photons intercepted per PSII per second, a damage rate of 4 x 10 to the minus 5 to 4 x 10 to the minus 4 per second, a half-time of undamaged PSII without repair of about 30 minutes to 5 hours. Grade: Argued (the product of two numbers from different sources).
- **Cost.** The review says photoinhibition is costly in energy and resources for repair and in photosynthesis lost during repair, with no number. `[page]` (PMC4030316). Grade: Not found as a number.
- **Protection.** An Arabidopsis mutant lacking non-photochemical quenching showed photoinhibition about 25% faster. `[page]` (Wikipedia, Photoinhibition). Sustained photoprotective quenching is part of photoinhibition in a haptophyte. `[snippet]`.

### 6.3 What cells do with absorbed light they cannot use

- Three fates: photochemistry, heat (non-photochemical quenching), fluorescence. `[page]` (Wikipedia, Non-photochemical quenching and Chlorophyll fluorescence; climexhandbook). No share is given for fluorescence in any page opened: Not found. Fv/Fm of unstressed leaves 0.832 +/- 0.004. `[page]` (climexhandbook). NPQ values 1 to 2 at blue wavelengths and about 0.2 at 625 nm; 0.90 at 300 and 1.94 at 1,200 micromoles in a temperate-sea assemblage. `[page]` (PMC8496463). Relaxation: qE half-time about 30 s, complete in 100 to 200 s; qT half-time 5 to 10 min; qI over 15 min and up to hours. `[page]` (Kalaji et al. 2014, PMC4210649, first 100,000 of 495,832 characters).
- In whole communities the unused light is mostly heat (section 1.4). Reader's inference: the unused share at one saturating light is 90 to 99% of what is absorbed (heat 96 to 98% of incident energy in biofilm at 200 to 1,000 micromoles).
- **One number with its range:** Ek 30 to 300 micromoles per square metre per second; maximum energy conserved 9 to 26% of absorbed energy; photodamage once per 10 to 100 million photons; relaxation of heat dissipation from 30 s to hours.

---

## 7. Telling where light comes from without eyes

- **Cell as a lens (cyanobacteria).** A Synechocystis cell about 3 micrometres across, index 1.4, focuses an image of the light source on the far edge; the focused spot was 4.1 +/- 1.5 times brighter than the edge facing the source (488 nm, n = 13). Angular resolution estimated from the spot about 21 degrees (full width at half maximum); movement direction had a spread of about 30 degrees; the spot was 609 +/- 30 nm wide. Cells switched direction within about 1 minute. They reversed when the front intensity was 2 to 10 times the intensity of the focused spot behind. A single cell absorbs at most about 20% of photons, and the lens effect is at least 20 times the intensity difference that shading would give. Photoreceptors in the membrane (probably PixJ1) switch off the pilus machinery on the lit-from-behind side. `[page]` (Schuergers et al. 2016, PMC4758948). Grade: Demonstrated (one group, direct imaging; one review also mentions it).
- **Eyespot with rotation (Chlamydomonas).** The eyespot is a reflecting layer of carotenoid vesicles behind the photoreceptor, so the sensor sees one side only; the cell rotates at 1.67 +/- 0.35 hertz (range 1.5 to 2.5), giving an oscillating signal; mean swimming speed about 75 micrometres per second, flagellar beat 43.2 +/- 8.0 hertz, cell radius 4.4 +/- 0.3 micrometres; the photoresponse takes about 0.5 s and recovery 1 to 2 s. The product of rotation frequency and adaptation time is 1.27 +/- 0.41 for Chlamydomonas, 1.20 +/- 0.44 for Volvox and 0.95 +/- 0.50 for Gonium. Stimuli 5 to 10 microeinsteins per square metre per second at 470 nm free-swimming. `[page]` (Leptos et al. 2023, PMC7616094, first 100,000 of 323,521 characters). No alignment accuracy is reported there. Grade: Demonstrated.
- **Lens against shading in Chlamydomonas.** The cell body focuses light (relative index 1.1, on-axis boost (n/(2-n)) squared, about 1.5); in eyeless mutants the signal from behind is about 50% stronger than from the front and the sign of phototaxis reverses; the eyespot blocks light passing through the cell. `[page]` (Birwa et al. 2026, PMC7619489, whole extract; Yang et al., PMC7619488). Photoreceptor 0.4 to 0.7 micrometres in radius in a cell of 5 micrometres. Grade: Argued (theory; the sign reversal in mutants is reported as observed).
- **Volvox.** Somatic cells with eyespots across a sphere stop their flagella when lit, so the colony turns and swims toward the light; colonies hold up to 50,000 cells. `[page]` (Ishikawa et al. 2025, PMC12423654, first 100,000 of 226,819 characters; Leptos et al.). No rotation rate or accuracy in the extracts. Grade: Reported.
- **Comparison across the body.** Dictyostelium slugs act as lenses focusing light on the far side; Euglena uses a shading stigma that blocks one of two swimming directions; stigmata can focus like a concave mirror; temporal comparison during rotation gives a signal that disappears when the axis points at the light. `[page]` (Jekely 2009, PMC2781859, first 100,000 of 218,621 characters). Flatworms and sea urchin tube feet use body shading. `[page]` (Brodrick and Jekely 2023, PMC10770211, first 100,000 of 253,041 characters). Platynereis ciliary photoreceptors cannot sense direction on their own. `[page]`.
- **No dedicated structure.** Most prokaryotes cannot sense light direction because the detector would be too small to tell one direction from another; halophilic archaea use a biased random walk with two sensory rhodopsins and need no direction; filamentous cyanobacteria slowly steer along a light vector on surfaces by a mechanism that is unknown; E. coli with proteorhodopsin changes speed with intensity without direction. `[page]` (Jekely 2009; Brodrick and Jekely). Grade: Reported (two reviews). Measured accuracy for eyeless cells other than Synechocystis: Not found; the reviews state that no measured accuracy is given for simple systems.
- **One number with its range:** lens contrast 1.5 (Chlamydomonas theory) to 4.1 (Synechocystis measured); direction resolution about 21 degrees, spread of movement about 30 degrees (cyanobacterium); rotation 1.5 to 2.5 hertz; reversal threshold 2 to 10 times between front and rear.

---

## 8. How simulations compute light

### 8.1 Methods in use, with cost and failings

| Method | Where used (as found) | Cost and failing, as stated | Source and tag |
|---|---|---|---|
| Beer-Lambert by column, broadband | Lagrangian plankton model (20,000 super-individuals, 1,000 passive particles, 10 minute step; Fortran with MPI) | Attenuation from water plus chlorophyll integrated from the surface; no shading between individual particles described; cost scales with particle number | `[page]` GMD 2025 (PIBM), first 100,000 of 186,603 characters |
| Beer-Lambert in canopies, with a clumping index | Land and crop models | Errors up to 100% where plant spacing exceeds canopy height (cited); the clumping index must be inverted from measurements; scattering and diffuse extensions exist | `[page]` GMD 2020 (Helios comparison), first 100,000 of 136,278 characters |
| Two-stream and three-stream | Land surface models (Dickinson, Sellers); an ocean model with phytoplankton, detritus and CDOM (three streams, spectral) | Standard in land models; coupling to ocean biology changed the depth of the subsurface chlorophyll maximum | `[snippet]` (search summary), `[abstract]` Dutkiewicz 2015 |
| Invariant imbedding (HydroLight) and Monte Carlo | Ocean optics reference | All orders of multiple scattering; analytic approximations compared with it: single scattering "almost a factor of four too small" at single-scattering albedo 0.7, quasi-single-scattering 16% too small there and 35% too small at 0.85 | `[page]` Web Book, QSSA page |
| Monte Carlo photon transport | Coral tissue (3D, ValoMC, mesh 2 micrometres minimum, smoothed on a finite-element mesh); biofilm hydrogels | The 2D slab was chosen to keep run time reasonable; no run times given | `[page]` PMC8437025 |
| GPU Monte Carlo (voxel, tetrahedral) | Tissue optics (MCX, MMC) | Two to three orders of magnitude faster than CPU Monte Carlo (self-reported, depends on baseline) | `[snippet]` |
| Ray tracing of leaves | Reference for canopies | Converges to the exact solution as rays increase; too costly for global models | `[page]` GMD 2020 |
| Light Propagation Volumes (grid, spherical harmonics, discrete ordinates) | Real-time graphics | No precomputation; nested lattices; fixed number of directions; light bleeding and self-illumination from trilinear interpolation; extra volume for occlusion | `[snippet]`; the original slides could not be opened |
| Integer flood fill | Minecraft | Integer levels 0 to 15; block light drops by 1 per block of taxicab distance; sky light 15 passes straight down through transparent blocks, drops by 1 horizontally; water reduces sky light by 1 (Java edition) | `[page]` minecraft.wiki, first 100,000 of 119,131 characters |

- Which run on graphics cards. Monte Carlo photon transport (MCX), light propagation volumes and Biomaker CA (2D grids of cellular automata run on GPUs through JAX) are documented as GPU methods. `[snippet]` (MCX, LPV); `[abstract]` (Biomaker CA, which does not describe its light or energy in the abstract). The plankton, canopy and coral models above were described as CPU codes (Fortran with MPI; Matlab and COMSOL). Whether any computes light on a graphics card in an evolving population of cells: Not found.
- Artificial life: older virtual-plant work used ray tracing to compute shading leaf by leaf, with photosynthate of each leaf falling with shading `[snippet]`; the "Enlightened Game of Life" uses a field energy and not depth-attenuated light `[snippet]`. A 2D integer-grid world with depth-attenuated light, shading between organisms and evolved phototaxis: not found in the search.
- Reader's inference: the cheapest methods (Beer-Lambert by column, integer flood fill) keep no angle and no scattering; the coral and biofilm measurements in sections 4 and 5 show scalar irradiance above the incident value near surfaces, which a pure downward attenuation cannot give.

### 8.2 Exact repeatability

- Integer arithmetic: Minecraft's light levels are integers (0 to 15); no scientific plankton, canopy or biofilm model computing light in integer or fixed-point arithmetic was found in the sources opened. Grade: Not found for models; Reported for the game.
- Floating point: reproducible on one machine with the same build and same inputs; across machines achievable but difficult; broken by compiler differences, fused multiply-add, x87 extended precision, transcendental functions (sin, cos differ between AMD and Intel), approximate reciprocal instructions, and library functions; the Supreme Commander engine reports success on AMD and Intel PCs by fixing the FPU mode every tick. `[page]` (Gaffer On Games, floating-point determinism). Grade: Reported (one article quoting practitioners).
- On graphics cards: atomic floating-point sums depend on the order of arrival and differ between runs; FP64 sums of up to 1 million elements varied by about 3.1 x 10 to the minus 15 (relative), growing roughly as the square root of the count; deterministic fixed-order sums cost 0.2 to 0.5% more on a V100, about 4.5 to 7.8% more on a GH200, and a naive deterministic reduction was about 135 to 245 times slower; deterministic PyTorch index_add was about 12 times slower. `[page]` (arXiv 2408.05148, html version). Grade: Demonstrated (one paper, measured on several GPUs). That integer addition is associative, so integer atomics give the same sum in any order, is not in a source opened; it is general knowledge `[recalled]`.
- **One number with its range:** per-run variability of floating atomic sums about 10 to the minus 15 (FP64) to 5 x 10 to the minus 6 (PyTorch operations); cost of making sums deterministic 0.2% to 12 times.

---

## Contradictions and weak points

1. Kd and sun angle: two pages of one source write the first-order relation with opposite dependence on the sun angle (section 1.2); Gordon's factor is written with cos on the page against "1/mean cosine" in words (section 2.3). I could not check the originals.
2. Euphotic depth: the Wikipedia page gives 200 m for the open ocean and also 1% at 100 m; measured datasets give 4.6/Kd, 66 m at Kd 0.07 (section 1.2).
3. The abstract of the hydrogel paper claims a fourfold increase in biomass growth while the extract's results give about 50% (1 mm gels) and 100% (2 mm gels) more cells; the optical numbers I use do not depend on this. `[page]` (PMC11161743, as the extraction tool noted).
4. Nearly all numbers for single cells (sections 3 and 4) are in figures or tables the extracts did not give; section 3.1's absorbed fractions are my own arithmetic.
5. The Fresnel table in section 2.1 and two sums in section 5 are computed, not read; the first by the extraction tool.

---

## Sources

| # | Source | Used in | URL | Tag |
|---|---|---|---|---|
| 1 | Ocean Optics Web Book, Absorption Overview | 1 | https://www.oceanopticsbook.info/view/absorption/absorption-overview | `[page]` |
| 2 | Ocean Optics Web Book, Brief Definitions | 1, 4 | https://www.oceanopticsbook.info/view/references/brief-definitions | `[page]` |
| 3 | Ocean Optics Web Book, Water | 1, 2 | https://www.oceanopticsbook.info/view/optical-constituents-of-the-ocean/water | `[page]` |
| 4 | Ocean Optics Web Book, Physics of Scattering | 1, 3, 4 | https://www.oceanopticsbook.info/view/scattering/physics-scattering | `[page]` |
| 5 | Ocean Optics Web Book, K functions | 1, 2 | https://www.oceanopticsbook.info/view/inherent-and-apparent-optical-properties/k-functions | `[page]` |
| 6 | Ocean Optics Web Book, The Level Sea Surface | 2 | https://www.oceanopticsbook.info/view/surfaces/the-level-sea-surface | `[page]` (table computed by the tool) |
| 7 | Ocean Optics Web Book, Light from the Sun | 2 | https://www.oceanopticsbook.info/view/light-and-radiometry/level-2/light-from-the-sun | `[page]` |
| 8 | Ocean Optics Web Book, Phytoplankton; Absorption by Oceanic Constituents; Fournier-Forand Phase Function; Quasi-Single-Scattering Approximation | 1, 3, 4, 8 | https://www.oceanopticsbook.info/view/optical-constituents-of-the-ocean/phytoplankton ; .../view/absorption/absorption-by-oceanic-constituents ; .../view/scattering/the-fournier-forand-phase-function ; .../view/radiative-transfer-theory/level-2/the-quasi-single-scattering-approximation | `[page]` |
| 9 | OMLC, Pope and Fry 1997 record | 1 | https://omlc.org/spectra/water/abs/pope97.html | `[page]` |
| 10 | Wikipedia: Photic zone; Electromagnetic absorption by water; Snell's window; Photoinhibition; Non-photochemical quenching; Chlorophyll fluorescence | 1, 2, 6 | https://en.wikipedia.org/wiki/Photic_zone and the other five pages of that site | `[page]` (Photic zone first 100,000 of 110,021 characters) |
| 11 | Kd(PAR) assessment paper, PMC4471105 | 1 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4471105 | `[page]` first 100,000 of 154,287 characters |
| 12 | Australian aquatic bio-optical dataset, PMC9364088 | 1 | https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9364088/ | `[page]` whole extract |
| 13 | Michel-Rodriguez et al. 2021, underwater light climate and photosynthetic parameters, PMC8496463 | 1, 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC8496463 | `[page]` first 100,000 of 270,908 characters |
| 14 | Schuergers et al. 2016, Cyanobacteria use micro-optics to sense light direction, eLife, PMC4758948 | 3, 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4758948 | `[page]` first 100,000 of 169,180 characters |
| 15 | Yang, Birwa, Goldstein, Algal optics, PMC7619488 | 4, 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC7619488 | `[page]` first 100,000 of 206,704 characters |
| 16 | Birwa et al. 2026, cell body lensing in eyeless Chlamydomonas, PMC7619489 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC7619489 | `[page]` whole extract |
| 17 | Chua et al. 2024, light management by algal aggregates in hydrogels, PMC11161743 | 4, 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC11161743 | `[page]` first 100,000 of 138,352 characters |
| 18 | Lain et al. 2023, Equivalent Algal Populations model, PMC10290707 | 3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC10290707 | `[page]` first 100,000 of 128,764 characters |
| 19 | Organelli et al. 2018, open-ocean missing backscattering, PMC6303329 | 4 | https://pmc.ncbi.nlm.nih.gov/articles/PMC6303329 | `[page]` first 100,000 of 202,953 characters |
| 20 | Lichtenberg, Brodersen and Kuhl 2017, radiative energy budgets, PMC5368174 | 1, 5, 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC5368174 | `[page]` first 100,000 of 176,332 characters |
| 21 | Wangpraseurt et al. 2012, light gradients and optical microniches in coral tissues, PMC3427877 | 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC3427877 | `[page]` whole extract |
| 22 | Taylor Parkins et al. 2021, multiphysics model of coral microenvironments, PMC8437025 | 1, 5, 8 | https://pmc.ncbi.nlm.nih.gov/articles/PMC8437025 | `[page]` first 100,000 of 169,282 characters |
| 23 | Catacora-Grundy et al. 2026, intra-colony light gradients in coral, PMC12904281 | 5 | https://pmc.ncbi.nlm.nih.gov/articles/PMC12904281 | `[page]` whole extract |
| 24 | Roach and Krieger-Liszkay 2014, photosynthetic electron transport and photoinhibition, PMC4030316 | 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4030316 | `[page]` first 100,000 of 218,121 characters |
| 25 | Kalaji et al. 2014, chlorophyll fluorescence FAQ, PMC4210649; climexhandbook chlorophyll fluorescence page | 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC4210649 ; https://climexhandbook.w.uib.no/2019/11/03/chlorophyll-fluorescence/ | `[page]` (PMC first 100,000 of 495,832 characters) |
| 26 | Lacour et al. 2022, photoacclimation of a polar diatom, PMC9488821 | 3, 6 | https://pmc.ncbi.nlm.nih.gov/articles/PMC9488821 | `[page]` first 100,000 of 169,045 characters |
| 27 | Frontiers in Marine Science 2017, article 283 (photoacclimation in models) | 3 | https://www.frontiersin.org/articles/10.3389/fmars.2017.00283/full | `[page]` whole extract |
| 28 | Inomura et al. 2020, macromolecular allocation and stoichiometry in phytoplankton, PMC7093025 | 3 | https://pmc.ncbi.nlm.nih.gov/articles/PMC7093025 | `[page]` first 100,000 of 376,581 characters |
| 29 | Leptos et al. 2023, phototaxis of Chlamydomonas, PMC7616094 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC7616094 | `[page]` first 100,000 of 323,521 characters |
| 30 | Ishikawa et al. 2025, physics of microbial taxis, PMC12423654 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC12423654 | `[page]` first 100,000 of 226,819 characters |
| 31 | Jekely 2009, Evolution of phototaxis, PMC2781859; Brodrick and Jekely 2023, PMC10770211 | 7 | https://pmc.ncbi.nlm.nih.gov/articles/PMC2781859 ; https://pmc.ncbi.nlm.nih.gov/articles/PMC10770211 | `[page]` first 100,000 of 218,621 and 253,041 characters |
| 32 | Dutkiewicz et al. 2015, optically important constituents in an ecosystem model, Biogeosciences 12:4447 | 1, 8 | https://bg.copernicus.org/articles/12/4447/2015/bg-12-4447-2015.html | `[abstract]` |
| 33 | PIBM 1.0, GMD 18:4155 (2025) | 8 | https://gmd.copernicus.org/articles/18/4155/2025/gmd-18-4155-2025.html | `[page]` first 100,000 of 186,603 characters |
| 34 | GMD 13:4789 (2020), Beer's-law canopy models against a leaf-resolving model | 8 | https://gmd.copernicus.org/articles/13/4789/2020/gmd-13-4789-2020.html | `[page]` first 100,000 of 136,278 characters |
| 35 | Minecraft Wiki, Light | 8 | https://minecraft.wiki/w/Light | `[page]` first 100,000 of 119,131 characters |
| 36 | Gaffer On Games, Floating point determinism | 8 | https://gafferongames.com/post/floating_point_determinism/ | `[page]` |
| 37 | arXiv 2408.05148, floating-point non-associativity and reproducibility | 8 | https://arxiv.org/html/2408.05148v3 | `[page]` |
| 38 | Biomaker CA (Randazzo and Mordvintsev) | 8 | https://arxiv.org/abs/2307.09320 | `[abstract]` |
| 39 | Search summaries used: Kd and Secchi in lakes and CDOM; package effect and Bricaud et al.; chlorophyll to carbon ratios; MCX and Light Propagation Volumes; Minecraft light flood fill; GPU atomic sums; artificial-life light | 1, 3, 8 | (search pages only) | `[snippet]` |
| 40 | Research notes 60, 78, 79 of this repo | throughout | docs/research/60-community-ecology-and-energy-flow.md ; 78-how-dissolved-matter-reaches-cells.md ; 79-energy-and-the-chemistry-of-living.md | read |

**Could not open:** Lin et al. 2016, "Photon fate" (PDF returned as binary; tool saved its own copy, not touched); Crytek Light Propagation Volumes slides (PDF binary; same); Europe PMC text for PMC3061097, PMC7771895, PMC39937, PMC22178, PMC98958, PMC4817679 (HTTP 500); Wikipedia "Diffuse attenuation coefficient" and "Photosynthesis-irradiance curve" (404); PeerJ article 12101 (403); bornhofen.perso.cyu.fr PDF (certificate mismatch). Smith and Baker 1981, Pope and Fry 1997 full text, Bricaud et al. 1995 and 2004, Finkel 2001, Morel and Bricaud 1981, Kuhl and Jorgensen 1994 and Whitmire et al. 2010 were only seen as search results and not read.

**Instructions seen inside pages:** none of the pages opened asked for any action. The extraction tool for the Level Sea Surface page said its table was its own calculation; that is recorded in section 2.1.

---

## Added by the lead, 3 Dec 2026: what this means for law L6 (light)

Inferences from the note, marked as such. The lead read sections 1 to 8 and the list of weak
points, and none of the sources. Nothing in the note was read as full text.

1. **By depth, light falls exponentially, and absorption sets the rate.** Scattering adds 10 to
   50% in the two worked cases. The depth of 1% light is 4.6 divided by the rate: 1 to 2 m in
   turbid water, 100 to 200 m in the clearest. Red is gone in 5 to 10 m and blue goes deepest,
   which is what two wavebands are for.
2. **Under water the hour changes how much light there is far more than where it comes from.**
   Refraction keeps direct light within 48 degrees of straight down, so a path is at most 1.5
   times the depth, and the loss by depth hardly changes between a sun at 40 degrees and one
   overhead (a calculation on the page). The amount entering halves by 60 degrees from overhead;
   the surface reflects 2 to 6% up to there and a third at 80 degrees. The diffuse share under
   water: not found.
3. **One cell is nearly transparent.** A cell 3 micrometres across absorbs at most a fifth of
   the light crossing it. Darkness needs depth of matter: light falls to a third in about 100
   micrometres of biofilm, and an inner cell 1 mm down in tissue gets a tenth to an
   eighteenth of an outer one. So shading among units is a matter of how many lie along the
   path, and treating the pieces in one cell of the grid as a cloudy medium agrees with how the
   measurements themselves are given (a loss per millimetre).
4. **Single cells scatter almost all of what they scatter forward** (1 to 2% back in a measured
   population; the sideways share was not found). Bright sediment reflects 28 to 30%, and inside
   dense scattering tissue the light just under the surface is 1.8 to 2 times the incoming. So
   scattered light matters next to sediment and inside dense bodies and little between free
   cells. The specification added scattered light so that a body is lit by other bodies and the
   direction of light becomes worth telling (review 74, finding 5); the evidence supports that
   for sediment and only weakly for bodies.
5. **Cells that tell where light comes from do not do it by one side being shaded.** They focus
   it (the far edge of one cyanobacterium is 4 times brighter than the near edge, and that
   effect is at least 20 times the difference shading would give) or they carry a screen on one
   side and rotate. Most bacteria cannot tell direction at all and only change speed with the
   amount. So a law that gives the lit half of a single unit clearly more than its far half
   would not be how cells are. "Telling where light comes from: no pathway known" stays open
   and is not to be solved inside L6.
6. **Use of light saturates low and the rest is heat.** Saturation at 30 to 300 against about
   2,000 for full sun, so at 2 to 15% of it. At most 9 to 26% of absorbed energy is conserved
   when light is short, a third to a quarter of that share at five times saturation; 63 to 99.5%
   of what is absorbed becomes heat. Law L5 already has the two limits that give this (a
   capacity from built matter and a store), with the excess going to heat. One half kept at
   capture and one half at reduction would keep a quarter, the top of the measured range.
7. **Light damages what captures it, in proportion to the light absorbed** (one centre in 10 to
   100 million photons; without repair half would be out in half an hour to five hours of strong
   light). Repair costs; no number was found. This is a second cause of breakdown tied to a
   unit's own activity, with those of notes 79 and 81, and goes to the law of decay and
   degradation.
8. **What captures light is a large share of a cell.** Up to 38% of its proteins; pigment for
   each unit of carbon varies twelve-fold and is adjusted over hours to days. So the amount of
   light-capturing matter is worth regulating and is a real cost in built matter.
9. **No model read computes light in integers.** The cheapest (loss down each column) keeps no
   angle and no scattering and cannot give the brightening under a surface. Real-time graphics
   carry light across a grid in a fixed number of directions. The reference method follows
   random photons and needs floating point. Sums of integers on a graphics card do not depend
   on order; sums of floating-point numbers do.

**What the lead takes to the law (a candidate, to be worked by hand).** Light as whole-number
amounts carried along lines of cells in a small fixed set of directions, in two wavebands. In
each cell a line loses a share to the water and a share to the pieces in that cell, by their
light-capturing matter; each line of cells is independent of the others, which is the form a
graphics card computes best. The hour sets the amount entering and picks the direction from a
few within 48 degrees of straight down. Part of what matter intercepts is sent on once in the
fixed directions and followed until absorbed (single scattering): this gives light from the
sediment and a lit side to what is near it, and it will not give the doubling under the surface
of dense tissue, which needs many scatterings. What a piece absorbs becomes usable energy at one
half and heat for the rest, through L5's income.
