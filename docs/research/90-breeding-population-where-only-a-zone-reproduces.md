# Research note 90: populations in which only a zone reproduces (expanding frontiers, compressible flows, source and sink), measures of effective size from complete ancestry, and how digital-evolution systems place a newborn

**What was asked.** (1) Effective population size against census size, and what sets it, for the growing edge of a colony, for organisms carried by a flow with divergence and convergence zones, and for source-sink systems; confirm the titles given. (2) Fixation probability of a beneficial mutant by where it arises, and the smallest advantage selection can act on, in terms of which size. (3) Established measures of effective size from complete ancestry records, and the generation time used when generations overlap. (4) Avida, Aevol and one more: well mixed or spatial, how a newborn's place is chosen, any reported effect. The note reports what sources say. "Reader's inference" marks my own remark. It advises nothing.

**Tags.** `[full]` = the text was read, but through a fetch tool that returns an answer written by a small model, so a number can be mis-copied and equations that are images did not come through. `[full, partial]` = only part of the text was returned. `[abstract]` = abstract only. `[snippet]` = a search summary. "Not read" = not read.

**Titles.** All eight titles you gave exist. Details: Plummer et al. appeared online 26 Dec 2018 and in PNAS 116(2) in 2019 (year depends on convention). Pulliam is Am. Nat. 132:652-661 (1988). Gralka et al. are Gralka, Stiewe, Farrell, Moebius, Waclaw, Hallatschek.

---

## 1. Frontier of a colony

