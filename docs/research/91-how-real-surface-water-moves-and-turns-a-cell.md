# Research note 91: how real surface water moves and turns a cell (Langmuir circulation, rotation of small cells in shear, division plane, mixing time)

**What was asked.** (A) How long one surface roll (Langmuir cell) or one convergence line (windrow) persists, how fast it drifts sideways, its width, depth and vertical speeds, how long a floating particle stays in one cell, and whether the authors call the pattern steady. (B) How water turns a small cell (Jeffery orbits, shear rates in the mixed layer, Brownian rotation at 1, 10 and 100 micrometres, how long a non-motile cell keeps its orientation). (C) Whether free single cells divide in a fixed direction against gravity or light. (D) How long a cell stays near the surface (mixing time of the layer). The note reports what sources say; nothing here is a design.

**Tags.** `[full]` = the page text was read, but through a fetch tool that returns an answer written by a small model, so a number can be mis-copied; `[full, partial]` = only part of the page came back. `[abstract]` = abstract only. `[snippet]` = a search-engine summary, not a reading. `[secondary]` = a textbook or encyclopedia page citing the primary work. `[computed]` = my own arithmetic from a formula in a source, shown in full. "Reader's remark" = my own remark, not a source's.

**Honest limit.** Almost every publisher and repository copy of the key Langmuir papers (Thorpe 2004, Leibovich 1983, Weller and Price 1988, Smith 1998 and 2001, Plueddemann 1996 full text, Gargett and Wells 2007 full text) either refused automated access (403, bot check) or was a PDF the fetch tool could not decode. So most of part A rests on abstracts and snippets. The one primary article read at length is Nayak et al. 2018 (part B).

---

## A. Surface rolls of real water

### A1. How long a cell or windrow lasts

