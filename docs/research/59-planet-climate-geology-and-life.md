# The planet underfoot: climate, geology, water, nutrients and vegetation, and how life and environment shape each other

Question: how do Earth-system science and its models represent climate, geology, water, nutrients and
vegetation together; how has the physical environment actually driven evolution and diversity on Earth, and life in
turn changed the planet; and which simulations have coupled an evolving biota to a changing landscape?

This note records findings only. It makes no recommendation and no design.

Marks: [read: URL] = I opened the page (through a fetch tool that returns a summary of the page made by a small
model, not the raw text) and it says this. For papers I usually read the Europe PMC full text through its REST
service, which opened where NCBI Bookshelf and Nature did not; those say "full text". [snippet: URL] = seen only in a
search-engine summary, which may be wrong or garbled. [memory] = recalled, not checked this session. Numbers are
quoted from the source named. Where the fetch tool said it covered only the first 100,000 characters of a long page,
I say "first part".

What the project already holds, not repeated here: the notes on how evolution works and is measured (58), gene
regulation and evo-devo (54, 55), and the earlier simulation surveys (01, 06). I do not re-describe Polyworld,
Bibites or EcoSim; where EcoSim is listed below it is only to say what I could not read.

Could not open or not read in full:
- Nature (Salles et al. 2023, via the PDF link): redirected to a login page. I used the Europe PMC full text instead.
- Hagen et al. 2021 (gen3sis): the Birmingham PDF returned 403; the Europe PMC XML opened but I read only the first
  100,000 of 385,669 characters (methods and case study; the discussion was not read).
- Rangel et al. 2018 (Science): the host PDF 404'd after a redirect and Europe PMC has no full text. Search summaries
  only.
- Budyko 1969 and Sellers 1969 themselves; the Wikipedia pages "Budyko-Sellers model" and "Energy balance model"
  both returned 404. All energy-balance numbers below are [memory] unless stated.
- Whittaker biome page (404), Holdridge life zones (not searched), Grime's triangle page (404).
- The pages for Antonelli et al. 2018, Rahbek et al. 2019 (the core.ac.uk PDF returned 403): search summaries only.
- Medium "Tectonic plates and where to find them" (403); Cordonnier et al. 2018 PDF (binary, unreadable by the tool;
  saved by the harness, not read); the "Procedural Tectonic Planets" paper (search summary only).
- Wright et al. 2004 (Nature; paywalled): search summaries only. Smith et al. 2001 and Sitch et al. 2003: summaries.
- Purves et al. 2008 PPA paper: the Europe PMC call failed (500); a search summary only.
- Landlab, goSPL and Badlands papers themselves: documentation summaries from search only.
- DREaD: I found nothing under that name in any search. I cannot say what it is. EcoSim was not searched.
- aDGVM2 papers themselves: search summaries and Europe PMC listings only.
- The Arnscheidt and Alkhayuon 2025 Daisyworld rate-induced collapse paper: only a listing.
- Odling-Smee et al. 2003 book; Jones, Lawton and Shachak 1994 paper (only the Laland 2016 introduction opened).
- Grime 1977 and Tilman 1982 themselves: Tilman through a summary of Wikipedia's R* page; Grime nothing.

---

## 1. The physical planet in the simplest models that still work

### 1.1 Energy balance models and the ice-albedo feedback

- **What they compute.** A zero- or one-dimensional model sets absorbed sunlight equal to emitted infrared at each
  latitude band, with heat carried poleward by a diffusion term or a transport coefficient. Budyko (1969) and Sellers
  (1969) are the classic papers [memory]. In the usual form outgoing longwave radiation is linear in temperature,
  OLR = A + B T, with A near 200 W/m2 and B near 2 W/m2 per degree C (Budyko's empirical fit; North's later
  versions use similar values) [memory]. Albedo steps up from about 0.3 for ice-free surface to about 0.6 where the
  surface temperature is below about -10 C [memory]. I could not open a page that states these numbers, so treat them
  as recalled orders of magnitude.
