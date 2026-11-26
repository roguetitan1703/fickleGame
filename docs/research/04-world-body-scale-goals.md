# 04. Body energy, world content, scale engineering, and measures of success

Web research, 27 Nov 2026. Four parts: (1) body and energy physiology with numbers to check a simulation against, (2) what ecological and game world models include, (3) scale and speed engineering for many thinking agents, (4) how projects without a single task state and measure success.

How claims are marked:
- **[read: URL]**: I opened that page (or a PDF from it, turned into text) and it says this.
- **[snippet: URL]**: the claim comes from search-result text quoting that page, but the page itself refused to load (403, bot wall, or a binary PDF). Treat it as weaker than [read].
- **[memory]**: what I believe but could not confirm on any page during this session.
- **[calc]**: my own arithmetic from the cited figures. The inputs are cited; the result is mine.

Pages I could not open (blocked or refused): Riek & Geiser 2013 (UNE), Ruf & Geiser 2015 full text, Sibly et al. 2013 full text, Nagy 1999 and 1994 full texts, Gilbert et al. 2010 full text, most JEB/Springer/BioOne pages, the Dwarf Fortress wiki (429 rate-limited), the HAL copies of Banzhaf et al. 2016 and Taylor et al. 2016 (bot wall; Taylor et al. was read from the Aston copy instead), Soros & Stanley 2014 PDF (connection refused).

---

## Part 1. The body and its energy

### 1.1 Metabolic scaling