1. **Windrows are described as finite-lived and random.** Csanady 1994, J. Mar. Res. 52(4), "Vortex pair model of Langmuir circulation" `[abstract]`: windrow "spacing and length are random, their strength varies, and their lifetime is limited"; analysis of several observation sets shows the probability distribution of windrow spacing is lognormal, which he reads as surface convergences forming at random times and places; an inviscid vortex pair "limits how long convergences remain at the surface, even without viscous decay". No lifetime number is in the abstract.
2. **Irregular, finite correlation in space and time.** McWilliams, Sullivan and Moeng 1997, J. Fluid Mech., "Langmuir turbulence in the ocean" (large-eddy simulation, steady aligned wind and waves, turbulent Langmuir number 0.3) `[abstract, via search page]`: "Langmuir cells have irregular patterns with finite correlation scales in space and time", with occasional mergers near the junctions between convergence zones. This is the authors' own statement for a model run with steady forcing: the pattern is unsteady even when the forcing is constant.
3. **Thorpe 2004** (Ann. Rev. Fluid Mech. 36, "Langmuir circulation") `[snippet]`: "the windrows amalgamate and meander in space and time." The full review could not be opened. Wikipedia lists the same review as saying the circulations are "transient" `[secondary]`.
4. **Bands before they merge.** Malarkey and Thorpe 2016, J. Phys. Oceanogr. `[snippet]`: bands of bubbles about 260 m long "before bifurcating or being interrupted by a band with a different orientation" (this length L0 is typical), bubble bands about 60 m long, about three times their spacing, before combining. The page was not opened; the snippet is a search summary.
5. **Merging of windrows, measured with floats.** A drifter and floating-plate experiment in the northern Gulf of Mexico, wind about 5-6 m/s, 2-hour release (J. Phys. Oceanogr. 49(12), 2019, "Small-scale dispersion in the presence of Langmuir circulation"; authors not seen on the page) `[abstract]`: plates "collect in windrows with 15 m spacing aligned with the wind" within 10 minutes; spacing then grew through windrow merger to about 40 m at 20 minutes and later to about 50 m at a slower rate. This is the only measured merger rate found.
6. **Merging in a model.** Li and Garrett 1993, J. Mar. Res. 51(4), "Cell merging and the jet/downwelling ratio in Langmuir circulation" `[abstract]`: from numerical integration of the Craik-Leibovich equations, counter-rotating vortices cancel, "so the dominant cells grow in scale"; opposite-sign vortices do not merge without external forcing, unlike like-signed vortices in two-dimensional turbulence. Not a field measurement.
7. **Time to form.** Smith 1992, J. Geophys. Res. 97, "Observed growth of Langmuir circulation" `[snippet via EarthRef abstract]`: after the wind rose to 13 m/s, Langmuir circulation developed within 15 min, initial streak-to-streak spacing about 16 m. A secondary account (arXiv 2309.10854, text not decoded; reached only by search summary) says the spanwise scale grew about 40 m per hour and well-spaced growth lasted about 50 min `[snippet]`; the two accounts differ and I did not read either primary text. Other quick-realignment figures (Stommel: small-pond windrows realign within 1-2 minutes after a wind shift; Langmuir's Atlantic pattern within about 20 minutes) are from a search summary only `[snippet]`.
8. **Persistence after the wind drops.** Plueddemann et al. 1996, J. Geophys. Res., "Structure and variability of Langmuir circulation during the Surface Waves Processes Program" (eastern North Pacific, Feb-Mar 1990, Doppler sonar) `[abstract]`: strength tracked (u* Us)^1/2, u* the friction velocity and Us the Stokes drift, and the circulation "remained detectable for up to a day after abrupt reductions in wind stress"; cell spacing covered about 2 to 200 m and the dominant scale changed over time. This is the longest persistence found, and it is persistence of the circulation as a whole, not of one named cell.
9. **Shallow water.** Gargett and Wells 2007, J. Fluid Mech. 576, "Langmuir turbulence in shallow water. Part 1. Observations" (bottom-mounted five-beam Doppler profiler off New Jersey) `[abstract]`: cells occur "episodically when a shallow water column experiences prolonged strong wind forcing"; wavelet analysis shows two scales of variability, a short one of about 1-2 minutes (matching surface-wave groups) and a long one of many minutes that the authors attribute to cells drifting past the instrument at a slowly time-varying crosswind velocity. No lifetime or drift speed is given in the abstract.
10. **Plain statements that lifetime is not measured.** Searches for a measured lifetime of one lake windrow, in minutes or hours, returned none `[snippet-level]` (see "Not found").

### A2. Sideways drift

11. No measured drift speed of windrows across the wind was found. What was found: cells drift past a fixed instrument at a crosswind velocity that varies slowly (item 9) `[abstract]`; the long axis of shallow-water cells lies about 10-20 degrees to the right of the wind `[abstract]`; in open water the circulation reorients to a new wind within minutes (item 7 `[snippet]`).

### A3. Width, depth and vertical speed

12. **Spacing.** Windrow spacing from about 1-2 m to hundreds of metres; Wikipedia gives "roughly 1-300 m (Leibovich 1983)" `[full, secondary]`. A search summary gives lakes 2-300 m and sea 2 m to 1 km (Thorpe's review) and, in Smith's 2001 review, "spacing is generally about twice the mixed-layer depth" `[snippet]`. A teaching page: "Typical cells are a few meters deep and a few meters to about 30 m wide", windrow spacing twice a cell's width `[full, secondary]`. Gargett and Wells: crosswind scale "roughly 3-6 times their vertical scale" `[abstract]`.
13. **Vertical speed.** Wikipedia (citing Leibovich 1983): for winds of 2-12 m/s the maximum vertical velocity is 2-10 cm/s, and the ratio of downwelling speed to wind speed is about 0.0025 to 0.0085 `[full, secondary]`. Zedel and Farmer 1991, J. Geophys. Res. 96, bubble plumes seen by a freely drifting sonar in the open ocean `[abstract]`: plumes about 3-5 m wide, up to 100 m long, spaced about 5 m (wind below 5 m/s) rising to about 10 m (above 10 m/s); maximum downward velocity about 0.06 m/s, at 8 m depth in the plume centres; mean penetration 6 m when wind exceeded 5 m/s, greatest penetration 12 m at 13 m/s. Li and Garrett (model): maximum downwelling 0.006-0.01 times the wind speed at Langmuir number about 0.01, "comparable to observations" `[abstract]`; scaling downwelling speed ~ La^(-1/3), layer thickness ~ La^(1/2). Search summary: typical downwelling "several cm/s, up to 20 cm/s" `[snippet]`.
14. **Upwelling is weaker and broader than downwelling.** Wikipedia (Leibovich 1983) `[full, secondary]`; Gargett and Wells: "stronger downward than upward flow and narrower downwelling zones" `[abstract]`. No upwelling speed in numbers was found.

### A4. How long a particle stays in one cell

15. No measurement or model statement of the residence time of a float or cell in one Langmuir cell was found. Related statements only: floating matter is carried to the convergence lines and stays there (Wikipedia, many sources) `[secondary]`; a 1998 Lagrangian model of plankton in Langmuir circulation identifies "resonant retention zones" and cell-to-cell mixing by lobe dynamics (search summary; title and authors not seen) `[snippet]`; "the details of water movement appear to be relatively unimportant compared to the details of phytoplankton movement" for accumulation in cells (search summary) `[snippet]`; a large-eddy-simulation study (Tergolina, Calzavarini, Mompean and Berti, arXiv 2109.11236) finds phytoplankton accumulate in downwelling regions of large coherent structures, "winter convection and Langmuir circulation" named as examples `[abstract]`.
16. Reader's remark: a float at a convergence line is held there by the horizontal inflow, so how long it stays is set by how long the line itself lasts (items 1-8), not by a cell turnover.

### A5. Cooling-driven convection (the other half of question A)

17. Little was found. A large-eddy-simulation paper defines the convective velocity scale W* = (Bf h)^(1/3) (Bf surface buoyancy flux, h layer depth) and uses h/W* as the turnover time of convection `[snippet]`; another search summary gives "typical convective plume timescales of about 2 to 3 hours depending on mixed-layer depth" `[snippet]`. Nocturnal cooling mixes the ocean surface layer nearly to its full depth each night, then daytime warming restratifies it (a search summary of an NSF-archived paper) `[snippet]`. No measured cell width, speed or lifetime of a convective surface cell was read.

---

## B. How water turns a small cell

### B1. Rotation of a sphere or rod in shear

18. **Sphere.** In simple shear with rate S a sphere turns at S/2, half the vorticity (Jeffery 1922; stated here as the standard result; Nayak et al. give the rod formula below, which at aspect ratio 1 reduces to S/2) `[full, partial]`.
19. **Rod (Jeffery orbit).** Nayak, McFarland, Sullivan and Twardowski 2018, Limnol. Oceanogr. 63(1):122-143, "Evidence for ubiquitous preferential particle orientation in representative oceanic shear flows" `[full, partial: first 100,000 of 124,087 characters]`: angular velocity w = S/(r^2+1) (r^2 sin^2 theta + cos^2 theta), period T = (2 pi / S)(r + 1/r), r the aspect ratio. With S = 0.1 per second the period is about 126 s (r = 1), 209 s (r = 3), 635 s (r = 10) (the fetch tool's arithmetic from the paper's formula; checked by me, 2 pi/0.1 times 2, 3.33, 10.1 gives 126, 209, 635). The fraction of time at each orientation "is independent of shear and depends only on aspect ratio"; particles of higher aspect ratio spend longer aligned with the flow before flipping quickly. The model assumes negligible Brownian rotation and inertia.

### B2. Shear rates in the upper mixed layer

20. Nayak et al. (same paper; data from profiling in several oceanic regimes) `[full, partial]`: shear (vertical gradient of horizontal velocity) was below 0.03 per second in the low-shear regions where preferential orientation appeared; most depths had shear below 0.1 per second; values above 0.1 per second occurred in the top 3 m at two stations (39 and 40); dissipation typically about 1e-7 m^2 s^-3; Kolmogorov scales 0.8-1.5 mm; "regions of high shear showed essentially randomly oriented particles."
21. Kolmogorov shear SK = (epsilon/nu)^(1/2) lies in the range 0.03-3 per second for the dissipation rates in one review, and roughly 0.01-10 per second in another `[snippet]` (two reviews, titles not seen). Reader's remark: with epsilon = 1e-7 m^2 s^-3 and nu = 1e-6 m^2 s^-1, (epsilon/nu)^(1/2) = 0.32 per second `[computed]`.
22. Because most phytoplankton are smaller than the Kolmogorov scale, they experience turbulence as a linear velocity variation across the cell (a local shear) `[snippet]`.

### B3. Brownian rotation

23. **Formula.** D_r = kT / (8 pi eta R^3), unit rad^2 per second; mean-square angular deviation about one axis 2 D_r t; correlation time of the first orientation mode tau_1 = 1/(2 D_r) `[full, Wikipedia "Rotational diffusion"; tau_1 is the page's general form tau_l = 1/(D_r l(l+1)) with l = 1, which the fetch tool derived]`. The page gives no value of D_r for any particle.
24. **Numbers, computed.** T = 293 K (kT = 4.04e-21 J), eta = 1.0e-3 Pa s, R the radius `[computed]`:

| Cell (diameter) | R | D_r (rad^2/s) | 1/D_r | tau_1 = 1/(2 D_r) |
|---|---|---|---|---|
| 1 micrometre | 0.5 micrometre | 1.3 | 0.8 s | 0.4 s |
| 10 micrometres | 5 micrometres | 1.3e-3 | 780 s (13 min) | 390 s (6.5 min) |
| 100 micrometres | 50 micrometres | 1.3e-6 | 7.8e5 s (9 days) | 3.9e5 s (4.5 days) |

    Each factor of 10 in size changes D_r by 1000. Spheres only; a rod has a larger friction on its long axis. Search-engine arithmetic for a 1-micrometre radius gave D_r 0.16 per second `[snippet, computed]`, the same formula with R = 1 micrometre, consistent with the table (1.3 / 8).
25. **Against shear.** Reader's remark `[computed]`: at S = 0.1 per second a sphere turns at 0.05 rad/s, so rotation by shear exceeds Brownian rotation by a factor of about 40 at 10 micrometres (0.05 / 1.3e-3), and about 4e4 at 100 micrometres; at 1 micrometre Brownian rotation is about 25 times faster than rotation by shear (1.3 against 0.05). The rotational Peclet number Pe_r = U/(L D_r) is the comparison used in the literature `[snippet]`.
26. **Measured rotational diffusion of a swimmer.** For the swimming alga Chlamydomonas augustae (cell about 10 micrometres), a stochastic-model paper uses "dr = 0.067 rad/s" taken from the literature, implying about 15 s, plus an orientation time B = 7.5 s (Cencini, Franchino, Santamaria and Boffetta, arXiv 1511.01255) `[full, via ar5iv]`. This is about 50 times the passive Brownian value in the table for a 10-micrometre sphere (0.067 against 1.3e-3), which is what swimming noise would add; the paper does not say so. I did not read the source of 0.067.

### B4. How long a non-motile cell keeps its orientation

27. No measurement of this was found. The nearest statements: the fractions of time spent at each orientation in a Jeffery orbit are fixed by aspect ratio (item 19) `[full, partial]`; a review says small non-motile cells "restrict their universe to a micrometric environment defined by their Brownian motion" (Basterretxea, Font-Munoz and Tuval 2020, Frontiers in Marine Science, "Phytoplankton orientation in a turbulent ocean: a microscale perspective") `[full, partial]`, with no persistence time; the same review says non-motile diatoms can show preferential orientation under gravity `[full, partial]`; after intense stirring, Phaeodactylum cells "rapidly reorient horizontally" once stirring stops (search summary) `[snippet]`; rotational noise "typically reduces the effective aspect ratio of cells" (Barry et al. 2015, search summary) `[snippet]`; elongated microbes align with flow and change light scattering, with backscatter up 20 percent under moderate shear (Marcos et al. 2011, PNAS 108:3860) `[snippet]`.

---

## C. Division plane against gravity or light

28. **No measurement found** of the orientation of the division plane of free planktonic single cells relative to the vertical or to light, and no plain statement that it is random. Searches on diatoms, flagellates, Chlamydomonas, Volvox, Euglena and Chlorella returned nothing on it `[snippet-level]`.
29. Related facts only. The centric diatom Stephanopyxis turris: displacing the spindle did not change the plane of division, so the plane is set in the cell cortex before mitosis (search summary; paper not opened) `[snippet]`. Euglena divides lengthwise, starting at the front end (a teaching page, search summary) `[snippet]`; its long axis is oriented by phototaxis and gravitaxis (same summary), so any link to light or gravity would pass through that orientation. Stahl 1880 said Euglena and Chlamydomonas do not orient to gravity, Schwarz 1884 said Euglena does (search summary of a gravitaxis paper) `[snippet]`. Volvox colonies orient their poles against gravity by bottom-heaviness `[snippet]`; this is swimming orientation, not division.

---

## D. Turnover of position in the mixed layer

30. Denman and Gargett 1983, Limnol. Oceanogr. 28(5):801-815, "Time and space scales of vertical mixing and advection of phytoplankton in the upper ocean" `[abstract, via catalogue records and search summary; the publisher page returned 403]`: in the surface layer, turbulent cycling times for displacements of about 10 m range "from about half an hour to hundreds of hours" depending on wind speed, current shear and stratification; in the seasonal thermocline turbulent diffusion takes weeks to months over several metres, internal waves minutes to hours.
31. A model of an upper mixed layer used a turbulent diffusivity of 50 cm^2 s^-1 in the mixed layer against about 0.3 cm^2 s^-1 below (search summary, paper not named) `[snippet]`. Reader's remark `[computed]`: for h = 20 m and K = 50 cm^2 s^-1 = 5e-3 m^2 s^-1, h^2/K = 8e4 s, about 22 hours. A review of the critical-depth concept says larger diffusivity shortens residence times, and that turbulence "is highly variable over time scales of hours" `[snippet]`.
32. Reader's remark: no source read reports how long a labelled cell stays within a given metre of the surface; item 30 is an estimate of cycling time, not a track.

---

## Table of numbers

| Quantity | Value | Where | Mark |
|---|---|---|---|
| Windrow spacing growth by merger | 15 m at 10 min, 40 m at 20 min, 50 m later | Gulf of Mexico, plates, wind 5-6 m/s | `[abstract]` |
| Time for cells to appear after wind rise to 13 m/s | within 15 min; first spacing about 16 m | Smith 1992 | `[snippet]` |
| Circulation after wind drops | detectable up to a day | N. Pacific, Doppler sonar, Plueddemann 1996 | `[abstract]` |
| Cell spacing range | 2-200 m | same | `[abstract]` |
| Plume width, length, spacing | 3-5 m, up to 100 m, 5-10 m | Zedel and Farmer 1991 | `[abstract]` |
| Max downward speed | about 0.06 m/s at 8 m depth; penetration 6 m (12 m at 13 m/s) | same | `[abstract]` |
| Max vertical speed vs wind | 2-10 cm/s for 2-12 m/s wind; ratio 0.0025-0.0085 | Leibovich 1983 via Wikipedia | `[full, secondary]` |
| Shear, upper ocean | mostly below 0.1 per s; below 0.03 per s in low-shear water; above 0.1 per s in top 3 m at two stations | Nayak et al. 2018 | `[full, partial]` |
| Jeffery period at S = 0.1 per s | 126 s (r=1), 209 s (r=3), 635 s (r=10) | Nayak et al., formula | `[full, partial]` |
| Brownian rotation time 1/D_r | 0.8 s, 780 s, 7.8e5 s for 1, 10, 100 micrometres | Stokes-Einstein, 20 C | `[computed]` |
| Rotational diffusion of swimming Chlamydomonas | 0.067 rad/s (15 s) | Cencini et al. | `[full, via ar5iv]` |
| Cycling time for 10 m displacement | 0.5 h to hundreds of hours | Denman and Gargett 1983 | `[abstract]` |

---

## Not found (plainly)

- A measured lifetime, in minutes or hours, of one Langmuir cell or one windrow in a lake or the ocean. Only the circulation as a whole (up to a day after the wind drops) and the merger rate of 15 to 40 m in 10 minutes were found.
- A measured sideways drift speed of windrows or cells (only that cells drift past instruments at a slowly varying crosswind speed).
- The residence time of a float or cell within one Langmuir cell, or its exchange rate between cells.
- An upwelling speed in numbers.
- Measured width, speed or lifetime of convective cells of a cooling water surface (only scalings and a 2-3 hour turnover quoted in a search summary).
- A measurement of how long a non-motile planktonic cell keeps its orientation.
- Any measurement or plain statement about the orientation of the division plane of free planktonic cells against gravity or light.
- A tracked residence time of a cell near the surface (only cycling-time estimates).

## Could not open, and what was tried

- Thorpe 2004 (Ann. Rev. Fluid Mech.): data-ww3.ifremer.fr copy 403; ftp.soest.hawaii.edu copy returned an undecodable PDF.
- Weller and Price 1988 (Deep-Sea Res.): ifremer copy 403.
- Leibovich 1983 (Ann. Rev. Fluid Mech.): soest copy undecodable.
- Smith 1998 (J. Geophys. Res.) and Smith 2001 (J. Mar. Res.): ucsd copies undecodable (scanned pages); ifremer copy 403.
- Core.ac.uk 4417569 and par.nsf.gov 10513382 (both PDFs): 403 and undecodable.
- Chamecki et al. 2019 (Rev. Geophys.), Brereton manuscript (NORA), Kim and Farrell arXiv 2509.00234, Basovich et al. arXiv 2309.10854 full text: PDFs undecodable by the fetch tool.
- Gargett and Wells 2007 full text, McWilliams et al. 1997 full text, Atot 1994 sonar paper, JPO 2019 full text: abstract only or 403.
- Plueddemann 1996 and Zedel and Farmer 1991 full text: EarthRef abstracts only.
- PMC 4685850 (title not seen) showed a bot check; I did not work round it. The Frontiers copy of the review was read instead. The "Sinking rates, orientation, and behavior of pennate diatoms" paper (HAL) returned a bot-protection page.
- Scilit page for Denman and Gargett: 403 (abstract taken from a search summary of catalogue records).
- Berg, "Random Walks in Biology", and Guasto, Rusconi and Stocker 2012 (Ann. Rev. Fluid Mech.): text not reached; the Brownian table was computed from the formula instead.
- No bot check or CAPTCHA was bypassed, no files were downloaded by me (the fetch tool saved some PDFs it could not decode in its own results folder, which I did not use), and no custom User-Agent was sent.

## Sources

1. Csanady, G. T. 1994. Vortex pair model of Langmuir circulation. J. Mar. Res. 52(4). https://elischolar.library.yale.edu/journal_of_marine_research/2106 `[abstract]`
2. Li, M. and Garrett, C. 1993. Cell merging and the jet/downwelling ratio in Langmuir circulation. J. Mar. Res. 51(4). https://elischolar.library.yale.edu/journal_of_marine_research/2079 `[abstract]`
3. McWilliams, J. C., Sullivan, P. P. and Moeng, C.-H. 1997. Langmuir turbulence in the ocean. J. Fluid Mech. https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/langmuir-turbulence-in-the-ocean/638FD0E368140E5972144348DB930A38 `[abstract]`
4. Gargett, A. E. and Wells, J. R. 2007. Langmuir turbulence in shallow water. Part 1. Observations. J. Fluid Mech. 576:27-61. https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/langmuir-turbulence-in-shallow-water-part-1-observations/34B9F1225E6BFC1B35A5FE14013E8302 `[abstract]`
5. Plueddemann, A. J. et al. 1996. Structure and variability of Langmuir circulation during the Surface Waves Processes Program. J. Geophys. Res. http://earthref.org/ERR/49923/ `[abstract]`
6. Zedel, L. and Farmer, D. 1991. Organized structures in subsurface bubble clouds: Langmuir circulation in the open ocean. J. Geophys. Res. 96. http://earthref.org/ERR/48289/ `[abstract]`
7. Smith, J. A. 1992. Observed growth of Langmuir circulation. J. Geophys. Res. 97:5651-5664. https://earthref.org/ERR/48572 `[snippet]`
8. Small-scale dispersion in the presence of Langmuir circulation. J. Phys. Oceanogr. 49(12), 2019. https://www.researchwithnj.com/en/publications/small-scale-dispersion-in-the-presence-of-langmuir-circulation/ `[abstract]`
9. Thorpe, S. A. 2004. Langmuir circulation. Ann. Rev. Fluid Mech. 36. https://data-ww3.ifremer.fr/BIB/Thorpe_ARFM2004.pdf (not opened); Malarkey, J. and Thorpe, S. A. 2016, J. Phys. Oceanogr. https://data-ww3.ifremer.fr/BIB/Malarkey_Thorpe_JPO2016.pdf (not opened) `[snippet]`
10. Wikipedia, "Langmuir circulation" (cites Leibovich 1983, Hamner and Schneider 1986, Thorpe 2004). https://en.wikipedia.org/wiki/Langmuir_circulation `[full, secondary]`
11. Segar, D., Introduction to Ocean Sciences, 8.12 Langmuir Circulation. https://geo.libretexts.org/Courses/American_Meteorological_Society/Introduction_to_Ocean_Sciences_(Segar)/08%3A_Ocean_Circulation/8.12%3A_Langmuir_Circulation `[full, secondary]`
12. Nayak, A. R., McFarland, M. N., Sullivan, J. M. and Twardowski, M. S. 2018. Evidence for ubiquitous preferential particle orientation in representative oceanic shear flows. Limnol. Oceanogr. 63(1):122-143. https://pmc.ncbi.nlm.nih.gov/articles/PMC5812062 `[full, partial]`
13. Wikipedia, "Rotational diffusion". https://en.wikipedia.org/wiki/Rotational_diffusion `[full, secondary]`
14. Cencini, M., Franchino, M., Santamaria, F. and Boffetta, G. 2015. Centripetal focusing of gyrotactic phytoplankton in solid-body rotation. arXiv:1511.01255. https://ar5iv.labs.arxiv.org/html/1511.01255 `[full]`
15. Basterretxea, G., Font-Munoz, J. S. and Tuval, I. 2020. Phytoplankton orientation in a turbulent ocean: a microscale perspective. Front. Mar. Sci. 7:185. https://www.frontiersin.org/journals/marine-science/articles/10.3389/fmars.2020.00185/full `[full, partial; no numbers returned]`
16. Marcos et al. 2011. Microbial alignment in flow changes ocean light climate. PNAS 108(10):3860-3864. https://pubmed.ncbi.nlm.nih.gov/21368125/ `[snippet]`
17. Denman, K. L. and Gargett, A. E. 1983. Time and space scales of vertical mixing and advection of phytoplankton in the upper ocean. Limnol. Oceanogr. 28(5):801-815. https://www.scilit.net/publications/20d1be6365b8204513f73e9675c08e71 (403; abstract from search summary) `[abstract]`
18. Tergolina, V. B., Calzavarini, E., Mompean, G. and Berti, S. Effects of large-scale advection and small-scale turbulent diffusion on vertical phytoplankton dynamics. arXiv:2109.11236. https://arxiv.org/abs/2109.11236 `[abstract]`
19. Somero, J. R., Basovich, A. and Paterson, E. G. 2018. Structure and persistence of ship wakes and the role of Langmuir-type circulations. arXiv:1807.00441. https://arxiv.org/abs/1807.00441 `[abstract]` (surface currents persist "tens of kilometers" through Langmuir-type circulation; no time given)
20. Dommermuth, D. G. et al. Direct simulations of wind-driven breaking ocean waves with data assimilation. arXiv:1410.0418. https://arxiv.org/abs/1410.0418 `[abstract]` (length and time scales of Langmuir cells "increase away from the free surface")
21. Basovich, A., Wall, D. and Paterson, E. A new mechanism for generation of Langmuir circulations. arXiv:2309.10854. https://arxiv.org/abs/2309.10854 `[abstract]`

---

## Added by the lead, 5 Dec 2026: what was read, and what it means beside our world

**Why the note was asked for.** World C's second span (E027) showed that over 126,000 steps
the living descend from about 70 pieces that hold the top rows at the two places where the
surface water parts, each the upper daughter at every division. Two things in our water
are fixed for ever: where the surface water parts, and the direction a unit points. Law
L11's page lists both "a flow that changes in time" and "the turning of a piece by the
water" as not yet included.

**What the lead read.** The note whole. Of its sources one, in the browser, in the parts
that bear on turning: Nayak, McFarland, Sullivan and Twardowski 2018 (PMC5812062). Its
own sentences: peaks of preferred orientation "were present at regions of very low
in-plane shear (< 0.03 s-1)"; "near random orientation was the norm in regions of high
in-plane shear areas, e.g., > 0.1 s-1, within the top 3 m" of two stations; the smallest
eddies were 0.8 to 1.5 mm, and most phytoplankton "reside below this length scale, and
thus experience a laminar shear"; the authors take 0.1 a second as a representative
shear. The water was a sheltered coastal sound with weak turbulence. Everything in part A
(the rolls) is from abstracts and summaries and was not read by the lead, so by rule 9.2
no number of part A decides anything; its direction is used below and marked.

**Beside our world, in generations** (the lead's arithmetic; the real figures of the
rolls are unread at their source):

| | Real water | Our world C | Our world of E025 |
|---|---|---|---|
| Time between divisions | hours to a day | about 1,500 steps | about 1,750 steps |
| A round cell turned once by the water | 2 to 7 minutes at a shear of 0.1 to 0.03 a second (read): tens to hundreds of turns in a generation | never (no law turns a free piece) | never |
| The pattern of the surface rolls | merges and re-forms within tens of minutes (abstracts): many times in a generation | fixed for ever | fixed for ever |
| Water going once round a roll | minutes (a few centimetres a second over about ten metres; abstracts): hundreds of rounds in a generation | the surface water at its fastest moves 0.00094 of a cell a step: half a roll's width in about 100,000 steps, some 67 generations | 0.0038 of a cell a step: about 17 generations |

So real plankton of the mixed layer are stirred through it many times in one generation
and keep neither a place nor a direction from parent to offspring. Ours keep both for
tens to hundreds of generations. That is the root of the belt (E025, E026, E027) and of
the permanent breeders, and it is the same mismatch plan check 4 named when it found
that a piece sinks one radius in about a doubling: our generation is very short for the
speeds at which our water can carry a piece.

**What our laws allow, as limits and not as proposals.** The water may carry a piece at
most a hundred and twenty-eighth of a cell a step (law L11's first limit, which is law
L2's limit of an eighth of a radius for the smallest piece): at that limit, 12 cells in
a generation. So no flow within the laws can stir the lit layer (16 to 48 rows) in one
generation, and a random walk at that step would move a piece a third of a cell in a
generation. Turning has no such limit: a direction can change at any rate.

**Candidates for plan check 11, not decisions.**

1. **Direction.** In real water a free cell's direction at its division is unrelated to
   its parent's at the last one. The nearest statement of that in our laws is that a
   free piece's axis does not pass to the next division: turned steadily by a law, or
   drawn afresh from the world's own random numbers. E029 says first whether direction
   matters at all.
2. **Place.** A flow whose sources move (the rolls drifting along the surface) would stop
   any place being a source for ever. It would not stir the layer in a generation; it
   would only put the time for a place to change on the scale of tens of generations.
3. **The generation.** Om closed its length on 4 Dec and it is not put to him again. The
   lead notes only that every remedy within the laws works on the scale of many
   generations, not one.
4. Whether selection can act at all where breeders are never replaced is the question
   step 2 exists to ask. It may be that the honest course is to state the mismatch, run
   step 2's instruments in the world as it is and in a world with directions drawn
   afresh, and let their agreement or disagreement show what the mismatch costs.

**Not found, and wanted before a flow that changes in time is written:** a measured
lifetime and drift of one roll, read at its source (Thorpe 2004 and Weller and Price 1988
could not be opened by the reader; the lead tries them by every route first).

## Added by the lead, 5 Dec 2026 (second reading): how fast shear turns a cell, at its source

**Read in the browser:** Karp-Boss and Jumars 1998, "Motion of diatom chains in steady
shear flow", Limnology and Oceanography 43(8), 1767 to 1773, its first two pages (the
introduction, the theory and figure 1; the methods and results were not read). Jeffery
1922 itself could not be opened (the Royal Society's page stops at a check for automated
visitors, which was left alone).

What it says, in its own words and equation:

- "The flow field to which a small phytoplankter is exposed in turbulent water is a
  laminar shear (Lazier and Mann 1989). Such a flow would, in general, cause the
  phytoplankter to both translate and rotate."
- Its equation 1, given as Jeffery's (1922): the period of rotation of a rigid spheroid
  of axis ratio `r` in a simple shear of rate `G` is `T = (2 pi / G) (r + 1/r)`. "The
  period of rotation has a minimum at r = 1; a perfect sphere rotates faster than any
  other rigid spheroid." For a sphere `T = 4 pi / G`.
- "Empirical studies with spheres show excellent agreement with Eq. 1 (Trevelyan and
  Mason 1951)." Both diatoms "underwent periodic rotation upon exposure to a simple shear
  flow, as predicted by theory", with periods shorter than the theory's for rigid
  spheroids of the same axis ratio.

**The lead's arithmetic from it.** With the shear rates of Nayak 2018 (0.03 to 0.1 a
second), a round cell turns once in 126 to 419 seconds. In one generation of 40 minutes
to a day (note 83's 40 to 147 minutes for a bacterium; hours to a day for plankton) that
is about 6 to 700 turns.

**The same for our own water.** World C's flow is law L11's rolls,
`psi = i (cw - i) j (cd - j)^2 >> cs` with `cw` 126, `cd` 256, `cs` 17 and a step of the
water worth `2^-21` of `psi`. Its greatest shear is at the surface in the middle of a
roll: `63 x 63 x 4 x 256 / 2^17 / 2^21` = 0.0000148 a step. A round piece in it would
turn at half that, once in about 850,000 steps: **once in some 570 generations**, against
6 to 700 times in one generation in real water. The turning real cells feel comes from
shear at scales far below one of our cells, which our water does not hold. So a law that
turned a piece by our own flow would be true to the equation and would change nothing;
what real water does to a free cell, at the scale we resolve, is that its direction at
one division is unrelated to its direction at the last.
