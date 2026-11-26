# 12. How a body budgets energy, water and heat over a whole life

Web research, 27 Nov 2026. The question: which established theory could we build on for body rules that hold from a beetle-sized body to a large mammal, instead of inventing our own? File 04 already covers Kleiber's law, field metabolic rate, the cost of walking, Herreid and Kessel's conductance, the main huddling and torpor figures, and a short note on DEB. `RESEARCH.md` section 2 compares our pen with those figures. This file does not repeat them. It adds the models themselves, precise enough to build, and new figures.

How claims are marked:
- **[read: URL]**: I opened the page or PDF (PDFs were turned into text locally) and it says this.
- **[snippet: URL]**: the claim comes from search-result text quoting that page, but I did not get the page itself. Weaker than [read].
- **[memory]**: what I believe but could not confirm on any page in this session.
- **[calc]**: my own arithmetic from cited inputs.
- "File 04" means `docs/research/04-world-body-scale-goals.md`, where the claim is already sourced.

Pages I could not open are listed at the end.

---

## 1. Whole-life energy budget models

### 1.1 Standard DEB (Kooijman)

**State variables.** One reserve E, one structure V (a volume), maturity E_H (energy invested in becoming complex, which is never stored as tissue) and, in adults, a reproduction buffer E_R [read: https://en.wikipedia.org/wiki/Dynamic_energy_budget_theory].

**Rules in words** [read: same page; read: DEB-IBM model description, https://deb2019.sciencesconf.org/data/Martin_et_al_2014_appendix_B.pdf]:
- Feeding and assimilation scale with surface area (V^(2/3)). Food intake follows a Holling type II curve, f = X/(K+X), where X is food density and K the half-saturation density.
- Everything assimilated goes into the reserve first. The reserve is drawn down (mobilised) at a rate set by the reserve density e = E/V and the size. This makes the animal partly independent of what it ate in the last hour. Martin et al. call it "metabolic memory".
- **The kappa rule.** A fixed fraction κ of the mobilised flux goes to the soma (somatic maintenance first, then growth). The remaining 1−κ goes to maturity maintenance first, then to maturation (juveniles) or the reproduction buffer (adults).
- Somatic maintenance scales with structural volume. Heating costs in endotherms scale with surface area (a separate term {p_T}). Maturity maintenance is proportional to maturity.
- Birth (start of feeding) and puberty happen when maturity crosses fixed thresholds, E_Hb and E_Hp.
- Under constant food and temperature the model reduces to von Bertalanffy growth.

**Equations in the scaled form used by DEB-IBM** [read: Martin et al. appendix B above]. L is structural length, U_E the scaled reserve, U_H scaled maturity, U_R the scaled reproduction buffer:
- dU_E/dt = S_A − S_C, with assimilation S_A = f·L² (zero for embryos).
- Mobilisation S_C = L² · (g·e/(g+e)) · (1 + L·k_M/v), with e = v·U_E/L³.
- dU_H/dt = (1−κ)·S_C − k_J·U_H, before puberty.
- dU_R/dt = (1−κ)·S_C − k_J·U_H^p, after puberty.
- dL/dt = (1/3)·(v/(g·L²)·S_C − k_M·L).
- Here g is the energy investment ratio (cost of new structure relative to κ times the maximum reserve density), k_M the somatic maintenance rate coefficient, v the energy conductance and k_J the maturity maintenance rate coefficient.

**Primary parameters (Add-my-Pet list)** [read: https://www.bio.vu.nl/thb/deb/deblab/add_my_pet/pars.html]:
- {F_m}: searching rate. κ_X: digestion efficiency. {p_Am}: surface-specific maximum assimilation. v: energy conductance. κ. [p_M]: volume-specific somatic maintenance. [E_G]: cost of structure. k_J. κ_R: reproduction efficiency. E_Hb and E_Hp. h_a: Weibull ageing acceleration. s_G: Gompertz stress coefficient. T_A: Arrhenius temperature.
- **Body-size rule:** across related species, {p_Am} is proportional to the zoom factor z (maximum length relative to a reference), and E_Hb and E_Hp are proportional to z³. The other parameters stay put.
- **What that implies [calc from the rule]:** ultimate length is L_m = κ{p_Am}/[p_M], so it is proportional to z. Maximum reserve density [E_m] = {p_Am}/v is also proportional to z. A larger body therefore carries proportionally more reserve per unit of structure, which is DEB's version of "big animals can fast longer".

**A real entry near our animal's size: the red fox (*Vulpes vulpes*), model "stx"** [read: https://www.bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Vulpes_vulpes/Vulpes_vulpes_par.html]. All values are at a reference of 20 °C:
- T_A = 8,000 K.
- {p_Am} = 5,897 J d⁻¹ cm⁻²; {F_m} = 6.5 l d⁻¹ cm⁻²; κ_X = 0.8; v = 0.0694 cm d⁻¹.
- κ = 0.974; κ_R = 0.95; [p_M] = 678 J d⁻¹ cm⁻³; {p_T} = 0; k_J = 0.002 d⁻¹; [E_G] = 7,832 J cm⁻³.
- E_Hb = 4,095 J; E_Hx (weaning) = 205,800 J; E_Hp = 4.44 × 10⁶ J.
- h_a = 2.55 × 10⁻¹² d⁻²; s_G = 0.01; shape coefficient δ_M = 0.112.

**The data it was fitted to** [read: https://www.bio.vu.nl/thb/deb/deblab/add_my_pet/entries_web/Vulpes_vulpes/Vulpes_vulpes_res.html]:
- Gestation 52 d; weaning 48 d after birth; puberty 304 d; life span 7,774 d (21 years).
- Birth weight 100 g; weaning weight 1,397 g; ultimate weight 7,500 g (predicted 8,070 g).
- Maximum reproduction 0.0137 young per day, about 5 a year.

**Working the fox entry through [calc]:**
- Ultimate structure: L = 0.974 × 5,897/678 = 8.47 cm, so V = 607 cm³.
- Somatic maintenance at 20 °C: 678 × 607 = 412 kJ/d.
- At a body temperature of 38 °C, the Arrhenius factor is exp(8,000/293.15 − 8,000/311.15) = 4.85. Maintenance is then about 2.0 MJ/d. I assume Add-my-Pet runs mammals at body temperature [memory].
- Maximum reserve: [E_m] = 5,897/0.0694 = 84,950 J cm⁻³, so the full reserve is about 51.5 MJ.
- Converting with the entry's own chemistry (550 kJ per C-mol, about 23.9 g dry per C-mol, dry density 0.3 g cm⁻³), the reserve weighs about 7.4 kg wet against 0.6 kg of structure.
- **The fox is about 92% "reserve" by weight.** That is the criticism of DEB in one number. The reserve is not fat. It is everything metabolically active that is not structure.
- A crude starvation time, reserve divided by maintenance, is about 26 days.

**Criticisms.** Heavy notation, many parameters, and abstract state variables and parameters that cannot be measured directly [read: Wikipedia page above]. Martin et al. 2013 say "most of the parameter values cannot be measured directly"; they are found by fitting the whole model to growth and reproduction data [read: https://ccl.northwestern.edu/papers/2013/martin2013.pdf].

### 1.2 DEB in individual-based models: DEB-IBM (Martin, Zimmer, Grimm and Jager 2012) and its test

**DEB-IBM** is a generic NetLogo implementation of the scaled standard model. It has four DEB state variables, two ageing variables (damage-inducing compounds q and damage h), and Euler steps. At each step, individuals forage, assimilate and mobilise, then discrete events may happen: reproduction or death [read: Martin 2013 and appendix B above; snippet: https://catalog.comses.net/publications/70357].

**What it needed beyond standard DEB** [read: Martin 2013]:
- **Starvation.** Standard DEB's own starvation rule (redirect the 1−κ flux to maintenance) gave starvation times "far too short (<1 day at 20 °C)" for *Daphnia*, so it was ruled out.
- They used **shrinking** instead. When the soma cannot pay maintenance, structure is burned. An individual that falls below **40% of its maximum mass so far** dies with probability **0.35 per day**. While shrinking, it keeps the feeding ability of its past maximum length.
- Individual differences come from a lognormal "scatter multiplier" on {p_Am}, with SD 0.05. All mortality is drawn at random [read: appendix B].
- The scaled model has 8 parameters, plus 2 for ageing and 2 for feeding.

**How well it did.** Against laboratory *Daphnia magna* populations, it predicted population growth rate, size distribution and peak density in every setting without recalibration. It "failed to capture the decline phase", when food per animal was low. Extra assumptions about food-dependent mortality of juveniles were needed [read: Martin 2013].

**Lesson the authors draw:** DEB handles the growth phase well. Starvation and recovery, which DEB leaves open, decide the population outcome [read: same].

### 1.3 DEBkiss (Jager)

DEBkiss drops the reserve. Assimilated energy goes straight to an assimilate buffer, then κ goes to structure and maintenance and 1−κ to a reproduction buffer. Reproduction switches on above a length at puberty [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4718611/table/pone.0140277.t001]. Software built on it uses parameters such as length at puberty L_p, maximum length L_m, κ, and K_RV (reproduction buffer per unit structure, kg/kg) [snippet: https://rdrr.io/cran/cvasi/man/DEBtox.html]. Its point is that every state variable can be weighed. I could not open the defining paper.

### 1.4 Simple energy budgets for agent-based models (Sibly et al. 2013)

The review that ten agent-based modellers wrote together recommends a budget built on measurable terms rather than DEB's reserve [snippet: https://www.usgs.gov/publications/representing-acquisition-and-use-energy-individuals-agent-based-models-animal; snippet: search summary of the same paper]:
- Animals forage as needed to meet maintenance, growth and reproduction.
- **Priority order:** maintenance first, then growth and reproduction, then storage. Under a shortfall, stores are drawn down. Below a critical reserve, all energy goes to maintenance.
- Ingestion and allocation rates depend on body mass and temperature, by allometric equations. Parameters that cannot be measured are borrowed from related species, taken from allometry, or found by pattern-oriented fitting.

I could not open the full text (403), so I cannot give its exact equations.

**A recent use: "Pattern-Informed Energetics"** (Gallagher, Radchuk, Dammhahn and Jeltsch, preprint):
- It keeps a mechanistic budget of this kind and fits the midpoints and steepness of condition-dependent allocation curves against many field patterns at once.
- It was applied to six mammal species and a spatial bank-vole model. Sixteen patterns pinned all four midpoints but only two of the four steepnesses.
- Allocation midpoints scaled strongly with body mass [snippet: https://ecoevorxiv.org/repository/view/8720/].

### 1.5 Metabolic theory and the ontogenetic growth model

**West, Brown and Enquist 2001** [read: https://e.math.cornell.edu/people/belk/modeling/OntogeneticGrowth.pdf]:
- Metabolic power B = B₀·m^(3/4) is split between maintaining existing cells and making new ones. This gives dm/dt = a·m^(3/4)·[1 − (m/M)^(1/4)], with a = B₀m_c/E_c, M the asymptotic mass, and M = (a/b)⁴.
- Solution: (m/M)^(1/4) = 1 − [1 − (m₀/M)^(1/4)]·exp(−a·t/(4M^(1/4))).
- The fastest growth comes at m = (3/4)⁴·M ≈ 0.32·M, where dm/dt = (27/256)·a·M^(3/4).
- Fitted a (g^(1/4) per day): cow 0.28, pig 0.31, rabbit 0.36, guinea pig 0.21, rat 0.23, shrew 0.83. Theory predicts a ≈ 0.25 for mammals.
- Tissue energy content is about 7 × 10⁶ J/kg (7 kJ/g). Growth takes about 10% of metabolic energy before maturity, and under 1% over a cow's 20-year life.
- **Its weak point for us:** it has no store, no feeding, no temperature and no reproduction beyond a 10% allowance.

**Hou et al. 2008** extends it so that assimilation = maintenance + E_m·dm/dt, adding storage. The theoretical biosynthesis cost is about 2,400 J/g [snippet: https://scholarsmine.mst.edu/biosci_facwork/183].

**Criticisms of metabolic theory.** The 3/4 exponent is disputed; file 04 gives 0.686 to 0.73 for basal rate. Wikipedia reports DEB-side claims of "consistency issues" with West, Brown and Enquist and calls the two "complementary to an extent" [read: DEB Wikipedia page, which carries a conflict-of-interest notice].

### 1.6 What agent-based modellers found workable

- **DEB:** the generic DEB-IBM worked for a laboratory crustacean once starvation was rebuilt by hand [read: Martin 2013].
- **Measured-term budgets:** the multi-author review steered modellers toward Sibly-style budgets because their terms can be measured or borrowed from allometry [snippet: USGS above].
- **Bears:** Molnár and colleagues built a DEB-derived model for polar bears that splits the body into **structure and storage** (fat and protein that can be used up), estimated from length and mass. It predicted 3 to 6% starvation among adult males over a 120-day fast and 28 to 48% over 180 days [snippet: https://www.math.ualberta.ca/~mlewis/Publications%202010/Molnar-Derocher-Thiemann-Lewis.pdf]. It is valid only for adult males in the ice-free season [snippet: same search].
- **Global scale:** Madingley uses allometric metabolism with cohorts (file 04).

The pattern across these: reserves that can be weighed, allometric defaults, and fitting to several patterns.

---

## 2. Heat

### 2.1 The Scholander–Irving model

**In the thermoneutral zone** (between the lower and upper critical temperatures, T_lc and T_uc), metabolic rate is basal and heat loss is adjusted by posture, fur erection and blood flow.

**Below T_lc**, heat production must equal heat loss: MR = C·(T_b − T_a), where C is the minimal whole-body conductance. Hence **T_lc = T_b − BMR/C** (file 04, Scholander et al. 1950).

**Above T_uc**, evaporative cooling costs water.

### 2.2 How conductance scales with size

- **Herreid and Kessel 1967:** whole-body C ∝ W^0.5 (file 04).
- **Aschoff 1981** gives separate lines for the active and resting halves of the day [read: https://archive.org/download/biostor-182920/biostor-182920.pdf, German companion paper in Z. Säugetierkunde; regression from Abb. 9]. With C in ml O₂ g⁻¹ h⁻¹ °C⁻¹ and G in g:
  - Active phase: C/G = 1.539·G^−0.517.
  - Resting phase: C/G = 1.022·G^−0.519.
  - Active-phase conductance is about 52% higher at every weight.
- **Bradley and Deavers 1980** (Comp. Biochem. Physiol. 65A:465) re-examined the same relation. I recall their result as about C = 1.0·W^−0.5 ml O₂ g⁻¹ h⁻¹ °C⁻¹ [memory]. I could not open it.
- **Riek and Geiser 2013:** across 204 species, (T_b − T_lc) scales with mass^0.19 and the zone's breadth with mass^0.17 (file 04).

**In energy units [calc, 1 ml O₂ ≈ 20.1 J]:** Aschoff's resting line gives a whole-body C of about **0.493·G^0.481 kJ d⁻¹ °C⁻¹**. With Kleiber BMR = 293·M^0.75 kJ/d (M in kg) and T_b = 38 °C:

| Body mass | BMR (kJ/d) | C, resting (kJ d⁻¹ °C⁻¹) | T_lc (°C) |
|---|---|---|---|
| 10 g | 9.3 | 1.5 | about 32 |
| 6 kg | 1,123 | 32.4 | about 3 |
| 100 kg | 9,262 | 125 | about −36 |

Mice really do have T_lc near 30 °C (file 04). Naked humans (27 to 29 °C) show that the average line fails for a body without fur.

### 2.3 Insulation and coat change

- Hart 1956 compared nine arctic and temperate mammals. Seasonal change in fur insulation was **12 to 52% of the winter value**, largest in big, thick-furred animals. Small mammals (mouse, lemming, red squirrel) changed little [snippet: https://openpolar.no/Record/crcansciencepubl:10.1139%2Fz56-007].
- Snowshoe hares lowered conductance 32% from autumn to winter (file 04).
- Fur depth raises insulation, but a sloth shows that insulation is not the whole story: T_lc depends on BMR × insulation (file 04).

### 2.4 Huddling, nests and shelter

These act by lowering the effective C (less exposed surface, no wind, dry fur) or by raising the local air temperature.
- Huddling saves 6 to 53% (file 04).
- Brandt's voles in groups of four had resting metabolic rate 35.7 to 37.2% below separated animals in cold and cool air [snippet: search summary; source among https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2018.00563/pdf and https://pmc.ncbi.nlm.nih.gov/articles/PMC5968109, not confirmed which].
- In house mice, oxygen use per animal falls with the number in the huddle. Savings grow with colder air and bigger groups, mainly through a smaller surface-to-volume ratio [snippet: same search].
- Wind: whole-body resistance fell 56% from 0.25 to 4 m/s in one study (file 04).

### 2.5 The detailed end: Porter's biophysical models (NicheMapR)

- **The ellipsoid model.** The animal is an ellipsoid with heat made evenly in the flesh and an outer fur layer. Given air temperature, wind, target core temperature, shape and size, fur depth and conductivity, and flesh conductivity, it returns the metabolic heat needed. When the predicted rate falls below basal, it gives a rough water-loss estimate. It holds only without sun, with surroundings at air temperature (Porter and Kearney 2009) [read: https://mrke.github.io/models/Endotherm-Models].
- **The full endotherm model (endoR).** It solves at the same time for metabolic rate, water loss, fur-surface and skin temperatures. Inputs include dorsal and ventral fur depth, hair diameter, length and density, and fur reflectivity. Outputs include heat generation (W), evaporation (g/h) and fur temperatures [snippet: https://rdrr.io/github/mrke/NicheMapR/man/endoR.html].
- **Heat balance:** generation minus respiratory and skin evaporation equals heat through the fur, which equals radiation plus convection plus conduction, minus solar gain [read: https://mrke.github.io/NicheMapR/inst/doc/endotherm-model-equations.html].
- **Order of responses.** It works through thermoregulatory responses in turn: posture, then fur, then flesh conductivity, then core temperature, then panting and sweating [memory; the tutorial page that lists them was truncated].
- **Use.** It is a steady-state solver per hour of weather [memory].

### 2.6 Worked example: 6 kg mammal, T_b 38 °C, BMR 1,123 kJ/d [calc throughout]

| Case | C (kJ d⁻¹ °C⁻¹) | T_lc (°C) | Extra heat cost at 2 °C (kJ/d) | Extra at 18 °C |
|---|---|---|---|---|
| Average coat, Aschoff resting line | 32.4 | 3.4 | 45 | 0 |
| Average coat, Herreid and Kessel (file 04) | 36.6 | 7.4 | 198 | 0 |
| Winter coat (C −32%, as in hares), Aschoff | 22.0 | −13 | 0 | 0 |
| Winter coat in a 4 m/s wind (resistance −56%) | 50 | 15.5 | 675 | 0 |
| Average coat in wind | 73.6 | 22.7 | 1,520 | 346 |
| Active phase, average coat (Aschoff) | 49.6 | 15.4 | 666 | 0 |

**Where this differs from `RESEARCH.md` section 2:**
- That file puts cold's onset at about 7 °C and the cost at 36 kJ/d per degree. That is the Herreid and Kessel row and is right for that line.
- Aschoff's resting line gives 3 °C and 32 kJ per degree. Both lines rest on laboratory data. I cannot say which dataset is larger.
- **Our pen's slope is about right; its threshold is not.** The pen's roughly 500 kJ/d at 2 °C equals 32 kJ per degree × (18 − 2) °C. A threshold of 18 °C behaves like a 6 kg animal in the open in wind, or one active by night, not one resting in shelter.
- Exposure (wind, wet, active versus resting) moves the cost more than the air temperature does.
- At 18 °C every case except the wind-exposed one costs nothing.

---

## 3. Winter strategies

### 3.1 Fat capacity and fasting endurance against size

- **Lindstedt and Boyce 1985:** fasting endurance is energy reserve divided by its rate of use. Stored fat becomes a larger fraction of body mass as size rises; Bullard 1968 found fat ∝ fat-free mass to an exponent above 1. Hence endurance favours large bodies in seasonal climates [snippet: https://www.journals.uchicago.edu/doi/10.1086/284385; snippet: search summaries of the same paper].
- **The exponents as I remember them:** fat ∝ M^1.19 (Calder 1984) and endurance ∝ M^0.44 [memory]. Millar and Hickling 1990 extended the argument to the evolution of mammal body size [snippet: Ergon et al. 2004, cited in search results].
- **Calder's equation, fat mass ≈ 0.075·M^1.19 kg (M in kg)** [memory: equation], gives [calc]:

| Body mass | Average fat | Days of BMR it covers |
|---|---|---|
| 10 g | 0.3 g, 3% of body mass | about 1 |
| 6 kg | 0.63 kg, 10.5% | about 19 |
| 100 kg | 18 kg, 18% | about 65 |

- **Seasonal fatteners go well beyond average:**
  - Edible dormice fatten about 35%; captive chipmunks gain about 45% in autumn; mountain pygmy-possums nearly double their mass [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC7251182/fullTextXML].
  - Northern raccoons carry about 20% fat (file 04).
  - An upper limit of 40 to 50% of body mass is cited (file 04).
- **Small bodies can go the other way.** Siberian hamsters in short days lose about 30% of body and fat mass, cutting their absolute need [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2981982]. Ergon et al. 2004 model winter body size as a trade-off between the cost of keeping warm and the risk of foraging [snippet: https://pure.qub.ac.uk/en/publications/optimal-body-size-and-energy-expenditure-during-winter-why-are-vo/].

### 3.2 Food hoarding

- Pilfering is often 2 to 30% of caches per day. Pilfering is often reciprocal, so it can be tolerated [snippet: https://econpapers.repec.org/RePEc:oup:beheco:v:14:y:2003:i:5:p:656-667].
- **Larder hoards** (one defended store) suit animals that can defend them. **Scatter hoards** rely on concealment and low cache density [snippet: same search].
- Clark's nutcrackers found their caches on about two of three attempts, before rodents found them [read: https://web.stanford.edu/group/stanfordbirds/text/essays/Finding_Hidden_Caches.html].
- **Red squirrels:** they cut 12,000 to 16,000 cones in a normal year, and a hoard can exceed 20,000 cones and stay edible for years. A captive trial needed about 194 old cones a day per squirrel [snippet: https://core.ac.uk/download/286607541.pdf; snippet: https://wgfd.wyo.gov/wyoming-wildlife/wyoming-wildlife-magazine/cache-reward]. A normal year's hoard is therefore about 60 to 80 days of food [calc].
- I could not open Vander Wall's 1990 book.

### 3.3 Torpor and hibernation

- **How low metabolism goes:** to about 5% of BMR in hibernators and about 30% in daily heterotherms. Torpor generally cuts metabolic rate by 50 to 95% [read: PMC7251182 above]. Ruf and Geiser 2015 give about 35% and 6% (file 04).
- **Bout length:** daily torpor bouts last 6 to 7 h in a 30 g animal; hibernation bouts last over 120 h. Minimum body temperature is about 17 °C in daily torpor (30 g) and about 4 °C in hibernation [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC8764563/fullTextXML].
- **Whole-season energy:** ground squirrels spent only 13 to 17% of their annual energy in the hibernation season. A pygmy-possum's captive season used about 4% of predicted field metabolic rate [read: PMC7251182].
- **Arousals** (with the warm spells between them) take at least 70% of winter energy, citing Wang 1979 [snippet: https://www.frontiersin.org/journals/physiology/articles/10.3389/fphys.2022.901270/pdf].
- **Bears** cut metabolism to about 25% of resting [read: PMC8764563].
- **At 6 kg [calc]:** hibernation at 5 to 6% of BMR is about 60 kJ/d. Hibernators of this size exist (marmots, file 04).

### 3.4 Migration cost by mode

- Schmidt-Nielsen 1972: for a given body mass, flying is a far cheaper way to reach a distant point than running, and swimming is cheaper still. A swimming duck pays about what a mammal of its size pays to run. Humans swim at 5 to 10 times their running cost [read: https://www.gwern.net/doc/psychology/animal/bird/1972-schmidtnielsen.pdf].
- Eels of about 240 g swam at 0.33 to 0.42 cal g⁻¹ km⁻¹ [read: same], which is 1.4 to 1.7 J kg⁻¹ m⁻¹ [calc]. Running at 240 g by Taylor's line (file 04) costs about 17 J kg⁻¹ m⁻¹ [calc]. **Fish-style swimming is about ten times cheaper than running at that size.**
- For our 6 kg walker, 100 km costs about 3.6 to 4.6 MJ, 1.3 to 1.6 days of field metabolic rate [calc from file 04].

### 3.5 Photoperiod as the inborn trigger

- Longer nightly melatonin under short days induces the winter state in Siberian hamsters: body and fat mass fall about 30%, testes regress, heat production rises, and the coat turns whiter and denser. Dim light at night blocks the response [snippet: PMC2981982 and related search results].
- In most photoperiodic mammals, the pineal gland's melatonin is necessary for most seasonal responses [snippet: same].
- Breaking winter refractoriness in spring took about six weeks after the equinox in one study [snippet: same].
- **The model this implies:** day length (and its direction of change) drives inner set-points for fat, coat and breeding, rather than the current temperature or food.

### 3.6 State-dependent models of winter fattening

- **Brodin 2007's review** of models for small wintering birds lists six predictions [read: https://lup.lub.lu.se/search/publication/656431]:
  1. Mortality is lowest at the fat level where the marginal risk of starvation equals the marginal risk of predation.
  2. Starvation risk can fall as food needs rise.
  3. Starvation mortality can rise with fat.
  4. Food stores can raise fitness even if never eaten.
  5. Temporary and permanent change move reserves in opposite directions.
  6. Hoarding can evolve under conditions that look like group selection.
- **The method:** dynamic programming over the state "reserve × time of day". It gives a target reserve that rises with uncertain food and falls with predation risk (Lima 1986; McNamara and Houston 1990) [memory].
- **What the store trades against:** heavier animals may escape predators less well [snippet: https://link.springer.com/article/10.1007/s00442-017-3923-3], and a heavier body costs more to carry [calc: walking cost is proportional to mass].

### 3.7 Worked example: a 6 kg animal's winter store [calc]

- **A sheltered, winter-coated animal at 2 °C:** BMR 1,123 kJ/d, heat 0 to 45, walking 3 km about 120. Add a feeding and posture allowance and the total is about 1.4 MJ/d.
- **A 15-day fast at that rate** needs 21 MJ, which is 630 g of adipose tissue at 33.5 kJ/g (file 04), about 10.5% of body mass. That matches Calder's average fat at 6 kg.
- **At full field metabolic rate** the same fast needs 43 MJ (file 04 and `RESEARCH.md`).
- **The difference** is whether winter spending drops. Real wintering mammals cut activity, and hares and porcupines still ran negative below their thermoneutral zone (file 04).
- **Our cap of 24,000 kJ** is 716 g of adipose tissue (12% of body mass). It covers about 17 days at 1.4 MJ/d but only 8 days at field rate.

---

## 4. Water

### 4.1 Turnover against size

- Arid marsupials: influx (ml/d) = 0.777·g^0.693 (file 04). Drinking water by Calder and Braun is 0.099·M^0.90 L/d (file 04, memory).
- Nagy and Peterson's 1988 monograph is the standard source, but I could not open it or any page quoting its mammal equation.

### 4.2 Sources of water

- **Food water:** typical diet water contents are green plants 67%, carnivore diet 70%, omnivore 68%, insects 66%, fruit 73%, dry seeds 10% (from Nagy and Peterson 1988) [read: https://escholarship.org/content/qt18s7d943/qt18s7d943_noSplash_3b9985c27b9bd3a7d530b74cb36bfd46.pdf].
- **Metabolic water:** oxidising 1 g of fat yields about 1.07 to 1.10 g of water; carbohydrate about 0.55 to 0.60 g; protein about 0.41 g. In mammals, the water from protein roughly equals the water needed to excrete its urea [snippet: https://en.wikipedia.org/wiki/Metabolic_water]. Per kJ, that is about 0.03 g [calc: fat 1.07/39, carbohydrate 0.56/17].

### 4.3 Losses

- Evaporation rises above the upper critical temperature, and respiratory loss rises with metabolic rate. NicheMapR computes these from first principles (section 2.5).
- Urine and faeces losses scale with intake [memory].

### 4.4 Days without water

- The usual lethal limit is a loss of water equal to about 10 to 20% of body mass; camels survive 25 to 30% [memory].
- I found no cross-species table of days survivable, and no source I could open.

### 4.5 Worked example for 6 kg [calc]

**Summer (18 °C), herbivore spending 2,860 kJ/d:**
- Food at 11.5 kJ/g dry matter (Nagy's figure for a fermenting herbivore, section 5) is 249 g dry matter, or 754 g fresh green plants. That carries about 505 ml of water.
- Metabolic water adds about 86 ml.
- Against Calder and Braun's 0.5 L/d drinking prediction, this animal needs to drink little or nothing on green food.

**Winter on dry seeds or dead grass:**
- Food water falls to about 30 ml, and the animal must drink about 0.4 to 0.5 L/d.
- Without water and losing about 0.4 L/d net, a 10 to 15% deficit (0.6 to 0.9 L) arrives in roughly 2 days. Death would follow in 2 to 4 days. This rests on the memory figure above.

---

## 5. Gut and feeding

### 5.1 Capacity and passage time

- **Clauss et al. 2007:** dry matter intake ∝ BM^0.76 across species, gut capacity ∝ BM^1.06, and mean retention time ∝ BM^0.14, far below the expected 0.25 [snippet: https://www.pubmed.gov/17643330/].
- **Müller et al. 2013 (77 species):** shallow retention-time scaling is common, and gut contents scale below 1.0 [snippet: https://ro.uow.edu.au/smhpapers/1742].
- Illius and Gordon's retention-time lines are in file 04.

**For 6 kg [calc]:**
- Retention is 14.8 h in a hindgut fermenter and 24 h in a ruminant (file 04's equations).
- Gut fill follows from intake × retention time: 249 g/d × 14.8/24 = 154 g dry matter in the gut, about 2.6% of body mass.

### 5.2 Food needed and food quality

- **Nagy 2001 (79 mammal species):** dry matter intake = 0.323·g^0.744 g/d, with an average error of 41% per species. Eutherians eat about 9% more than the all-mammal line; herbivores and mesic rodents eat more, carnivores and desert mammals less [read: Nagy 2001 above].
- **Metabolisable energy per gram of dry matter** [read: same]:

| Diet | kJ/g dry matter |
|---|---|
| Mammal insectivore | 18.7 |
| Mammal carnivore | 16.8 |
| Fish | 18.7 |
| Granivore | 16.9 |
| Nectar | 16.0 |
| Omnivore | 14.0 |
| Fermenting herbivore | 11.5 |
| Non-fermenting herbivore | 10.0 |
| Fruit | 6.6 |

- **For 6 kg [calc]:** the all-mammal line gives 209 g dry matter a day. A herbivore spending 2,860 kJ/d needs 249 g; a carnivore needs 170 g.
- **This differs from file 04's 310 g,** which assumed 18.5 kJ/g gross energy at 50% digestibility (9.25 kJ/g). Nagy's factors are measured diet values, so they are better sourced.

### 5.3 Maximum intake: sustained metabolic scope

- **Peterson, Nagy and Diamond 1990:** sustained scope (sustained rate ÷ resting rate) is always below 7 and mostly 1.5 to 5 [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC53679].
- **Hammond and Diamond 1997** asked why sustained budgets stop near seven times resting rate [snippet: https://scilit.net/publications/b60125ad8ad114b8b91352f3c5f5c1f0].
- **Thurber et al. 2019, on humans** [read: https://www.ebi.ac.uk/europepmc/webservices/rest/PMC6551185/fullTextXML]:
  - Scope falls logarithmically with event duration (r² = 0.98).
  - Tour de France riders held 3 to 5 × BMR. Long events approach an alimentary limit of about 2.5 × BMR.
  - Pregnancy and lactation peak near 2.2 × BMR.
  - In heat, losing heat may become the limit instead.
- **For 6 kg [calc]:** a sustained ceiling of 2.5 to 5 × BMR is 2.8 to 5.6 MJ/d; a short-term ceiling of 7 × is 7.9 MJ/d.

### 5.4 Handling time and functional response

- **Holling type II:** intake = a·X/(1 + a·h·X), where a is the search (encounter) rate, h the handling time per item and X the food density. DEB uses the same shape, f = X/(K+X) (section 1.1).
- **For herbivores:** Spalinger and Hobbs 1992 made handling time depend on bite size. Gross et al. 1993, across 12 herbivore species spanning four orders of magnitude of body mass, found that chewing (processing), not cropping, sets the upper limit of short-term intake [snippet: search results citing both].
- I did not find measured handling times for small mammals that I could open.

---

## 6. Growth, reproduction cost and ageing

### 6.1 Growth for 6 kg (West's equation) [calc]

- With M = 6,000 g and a = 0.25, the fastest growth is 0.105 × 0.25 × 6,000^0.75 = 18 g/d. With the rabbit's a = 0.36 it is 26 g/d.
- From a 100 g birth weight to 90% of adult mass takes about 450 days at a = 0.25.
- The fox reaches 1.4 kg at weaning (48 days), about 27 g/d, and puberty at 304 days. That matches a ≈ 0.36 better than the theoretical 0.25.

### 6.2 Cost of reproduction

- **Lactation** is the most costly part of female mammalian reproduction (Gittleman and Thompson 1988) [snippet: https://repository.si.edu/items/fe80d13a-34a8-4252-bdb4-7ce68ef215f4/full]. I recall their figures as pregnancy adding about 25% to intake and lactation 66 to 188% [memory].
- In small mammals, energy intake during lactation is typically two to four times that of non-breeding animals [snippet: search results around https://pmc.ncbi.nlm.nih.gov/articles/PMC2606756]. In one example, food intake in pregnancy rose from 5.5 g to about 8 g [snippet: Speakman 2008, same URL].
- **Fox-like litter of five at 6 kg [calc]:**
  - The pups gain about 6.5 kg in total by weaning. At 7 kJ/g of tissue (West) that is 45 MJ over 48 days, about 0.95 MJ/d of tissue alone.
  - Add five pups' upkeep: at about 0.75 kg each, BMR is about 236 kJ/d apiece, so at least 1.2 MJ/d together.
  - The mother's total is about 5 to 7 MJ/d, roughly 2 to 2.5 times her own field rate. That is at or above the sustained ceilings in 5.3, which is why litter size and lactation are limited.

### 6.3 Maturity and lifespan scaling

- **Maximum lifespan** of non-flying eutherians is about 10.67·M^0.189 years (Austad and Fisher) [snippet: search summary, source given as https://pmc.ncbi.nlm.nih.gov/articles/PMC6287922]. Other fits give exponents of 0.13 to 0.2 [snippet: same search].
- **For 6 kg [calc]:** about 15 years. The captive fox record is 21 years (above).
- **Age at maturity** scales roughly with M^0.25 [memory]. West's equation gives it as a function of a and M (6.1).

### 6.4 Senescence in individual-based models

- **DEB:** Weibull ageing, with damage-inducing compounds produced in proportion to mobilisation, the hazard rising with accumulated damage, and the Gompertz coefficient s_G shaping the curve [read: Add-my-Pet parameters; read: DEB-IBM appendix B].
- **Madingley:** senescence mortality is separate from starvation (file 04).
- **Other models:** a Gompertz hazard, h(t) = h₀·e^(γt), is the common phenomenological choice [memory].

---

## 7. How individual-based models assemble this for mammals in seasonal worlds

| Model | Body state | Step | What went wrong or was learned |
|---|---|---|---|
| DEB-IBM (*Daphnia*; generic NetLogo) | Reserve, structure, maturity, reproduction buffer, two ageing variables | Euler; daily-scale | DEB's own starvation rule was useless; added shrinking and death below 40% of maximum mass; missed the decline phase [read: Martin 2013] |
| Polar bear energy budget (Molnár et al.) | Structure plus storage (fat, protein) from length and mass | Days | Valid only for adult males fasting; starvation rises steeply (sigmoid) as the fast lengthens [snippet: Molnár 2010 URL above] |
| Pattern-Informed Energetics (bank vole and five other mammals) | Measured-term budget with condition-dependent allocation curves | Not stated in what I read | Only some allocation parameters could be pinned even with 16 patterns [snippet: ecoevorxiv URL above] |
| DEPONS (harbour porpoise) | One energy level, 0 to 20, abstract; survival chance falls as it drops | 30 min [memory] | Version 4.0 added "more detailed energetics" so populations respond to temperature [snippet: https://dce.au.dk/fileadmin/dce.au.dk/Udgivelser/Videnskabelige_rapporter_700-800/SR705.pdf] |
| Madingley (all animals) | Cohort body mass, reproductive mass | Monthly; daily too costly | Mortality too high, large herbivores too abundant (file 04) |
| Mule deer winter energy balance (Hobbs 1989) | Fat and protein reserves against snow and forage | Daily [memory] | Not opened; later work says lipid reserves must be modelled for any ungulate energetics [snippet: https://bioone.org/journals/journal-of-mammalogy/volume-101/issue-5/gyaa091/] |

**Patterns across them:**
- Body state is updated on a coarser step than behaviour. Day-scale steps for fat and structure are normal; DEPONS uses 30 minutes for movement.
- The failures sit where bodies run out: starvation, recovery and mortality.
- The simplest "energy level" models were later given more physiology so they could respond to temperature.

---

## 8. Summary

### (a) The smallest complete body model that holds from 10 g to 100 kg

All of the following is assembled from the sources above. Constants are the cited ones.

**State variables (per animal):**
1. Structure S: lean mass in g. It grows, and shrinks when burned.
2. Fat F: kJ, or g at 33.5 kJ/g adipose (39 kJ/g pure lipid).
3. Gut contents G: g dry matter, each part tagged with its metabolisable energy per gram.
4. Body water W: g.
5. Core temperature T_b: °C, normally 36 to 39; lower in torpor.
6. Coat insulation I: a multiplier on conductance, changing slowly.
7. Maturity H: kJ invested, or age with a threshold.
8. Reproduction load: buffer R in kJ, plus the state of pregnancy or lactation.
9. Damage D, which drives the ageing hazard.
10. An inner day-length clock, read from the world.

**Equations (M = S + adipose, in kg unless noted):**
- **Basal rate:** BMR = 293·M^0.75 kJ/d (Kleiber; exponent 0.69 to 0.75, file 04), scaled by T_b in torpor down to about 5% (hibernation) or 30% (daily torpor).
- **Conductance:** C = 0.493·g^0.481 × I × k_wind × k_wet × k_huddle kJ d⁻¹ °C⁻¹ (Aschoff resting line; × 1.5 when active).
- **Heat:** metabolic rate = max(BMR + activity, C·(T_b − T_local)), where T_local is raised by a nest or shelter.
- **Movement:** walking costs 10.7·M^−0.32 J kg⁻¹ m⁻¹ × M × distance (file 04).
- **Intake:** intake per step ≤ min(what the gut can hold, the processing rate). Gut capacity is about 0.02 to 0.03·M in dry matter by intake × retention time; retention time is about 9 to 15·M^0.14 to 0.25 h. Assimilated energy = metabolisable energy per gram × throughput. A sustained ceiling of 2.5 to 5 × BMR applies, with up to 7 × for short periods.
- **Fat:** dF/dt = assimilated − spent; no store above f_max·M (about 0.4 to 0.5).
- **Starvation:** when F = 0, burn S (lean tissue is about 5 to 7 kJ/g [memory]). Death when S falls below a fraction of its maximum (0.4 in DEB-IBM's *Daphnia*; unknown for mammals).
- **Water:** dW/dt = drink + food water + 0.03 g/kJ × metabolic rate − evaporation (rising with metabolic rate and above T_uc) − urine and faeces. Death at a loss of about 10 to 20% of M.
- **Growth:** dS/dt ≤ a·S^0.75·[1 − (S/S_max)^0.25] with a about 0.2 to 0.4 g^(1/4)/d, paid at about 7 kJ/g of tissue plus the synthesis cost.
- **Maturity and breeding:** maturity at a threshold of H (or S). Pregnancy and lactation add to demand, with lactation driving intake to 2 to 4 × the non-breeding level, capped by the scope ceiling.
- **Ageing:** hazard rising with D or with age (Gompertz or Weibull), calibrated so that maximum lifespan is about 10.7·M^0.19 years.
- **Seasonal set-points:** day length sets the target fat fraction, the target coat I, and breeding readiness.

**Parameters:** about 15, and nearly all are allometric constants given above, so a body's whole budget follows from its mass, its coat, its diet's quality and a few inherited set-points.

### (b) Closest published framework, and where it departs

It is closest to the measured-term budget of Sibly et al. 2013: priority to maintenance, allometric defaults, and parameters borrowed or fitted to patterns. It adds Scholander–Irving heat, as is done in NicheMapR at the simple end, and the structure-plus-storage split of Molnár's polar-bear model. It departs from:
- **Standard DEB:** fat and lean structure replace the abstract reserve, which is 92% of a fox's mass in Add-my-Pet. Priority rules replace the fixed κ split. Heat loss is explicit and depends on coat and shelter rather than folded into [p_M]. DEB's z-scaling is kept only in spirit (reserve capacity rising with size).
- **West's growth model:** feeding, store, temperature and reproduction are added.
- **DEPONS-style energy levels:** the store is in real units.

### (c) What a faithful body must do that ours cannot

Ours has seven needs (energy, water, damage, tired, alone, cold, full), one fat store capped at 24,000 kJ, and cold felt below 18 °C. A faithful body must do the following:
1. **Size its store by its mass and season.** Average fat is about 10% at 6 kg and seasonal fatteners reach 20 to 50%, against our fixed cap, which is 12% of body mass.
2. **Fatten ahead of need on a day-length cue,** and moult on the same cue. Ours has no clock and no coat.
3. **Feel cold through T_lc = T_b − BMR/C,** which falls to between 3 °C and −13 °C at 6 kg depending on coat, and rises with wind, wet fur and activity. Ours uses a fixed 18 °C. Our slope of about 32 kJ/d per degree is right.
4. **Lower its own body temperature** (torpor or hibernation) to 5 to 35% of BMR, paying for arousals. Ours has no body temperature state.
5. **Burn lean tissue when fat runs out,** with death at a structural threshold. Ours goes from an empty store to a need, not to wasting.
6. **Limit intake by gut fill, passage time and processing,** with food quality varying from 6.6 to 18.7 kJ/g, and cap sustained spending at a few times BMR. "Full" exists in ours, but there is no ceiling that pits breeding against cold.
7. **Get water from food and from burning fuel,** so a herbivore on green food barely drinks while one on dry food dies in days. Ours has a water need, but not tied to diet or heat.
8. **Grow from birth size to adult,** pay for growth, mature at a threshold, and pay lactation costs that double or triple intake.
9. **Age,** with a hazard rising over a lifespan that scales with mass.
10. **Let shelter and company act through conductance and local temperature,** with savings that grow with group size and cold, rather than as a separate "alone" need doing thermal work.
11. **Scale every one of these numbers from body mass,** so that a beetle-sized or human-sized body inherits a consistent budget without new rules.

---

## Could not open

- Sibly et al. 2013 full text (PNNL Tethys, 403).
- Jager's DEBkiss papers and the PMC table (bot check).
- Riek and Geiser 2013 PDF (403).
- Bradley and Deavers 1980.
- Lindstedt and Boyce 1985 (University of Alberta repository, 403).
- Millar and Hickling 1990.
- Vander Wall 1990 (book).
- Hammond and Diamond 1997.
- Gittleman and Thompson 1988 (Smithsonian PDF, 403).
- Speakman 2008 (Europe PMC, 500 error).
- Nagy and Peterson 1988 (monograph).
- Alexander 2005 (JEB, 403).
- Hou et al. 2008 PDF (404).
- Molnár et al. 2009 PDF (403).
- Nabe-Nielsen et al. 2018 DEPONS paper (bot wall).
- Pattern-Informed Energetics preprint PDF (empty response).
- Hobbs 1989.
- The EPA Wildlife Exposure Factors Handbook PDF (empty).
- The truncated part of the NicheMapR equations tutorial.
- Lima 1986 and McNamara and Houston 1990 (not attempted beyond Brodin's abstract).