1. **Only a thin layer reproduces.** "The effective population of reproducing individuals is a small fraction of the total population"; the layer of growing "pioneers" is "about 30 micrometres" thick, estimated as growth velocity (1.3e-2 micrometres per second) times doubling time. Hallatschek et al. 2007, Results and Discussion, paragraph on drift `[full]`. No number for an effective size and no formula for the number of cells contributing is given there. Grade: Demonstrated (E. coli colonies).
2. **Sector boundaries wander superdiffusively.** Wandering exponent 0.65 +- 0.05 (mean-square displacement scales as L^(2 zeta)); the Eden model gives 2/3 (roughness exponent 1/2, dynamical exponent 3/2). Same paper, Fig. 2 text `[full]`. Number of surviving sectors scales as r0^(1 - zeta) (superscript inferred by the fetch tool). Grade: Demonstrated. Neutral mutants "quickly segregate into monoclonal domains that further coarsen"; no heterozygosity formula in this paper.
3. **Stepping-stone formulas.** Korolev et al. 2010 `[full, partial: first 100,000 of 167,960 characters; equations garbled]`: genetic diffusion constant D_g = 2a/(tau_g N), so D_g "sets the effective deme size" (Sec. III); local fixation time tau_f = 8 D_s/(pi D_g^2) ~ N^2 tau_g (Sec. IV); local heterozygosity H(t,0) ~ t^(-1/2) in a stationary line, ~ t^(-1) on an inflating circular front (Sec. VIII, "expansion"); the paper "does not explicitly define" an N_e for fronts. Grade: Established (theory), formulas as reconstructed by the fetch tool, to be checked against the typeset paper.
4. **Effective size of a pulled front.** Hallatschek and Nelson, gene surfing (arXiv q-bio/0703040; title and authors not seen on the page, given by the search as "Gene surfing") `[full]`: in the strong-migration approximation 1/N_e = integral of P_st^2(xi)/c_st(xi) d xi (Eq. 8); heterozygosity decays as exp[-2(tau - t)/N_e]; in simulations N_e grows sublinearly with deme size N, fitted log-log slopes 0.30 and 0.42 (Fig. 4 caption; which slope belongs to which wave type is not stated); pure mean-field pulled waves give P_st = 0 (no surfing); stochastic pulled waves still show finite surfing up to deme sizes near 1e5; an Allee effect (pushed wave) greatly raises N_e; Fisher speed v >= 2 sqrt(Ds). Grade: Demonstrated (simulation and theory).
5. **Surfing in microbes.** Gralka et al. 2016 `[full]`: only mutants "within about one cell diameter of the front" have a real chance of long-term surfing (Fig. 3h); the effective mutation rate at the front is reduced by d/lambda (cell width over growth-layer width), "on the order of a few percent"; in 2D the number of sectors is proportional to s (Eq. A15, they note this matches Haldane's 2s), predicted about s^3.45 in 3D; surfing probability differed up to tenfold between strains at the same s, higher when neutral competitions show more sectors (weaker drift); at s = 0.15 mutants reached nearly 50% in range expansions against under 10% well mixed. No numerical frontier population size or lambda in the main text.
6. **Jackpots.** Fusco et al. 2016 (Nature Communications): the published text could not be read (below). The bioRxiv preprint `[full, preprint]`: about 10 times more mutants above frequency 1% in colonies than in liquid; the growing layer has width lambda cell diameters, each generation adds lambda to the radius, so generations at the front scale as R/lambda ~ N^(1/2)/lambda; expected mutants ~ mu N log2 N well mixed against ~ mu N^(3/2)/lambda in a range expansion. The preprint defines no effective size. Grade: Demonstrated (E. coli, yeast).

## 1(b). Flows with divergence and convergence

7. **Carrying capacity falls and fixation speeds up under compressible flow.** Pigolotti et al. 2012 (arXiv 1106.3506) `[full]`: "a large reduction in the global carrying capacity"; the time to fixation falls sharply once the time-averaged ratio of particle number to no-flow capacity falls below 1; linear sink gives two groups of fixation times, the long ones a demixed state with one boundary (k = 0.075, mean ratio about 0.38). The paper studies convergence zones only; "sources" are not studied. It does not use the term effective population size (it uses a local carrying capacity N_l and D_g inversely proportional to N_l). The text gives the well-mixed fixation time as 2N<Z>/mu and its Fig. 2 caption as N<Z>/2; the source disagrees with itself. Plankton: it cites satellite chlorophyll patches off South America (ref. 10, D'Ovidio et al.); no counts or capacities. Grade: Demonstrated (simulation).
8. **Effective size in a sine-wave flow.** Plummer et al. 2019 `[full]`, flow u(x) = A0 sin(x - pi/2) on a periodic domain of length 2 pi, source (divergence) at pi/2, sink at 3 pi/2: quasi-neutral N_eff = B1 rho0 sqrt(D/A0) with B1 = 3.5 (Eq. 7); example N_eff = 71 against N_tot = 394 (Fig. 2). Turbulent shell model: N_eff = rho0 v_C sum(tau_i) (Eq. 10) = B3 rho0 L/u_rms, B3 = 0.031 (Eq. 13), example N_eff = 147 against N_tot = 382 (Fig. 5). Stated conditions: one dimension, s << 1, roughly uniform density, flow weak enough not to arrest the genetic wave. Grade: Demonstrated.
9. **Beyond the paper's flows.** The paper estimates D about 1e-13 m^2/s and mu = 1 per day for plankton, giving 2 sqrt(D mu) about 2e-4 m/day against vertical velocities near 5 m/day, so strong upwelling falls in its regime (i) (flow can arrest population waves and localize the population), which the paper does not study. Secondary description of this arithmetic: none; read in the paper's text.

## 1(c). Source and sink

10. **Pulliam 1988** exists (Am. Nat. 132:652-661). Text not read; a secondary summary says only a small share of the total population lives where local births offset deaths if the source surplus is large and the sink's per-capita deficit small `[snippet]`. Grade: Not shown (not read).
11. **Effective size, advective source and sink.** Wares and Pringle 2008, BMC Evol Biol 8:235, "Drift by drift: effective population size is limited by advection" `[full]`: Ne = H_dens L_diff^2 / L_adv (eq. 2), H_dens carrying capacity per unit length; retention length L_reten = L_diff^2/L_adv; Ne is set by "a small upstream portion of the species domain"; "this value of Ne should be much less than the census population size"; simulations show Ne falling "several orders of magnitude" as L_adv rises; Fig. 1 example L_adv = 4 km/generation, L_diff = 10 km, L_reten = 25 km; neutral fixation time about 2.7 Ne. Conditions: density dependence, no outside immigration, uniform habitat downstream, near-Gaussian kernel. Grade: Demonstrated (simulation, one-dimensional, dispersal by larvae).
12. **Other source-sink genetics.** Gaggiotti 1996 (Theor. Pop. Biol. 50:178) `[abstract]`: "a collection of interconnected sinks can maintain a substantial fraction of the genetic variability." Whitlock and Barton 1997 (Genetics 146:427) `[abstract]`: long-term effective size for unequal deme fitness is Ne = 1/(1 + var(xi) <(1 - F_STi)/(N_i n)>) as garbled in the abstract (xi = eventual contribution of a deme, scaled to sum n; average weighted by xi^2); "the usual effect of population subdivision is to decrease the effective size." A thesis (birc.au.dk) has a section "The Source-sink Effective Population Size"; its text was unreadable. No source-sink Ne formula was read.

## 2. Selection

13. **Beneficial mutant by origin, flow.** Plummer et al., quasi-neutral: P_fix(x, Delta, A0) ~ Delta times a normal density centred on the source with variance D/A0 (Eq. 6); source length l_s = sqrt(D/A0); Discussion: organisms born near sources "have a much higher fixation probability, even with weak selection." `[full]`
14. **Formula and smallest s, flow.** Kimura, P_fix = (1 - exp(-s N f))/(1 - exp(-s N)) (Eq. 3), "breaks down" under weak compressibility; for small s dP_fix/ds ~ f(1-f)/(2N), with N replaced by N_eff (Eq. 4). Under strong selection (A0 > 2 sqrt(D mu s)) the size used is the larger of N_eff and N_g = 2 rho0 delta(s) (Eq. 9; Fig. 4), delta from A0 sin(delta) = 0.5 (2 sqrt(D mu s)). Genetic-wave speed threshold 2 sqrt(D mu s). `[full]`
15. **Frontier.** Korolev et al.: selection acts effectively when s D_s/D_g^2 >= 1 (strong), "cannot act effectively when s <~ D_g^2/D_s"; Fisher speed 2 sqrt(s D_s); sweeps then proceed with time constant ~ s^-2 under strong drift; survival of a few advantageous copies p = 1 - exp[-(2 s/D_g) integral f(0,x) dx] (Eq. 59), independent of D_s; inflation of a circular front lowers the efficiency of selection (Sec. VI, VIII). `[full, partial]` Gralka: see item 5 (near the front only). Well-mixed, any variance: the general fixation probability divides s by the variance in offspring number (Patwa and Wahl 2008, already in `9-sources.md`; not re-read).

## 3. Effective size from complete ancestry

16. **Definitions.** Wang, Santiago and Caballero 2016, Heredity 117:193 `[full, partial: 100,000 of 193,163 characters; equation images lost]`: inbreeding Ne = size of an ideal population with the observed rate of inbreeding; variance Ne = size with the observed rate of change of gene-frequency variance (Wright 1938 relation, equation not captured; Poisson progeny reduces it to the classical result; complete selfing with Poisson progeny gives N/2); eigenvalue Ne from the largest non-unit eigenvalue of the allele-frequency Markov chain; coalescent Ne from the expected coalescence time of two gene copies, T = 2 Ne generations, per-generation coalescence probability 1/(2N). The text states that inbreeding and variance Ne differ permanently only when a population is permanently split into independent sublines or changes size. Which Ne to use for a structured population: "does not say"; the source-sink concept is not discussed. Caballero 1994 (via a search summary): drift-based and inbreeding-based values agree under random mating at constant size and can diverge otherwise `[snippet]`.
17. **Overlapping generations.** Hill 1972 (Theor. Pop. Biol. 3:278) not read. Waples 2016 (Heredity; PMC5026752) `[full]`: Hill's method is "the most general and widely used"; Ne per generation = 4 N1 T/(Vk + 2) (this equation was an image in the page, so its form is from the search summary of the same paper `[snippet]`), N1 newborns per time period, Vk lifetime variance in reproductive success within a cohort; T = sum(x l_x m_x)/sum(l_x m_x), "the average age of parents at birth of a cohort"; assumes constant N, stable age structure, independence across time steps. Felsenstein 1971 (Genetics 68:581) not read; cited for populations growing or declining at a constant rate and for weighting by reproductive value `[snippet]`. Hill 1979: same Ne as a discrete-generation population with the same lifetime family-size variance and number entering per generation `[snippet]`. Grade: Established for the formula; not read at the primary source.
18. **Structured population.** Whitlock and Barton 1997 (item 12) is the only source reached that gives a general long-term formula with unequal deme contribution; abstract only. No source read states which measure is "recommended."

## 4. Digital evolution

19. **Avida.** The system's own configuration file (`avida.cfg`, devosoft/avida, master) `[full]`: BIRTH_METHOD comment "Which organism should be replaced when a birth occurs?": 0 = random organism in neighbourhood (the value set in the file), 1 = oldest in neighbourhood, 2 = largest age/merit in neighbourhood, 3 = only empty cells in neighbourhood, 4 = "Random from population (Mass Action)", 5 = oldest in entire population, 6 = random within deme, 7 = organism faced by parent, 11 = local neighbourhood dispersal, others; WORLD_X = WORLD_Y = 60. A Kenyon College teaching page `[full, short]`: offspring "placed in a nearby cell, possibly over-writing (killing) the occupant." Adami and Brown 1994 (arXiv adap-org/9405003) `[abstract]`: "the spatial geometry is conducive to the development of diversity and thus improves adaptive capabilities"; they also examine dependence on mutation rate and population size. Full text not readable (ar5iv returned nothing).
20. **Aevol.** Luiselli et al. 2025, Aevol-9 (bioRxiv 2025.04.10.648095) `[full]`: a population "on a grid"; "selection operates locally within a 3 x 3 neighborhood"; "the whole population is replaced at each generation, and individuals compete to populate the next generation"; competition "can be global or local"; the text does not say how each cell's new occupant is chosen, and reports no result on spatial structure. A search summary of aevol.fr's model description says the grid is toroidal with one individual per cell, selection fitness-proportionate within the neighbourhood, and that "the more local the selection scope, the more the population model diverges from the panmictic Wright-Fisher model" with a larger effective size for a given census size `[snippet; the page itself returned 404]`. Knibbe et al. 2007 (note 89): N = 1,000, exponential ranking, no grid stated.
21. **Third system, DISHTINY.** Moreno, Rodriguez Papa and Ofria (arXiv 2405.07241v2) `[full, partial]`: toroidal grid 120 x 120 by default; a cell replicates "by copying program content into a chosen neighbor cell", one of four adjacent cells, replaceable only if it holds less than 1.0 resource; how the neighbour is chosen is not stated; no comparison of structures. Reader's note: a 2026 robotics preprint (Peterson et al.) reports 4.9% higher peak fitness for proximity pairing than random, possibly within noise; it is not a digital-genome system.

## Not read, or not found

- Fusco et al. 2016 published text: PMC showed a bot check, nature.com redirected to a login handshake, the Max Planck repository returned 403; I did not work around them. Only the bioRxiv preprint was read. The power-law exponents of the clone-size distribution were not stated in the text returned.
- Pulliam 1988 full text (publisher 403; a scanned PDF came back unreadable). Hill 1972, Felsenstein 1971, Hill 1979, Whitlock and Barton 1997 beyond the abstract, Wakeley and Aliacar 2001, Adami and Brown 1994 text, Wang and Whitlock 2003 beyond the abstract (it concerns estimating Ne and m from samples, not ancestry records).
- A source-sink effective-size formula for a closed source-sink population (thesis unreadable).
- Any measured effective size against census size in real plankton or a real colony frontier; any measured effect of birth placement on adaptation in Avida or Aevol (only the 1994 abstract statement).
- No source reached gives a variance in offspring number for a thin-zone population.
- The fetch tool could not return typeset equations for Korolev 2010, Wang 2016, Waples 2016; formulas above are as the tool reconstructed them.

## Added by the lead, 5 Dec 2026: what was read, what it bears on, and what it cannot be used for

**Why the note was asked for.** E026's marked run (nothing changed, one living unit in
eight followed by descent) showed that every unit living after 42,000 steps in E025's
world comes from 81 of the 1,361 living at the start, all in the top 16 rows and 58 of
them in the middle sixth of the occupied width, where the surface water of two rolls
parts. The lead had not predicted it and did not know the field.

**What the lead read.** The note whole, and one of its sources: Plummer, Benzi, Nelson
and Toschi 2019, from the arXiv copy (1808.07128), through a fetch tool, with nine
questions answered in the paper's own sentences. Nothing else in the note was read by the
lead, so by rule 9.2 only that paper may bear on a decision, and its figures only as the
tool returned them.

**What that paper says, beside what our world shows.**

| The paper (one dimension, two competing kinds, a sine-wave flow with one source and one sink) | Our world (E025's, the marked run of E026) |
|---|---|
| Organisms "restricted to live at a specific depth" feel a compressible flow although the water is not compressible | Units stay near the surface, where the light is; the four rolls give the surface layer one place where water parts inside the population and two where it meets |
| The effective population size is 3.5 times the density times the source length, `sqrt(D/A0)`: the organisms within a few source lengths of the source. In its figure, 71 against 394 in all (0.18) | 81 founders of 1,361 living (0.06), which is 81 of the 454 in the top layer (0.18); 58 of the 81 within 42 columns of where the water parts |
| An organism that moves much further than a source length from the source "is unlikely to be able to return, and has a negligible chance of fixation as it is drawn into the sink" | A line founded at column 251 is at columns 181 to 314 after 42,000 steps; no unit of the layer below row 16 has a living descendant after 28,000 steps |
| It holds where the flow is too weak to change the density ("the total concentration of organisms remains approximately uniform"). A flow strong enough to "localize the population, for example, near a sink" is its regime 1, which it does not study | The living are piled where the surface water meets, and the layer under them starves. That is nearer the regime the paper leaves out |

So the paper gives the direction and the reason, in a simpler system, and its formula is
**not** carried to our world: our flow moves the density, ours has depth, light and
starvation, and our units divide all over the top layer (3,459 divisions spread over the
whole width) while only the lines started at the source last. The agreement of the two
shares (0.18) is noted and nothing is built on it.

**Candidates for plan check 9, not decisions.**

1. **The size that matters for selection is the breeding population, read from descent,
   and it is far smaller than the number living in every fast world run so far** (the
   units with living descendants 42,000 steps later were 17 to 81 of 358 to 1,361). The
   paper's equation 4 puts the effective size where Kimura's formula has the population
   size, so the smallest advantage selection can act on is about one over the effective
   size, not one over the number living. Choice 7's sixth criterion (a thousand living)
   counts the wrong thing.
2. **How to state the measure.** The established definitions are in items 16 and 17
   (coalescent effective size; generation time as the mean age of parents at the birth of
   a cohort). The lead has read neither Hill 1972 nor Waples 2016. Until one is read, the
   measure is stated in raw form, which needs no model: the number of units living at one
   step that have living descendants a set number of steps later, and the chance that two
   units living then share an ancestor among them.
3. **A place is inherited here, in effect.** A line lasts by starting at the source. A
   level that kept a unit near the source would be selected for whatever it cost in
   growth. Whether that is wanted in the world step 2 starts in is for the plan check.
4. **Structure is usual in the systems that evolve programs** (item 19: Avida's default
   puts a newborn over a random neighbour; item 20: Aevol competes within three by three
   cells), but no source reached gives a measured effect of that choice. Not a guide yet.

**Not found, and still wanted:** a measured effective size against the number present
for real plankton or a real colony edge; a formula for a source and sink population that
is closed; the lead's own reading of Hill 1972 or Waples 2016 before the measure in 2 is
given a generation time.

## Added by the lead, 5 Dec 2026: two sources on effective size read, and what the records hold

**Read by the lead, in the browser, from the open copies** (the equations as pictures, looked
at one by one):

- **Waples 2016** (Heredity 117:241; PMC5026752): the introduction, methods and the parts on
  generation length and on variance in reproductive success. Its equation 1, Hill's (1972)
  formula, is `Ne = 4 N1 T / (Vk + 2)` for two sexes: `N1` the number born each period, `T`
  the generation length, `Vk` the variance among the members of one cohort in offspring over
  a whole life. `T` is "the mean age of parents of a cohort of newborn offspring". It
  assumes "population size is constant, age structure is stable and probabilities of
  survival and reproduction are independent across time". Hill 1972 itself is not read.
- **Engen, Lande and Saether 2005** (Genetics 170:941; PMC1450432): the introduction, the
  section on a haploid population, part of the last section and the discussion. For a
  haploid or asexual population the sampling variance of a neutral allele's frequency in a
  unit of time is `p(1 - p) sd2 / N`, with `sd2` the demographic variance (the variance
  among individuals in what each adds to next year: its offspring and its own survival).
  The variance effective size is the size of an ideal haploid population with separate
  generations that has the same sampling variance in one generation, `p(1 - p) / Ne`, so
  `Ne = N / (sd2 T)` (its equation 4a), `T` again the mean age of parents of newborn
  individuals. It is derived with no regulation by density and "no demographic covariance
  of vital rates between age classes", and "agrees with previous expressions derived by
  Felsenstein (1971) and Hill (1979) under some simplifying assumptions".

**What is taken.** The definition: effective size is the size of an ideal population with
the same sampling variance of a neutral marker in one generation, and a generation is the
mean age of parents at the birth of their offspring. What is measured is a rate in time;
the generation length only turns it into a number of individuals.

**What is not carried to our world.** Both formulas need individuals that differ only by
age, with nothing passed from parent to offspring that changes the offspring's chances. In
our world the place is passed on (a daughter starts where its parent was), and so is the
direction a unit points (below). So no formula is used; the measure is read from descent.

**The measure reported from now on** (the lead's, from the definition above): the rate at
which lines are lost, as the rise in the chance that two living units share an ancestor,
for each step of the span. It needs no generation length. An effective size is stated
only with the generation length it was divided by.

**What the records hold, found while computing a generation length for world C.**

1. **The records' "age at division" is the age of the piece, not the time since it last
   divided.** By law L10 the front daughter keeps the parent's number, and the engine
   keeps its step of making; only the back daughter is given a new one. The lead read the
   figure as a doubling time in plan check 9 (finding 3) and in check 10's table. That
   was wrong and is corrected in both.
2. **The time between divisions** (from the events, the lead's script): in world C over
   steps 84,000 to 126,000, median 1,486 and 1,497 steps (the two seeds), mean 2,996 and
   3,070, a tenth under 1,145 and a tenth over 6,050. In E025's world over its last 42,000
   steps: median 1,748, mean 3,562. E022 measured the hand-made unit's doubling at about
   1,400 to 1,700 steps, and criterion 5 has used that figure throughout.
3. **Every unit points up, and so each division puts one daughter above the other.** The
   first units are placed with the axis up; daughters keep the axis (law L10); a piece
   turns only by the torque of a bond (law L3), and units without adhesion have none. The
   front daughter is the upper one. Law L10's page says so ("the front daughter of an
   upward-pointing parent is the one nearer the light"); the lead had not carried it to
   the population.
4. **The upper daughter goes on to divide again in about 0.73 of cases, the lower in about
   0.27.** In world C over the same span, 6,014 divisions: 4,393 by pieces that had
   divided before, 1,621 by back daughters dividing for the first time (seed 2: 4,329 and
   1,627 of 5,956). The divisions were done by 1,955 pieces; 439 of them divided five
   times or more and did 2,716 of the divisions; the most by one piece is 15. Of the 751
   living in the top 16 rows at the end, 136 are pieces older than 42,000 steps (the
   oldest piece that divided was 124,568 steps old); of the 1,614 in rows 16 to 47, 16.
5. **So the direction a unit points is inherited outside any genome, and it decides which
   daughter breeds.** The plan's control for step 2 asks that "any change in what is
   inherited besides the genome is reported"; this is one, present before a genome exists.
6. **A generation length for world C, by the definition read:** 2,996 steps if both
   daughters are counted as new (the time between divisions), 16,349 if the front daughter
   is counted as the parent living on (the mean age of the piece at division). The rate at
   which lines are lost does not depend on the choice: about 0.0000001 a step past the
   first 21,000 steps (0.0029 over 28,000 steps in seed 1, 0.0027 in seed 2). One over
   that rate, divided by the generation length, is about 3,300 with the first and about
   610 with the second. Both are the lead's arithmetic, working figures, and neither is
   used to decide anything until step 2's three measurements are run.

**For the law of heredity, as questions and not decisions:** which daughter carries a
changed copy of the genome, when the two daughters have unequal prospects; whether the
first units should all point up (it is our hand, in the placing); what a marker with no
effect does in a population where the upper daughter of the upper daughter keeps
dividing.

The scripts are `docs/spec/worked/readings/gen.py` (the time between divisions) and
`who.py` (which pieces divide; the age of the living by depth).