- **Ice-albedo feedback and the snowball threshold.** Ice reflects far more sunlight than open water or land, so
  more ice means more cooling means more ice. A Wikipedia summary of Snowball Earth states that modelling suggests
  once ice reached about 25 to 30 degrees from the equator, ice-albedo feedback would push it rapidly to the equator,
  that Budyko's 1960s model showed this runaway was possible, and that Budyko concluded it had never happened because
  his model had no way out of it [read: https://en.wikipedia.org/wiki/Snowball_Earth, first part].
- **Escape.** The same page says the CO2 needed to thaw the planet is estimated at about 350 times present levels
  (roughly 13 per cent of the atmosphere), building up from volcanic CO2 over roughly 4 to 30 million years
  [read: https://en.wikipedia.org/wiki/Snowball_Earth, first part]. It names the Sturtian (about 717-660 Ma) and
  Marinoan (about 650-635 Ma) glaciations [read: same].
- **Disputed.** The page records the "slushball" alternative (an ice-free or thin-ice band stays near the equator),
  notes that a more detailed model with a full dynamic ocean failed to freeze to the equator, and that critics call
  the roughly 130,000 ppm of CO2 needed to melt global ice unreasonably large [read: same].
- **Present-day magnitudes of the feedback.** A Wikipedia summary gives, from model estimates: total loss of Arctic
  summer sea ice would add about 0.19 C of global warming (range 0.16-0.21 C); the Arctic sea-ice decline 1979-2011
  corresponded to about 0.21 W/m2 of radiative forcing, about a quarter of the CO2 increase over the same period
  [read: https://en.wikipedia.org/wiki/Ice%E2%80%93albedo_feedback, first part]. These are modern values, not the
  forcing of a snowball transition.
- **Does NOT show.** Simple energy balance models have no ocean dynamics, no weather and no cloud feedback; the
  snowball threshold they produce is a property of the model's albedo step, and the sources above say a dynamic-ocean
  model did not freeze fully.

### 1.2 Atmospheric circulation, deserts and rain belts

- Air rises near the equator and sinks in the subtropics "at around 30 degrees latitude"; annually the sinking branch
  sits near 25 N and 25 S. The sinking air suppresses rain, and many deserts lie under it. The rising branch is the
  Intertropical Convergence Zone (ITCZ), where trade winds converge; it sits near the equator or moves toward the
  summer hemisphere. Most of the rising happens in thunderstorms covering about 1 per cent of the tropics
  [read: https://en.wikipedia.org/wiki/Hadley_cell, first part].
- Mid-latitude Ferrel cells lie between the Hadley cells and the pole [read: same].
- **Seasonality.** Near the equinoxes there are two weaker cells sharing a rising zone over the ITCZ; near the
  solstices one stronger cross-equatorial cell rises in the summer hemisphere and sinks in the winter one, and the
  transition is abrupt; continents strengthen the contrast [read: same]. (The page does not name axial tilt as the
  cause; that is standard physics [memory].)
- **Rotation.** Faster rotation contracts the cells; slower rotation lets them extend farther poleward, with Venus and
  Titan cited [read: same].
- **Orographic rain and rain shadows.** Air forced up a mountain cools, drops its moisture on the windward side, and
  arrives dry on the lee side [memory]. I did not open a page on it. The rain-shadow effect is the standard reason for
  deserts behind mountain ranges; the Andes, Himalaya and Sierra Nevada are the usual examples [memory].
- **Ocean currents in outline.** Wind-driven gyres move warm water poleward on western sides and cold water
  equatorward on eastern sides; coastal upwelling brings nutrients; the thermohaline circulation is slow (about
  1,000 years turnover) [memory]. I opened nothing on this.
- **Does NOT show.** These pages describe the modern Earth; none says how the cell boundaries move on a planet with
  different continents.

### 1.3 Orbital cycles and glacial cycles

- Eccentricity: main component about 405,000 years, with others near 95,000 and 124,000 years combining to a loose
  100,000-year cycle; present value 0.0167; highest in the last 250 million years 0.0679. Obliquity varies between
  22.1 and 24.5 degrees on about 41,000 years (now 23.446). Precession: axial about 25,700 years, perihelion cycle
  about 21,000 years now [read: https://en.wikipedia.org/wiki/Milankovitch_cycles, first part].
- From about 1 to 3 million years ago the climate record follows the 41,000-year obliquity cycle; after about
  1 million years ago it shifts to about 100,000 years, which the page calls the "transition problem"
  [read: same]. Proposed explanations for the 100,000-year problem include frequency modulation, feedbacks involving
  ocean circulation, CO2 and ice sheets, and stochastic resonance [read: same]. The orbital forcing at 100,000 years
  is weak, so the large response is attributed to feedbacks; that is disputed, not settled.
- Sea level at the Last Glacial Maximum was more than 110 m lower than now (up to 120 m in the Pleistocene)
  [read: https://en.wikipedia.org/wiki/Wallace_Line]. This is the link from orbital cycles to island connectivity.
- **Does NOT show.** Orbital cycles alone do not predict the size of glaciations; ice-sheet and carbon feedbacks are
  needed.

### 1.4 The carbonate-silicate thermostat

- CO2 dissolves in rain to form carbonic acid, which weathers silicate rock; rivers carry calcium and bicarbonate to
  the sea; marine organisms build carbonate shells that are buried; at subduction zones carbonate is carried down and
  volcanoes return the CO2. If CO2 rises, warming increases rain and weathering, which pulls CO2 down: a negative
  feedback [read: https://en.wikipedia.org/wiki/Carbonate%E2%80%93silicate_cycle].
- It acts over "tens to hundreds of millions of years" and on "million-year" scales [read: same]. The page says deep
  time records suggest the feedback is relatively insensitive: roughly double the CO2 corresponded to temperatures up
  to 5-6 C higher [read: same]. About 99.6 per cent of Earth's carbon is in the rock reservoir; about 0.002 per cent
  in the biosphere [read: same].
- Plant roots and fungi secrete organic acids and root respiration raises soil CO2, both increasing weathering
  [read: same].
- **Does NOT show.** The page does not explain snowball escape beyond mentioning it; the thermostat is too slow to
  stop a glacial cycle of tens of thousands of years.

### 1.5 What a planet generator needs for plausible biomes

- **Koppen.** Inputs are 12 monthly mean temperatures, 12 monthly precipitation totals and the hemisphere. Groups:
  A tropical (every month at or above 18 C), B arid, C temperate, D continental, E polar. The B threshold is 20 times
  the annual mean temperature plus 280 mm (70 per cent or more of rain in the high-sun half), 140 mm (30-70 per cent)
  or 0 mm (under 30 per cent); annual precipitation under half the threshold is desert (BW), 50-100 per cent is steppe
  (BS). C versus D is decided by the coldest month at 0 C (some maps use -3 C); E requires every month below 10 C;
  Af needs every month at or above 60 mm; Am and Aw/As use 100 minus annual rain over 25
  [read: https://en.wikipedia.org/wiki/K%C3%B6ppen_climate_classification, first part].
- **Whittaker biomes** put biome on a plane of mean annual temperature and mean annual precipitation [memory]; I
  could not open a page on it. **Holdridge life zones** use biotemperature, annual precipitation and the ratio of
  potential evapotranspiration to precipitation on a triangular chart [memory]; not opened.
- **Does NOT show.** All three are descriptive maps of where vegetation sits under today's climate; they take
  climate as input and give no way for vegetation to change climate or for biomes to lag behind climate.

---

## 2. Geology on evolutionary timescales

### 2.1 Plate tectonics in outline

- Fastest plate motion about 16 cm per year (the Nazca plate; the page states "about 160 millimetres per year");
  slowest about 1 cm per year (the Mid-Atlantic Ridge); the introduction gives "zero to 10 cm annually". Seven or eight
  major plates plus many minor ones; slab pull is called the greatest force acting on plates; ridge push, mantle
  convection, plumes and hot spots are also listed [read: https://en.wikipedia.org/wiki/Plate_tectonics, first
  part]. (The two speed ranges on that page disagree with each other.)
- Supercontinent cycle length: not on the page I read. About 300 to 500 million years between supercontinents (Pangaea
  assembled about 300 Ma, broke up from about 200 Ma) is standard [memory]; I did not read a source for it.
- **What a plate-motion run at 5 cm per year means:** 5 cm a year is 50 km per million years, so a continent moves
  across an ocean basin of 5,000 km in 100 million years [arithmetic from the figure above].

### 2.2 Uplift, erosion and the stream power law

- The stream power law: E = K A^m S^n, with E erosion rate, A upstream drainage area, S channel slope, K, m and n
  positive parameters that may depend on erosion process, rock erodibility, climate, sediment flux and threshold.
  Steady-state rivers suggest m/n should be about 0.5. The equation is a one-dimensional advection equation that
  propagates incision pulses as knickpoints; first-order finite-difference schemes add numerical diffusion. The page
  calls it "a heuristic description of erosion processes" rather than a true law
  [read: https://en.wikipedia.org/wiki/Stream_power_law].
- Landlab's FastscapeEroder implements E = K A^m S^n minus a threshold (defaults K = 0.001, m = 0.5, n = 1, threshold
  0), using the Braun and Willett (2013) implicit algorithm, which is stable for larger timesteps than an explicit
  scheme [snippet: https://landlab.readthedocs.io/en/latest/reference/components/stream_power.html].
- Hillslopes are modelled by linear diffusion (soil creep). goSPL's documentation lists hillslope diffusion, fluvial
  incision by stream power, tectonics, and climate or sea-level forcing, and reuses Badlands methods for marine
  sediment [snippet: https://csdms.colorado.edu/wiki/Model:Gospl and pypi.org/project/gospl].

### 2.3 What these models cost

- goSPL (Salles et al. 2023 paper, full text): global run at about 5 km resolution (about 0.05 degrees at the
  equator) on an icosahedral mesh of over 10 million nodes and 21 million cells; 108 palaeo-elevation maps from the
  PALEOMAP atlas at about 5 Myr intervals back to 541 Ma; each time slice runs 2 Myr without tectonic forcing and then
  continues with uplift until erosion balances uplift, within the first million years; runs use 168 CPUs
  [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC10700141/fullTextXML, full text first part]. Parameters
  there: hillslope diffusion 0.5 m2 per year, m = 0.5, n = 1, erodibility 4.0e-7 per year, runoff exponent 0.42
  [read: same].
- An old goSPL release listed timings for meshes of about 10 and 17 million points: the 10 million point run dropped
  from about 17 hours on 8 CPUs to under 3 hours on 128 CPUs [snippet: search summary of pypi.org/project/gospl/0.1.1;
  old version, indicative only].
- Calibration in that paper: modern average erosion 63 m per Myr (SD 15) against 71 modelled; sediment flux 12.8 Gt
  per year (BQART estimate) against 12.15 modelled; about 25 per cent of present landmasses are endorheic (closed
  basins) [read: same].
- Limits stated there: erodibility is uniform across continents; lithology, temperature, seasonality and biological
  effects are not modelled; palaeo-elevation maps are uncertain (the early Andean rise "likely misrepresented");
  sensitivity tested on one time slice [read: same].

### 2.4 How games and generators fake plate tectonics

- Hobby and academic generators seed plates as Voronoi cells, give each a velocity, and classify boundaries as
  converging (mountains), diverging (rifts) or transform; a pipeline sketch runs plate graph, plate motion and boundary
  type, uplift/subsidence maps, base heightmap [snippet: search summaries of docs.rs/proof-engine tectonics.rs,
  medium.com/procedural-emotions, and a Telegram post].
- Cordonnier et al. (2016, Eurographics) combine a user-painted uplift map with stream-power erosion; a 2018 TVCG paper
  simulates erosion and uplift jointly in real time, with uplift from plate-collision deformation; "Procedural Tectonic
  Planets" approximates subduction and collision on continental and oceanic crust with user-triggered events such as
  rifting [snippet: search summary; PDFs not read].
- The search summary says these methods have been shown at landscape scale for terrain authoring; it gives no test
  of whole-planet realism [snippet: same].

### 2.5 Volcanism, sea level, islands

- Volcanic flood basalts and large igneous provinces are named causes in the mass-extinction table (section 3.5).
- Island formation (hot-spot chains) and island life are covered under island biogeography (section 3.1). I opened no
  page giving numbers for volcanic island growth and subsidence [memory only].

---

## 3. Environment as the driver of evolution

### 3.1 Vicariance, dispersal and islands

- **Wallace's Line.** It divides Asian fauna to the west from Australian fauna to the east, with a transition zone,
  Wallacea. Ocean was up to 120 m lower in the Pleistocene and more than 110 m lower at the Last Glacial Maximum, yet
  the deep Lombok Strait (about 35 km wide) remained a barrier. Weber's line marks where Asian and Australian-origin
  species roughly balance. Caveats: the line's position varies by author; flora follow it less closely than fauna;
  bats cross it; macaques, pigs and tarsiers on Sulawesi do not follow the general pattern
  [read: https://en.wikipedia.org/wiki/Wallace_Line].
- **Isthmus of Panama and the Great American Biotic Interchange (GABI).** Full text of O'Dea et al. 2016:
  the Isthmus "sensu stricto" formed about 2.8 Ma, supported by the end of shallow marine gene flow after about
  3.2 Ma, the end of surface-water exchange at 2.76 Ma, and an acceleration of terrestrial mammal dispersal just
  before 2.7 Ma. Others proposed an initial land bridge as early as 23 Ma, or closure of the Central American
  Seaway by 15-13 Ma; deep-water connection was shut at 12-9.2 Ma (well supported, but not a land link). GABI is
  traditionally dated from about 2.6 Ma; earlier land mammal dispersals began about 20 Ma, mostly by rafting; from the
  early to middle Miocene the continents exchanged few non-flying vertebrates for over 40 million years
  [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4988774/fullTextXML, first part]. Disputes noted there:
  the molecular dating used a universal mtDNA rate of 2 per cent per million years that "is inappropriate" because
  rates vary between clades, and divergence between continental sister taxa is a poor proxy for when a land bridge
  formed [read: same]. So the date of the barrier's removal is itself contested.
- **Island biogeography (MacArthur and Wilson).** The equilibrium theory sets richness by immigration (falls with
  distance) and extinction (falls with island area); the rescue effect and target effect are listed. The
  species-area relation is S = c A^z. Simberloff and Wilson fumigated small mangrove islands in the Florida Keys; the
  islands returned to pre-fumigation richness within a year, closer ones faster. SLOSS (one large or several small
  reserves) remains argued [read: https://en.wikipedia.org/wiki/Island_biogeography]. The page gives no value of z;
  commonly 0.2-0.35 [memory]. I did not open sources on Krakatau or on relaxation times (the Europe PMC listing
  showed Diamond 1972, "Biogeographic kinetics: estimation of relaxation times for avifaunas of southwest pacific
  islands", PMC389735; abstract not read).
- **Does NOT show.** Equilibrium theory assumes a fixed species pool and neutral species; it does not speciate or move
  barriers.

### 3.2 The latitudinal diversity gradient

- Proposed causes on the page: geographical area (tropics the largest biome, Terborgh 1973), historical
  perturbation (high latitudes recolonised after glaciation), species-energy, climate stability, evolutionary speed
  (temperature, mutation, generation time), effective evolutionary time, mid-domain effect, climate harshness, biotic
  interactions. Hillebrand's meta-analysis covered nearly 600 gradients. Recent work on marine fish and flowering
  plants found speciation rates decrease from poles to equator, which runs against the evolutionary speed hypothesis.
  The page says there is no consensus and that its own accuracy is flagged as disputed (September 2024 tag)
  [read: https://en.wikipedia.org/wiki/Latitudinal_gradients_in_species_diversity, first part]. Counter-examples
  listed there: tropical mountaintops are stable but poor; marine systems show a gradient without a matching
  perturbation gradient.
- **Tested in simulation:** section 6.1 (gen3sis).

### 3.3 Mountains and diversity

- Rahbek et al. 2019 (Science): high diversity in most tropical mountains linked to bedrock geology, especially
  mafic and ultramafic rock, rich in magnesium and poor in phosphate, which poses special requirements for plant
  physiology; the northern Andes hold roughly half the world's climate types in a small area
  [snippet: search summary of Science paper and today.uconn.edu].
- Antonelli et al.: a companion summary says long-term erosion is a strong predictor of mountain diversity in some
  cases, while in others recent erosion and climate overrule deep-time processes
  [snippet: search summary; paper not opened]. Perrigo, Hoorn and Antonelli (2020) tie uplift, habitat formation and
  diversification together [snippet].
- Salles et al. link plant diversity to sediment cover (section 6.2).
- **Does NOT show.** The sources give correlations; the snippets do not report a controlled test.

### 3.4 Climate pulses and turnover

- Vrba's turnover-pulse hypothesis: major climate change triggers extinction and speciation pulses across lineages at
  about the same time, drawn from African antelopes; she placed the burst at 2.8-2.5 Ma. A study of Iberian rodents
  found a shift in specialisation about 2.75 Ma. Critiques: Turkana fossils show 50-60 per cent turnover over about
  1 million years, not about 90 per cent in a few hundred thousand years; abundance variation may have created a false
  peak; the Red Queen view predicts constant turnover; several regions show no pulses
  [read: https://en.wikipedia.org/wiki/Turnover-pulse_hypothesis].
- Refugia in ice ages: Rangel et al.'s model (section 6.3) is built to find "museums" where lineages persist
  [snippet].

### 3.5 Mass extinctions and their causes

Table from [read: https://en.wikipedia.org/wiki/Extinction_event, first part]:

| Event | Loss | Proposed causes on the page |
|---|---|---|
| Late Ordovician, 445-444 Ma | 85% of species | cooling and glaciation then thaw; a 2020 study favoured warming, volcanism, anoxia |
| Late Devonian, 372 Ma | at least 70% | anoxic events; volcanism, land-plant weathering, climate change; nutrient runoff and algal blooms |
| Permian-Triassic, 252 Ma | about 81% marine, about 70% land vertebrates | Siberian Traps volcanism, CO2 warming |
| Triassic-Jurassic, 201.3 Ma | 70-75% | flood basalt volcanism; no single agreed cause |
| Cretaceous-Paleogene, 66 Ma | 75% | Chicxulub impact; ocean acidification; flood basalts possible contributor |

Background rate: about two to five marine animal families lost per million years. Disputed: the number of major
events over 540 Myr ranges from five to more than twenty; whether the impact was the sole cause of the end-Cretaceous
event; whether the end-Permian had no mass extinction on land [read: same]. Note that the Devonian entry names land
plants as a possible cause, which links to section 4.

### 3.6 The Great Oxidation Event and early limits

- Donoghue et al. 2025 (full text, first part): before life, surface O2 was about one part in a trillion; before
  oxygenic photosynthesis (about 3 Ga) the biosphere was concentrated in volcanic provinces fuelled by hydrogen and
  ferrous iron at vents. The Great Oxidation (2.4-2.2 Ga) shifted the atmosphere irreversibly to an oxidising state;
  phosphorus availability, which depends on continental weathering, controlled biogenic oxygen production. Horne et
  al. argue an earlier origin of oxygenic photosynthesis would have locked more phosphorus into sediments and delayed
  the oxidation. Cyanobacteria apparently colonised the open ocean only around the Neoproterozoic-Phanerozoic boundary
  [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC12329433/fullTextXML, first part].
- Disputed in the same paper: crown eukaryote origin ranges from the Neoarchaean to the Neoproterozoic; a hard-steps
  model treats complexity as a few unlikely events; whether the late timing is contingent or required [read: same].
- **Does NOT show.** The text does not say which nutrient (iron, phosphorus, nitrogen) is the limit in a given era
  with certainty; it lists competing proposals.

---

## 4. Life changing the planet

### 4.1 Oxygen, productivity and the long record

- Lenton 2025 (full text, first part): LUCA about 4.2 Ga; metabolic innovation accrued rapidly 3.5-3.0 Ga;
  oxygenic photosynthesis about 3 Ga; productivity of roughly modern order by about 2.7 Ga; Great Oxidation about 2.4
  Ga; land plants roughly doubled global productivity in the Palaeozoic; snowball episodes about 720-635 Ma with cause
  (endogenous or exogenous) unclear; carbonate-carbon isotope variation has declined since, read as carbon-cycle
  stabilisation; Phanerozoic background extinction rates declined while diversity rose
  [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC12329439/fullTextXML, first part].
- From Donoghue et al.: life maintained a reducing late Archaean atmosphere; methanogens may have held methane at
  hundreds of ppm, 2-4 orders of magnitude above O2; through the Proterozoic O2 was regulated at about 10 per cent of
  present levels (about 2 per cent of the atmosphere) by negative feedback from oxidative weathering; transient methane
  drops at the Great Oxidation and the end of the Proterozoic could have cooled the climate and contributed to
  low-latitude glaciation [read: PMC12329433 full text].

### 4.2 Land plants, weathering and soil

- Morris et al. 2018 (full text, first part): molecular clocks put crown land plants (embryophytes) at 515-470 Ma
  and crown vascular plants at 472-419 Ma; the earliest body fossil, Cooksonia, is about 427 Ma, so the clock
  estimate is about 40 Myr older. The paper says GEOCARB and COPSE models have CO2 falling in the Devonian from about
  16 times to about 3 times present, and O2 rising to about 1.5 times present by the end of the Carboniferous; it
  argues early ground covers weathered minerals significantly and that this is underestimated in models; it cites a
  dissenting view on the claim that plants drove the CO2 drop [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC5877938/fullTextXML, first part].
- Carbonate-silicate page: roots and fungi increase weathering; carbonate biomineralisation near the
  Precambrian-Cambrian boundary may have made removal of weathering products from the ocean more efficient
  [read: https://en.wikipedia.org/wiki/Carbonate%E2%80%93silicate_cycle].
- Soil formation and the biological pump: I opened no page with numbers on these. The biological pump (sinking
  organic carbon and shells) and the role of soil as a plant growth store are standard [memory]. Salles et al. argue
  soil/sediment cover limits plant diversification (section 6.2).

### 4.3 Niche construction and ecosystem engineers

- Definition quoted from Laland et al. 2016: "Niche construction is the process whereby organisms actively modify
  their own and each other's evolutionary niches"; ecological inheritance means modified environments continue to shape
  selection on descendants; beaver dams are the example whose effects outlast the builders. The occurrence of niche
  construction is not disputed; the controversy is whether it requires changes to evolutionary theory (Laland et al.
  2014 against Wray et al. 2014); the paper reports no model numbers
  [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC4922671/fullTextXML].
- Jones, Lawton and Shachak's "ecosystem engineers" (physical modification of habitat; autogenic and allogenic)
  [memory]; not opened.

### 4.4 Gaia, Daisyworld and the selection question

- **Daisyworld** (Watson and Lovelock 1983) as summarised: a grey planet orbits a brightening star; temperature is the
  only environmental variable; black daisies absorb light and warm, white daisies reflect and cool, both with the
  same optimum growth temperature; competition shifts planetary albedo and keeps temperature near the optimum over a
  broad luminosity range, switching from black to white as the star brightens; without life temperature would rise
  about linearly. An ad-hoc death rate is needed for homeostasis. The page gives no albedo or optimum numbers
  [read: https://en.wikipedia.org/wiki/Daisyworld]. (Values used in the original: albedos 0.75 white, 0.25 black,
  ground 0.5, optimum 22.5 C, death rate 0.3 [memory]; not verified.)
- Variants on the page: grey daisies, grazers and predators (von Bloh et al. 1999) increased stability; a clouds
  variant keeps regulation but the temperature is on the cold side; Lovelock (2000) suggested more species improve
  regulation and that stable environments lose diversity while mild perturbations raise it
  [read: same].
- **Criticisms on the page:** Wood et al. 2008 — the daisies alter temperature in the same direction locally and
  globally, an uncommon special case; Dawkins — planet-level regulation would need planetary natural selection;
  Doolittle — it seems to require a "secret consensus"; the model does not distinguish species-level from
  individual-level effects [read: same]. A 2025 listing shows "Rate-induced biosphere collapse in the Daisyworld
  model" (Arnscheidt and Alkhayuon) [snippet: Europe PMC listing; not read].
- **Tangled Nature** (Christensen et al. 2002): genomes are binary strings of length L; identical strings are a
  species; coupling matrix J is not symmetric; fitness H = -mu N + (1/N) sum J N_b; an individual reproduces with
  sigmoid probability of H and dies with a constant probability; mutation flips bits. Result: long quasi-stable states
  with a few populous "core" species and a "cloud" of small ones, ended abruptly by invaders and replaced by new states
  (three states in 50,000 generations in the page's plot; four core species at 10,000 generations). The page names
  Gaia as an application [read: https://en.wikipedia.org/wiki/Tangled_nature_model]. It gives no parameter values.
- **Flask and sequential selection.** Williams and Lenton (2007, Oikos): an evolving microbial community in a
  flask with prescribed nutrient input; ecosystems tend toward efficient nutrient recycling; "rebel" organisms can push
  the environment into a state the majority is not adapted to [snippet: search summary of the Exeter and Southampton
  repositories]. Lenton 2025: in the Flask model nutrient recycling becomes more efficient and extinction rates
  decline over time; in a spatial version environmental regulation emerges and selection between ecosystems favours
  environment-improving communities; in Tangled Nature starting with more species gives higher population and the
  waiting time between quakes lengthens; the claim is a probabilistic tendency, "on average, things get more stable"
  [read: PMC12329439 full text]. Arthur and Nicholson (arXiv 2301.02150): an abstract "tangled-ecology" model where
  life affects a global "temperature"; species tend to regulate it but the system can jump between equilibria; "entropic
  Gaia"; "sequential selection with memory" [read: https://arxiv.org/abs/2301.02150, abstract only].
- **Critique (Hermida and Okasha 2025, full text):** persistence and sequential selection cannot establish evolved
  adaptation for the biosphere; with one planet (n = 1) selection and drift cannot be told apart; sequential selection
  is "satisficing, not optimizing" and the ratchet model shows only that later states are more resilient; Daisyworld
  shows negative feedback can stabilise but positive feedback can also emerge; the feedbacks are side effects of
  individual-level selection; no actual population of biospheres is shown [read:
  https://www.ebi.ac.uk/europepmc/webservices/rest/PMC12329436/fullTextXML]. Lenton himself writes the models "show the
  mechanisms can operate, not that they did operate on Earth" and that "it is hard to say" whether stability has
  increased (paraphrase of the fetch summary) [read: PMC12329439].
- **Does NOT show.** None of these models contains space, plate motion, or a landscape; the Flask model has a flask.

---

## 5. Vegetation in models, coarse to fine

### 5.1 Dynamic global vegetation models (DGVMs) and plant functional types

- A DGVM uses climate time series plus latitude, topography and soil to model ecosystem processes monthly or daily,
  spun up from bare ground to equilibrium; processes include photosynthesis (Farquhar; Collatz), stomatal
  conductance, net primary production, competition for light, water and nitrogen, establishment, mortality (carbon
  balance, self-thinning, fire, drought); time steps range from 1 hour (IBIS, ED2) to 1 year (VECODE); grid spacing from
  several degrees to 30 arc-seconds with homogeneous cells; disturbance is often limited to wildfire
  [read: https://en.wikipedia.org/wiki/Dynamic_global_vegetation_model]. Listed: LPJ, IBIS, MC1, HYBRID, SDGVM,
  SEIB-DGVM, TRIFFID, VECODE, CLM-DGVM, ED/ED2, VEGAS.
- Plant functional types (PFTs) are a small fixed set of categories (for example tropical broadleaved evergreen,
  C3 and C4 grass) each with fixed parameters [memory]; the page I read did not define them.
- LPJ-GUESS has three modes: population (the LPJ-DGVM, Sitch et al. 2003), cohort and individual (GUESS, Smith et
  al. 2001); version 3 added an interactive nitrogen cycle (Smith et al. 2014). Smith et al. 2001 found the
  individual-based model did better where deciduous and evergreen types mix, attributed to light competition and
  stress mortality [snippet: search summary of web.nateko.lu.se/lpj-guess].

### 5.2 Trait-based and individual-based models

- aDGVM2 (Scheiter, Langan and Higgins 2013, New Phytologist 198:957): each plant carries its own trait values,
  traits govern growth and competition, trade-offs between traits are the central issue, traits pass to offspring and
  the environment filters them; Higgins et al. 2014 defend it against a criticism by Verheijen et al. 2013, saying
  some trade-offs are empirical and others emerge from mass-conservation and mechanical constraints
  [snippet: search summary]. Whether it uses a genetic algorithm I could not confirm.
- Uses seen in listings: simulated global specific leaf area (Langan et al. 2025 preprint); Amazon drought
  resistance raised by diversity in hydraulic traits (Langan et al. 2025, Nature Communications, PMC12420827); climate
  change promotes tall evergreen vegetation in tropical Asia (Scheiter et al. 2020); grassland functional diversity
  (Wirth et al. 2026) [snippet: Europe PMC listing; abstracts not read].
- JeDi and Plant-FATE: nothing found in my searches that I could open; the Plant-FATE search returned unrelated
  optimality papers. Not covered.

### 5.3 Light competition and the perfect plasticity approximation (PPA)

- The PPA treats crowns as perfectly plastic, filling available canopy space, derived from SORTIE by swapping a
  rigid-crown assumption; trees are assigned to crown layers; Z* is the height of the shortest tree in the upper
  layer; light is uniform in a layer and falls from taller to shorter layers. At Barro Colorado Island mean crown area
  index was 3.1. It does not allow size-related variation in growth or mortality of canopy trees, which led to the
  CAIN cohort model [snippet: search summary of Purves et al. 2008 PNAS, PMC2579370; not opened].

### 5.4 Plant strategy and resource theory

- Leaf economics spectrum: GLOPNET, 2,548 species from 219 families at 175 sites, about 1 per cent of vascular plant
  species; a spectrum from quick to slow return on nutrient and dry-mass investment, largely independent of growth
  form; climate modulates leaf traits "surprisingly modestly" [snippet: search summaries of Wright et al. 2004].
- Tilman's R* rule: with one limiting resource the species that persists at the lowest resource level dominates;
  with two resources coexistence needs each species to have the lower R* on a different resource (a trade-off);
  tests in larger organisms are scarcer because it is hard to arrange a single limiting resource
  [snippet: search summary quoting Wikipedia "R* rule (ecology)"].
- Grime's CSR (competitor, stress-tolerator, ruderal) is a strategy triangle on stress and disturbance axes
  [memory]; the page 404'd.

### 5.5 Fire, succession, herbivory

- Fire appears in DGVMs as a mortality and disturbance process [read: DGVM page, above].
- Ehrlich and Raven (1964, Evolution 18:586-608): plants evolve novel chemical defences and escape most herbivores;
  related insects later evolve counter-adaptation; Janz's review (2011) says the scenario implies asynchronous
  radiations, not cospeciation, and that it met criticism (Jermy 1984, Strong 1988). A 2015 genomic study (press
  summary) found cabbage butterflies evolved glucosinolate detoxification soon after the plant defence appeared
  [snippet: search summary; press report only].
- Succession theory: not opened [memory only].

---

## 6. Coupled simulations of evolving life on changing landscapes

### 6.1 gen3sis (Hagen et al. 2021, PLOS Biology)

- **What it is.** A spatially explicit, modular engine for macroecology and macroevolution on changing landscapes,
  distributed as an R package. Full text read up to the case study.
- **Space and time.** A grid over the globe or a region. The Cenozoic landscapes have 1 degree spatial and about
  170 kyr temporal resolution; coarse runs used 4 degree cells (cell count not stated); runs start at 65 Ma. About 380
  steps (my division of 65 Myr by 170 kyr) [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8384074/fullTextXML,
  first part].
- **What is represented.** Species abundance per site, species trait values (temperature niche optima per
  population), a divergence matrix between populations of each species, and the phylogeny. Populations, not
  individuals. Four functions run in order each step: speciation, dispersal, evolution, ecology; uninhabitable sites
  are removed at the start of a step [read: same].
- **Case study.** Five hypotheses for the latitudinal diversity gradient: M1 null; M2 niche conservatism; M3
  temperature-dependent diversification; M4 uniform carrying capacity; M5 carrying capacity scaled by temperature and
  aridity. Full-factorial runs at 4 degrees: 300, 780, 1,020, 300 and 780 for M1-M5 (3,180 total per setting).
  Parameter ranges: Weibull dispersal shape 2-5, scale 550-850, drift variance of the temperature optimum
  0.001-0.010, speciation threshold 6-60. Filters required at least 20 species today, under 50,000 total, under
  10,000 coexisting in a site [read: same].
- **Result (as far as read).** The best 1-degree M5 run (selected from 12 best-matching runs) gave about 4.6 per
  cent species loss per latitudinal degree; Pearson correlations with empirical gradients: mammals 0.6, birds 0.57,
  amphibians 0.57, reptiles 0.38 [read: same]. A summary from the abstract says several patterns reproduced at once
  (gradient, current richness, range sizes, phylogenetic metrics) [snippet: search summary].
- **Stated limits.** Parameter exploration is illustrative; case study starts from a single ancestor; paleoenvironment
  reconstructions uncertain; the highlighted run is the best match after exploration [read: same]. The summary did not
  give run time.
- **Does NOT show.** The landscape and climate are inputs read from reconstructions; life does not change them.

### 6.2 Salles et al. 2023 (Nature, goSPL and Phanerozoic diversity)

- goSPL on 108 PALEOMAP elevation maps with HadCM3BL palaeo-precipitation (setup in section 2.3) gives erosion,
  drainage, sediment yield to the ocean, endorheic basin area, and physiographic diversity (P_DIV) and variety (P_VAR).
  Results: net sediment flux to the ocean against marine families (Sepkoski) r = 0.88 and against marine genera
  r = 0.61; continental sediment flux against land plant diversity r = 0.67; cumulative sediment-covered area against
  plant diversity r = 0.91 (0.96 for gymnosperms and angiosperms); multivariate fit R2 about 0.9 with equation
  0.019 + 0.27 P_VAR + 0.61 S_COV; continental fragmentation index against marine diversity r = 0.46 (families)
  and 0.54-0.58 (genera) [read: PMC10700141 full text, first part].
- Mechanism proposed: rivers supply nutrients to the ocean limiting marine carrying capacity; endorheic basins trap
  sediment and build soil cover that limits plant diversification; Pangaea-era basins trapped up to about 30 per cent
  of eroded material [read: same].
- **Disputes and limits (stated by the paper):** results are correlations between mean time series, not proven
  causation, other tectonic models could produce similar trends; fossil-record preservation bias; sensitivity tested on
  one time slice; uniform erodibility [read: same]. A search summary says I found nothing linking this paper to
  gen3sis or Badlands; it is a correlation of landscape metrics with fossil richness, not a simulation of evolving
  species [snippet: search result].
- **Does NOT show.** No species are simulated; no feedback from life to landscape.

### 6.3 Rangel et al. 2018 (Science, South America)

- Spatially explicit mechanistic simulation of South American life: adaptation, range shifts, fragmentation,
  speciation, dispersal, competition, extinction; driven by modelled climate of the past 800,000 years; only four
  parameters: dispersal distance, evolutionary rate, speciation time, competition intensity; temperature and
  precipitation reconstructed at 500-year intervals; outputs identify cradles (speciation), museums (persistence) and
  graves (extinction); no target pattern and no empirical calibration, yet emergent richness maps closely resembled
  contemporary maps for major taxa; smoothing the climate maps (removing heterogeneity) tested the role of
  topography [snippet: search summary of Science eaar5452, oro.open.ac.uk/55854, today.uconn.edu]. Abstract-level only.
- gen3sis is described as building on this line [snippet: search summary; the paper lists Rangel as an author].

### 6.4 SLiM, Avida, EcoSim, DREaD

- **SLiM** (Haller and Messer): individual-based, forward, continuous 2D space; each step includes mate choice,
  offspring dispersal, adult movement, interactions; local density is a kernel-weighted sum of neighbours with
  interaction scale sigma; mortality uses a Beverton-Holt form or fecundity a Ricker form; the neighbourhood size
  N_X = 4 pi sigma^2 K; naive density cost about T times N_X operations per step, so map approximations are needed;
  example runs about 1,500 individuals (pika), an initial release of 10,000 cane toads; time steps one year (pika),
  one day (mosquito). Stated limits: kernel and boundary choices strongly affect outcomes; plant interaction scales
  are hard to estimate; realistic mosquito populations would need more efficiency [read:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC11997375/, first part]. SLiM 4 adds multiple species with ecological
  interactions such as predation, parasitism and mutualism [snippet: search summary]. It resolves individuals and
  their genomes, so it is population genetics on a map, not macroevolution.
- **Avida:** digital organisms with their own protected memory and virtual CPU; tasks earn extra CPU time; the 2003
  Nature paper showed an equals operation evolving from simpler bitwise operations; the page gives no spatial grid and
  no environment-change experiments [read: https://en.wikipedia.org/wiki/Avida_(software)]. I could not verify the
  "Avida with environment" experiments (a 2004 Science paper on adaptive radiation from resource competition is named
  by title only on that page).
- **EcoSim and DREaD:** not opened; DREaD not found.
- **Gotelli et al. 2009 (Ecology Letters)** describe a general simulation of the origin, spread and extinction of
  species ranges on a heterogeneous grid [snippet: search summary naming it as the precursor].

---

## 7. The timescale problem

- **Asynchronous (periodic synchronous) coupling.** Pollard et al. 1990 (Annals of Glaciology) evaluated asynchronous
  schemes between ice-sheet and atmosphere models for ice-age runs, alternating short synchronous periods with long
  asynchronous ones; the logic is that hundreds of years pass with no appreciable change in atmospheric climate. A
  1995 energy-balance model used it to exploit the long time constant of ice sheets against the fast atmosphere
  [snippet: search summary of the Cambridge Annals of Glaciology pages]. In "periodic synchronous coupling" the fast
  component's output is averaged over a short period and used to force the slow component over a longer uncoupled one
  [snippet: same].
- **Time compression.** A 2024 GMD paper extends this with a time-compression method that runs the ocean model alpha
  times faster than real time; its authors warn it works for steady or slowly varying forcing and may not apply to
  variability on sub-decadal to decadal scales or fully coupled climate models with interactive ice sheets
  [snippet: search summary of gmd.copernicus.org/articles/17/8243/2024].
- **Slow processes as boundary conditions.** gen3sis reads climate and landscape as time series of maps at about
  170 kyr; Rangel et al. read climate at 500-year steps; goSPL reads elevation at about 5 Myr slices and, within each,
  runs a 2 Myr no-uplift spin-up and then uplift to quasi-steady state (sections 2.3, 6.1, 6.3).
- **Discrete events for the slowest processes.** The procedural generators fire rifting and collision events at
  chosen times [snippet: search summary of "Procedural Tectonic Planets"].
- **Quasi-equilibrium assumption.** goSPL's per-slice scheme assumes erosion reaches balance with uplift within about
  1 million years [read: PMC10700141]; the stream power law is itself an advection equation whose knickpoints take
  time to cross a landscape [read: Stream power page].
- **Pitfalls named in sources:** numerical diffusion in explicit stream-power solvers [read: Stream power page];
  stability of Landlab's implicit scheme should be checked by the user (docs caution) [snippet]; palaeo-input
  uncertainty and single-slice sensitivity tests [read: PMC10700141, PMC8384074]; time compression fails for
  variability [snippet].
- **Does NOT show.** I found no source that couples all of climate, tectonics, landscape, vegetation and an evolving
  biota in one run; sections 6.1 to 6.3 each omit one or more.

---

## Closing sections

### (a) The least set of physical processes that still gives distinct climates and changing barriers, as the sources show it

- Latitude-dependent sunlight with seasons from axial tilt [Milankovitch page; Hadley page].
- A heat balance with ice-albedo feedback (which gives the snowball threshold) [Snowball page].
- Hadley-type circulation that places a wet belt at the equator and dry belts near 25-30 degrees, shifting with the
  season [Hadley page].
- Moisture lifted over mountains and dropped on the windward side [memory only].
- Temperature and monthly rainfall fed to a classification (Koppen) to name climates [Koppen page].
- Elevation changed by uplift, stream-power erosion with E = K A^m S^n and hillslope diffusion [Stream power page;
  PMC10700141].
- Plate motion of about 1 to 16 cm per year moving continents and building mountains at collision [Plate tectonics
  page].
- Sea-level change linked to glacial cycles, opening and closing land bridges and island links [Wallace Line page;
  Milankovitch page].
- A slow CO2 thermostat from weathering [Carbonate-silicate page].
- Each is supported at the level shown above; none of the pages shows that this set suffices for plausible results.

### (b) Environment drives diversification; life changes environment: the best evidence

- Environment to life: the GABI and Panama barrier (a barrier removal with a dated interchange, though the date is
  disputed) [PMC4988774]; Wallace's Line as a barrier that persisted through 110 m of sea-level fall [Wallace Line];
  mass extinctions with volcanic and impact causes [Extinction event page]; Salles et al. correlations of sediment
  flux and soil cover with richness (r up to 0.96, correlation only) [PMC10700141]; the Rangel et al. simulation
  reproducing richness maps from climate alone [snippet]; the Vrba pulse (contested) [Turnover-pulse page]; the
  latitudinal gradient (no consensus) [LDG page].
- Life to environment: oxygenation from about 3 Ga and the Great Oxidation 2.4-2.2 Ga [PMC12329433]; methane
  regulation in the Archaean and Proterozoic O2 regulation [PMC12329433]; land plants and the Devonian CO2 fall (clock
  evidence for earlier land cover, but a dissenting view on cause) [PMC5877938]; roots and fungi increasing weathering
  [Carbonate-silicate page]; niche construction (occurrence undisputed, theoretical weight disputed) [PMC4922671].
- Gaia-type regulation: shown in models (Daisyworld, Flask, Tangled Nature) as possible; criticised as not shown for
  Earth [PMC12329436; PMC12329439].

### (c) How plants are represented, coarsest to finest, and what each allows

1. Biome class from temperature and rain (Koppen, Whittaker, Holdridge): a label per cell; no dynamics [Koppen page;
   memory].
2. Daisy-type single parameter: one number (albedo) with growth set by temperature; allows feedback to climate
   [Daisyworld page].
3. Plant functional types in a DGVM: a few fixed types with fixed parameters; allows carbon, water and fire,
   spin-up and climate response; cannot evolve new strategies [DGVM page; memory].
4. Cohorts and individual plants in a patch (LPJ-GUESS cohort/individual modes): size classes, light competition,
   succession; better where deciduous and evergreen mix [snippet].
5. Crown layers by height (PPA): analytically tractable light competition from individual allometry [snippet].
6. Individual plants with evolvable trait vectors (aDGVM2): trade-offs decide success; allows trait diversity and
   response to drought [snippet].
7. Species-level resource competition (Tilman R*): coexistence from resource-ratio trade-offs [snippet].
- Leaf economics (2,548 species) gives the empirical axis along which a trait vector can sit [snippet].

### (d) How coupled eco-evolutionary simulators handle space, time and individuals

| Simulator | Space | Time step | Unit | Landscape source | Life changes landscape? |
|---|---|---|---|---|---|
| gen3sis | global or regional grid, 1 or 4 degree | about 170 kyr, from 65 Ma | populations per cell, species with traits and divergence | input maps | no (stated inputs) |
| Rangel 2018 | South America grid | 500-year climate steps, 800 kyr | species ranges (summary) | modelled climate | no |
| Salles 2023 | icosahedral mesh, about 5 km | 5 Myr slices, 541 Ma | no species; landscape metrics vs fossil richness | goSPL run | not applicable |
| SLiM spatial | continuous 2D | day to year | individuals with genomes | user maps | no |
| Avida | no grid on the page I read | CPU cycles | digital organisms | not applicable | not applicable |
| Tangled Nature | none | per update | individuals | none | via a global parameter in variants |

All entries are from the sections above. None resolves individuals across a global landscape over millions of years.

### (e) Open disputes and what nobody has been shown to simulate

- Disputes: the date of the isthmus (2.8 Ma versus 23 Ma) [PMC4988774]; the cause of the latitudinal gradient [LDG
  page]; whether Vrba's pulses exist [Turnover-pulse page]; correlation versus cause for sediment flux and
  diversity [PMC10700141]; land plants and the Devonian CO2 fall [PMC5877938]; the cause and severity of snowball
  Earth (slushball) [Snowball page]; the 100,000-year ice-age cycle [Milankovitch page]; whether the biosphere has
  evolved homeostasis [PMC12329436 against PMC12329439]; whether niche construction needs new theory [PMC4922671];
  the status of m and n in the stream power law [Stream power page].
- Not found in the sources I could open: a simulation in which species evolve on a landscape and change that landscape
  (soil, weathering, vegetation-dependent erosion) while plates move; a coupled test of vegetation, climate and
  landscape feedbacks over deep time with evolving plant traits; a published run time for gen3sis at global scale (not
  in the part I read); JeDi, Plant-FATE and DREaD details. These are gaps in what I could open, not proof that none
  exist.