- **Kleiber's law.** Basal metabolic rate (BMR) ≈ 70·M^0.75 kcal/day, or ≈ 3.4·M^0.75 W, with M in kg [read: https://en.wikipedia.org/wiki/Kleiber%27s_law]. The exponent is disputed: 2/3 fits small animals better. White, Blackburn & Seymour (2009) found that phylogenetically informed analysis of mammal BMR supports neither 2/3 nor 3/4. Brody (1932) found about 0.73 [read: same page]. White & Seymour put the BMR exponent at 0.686 and argue that large herbivores inflate it [read: https://journals.biologists.com/jeb/article/208/9/1621/9367/Field-metabolic-rates-and-body-size].
- **BMR for the size in question [calc from Kleiber]:** 5 kg ≈ 980 kJ/day; 6 kg ≈ 1,120 kJ/day (268 kcal); 10 kg ≈ 1,650 kJ/day.
- **Field metabolic rate (FMR, the measured daily spend of a free-living animal, by doubly labelled water).**
  - Nagy 1994, 61 mammal species: FMR (kJ/day) = 5.27·g^0.723, r² = 0.961. Eutherians only (44 species): 4.63·g^0.762 [snippet: https://publish.csiro.au/ZO/ZO9940043].
  - Nagy, Girard & Brown 1999 (79 mammal species): mammal slope 0.734 [snippet: https://doi.org/10.1146/ANNUREV.NUTR.19.1.247]. A code gist that implements the equation gives the coefficient as 4.82·g^0.734 kJ/day, citing "Nagy 1999, Table 2, Mammals" [read: https://gist.github.com/FlukeAndFeather/468f20ed27de03a71d0a76245cb2d4cb]. I could not check the coefficient against the paper.
  - FMR scaling exponents vary from below 0.6 to above 0.9 across 229 species of mammals, birds and reptiles. Metabolic rate can differ by a factor of 10 or more with activity [read: https://journals.biologists.com/jeb/article/208/9/1621/9367/Field-metabolic-rates-and-body-size].
- **FMR for the size in question [calc]:** with 4.82·g^0.734: 5 kg ≈ 2,500 kJ/day, 6 kg ≈ 2,860 kJ/day, 10 kg ≈ 4,160 kJ/day. Nagy's 1994 all-mammal equation gives about 2,840 kJ/day at 6 kg. The eutherian equation gives about 3,500 kJ/day at 6 kg. So FMR is about **2.5 to 3.1 times BMR** at 6 kg.
- **Cost of transport (COT).**
  - Taylor et al. 1982: minimum COT = 10.7·M^-0.32 J kg⁻¹ m⁻¹ (M in kg), across more than 90 species of mammals and birds from 7 g to 260 kg. Adding animals under 1 g gives 10.8·M^-0.32 (Full & Tu 1991). For walking specifically, Rubenson et al. 2007 give a net COT of 17.80·M^-0.471, fitted on birds and mammals from 0.29 to 1,542 kg [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC4392593].
  - Metabolic power rises linearly with speed. Net cost is total cost minus the zero-speed intercept, which is roughly the cost of standing [snippet: https://cob.silverchair.com/jeb/article-pdf/215/14/2349/1280330/2349.pdf].
  - Human walking: about 3.3 kJ kg⁻¹ km⁻¹ at the best speed of 1 to 1.5 m/s [read: https://en.wikipedia.org/wiki/Cost_of_transport].
  - **For 6 kg [calc]:** 10.7·6^-0.32 ≈ 6.0 J kg⁻¹ m⁻¹, and Rubenson's walking fit gives ≈ 7.7 J kg⁻¹ m⁻¹. Walking 1 km costs a 6 kg animal about 36 to 46 kJ, which is about 1.3 to 1.6% of its daily FMR. Moving itself is cheap. Most of the daily budget is upkeep and heat.

### 1.2 Thermoregulation

- **The classic model (Scholander et al. 1950).** Below the critical temperature, heat loss is "essentially proportional to the body-to-air gradient". The critical gradient (body temperature minus lower critical temperature) is proportional to maximal insulation × basal metabolism [read: https://archive.org/download/biostor-7665/biostor-7665.pdf, Biological Bulletin 1950, read from its PDF text]. Measured examples:
  - White (arctic) foxes of **3.8 to 5.5 kg** did not raise their metabolism anywhere between +30 °C and −30 °C. The authors put an arctic fox's critical temperature at about −40 °C, and computed that a 37% rise in heat production would hold it at −70 °C.
  - Small arctic mammals (lemming, weasel) and tropical mammals have much higher critical temperatures. Tropical mammals' metabolism climbs steeply as the air cools.
  - A sloth has thicker fur than an arctic weasel yet is very cold-sensitive, because its basal metabolism is low. Insulation alone does not set the slope.
  - Naked humans: critical temperature 27 to 29 °C [all read: same PDF].
- **Assumptions and criticism.** The model assumes constant conductance below the thermoneutral zone (TNZ), a near-constant body temperature, and a single critical temperature. A 2019 editorial (Boyles et al., Ecology and Evolution) says constant conductance has "long been discounted". Homeothermy within ±1 °C holds in under 30% of mammals with winter data. Fitted lines often overestimate body temperature by up to 10 °C. Many species show no clear breakpoint [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC6854103/fullTextXML].
- **How conductance scales.** Herreid & Kessel 1967, 24 mammal species: log C = 0.691 − 0.505·log W, with C in cal g⁻¹ h⁻¹ °C⁻¹ and W in g. Birds are not significantly different [read: https://researchconnect.buffalo.edu/en/publications/thermal-conductance-in-birds-and-mammals/]. Whole-body conductance therefore scales about as W^0.5, while BMR scales about as W^0.75. Larger animals have a wider gap between body temperature and critical temperature.
- **Per-degree cost for an average 6 kg mammal [calc from Herreid & Kessel].** C ≈ 0.061 cal g⁻¹ h⁻¹ °C⁻¹, about 36 kJ/day per °C below the critical temperature for the whole animal. That is about 3.3% of BMR per degree. Dividing BMR by this C gives a critical gradient of about 31 °C, so an average-insulated 6 kg mammal with a 38 °C body would have a critical temperature near 7 °C. Arctic foxes of the same size reach −40 °C, which shows that a 6 kg body's insulation can move its critical temperature by roughly 50 °C.
- **Allometry of the TNZ.** Phylogenetic analysis of 204 mammal species gives an exponent of 0.19 for (body temperature − lower critical temperature) and 0.17 for TNZ breadth. The phylogenetic signal is strong [snippet: https://rune.une.edu.au/web/handle/1959.11/14378]. Example TNZs: dogs 20 to 30 °C, domestic cats 30 to 38 °C, horses about 5 to 30 °C, mice a thermoneutral point of 29 to 33 °C [read: https://en.wikipedia.org/wiki/Thermoneutral_zone].
- **Seasonal change.** Snowshoe hares (about 1.5 kg) had resting metabolic rate 20% lower and thermal conductance 32% lower in winter than in autumn, at similar body mass [snippet: https://bioone.org/journals/Journal-of-Mammalogy/volume-90/issue-3/08-MAMM-A-247R.1/...]. Neither hares nor porcupines reached energy balance below their TNZ in a winter activity study [snippet: https://www.zoology.ubc.ca/~krebs/papers/225.pdf].
- **Huddling** cuts energy spend by **6 to 53%**, depending on group size, species, air temperature and how tightly the animals pack (Gilbert et al. 2010 review). It works by shrinking exposed surface, warming the local air, and sometimes lowering metabolic rate [read: https://eprints.gla.ac.uk/44896]. Loosely grouped emperor penguins cut metabolic rate by 39% compared with isolated birds, and 32% of that benefit came from wind protection [snippet: https://cob.silverchair.com/jeb/article/211/1/i/17425/HOW-HUDDLES-HELP-PENGUINS-WEATHER-WINTER].
- **Wind and wet fur.** A wind-tunnel study of Svalbard reindeer fur found that light misting did not raise heat loss, but simulated heavy rain raised it dramatically. Another study reported whole-body thermal resistance falling 56% as wind rose from 0.25 to 4 m/s, in a species not identified in the snippet [both snippet: https://doaj.org/article/b354b445ba034db8b3700d12dc36b2f4]. Wind penetrates dense fur only a little way [snippet: https://scilit.com/publications/2083fb4a030f9ee6db6378d3636df7b7]. In kangaroo coats, total insulation fell with wind speed from 1 to 10 m/s [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC10940446/fullTextXML]. I found no single wet-to-dry conductance ratio for a mammal of this size.
- **Shelter** works through the same terms: lower wind (convection), less wetting, and a warmer local air temperature. I found no single cross-species percentage [memory].

### 1.3 Fat, winter strategies, gut and water

- **Energy in fat.** Adipose tissue holds about 33.5 kJ/g, because it is roughly 85% lipid (Flatt 1995, citing Cahill 1971) [read: https://bionumbers.hms.harvard.edu/bionumber.aspx?id=110216]. Pure lipid is about 37 to 39 kJ/g [memory]. A textbook box uses about 35.6 kJ/g [snippet: https://learninglink.oup.com/...Box-10.1.pdf].
- **Autumn fattening, examples.**
  - Alpine marmots: modelled body mass 2,919 g at emergence (15 April) and 4,258 g before hibernation (15 September), about +46%. The text says +68%, which conflicts with its own table. They hibernate 6 to 7 months, arouse on average every 12 days, and cut metabolic rate by about 95% in deep torpor [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC9852207/fullTextXML].
  - Raccoons (5 to 8 kg) at the northern edge of their range (Manitoba) carried 20.5 ± 0.46% total body fat in autumn [snippet: https://bioone.org/journals/journal-of-wildlife-management/volume-72/issue-2/2005-761/...]. Northern raccoons, which stay dormant but do not hibernate, may lose more than half their weight over winter [snippet: https://core.ac.uk/download/158317834.pdf].
  - Snowshoe hares do not fatten. Their fat lasts only a few days before starvation [snippet: https://www.zoology.ubc.ca/~krebs/papers/225.pdf].
  - An animal can store fat equal to about 40 to 50% of its body mass [snippet: textbook box above].
- **How long reserves last for a 6 kg animal [calc].** A 15-day winter (a quarter of a 60-day year) at FMR (2.86 MJ/day) needs about 43 MJ, about 1.28 kg of adipose tissue, or about **21% of body mass**. At BMR only (1.12 MJ/day) it needs about 0.50 kg (8%). Measured autumn fat levels of 20% (raccoons) sit at the top of this range.
- **Torpor and hibernation.** Mean minimum torpor metabolic rate is about 35% of BMR in daily heterotherms and about 6% of BMR in hibernators (Ruf & Geiser 2015) [snippet: https://www.une.edu.au/.../RufGeiser_DailyTorpor-and-Hibernation_BiolRev2015.pdf]. Geiser gives hibernators an average of about 5% of BMR and daily heterotherms 5 to 30% [snippet: https://www.une.edu.au/.../annurevphysiol04.pdf]. Torpor metabolic rate in hibernators is almost independent of body mass [snippet: same]. Arousals from torpor take most of a hibernator's winter energy [memory]. In black-capped chickadees, nightly torpor saves about 30% of the fat built the previous day [read: https://en.wikipedia.org/wiki/Torpor].
- **Other strategies** (food caching, reduced activity, migration): I did not find cross-species percentages I could open. Qualitatively, caching moves food from a time of plenty to a time of want without paying the cost of carrying fat. Reduced activity removes the movement and foraging share of FMR, leaving the BMR plus heat share [memory].
- **Gut capacity and throughput.** Gut contents scale about isometrically (M^1.0) from mice to elephants (Van Soest 1996). Intake scales near M^0.75, so retention time should scale near M^0.25 (Demment & Van Soest 1985). Illius & Gordon (1992): mean retention time (h) = 9.4·M^0.255 in hindgut fermenters and 15.3·M^0.251 in ruminants. Müller et al. (2013, 77 species) found the gut-capacity exponent below 1.0 and questioned the chain [snippet: https://www.pubmed.gov/17643330/ and https://ro.uow.edu.au/smhpapers/1742].
- **Digestion efficiency by food type.** Herbivores assimilate about 15 to 80% of what they eat, depending on the plant part. Seed and young-shoot eaters are at the high end [snippet: https://www.britannica.com/topic/assimilation-efficiency]. In birds, efficiency runs from under 20% (some herbivores) to nearly 100% (nectar feeders) [snippet: https://www.internationalornithology.org/PROCEEDINGS_Durban/Symposium/S37/S37.4.htm]. Meat-eaters assimilate about 80 to 90% [memory].
- **Daily food for a 6 kg herbivore [calc, partly from memory].** Plant dry matter holds about 18.5 kJ/g gross [memory]. At 50% digestibility, 2.86 MJ/day needs about 310 g dry matter per day, about 5% of body mass.
- **Water.** For arid-zone species, water influx (ml/day) = 0.777·g^0.693 (Nagy & Bradshaw 2000) [snippet: https://complete.bioone.org/journals/journal-of-mammalogy/volume-81/issue-4/...]. For 6 kg that is about 330 ml/day [calc]. Calder & Braun's 1983 drinking-water equation for mammals, 0.099·M^0.90 L/day, gives about 0.5 L/day at 6 kg [memory: equation; calc: value]. Much of a herbivore's water can come from its food [memory].

### 1.4 Energy-budget models

- **Dynamic Energy Budget (DEB) theory, Kooijman.** State variables are reserve, structure, maturity and, in adults, a reproduction buffer. A fixed fraction κ of mobilised reserve goes to somatic maintenance plus growth, and 1−κ goes to maturity maintenance plus maturation or reproduction. Maintenance comes before everything else. Under constant food and temperature the model reduces to von Bertalanffy growth. The Add-my-Pet collection holds DEB parameters for over 1,000 species. Critics say its variables are abstract and cannot be measured directly. DEBkiss is a simpler version [read: https://en.wikipedia.org/wiki/Dynamic_energy_budget_theory].
- **Simpler budgets for individual-based models (Sibly et al. 2013, Methods in Ecology and Evolution 4:151).** Modelled animals forage as needed to meet maintenance, growth and reproduction. Ingestion and allocation rates depend on body mass and temperature. Parameters that cannot be measured are borrowed from allometric equations or found by pattern-oriented modelling or artificial evolution [snippet: https://www.usgs.gov/publications/representing-acquisition-and-use-energy-individuals-agent-based-models-animal].
- **Madingley's version (below, Part 2).** Organisms are lumped into cohorts with a continuous body mass. Metabolism, eating, reproduction above a threshold, and death by starvation, senescence or predation are the whole budget [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC3995663/fullTextXML].

### 1.5 Optimal foraging, and how well animals match it

- **Marginal value theorem (Charnov 1976).** Leave a patch when its intake rate falls to the habitat-wide average. Stay longer when patches are farther apart. Support is good in kind but often poor in amount. Cassini et al. (1990): hairy armadillos and guinea pigs drained patches further than predicted. Dung flies: predicted copulation time about 40 min, observed 36 min. Great tits foraged about 30% better than random (Naef-Daenzer 1999). Suggested reasons for misfit: payoffs are hard to measure, animals spend time sampling uncertain places, and predation and mating compete with foraging [read: https://en.wikipedia.org/wiki/Marginal_value_theorem].
- **Diet breadth.** Always take the most profitable prey (energy ÷ handling time). Take a poorer prey only if its profitability beats the rate available by searching for the better one. Whether to include a prey depends on the abundance of better prey, not its own. Oystercatchers were predicted to prefer 50 to 55 mm mussels but took 30 to 45 mm; the fit improved when prey density was added. Starling load sizes closely matched the net-rate model [read: https://en.wikipedia.org/wiki/Optimal_foraging_theory].
- **Giving-up density (Brown 1988).** The food left in a patch when a forager quits measures the forager's costs: metabolism, predation risk and missed chances elsewhere [memory].
- **When learning pays (Stephens 1991).** Learning is favoured when the environment changes between generations but stays regular within a lifetime. Where some change exists, more within-lifetime persistence favours learning, and between-generation persistence has no effect [snippet: https://scilit.com/publications/7d28cead326d5918284edc783fad0111].

### What the sources say is essential (Part 1)

- Upkeep scales near M^0.75. Daily spend in the wild is 2.5 to 3 times basal. Movement is a small share for a 6 kg walker, about 40 kJ per km against about 2,900 kJ per day.
- Heat loss below the critical temperature is roughly linear in (body temperature − air temperature). Its slope is set by insulation, and the critical temperature by insulation × basal rate. Insulation can move a 6 kg animal's critical temperature from near +7 °C to −40 °C.
- Huddling (6 to 53%), torpor (to 5 to 35% of BMR) and seasonal drops in conductance are the measured ways to cut the winter bill.
- Fat stores near 20% of body mass are real for medium mammals that winter without hibernating. Some species store almost nothing and rely on food all winter.
- Digestibility differs about fivefold between foods, and gut capacity caps intake per day.
- Animals follow the logic of foraging theory in kind but not in exact amounts. Learning pays only where the world is regular within a lifetime.

---

## Part 2. The world

### 2.1 Sugarscape

Agents on a grid (51×51 in the original) look for the nearest sugar, move to it and metabolise. Depending on the scenario they reproduce, die, trade, inherit, pollute or spread disease. Exact replication of the book's results "can be problematic" [read: https://en.wikipedia.org/wiki/Sugarscape]. Agent vision and metabolism traits, regrowth of sugar at a fixed rate per step up to each cell's capacity, two sugar mountains, and seasonal regrowth that alternates between hemispheres are from the book *Growing Artificial Societies* [memory].

### 2.2 The Madingley general ecosystem model (Harfoot et al. 2014, PLoS Biology)

- **Content.** Organisms are described by traits, not species. Categorical traits: feeding mode, mobility, reproduction, thermoregulation, realm. Body mass is continuous. Plants are stocks: on land, one deciduous and one evergreen leaf stock per cell, driven by remotely sensed net primary productivity (NPP) split over months in observed seasonal shares. Animals are cohorts of identical individuals in a cell. Processes: herbivory, predation, omnivory, metabolism, reproduction above a threshold, death (senescence, starvation, background, being eaten) and dispersal. Cohort actions run in random order each step [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC3995663/fullTextXML].
- **Scale.** 1° cells for focal sites and 2° globally, 65°N to 65°S. About 1,000 cohorts per cell at start (112 for each of nine land groups), with merging of the closest cohorts above a threshold (500 to 10,000 tested). Long runs used a monthly step; a daily step was "only feasible over shorter time periods and for single grid cells due to the computational demand". Runs settled in under 100 years and were run to 1,000 [read: same].
- **What matched data.** Land herbivore to plant biomass ratio 0.98% against an empirical median of 0.93%. Growth rates and age at maturity were close (growth a little fast). A weak positive trend of reproduction with body mass. Savanna agreed best. All four trophic groups persisted in all runs [read: same].
- **What did not match.** Large herbivore biomass was 4 to 6 times a Ugandan field estimate. Mortality was too high, especially for large animals. Reproduction rates were too variable. Forest, desert and tundra heterotroph to plant ratios were often far too high. Omnivores outnumbered herbivores. The authors suggest herbivores may be "eating too efficiently". Their next steps include detritus, refuges and sub-cell habitat structure, and "intelligent behaviour" [read: same].

### 2.3 Individual-based modelling practice: ODD and pattern-oriented modelling

- **ODD protocol (second update, Grimm et al. 2020, JASSS 23(2):7).** Seven elements: purpose and patterns; entities, state variables and scales; process overview and scheduling; design concepts (11, including emergence, adaptation, objectives, learning, prediction, sensing, collectives); initialisation; input data; submodels. Element 1 now lists the patterns used to judge whether the model is realistic enough, including patterns the model failed to reproduce. "A full model description is a conditio sine qua non" for using agent-based models as science. Versions of software and libraries should be recorded [read: https://www.jasss.org/23/2/7.html].
- **Pattern-oriented modelling (Grimm et al. 2005, Science 310:987).** A single pattern rarely constrains a model's structure. Use several patterns at different scales and levels at once to filter structures and parameters. Model complexity has a middle "Medawar zone" where the most is learned [read: https://en.wikipedia.org/wiki/Pattern-oriented_modeling; snippet: https://pubs.usgs.gov/publication/70161783].

### 2.4 Predator-prey stability in simulations

- **Paradox of enrichment (Rosenzweig 1971).** With logistic prey and a saturating (type II) predator response, raising prey carrying capacity past a threshold turns the equilibrium into a limit cycle (a Hopf bifurcation). Cycles can end in crashes. Listed stabilisers: inedible or invulnerable prey (refuges in space or time), unpalatable prey at high density, ratio-dependent predation, spatial heterogeneity, inducible defences, density-dependent predator death, and prey toxicity. Evidence comes mostly from small laboratory systems [read: https://en.wikipedia.org/wiki/Paradox_of_enrichment].
- **Gause, Huffaker, Luckinbill.** Gause's *Didinium* ate all its *Paramecium* and then died out. Hiding places let systems last many cycles [read: https://bio.libretexts.org/.../12.08%3A_Effects_of_Space]. In Huffaker's 1958 mite and orange universes, every arrangement except the last gave one peak and a crash. Universe I (120 oranges with barriers of petroleum jelly, posts that helped prey disperse, and a fan) gave three full oscillations. Prey dispersed more easily than predators, so local extinctions did not end the whole system [read: https://en.wikipedia.org/wiki/Huffaker%27s_mite_experiment]. Luckinbill: larger vessels and food-limited prey let predator and prey coexist. Methyl cellulose, which slows contact, prolonged coexistence [snippet: https://www.nies.go.jp/chiiki1/protoz/refere/id999/913.htm].

### 2.5 Plant growth and seasonal productivity simple enough for a game

- **Measured rates.** A native temperate grassland (Argentina) grew 4 kg dry matter/ha/day in autumn and 30 kg/ha/day at the spring peak, about 0.4 to 3 g/m²/day [snippet: https://www.frontiersin.org/articles/10.3389/fpls.2022.899800/full]. Konza tallgrass prairie: aboveground NPP 394 g/m²/yr (10-year mean). Osage, Oklahoma: 346 g/m²/yr [snippet: https://daac.ornl.gov/NPP/guides/NPP_KNZ.html].
- **For a 96 m square (9,216 m²) [calc].** 3.7 kg dry matter/day in autumn, 27.6 kg/day at the spring peak, and about 3.6 t/yr at Konza's rate. Against about 0.31 kg/day for one 6 kg herbivore (1.3 above), the square at peak grows 90 animals' daily need. In autumn it grows 12. This assumes all of it is edible and reachable.
- **Climate-driven NPP.** The Miami model (Lieth 1975) estimates annual NPP from mean temperature and precipitation and takes the lower of the two [snippet: https://www.pik-potsdam.de/avec/peyresq2005/posters/david_zaks.pdf]. Its usual form is NPP_T = 3000/(1+e^(1.315−0.119T)) and NPP_P = 3000(1−e^(−0.000664P)) g/m²/yr [memory].
- Madingley's approach (observed NPP split into monthly shares, with leaf death and an evergreen/deciduous split) is the simplest scheme used by a published global model [read: Madingley above].

### 2.6 What makes resources patchy and predictable enough for learning

- Huffaker's result: spatial patchiness plus limited, uneven dispersal is what kept a predator-prey system going [read: Huffaker page above].
- Stephens 1991: learning is worth having when change happens across generations but regularity holds within a lifetime [snippet: above].
- Neural MMO: food on forest tiles is limited and regrows slowly, while water is unlimited at the shore. Agents explored more of the map as the number of concurrent agents grew. With more separate populations, groups spread out and foraged in different areas (niche formation) [read: https://openai.com/index/neural-mmo/].
- JaxLife: terrain cells have energy, gain rates and action costs. A moving Perlin-noise "weather" base map shifts each step, and cells drift back toward it. Larger populations showed sharper energy peaks and troughs from exhausting the main food [read: https://arxiv.org/html/2409.00853].

### 2.7 Deep world simulations in games

- **Dwarf Fortress.** World generation builds elevation, rainfall, mineral distribution, drainage and temperature. Biomes follow from these, rivers are traced from eroded mountains, and 50 to 100 years of history are simulated before play. Each creature's limbs are modelled with bone, fat, nerve, muscle and skin. Water is a cellular "falling sand" scheme with up to seven levels per tile. Computer load depends on the number of units and path complexity (A* pathfinding) [read: https://en.wikipedia.org/wiki/Dwarf_Fortress]. Temperature is a 16-bit integer scale ("Urist", water freezes at 10,000). Melting and freezing points coincide. An item changes temperature by the temperature difference divided by its specific heat [snippet: https://dwarffortresswiki.org/Temperature]. The creator says optimisation has to be watched "all the time". He uses flags, event timers and dirty buffers. He moved items from inheritance to components. For wind he used a discrete simulation rather than a partial differential equation: "faster just to use discrete simulation and miss a little bit" [read: https://stackoverflow.blog/2021/09/21/podcast-377-you-dont-need-a-math-phd-to-play-dwarf-fortress-just-to-code-it/]. Late-game slowdown ("FPS death") and an option to switch temperature off are well known to players [memory].
- **Ecosystem (Slug Disco).** Creatures grow from synthetic DNA that encodes skeleton, nervous system and combat stats, and swim in a physically simulated ocean by applying torque at joints. Random starting brains and bodies become capable swimmers in about ten generations. The store page names no energy or metabolism system [read: https://store.steampowered.com/app/1133120/Ecosystem/].
- **Equilinox (ThinMatrix).** Every species has needs. Happier animals live longer and breed more. Biomes do not spread on their own. The developer said it "was designed to be more of a game than a simulation" [snippet: https://steamcommunity.com/app/853550/discussions/0/1744480967009603065/?ctp=4].
- **Eco (Strange Loop Games).** Thousands of simulated plants and animals. An ecosystem layer sets temperature, soil moisture and climate change from atmospheric CO2. Overharvesting and pollution can make species extinct [snippet: https://strangeloopgames.com/user-generated-societies; read: https://en.wikipedia.org/wiki/Eco_(2018_video_game)]. I found no public account of how populations are stored or updated.

### What the sources say is essential (Part 2)

- Trait-based organisms with continuous body mass, a full energy loop (eat, metabolise, reproduce above a threshold, die of several causes), seasonal plant production as the base, and dispersal (Madingley).
- Space, refuges, patchiness and uneven dispersal are what keep predator and prey alive together. Well-mixed, enriched systems cycle and crash.
- Judge a model against several patterns at once, and report the ones it misses (POM, ODD element 1).
- Games cut corners in the same places: integer or discrete physics, coarse cellular fluids, and a world that is either player-driven (Equilinox) or very expensive late in a run (Dwarf Fortress).

---

## Part 3. Scale and speed engineering

### 3.1 Published throughput

- **Agents.jl comparison** (time ratios relative to Agents.jl 6.2.10 = 1.0; lower is faster) [read: https://github.com/JuliaDynamics/ABMFrameworksComparison]:

| Model | Ark.jl 0.5.1 | MASON 22.0 | NetLogo 6.4.0 | Mesa 3.2.0 |
|---|---|---|---|---|
| Wolf-sheep, small | 0.36 | 5.29 | 9.94 | 9.38 |
| Wolf-sheep, large | 0.17 | 7.8 | 4.81 | 3.28 |
| Flocking, small | 0.74 | 1.42 | 15.37 | 159.29 |
| Flocking, large | 0.36 | 0.61 | 19.14 | 59.5 |
| Schelling, large | 0.99 | 1.51 | 14.33 | 26.66 |

  Ark.jl is an entity-component framework, and it is the fastest on the wolf-sheep model by 3 to 6 times. Python Mesa is 3 to 160 times slower than Agents.jl.
- **FLAME GPU 2** (circles benchmark, 1,000,000 agents, 200 steps) [read: https://rse.shef.ac.uk/blog/2023-08-18-benchmarking-flamegpu2-on-h100-a100-and-v100-gpus]:
  - Brute force, where every agent reads every message: 1,457 s on a V100 (about 7.3 s per step).
  - Spatially partitioned messages: 0.94 s on a V100 (about 4.7 ms per step), and 0.43 s on an H100 with run-time compilation (about 2.1 ms per step).
  - Each agent read on average 204.5 messages instead of 1,000,000. Runtime scales close to linearly with population when density and radius are fixed. Newer GPUs gave up to 1.75×.
  - NVIDIA's blog claims hundreds of millions of agents [snippet: https://developer.nvidia.com/blog/?p=60478].
- **Neural MMO.** Up to 128 concurrent agents per server across 100 servers in the 2019 experiments. Policies can be trained on a single desktop CPU [read: https://openai.com/index/neural-mmo/]. Version 2.0 is a full rewrite, about 3 times faster, with 128 agents as the standard setting and a task system for many objectives [read: https://arxiv.org/abs/2311.03736].
- **JaxLife.** 128 agents and 32 programmable robots, with a scaling study at 32 to 256 agents. One A100 GPU, 2^16 steps per main run. Steps per second are not reported. Agents use an LSTM with attention over nearby entities. Selection comes only from limited energy, reproduction is asexual with weight noise, and an extinct population is reseeded at random. The authors' limits: all agents have identical bodies, results vary with initial conditions, and low-level physics is omitted on purpose [read: https://arxiv.org/html/2409.00853].
- **Craftax** (a JAX rewrite of Crafter): up to 250 times faster than the Python original. One billion environment steps of PPO in under an hour on one GPU [read: https://arxiv.org/abs/2402.16801].
- **ALIEN** (Christian Heinemann): a CUDA particle engine in which cells with small neural networks form creatures. Energy circulates between cells, free particles and an optional external pool. It claims "Millions of particles in real time" but gives no benchmark. It supports save, autosave and "flashbacks", a shared browser of worlds and genomes, and a headless command-line runner [read: https://github.com/chrxh/alien].
- **Lenia.** A continuous cellular automaton: a large fixed kernel convolution plus a growth function, which is like one convolution layer. More than 400 "species" have been catalogued [read: https://en.wikipedia.org/wiki/Lenia]. It is cheap per cell on a GPU but has no agents or energy as such [memory].
- **Repast4Py / Repast HPC.** MPI-distributed: each process holds some agents, plus "ghost" copies of agents on other processes [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC9912342]. I could not open the scaling figures.

### 3.2 What limits them

- **Neighbour queries.** Brute-force interaction is quadratic. Spatial partitioning (a uniform grid or spatial hash with a fixed radius) turns it nearly linear. That is the 1,457 s to 0.94 s gap above [read: FLAME GPU blog].
- **Memory bandwidth**, not arithmetic, limits the brute-force GPU kernel [read: same].
- **Time step versus cost.** Madingley could afford a daily step only for single cells and short runs [read: Madingley].
- **Pathfinding and unit count** dominate Dwarf Fortress's load [read: Dwarf Fortress Wikipedia page].
- **Per-agent neural networks.** JaxLife and Neural MMO run in the hundreds of agents, not millions. Each agent's network evaluation is the cost [read: both pages; the inference is mine].

### 3.3 Techniques

- **Time-stepping versus events.** Turn-based handling of many actors was "gonna take a zillion years" in a Dwarf Fortress side project. The creator relies on event timers and dirty flags so work is done only when something changed [read: Stack Overflow podcast page]. MASON offers a discrete-event extension (MASON DES) beside its stepped scheduler [read: https://people.cs.gmu.edu/~eclab/projects/mason/].
- **Level of detail for agents.** Simulation LOD lowers the fidelity of unseen or unimportant agents. Wißner, Kistler & André tested it on a crowd of 250 in a model of Augsburg's centre, cutting pathfinding, animation, movement and crowd steps. Osborne & Dickinson (2010) proposed grouped hierarchical LOD and warned of problems when the simple model is visibly inconsistent with the full one. Brom, Šerý & Poch (2007) noted that, unlike graphics LOD, simulation LOD was "almost unstudied" [snippet: https://opus.bibliothek.uni-augsburg.de/opus4/frontdoor/deliver/index/docId/46028/file/46028.pdf and https://core.ac.uk/download/55114.pdf].
- **Entity-component and data-oriented layouts.** Entities are IDs, components are data, systems act on all entities with given components. Contiguous component storage (structure of arrays, archetype tables as in Unity DOTS) gives cache efficiency and easy parallelism. Bugs can hide in values passed between systems [read: https://en.wikipedia.org/wiki/Entity_component_system]. Ark.jl's lead above is an instance of this.
- **Deterministic replay and lockstep.** Lockstep sends only inputs. It needs the same start state, the same inputs, the same time step and bit-exact results, checked by a checksum of the state each frame. Bandwidth does not depend on the number of objects [read: https://gafferongames.com/post/deterministic_lockstep/]. Floating point is deterministic only with the same executable, compiler and architecture, fixed FPU modes, no automatic fused multiply-add, and wrapped or avoided transcendental functions (Battlezone 2 found AMD and Intel differed on these). Input replays "cannot be played back on machines with different CPU architectures" (Hargreaves). Reproducibility is "largely incompatible with parallelism" (Maclaren) [read: https://gafferongames.com/post/floating_point_determinism/]. Integer or fixed-point state avoids these issues by construction [memory; consistent with Dwarf Fortress's integer temperatures above].

### 3.4 Saved worlds and saved agents

- ALIEN saves full simulations, autosaves, rewinds, and shares worlds and genomes separately [read: ALIEN README].
- Gymnasium's functional environment API passes state and a random-number generator explicitly (`initial(rng)`, `transition(state, action, rng)`), giving direct access to environment state. Versioned environment IDs are its main guarantee of reproducibility [read: https://arxiv.org/html/2407.17032v4].
- Hidden randomness breaks reproducibility. An unseeded UUID made a multi-agent RLlib run irreproducible. Multiple workers, GPUs and asynchronous training also break it [snippet: https://discuss.ray.io/t/unable-to-make-training-results-reproducible-with-debugging-seed-paramter-of-the-algorithm-config-in-multi-agent-environments/22923].
- ODD asks for software, library and operating-system versions to be recorded [read: JASSS ODD].
- MASON was built for checkpointing a running model to disk and for results that duplicate across platforms [memory; the project page I opened does not say so].

### What the sources say is essential (Part 3)

- Spatial partitioning for every neighbour query. It is the largest single speedup measured.
- Data laid out by component, not by object. Ark.jl and Agents.jl beat object-based Mesa and NetLogo by 1 to 2 orders of magnitude.
- Compute only on change: event timers and dirty flags. Lower the fidelity of agents nobody is watching, but keep their outcomes consistent.
- Exact replay needs bit-identical arithmetic, explicit seeded randomness, a fixed step and recorded versions. Floats across machines are fragile.
- Neural agents cost per agent per step. Published learning worlds sit at 10² to 10³ agents.
- Saved state should include the random-number generator state and be separable into world and agents.

---

## Part 4. Goals and measures

### 4.1 Open-ended evolution: definitions and kinds

- **Taylor et al. 2016 (Artificial Life 22(3):408, OEE workshop in York).** Main conclusion: "pluralism about OEE", meaning there is more than one kind. Keep observable hallmarks separate from the mechanisms proposed to cause them [read: https://publications.aston.ac.uk/id/document/88319, Aston copy turned into text; also https://tim-taylor.com/paper-details/taylor2016openended.html]. The York hallmarks:
  1. Ongoing adaptive novelty: (a) new adaptations, (b) new kinds of entities, (c) major transitions, (d) evolution of evolvability.
  2. Ongoing growth of complexity: (a) of the most complex entities (not the mean), (b) of interactions, for example food webs.
- **"Ongoing" versus "perpetual" (same paper).** Unboundedness cannot be shown in finite time. Claims should be stated as "a metric rising without bound up to time T", or as "rising further as limits such as population size or memory are raised" (Ackley's indefinite scalability). Boundedness can be tested by fitting bounded and unbounded functions and checking which fits better [read: same].
- **Banzhaf et al. 2016.** Three kinds of novelty: novelty within a model (variation), novelty that changes the model (innovation), and novelty that changes the meta-model (emergence). Banzhaf's position is that unbounded novelty, not unbounded complexity, is enough [read: Taylor et al. 2016 text, summarising Banzhaf's talk; snippet: https://www-users.york.ac.uk/~ss44/bib/ss/nonstd/tbs16.htm].
- **Packard et al. 2019 (Artificial Life 25(2):93, overview).** The "Tokyo categories" are ongoing generation of: (1) interesting new kinds of entities and interactions, (2) evolution of evolvability, (3) major transitions, (4) semantic evolution. They call "interesting" vague and subjective. Conclusion: "our work is not done". Biological open-endedness "remains out of reach of today's ALife models" [read: https://arxiv.org/pdf/1909.04430, turned into text].
- **Soros & Stanley 2014, Chromaria.** Four necessary conditions:
  1. A nontrivial minimal criterion must be met before reproducing, and the seed must meet it.
  2. Evolution must create new chances to meet the criterion.
  3. Individuals decide how and where they interact with the world.
  4. Potential size and complexity of individuals are in principle unbounded.

  Chromaria stagnated when any condition was removed. Stanley later relaxed the third condition [read: https://www.oreilly.com/radar/open-endedness-the-last-grand-challenge-youve-never-heard-of/; snippet: https://stars.library.ucf.edu/scopus2010/9117].
- **Stanley, Lehman & Soros 2017.** Open-endedness is ongoing production of novelty and complexity over very long periods. Past systems (Tierra, Avida, Polyworld, Geb, novelty search, quality-diversity) "eventually run out of interesting outcomes". They find new solutions to old challenges but do not create new challenges. "Observing something interesting happening" is "not the same as an explosion of complexity on the scale of nature" [read: O'Reilly page above].

### 4.2 Measures

- **Bedau & Packard evolutionary activity.** Each component (genotype or family) accumulates "activity" while it persists. Activity is checked against a neutral "shadow" run to remove persistence by chance. Cumulative activity measures accumulated adaptive success. The fossil record of taxonomic families classes as unbounded. The Tierra-like Evita was bounded where the fossil data were unbounded. Geb (Channon) was the first artificial life system classed as unbounded, and Pichler's ecosystem was the second. In Geb it "becomes increasingly difficult (over evolutionary time) to visually observe the behaviors that evolve" [read: Taylor et al. 2016 text]. Ackley's objection: component-based statistics need the components chosen in advance, so they cannot detect major transitions [read: same]. Packard et al. note that one workaround is a large possibility space seeded small, which shows open dynamics only "until the limits of the space are exhausted" [read: Packard 2019 text].
- **MODES toolbox (Dolson et al. 2019).** Change potential, novelty potential, complexity potential and ecological potential, with a C++ implementation [read: Packard 2019 text].
- **Complexity measures (Standish).** In a size-neutral Tierra run, organisms grew from 80 to 526 instructions without any rise in measured complexity. A cheap proxy counts sites where every mutation changes the phenotype: about 3 CPU hours, against about 8 CPU years for a fuller measure [read: https://ar5iv.labs.arxiv.org/html/nlin/0210027].
- **Channon's milestones.** More systems classed as open-ended by activity statistics. Complex behaviours that arise from evolution, not from a few mutations of a hand-built ancestor. Long sequences of evolved behaviours, "not been conclusively observed" so far [read: Taylor et al. 2016 text].

### 4.3 Behavioural benchmarks from animal cognition

**Animal-AI Testbed.** 900 tasks in 10 levels of 30 tasks × 3 variants:
1. Food retrieval
2. Preferences
3. Static obstacles
4. Avoidance
5. Spatial reasoning and support
6. Generalisation
7. Internal modelling
8. Object permanence and working memory
9. Numerosity and advanced preferences
10. Causal reasoning, including tool-like use of movable blocks

Results [read: https://arxiv.org/html/2312.11414]:
- Children aged 6 to 10 (n = 59) beat the best 2019 competition agents.
- Dreamer-v3 would have placed 25th of 64 and PPO 61st.
- Levels 8 to 10 were hard for every agent, children included.
- The tests are hidden variants drawn from comparative-cognition paradigms, so agents cannot be trained on the test distribution [read: https://arxiv.org/abs/1909.07483].

### 4.4 Ecological measures of a healthy simulated ecosystem

- **Persistence of all trophic groups across replicate runs**, and a plant-to-herbivore biomass ratio near observed values (Madingley: 0.98% against 0.93%) [read: Madingley].
- **Trophic pyramids and body mass–abundance relations** as emergent checks: Madingley shows relative biomass by trophic level and body mass–abundance distributions [read: Madingley]. Damuth's rule (population density ∝ M^-0.75 in mammals) is the usual reference [memory; the Wikipedia page returned 404].
- **Predator-prey persistence over several cycles** without a crash, Huffaker's criterion [read: Huffaker page].
- **Growth rates, age at maturity, mortality and reproduction against allometric data**, as Madingley tested. Mortality and reproduction variance were where it failed [read: Madingley].

### 4.5 Pattern-oriented validation

Use several patterns at once, at different scales (individual, population, landscape). List them in the model description. Report failures as well as successes, because one pattern rarely limits structure or parameters [read: JASSS ODD; https://en.wikipedia.org/wiki/Pattern-oriented_modeling]. Madingley is a worked case: about ten individual-to-global patterns compared against data, with misses stated [read: Madingley].

### 4.6 Stated reasons long-running worlds stall or collapse

- **Exhausted, fixed possibility space.** Tierra and Avida "produced a rich diversity of organisms initially, yet ultimately peter out". They adapt to a simple environment and use up its possibilities [read: Standish]. Each Tierra run reached stasis with only neutral variation [read: Taylor et al. 2016 text]. Fixed instruction sets and static or repetitive conditions give a "finite evolutionary horizon". Closed systems pass the artificial-life test only with noise filtering. Exogenous perturbation is held essential for indefinite scalability (Ackley & Small) [read: https://arxiv.org/html/2506.04236v1].
- **No new challenges created.** Solutions do not open new problems [read: O'Reilly].
- **Complexity engineered in, not grown.** Avida's rise in complexity came from nine reward functions provided by the authors [snippet: same arXiv search, citing critiques].
- **Missing conditions.** Chromaria stalled when any of the four conditions was removed [read: O'Reilly].
- **Finite size limits major transitions.** Each transition makes larger, slower, rarer individuals. A finite system eventually runs out [read: Taylor et al. 2016 text].
- **Ecological collapse.** Enriched, well-mixed predator-prey systems cycle to extinction without refuges or patchiness [read: paradox of enrichment; Huffaker].
- **Observer limits.** Evolved behaviour becomes hard to see by eye over time (Geb) [read: Taylor et al. 2016 text].

### What the sources say is essential (Part 4)

- State which kind of open-endedness is claimed (York or Tokyo categories), and keep hallmarks apart from mechanisms.
- State claims as bounded or unbounded up to a time or a resource limit, tested by fitting curves. "Forever" cannot be shown.
- Use a neutral shadow baseline so persistence by chance is not counted as adaptation.
- Pair system-level measures (activity, diversity, MODES potentials) with behavioural probes (Animal-AI-style hidden tests) and ecological checks (persistence, trophic ratios, body-size patterns).
- The usual causes of stalling: a fixed, small possibility space; no new challenges arising from what evolves; no outside input; and no spatial refuges.
