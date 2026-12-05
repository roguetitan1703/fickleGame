# 9. Sources, and how far each can be trusted

This file holds the grades of evidence, the index of research notes with their reliability, and the
corrections made so far. It draws no conclusions; those are in [8-concepts.md](8-concepts.md).

## 9.1 Grades of evidence

| Grade | Meaning |
|---|---|
| **Established** | Standard science, read in primary sources or textbooks |
| **Demonstrated** | Shown in at least one published simulation or experiment |
| **Argued** | Proposed with reasons; not shown |
| **Not shown** | We looked and found no demonstration |

"Not shown" means our readers did not find it. It does not mean it does not exist.

## 9.2 How the notes were made, and what that limits

- The notes in `docs/research/` were written by reader agents, not by the lead. Each statement in a
  note is marked by how the reader got it: read in the source, seen only in a search snippet, or
  recalled from memory.
- Several readers were blocked from journals and fell back on encyclopaedia pages. From note 66 on,
  readers used the browser and open full texts, and those notes rest mainly on primary papers.
- **Agreement between notes is not verification.** Two notes can repeat the same secondary source.
- **Rule.** Before a claim graded Established or Demonstrated is used to decide anything, its primary
  source is read by the lead.

## 9.3 Notes written for this vision (2 Dec 2026)

| Note | Subject | Rests mainly on primary sources? |
|---|---|---|
| 46 | Learning combined with heredity in simulated populations | Not assessed |
| 47 | Real nervous systems built for survival | Not assessed |
| 48 | Genomes that encode both body and nervous system | Not assessed |
| 49 | Open-endedness, and how to observe what is new | Not assessed |
| 50 | Food chains and hunting in groups | Not assessed |
| 51 | How genes build bodies | **No** |
| 52 | Artificial bodies made from building blocks | Not assessed |
| 53 | Instinct and learning: one system or several | Not assessed |
| 54 | Gene regulation that both builds and behaves (the Protozoa paper) | **Yes** |
| 55 | Gene regulation and evolutionary developmental biology | **Yes** |
| 56 | From cells to bodies and societies | **Yes** |
| 57 | How a single cell lives and decides | In parts no |
| 58 | How evolution works and is measured | **No** |
| 59 | Planet, climate, geology and life | In parts no |
| 60 | Community ecology and energy flow | In parts no |
| 61 | What a world offers to sense and exploit | In parts no |
| 62 | Tissues, modules and the origin of neurons | Not assessed |
| 63 | Sex, life history, parasites and ageing | In parts no |
| 64 | Map of the fields, and 32 questions we had not asked | Not assessed |
| 65 | Simulating many organisms over deep time | Not assessed |
| 66 | The minimal living system, and what to place at the start | **Yes** |
| 67 | New primitives, and organisms made of units | **Yes** |
| 68 | Interaction, individuality, heredity and feedback | **Yes** |
| 69 | Multi-resolution simulation and cached interactions | **Yes** |
| 70 | Modes of reproduction and how they arise | In parts. 13 sources in full, among them the main experiments and the simulations; the cues that change the mode in each organism, and the snail studies, are from snippets only |
| 71 | Artificial chemistries and the matter of a simulated world | In parts. 23 sources in full or in their relevant sections; the standard review of the field (Dittrich et al. 2001) and Fontana and Buss 1994 were not opened and are reported from secondary summaries |
| 72 | Speed and exact repeatability of unit-based simulations | Mostly. 17 sources in full; web pages were read through an automatic extract, not the raw page; about 20 by abstract or snippet only |

Note 73 is not a source. It is the outside review of the plan of building, draft 1: twelve
findings, all accepted at least in part, answered in draft 2 of `docs/plan/README.md`.

Note 74 is the outside review of the specification, draft 1: fourteen findings, among them one
error of physics by the lead, all answered in draft 2 of `docs/spec/`.

Papers read by the lead directly:

- Gerland, Moroz and Hwa 2002, "Physical constraints and functional characteristics of
  transcription factor–DNA interaction" (PNAS; PMC129390), read whole as text on 5 Dec for the
  law of heredity. Its equations are images and were not captured. Recorded at the end of note 86.

- Rillig and Antonovics 2019, "Microbial biospherics" (PNAS), on closed ecosystems, read as text
  from its PubMed Central page up to its section on evolution. Choices 3, 7 and 8 of the
  specification lean on it.

- Tiwary et al. 2025, on eye forms evolved under physically based optics.
- Jacobeen et al. 2018, "Cellular packing, mechanical stress and the evolution of multicellularity"
  (Nature Physics; PMC6853058): main text, the methods on fracture and the model, read 2 Dec for the
  law of adhesion. Recorded at the end of note 76.
- Patwa and Wahl 2008, "The fixation probability of beneficial mutations" (J. R. Soc. Interface), a
  review, read as text from its PubMed Central page: sections 2, 4, 6 and 7. Its equations are
  images and were not captured; the relations quoted in K25 are those written out in its text.

## 9.4 Earlier notes still drawn on (27-28 Nov 2026)

Written for the earlier approach. Their findings about real animals and about other people's systems
still hold; their recommendations for the old brain do not apply.

| Note | Subject |
|---|---|
| 01 | How long-lived artificial-animal systems store instincts and learn |
| 02 | What real animals can do, and the cheapest mechanism proposed for each ability |
| 03 | Whole-animal architectures |
| 04 | Body energy, world content, scale engineering, measures of success |
| 05 | Making things, and custom that survives |
| 06 | Signals that get meaning from use, knowing another, ranking urges |
| 07 | The recorder: how others found what is new and kept people watching |
| 08 | Deep time, joining scales, heredity that makes new kinds |
| 09 | Learning what follows what |
| 10 | Two candidate architectures for many needs |
| 11 | Inherited networks that rewire themselves; rule sets bred within a life |
| 12 | How a body budgets energy, water and heat over a life |
| 13 | A deep-learning brain against the alternatives |
| 14 | How a simulation like ours is judged |
| 15 | Needs beyond the body |
| 16 | Habit and foresight; test batteries for animal-like agents |
| 17 | Tyrrell (1993) on action selection |
| 18 | The brain as a circuit of parts |

Notes 19 to 45 are records of the earlier pen, its reviews and its audits. They are history, and
were moved to `docs/history/research/` on 3 Dec 2026.

## 9.5 Corrections

Kept so that the same error is not made twice.

| What was said | What reading showed | Source |
|---|---|---|
| Inherited values were measured to decay over generations | It was a prediction by the authors, not a measurement | 46 |
| Instinct and learning are one material | Inborn and learned pathways share outputs, not connections | 53 |
| Nobody has simulated organisms of tens of units | Done many times | 67 |
| Differentiation among identical units was shown by nobody | Shown for abstract digital cells | 67 |
| A separate genome is necessary for heredity without limit | Argued, not established | 68 |
| A variant with advantage `s` becomes established about `2s` of the time (used as a fixed target for calibration) | Holds only for Poisson-distributed offspring number; the general form divides by the variance in offspring number, and the value depends on how the advantage is gained. Confirmed in a primary review | 58, 73; Patwa and Wahl 2008 |
| Each mismatch in a regulator's site costs about 2 kT, as a measured figure | Measured: 1 to 3 kT, for three regulators of bacteriophages. About 2 kT is the value the authors' argument picks, not a measurement. That binding stops depending on sequence at 4 to 5 mismatches is a private communication | 86; Gerland, Moroz and Hwa 2002 |

## Change log

- 2 Dec 2026: created from `docs/VISION.md` draft 2 sections 0 and 14.
- 2 Dec 2026: note 72 added.
- 2 Dec 2026: notes 70 and 73 added; one correction added.
- 2 Dec 2026: note 71 added.
- 2 Dec 2026: Patwa and Wahl 2008 read by the lead; the correction on `2s` confirmed.
- 2 Dec 2026: note 74 and Rillig and Antonovics 2019 added.
- 2 Dec 2026: note 76 and Jacobeen et al. 2018 added.
- 2 Dec 2026: note 77 added (engines on graphics cards: structure, reported speed, repeatability, toolkits, two cards), with the lead's reading at its end.
- 3 Dec 2026: note 78 added (how dissolved matter reaches cells: one cell, a clump, a sealed space, direct channels, and how simulations join cells to a grid), with the lead's reading at its end.
- 3 Dec 2026: note 79 added (energy and the chemistry of living: what transformations keep and lose, the cost of building and of staying alive, oxidation and decay without life, what cells are made of, how simulations account for energy), with the lead's reading at its end. No source in it was read as full text.
- 3 Dec 2026: notes 80 (light in water and how cells use it) and 81 (how dead matter returns: self-digestion, the routes of return in water, enzymes released outside the cell, one kind alone in a closed vessel) added. No source in either was read as full text; the lead's reading of each is added at its end when it is done.
- 4 Dec 2026: notes 82 (heat in water and in living things), 83 (how a cell's make-up sets its properties) and 84 (cell division and the circulation of water) added. No source in any of them was read as full text; note 84's part on circulation is thin. The lead's reading of each is added at its end when it is done.
- 4 Dec 2026: note 85 (small bodies in overturning water) added, for the law of circulation. It rests on extracts and search summaries throughout; Stommel 1949 was not read. The lead's reading is at its end.
- 5 Dec 2026: note 86 (the quantities of gene regulation in single cells: the input function of a gene, binding strength against mismatch, lifetimes and response times, costs, what a cell is made of, when a cell divides, regulation by the cell's own state) added, for the law of heredity. No source was read as full text; the growth cost of expression and the energy per gene were not found. The lead's reading is at its end.
- 5 Dec 2026: note 87 (evolved artificial genomes whose genes regulate one another: Banzhaf's network, Aevol, the Hogeweg group's virtual cells; and the rates and effects of mutation in single-celled organisms) added, for the law of heredity. It rests on extracts and search summaries throughout; Banzhaf 2003 and the regulated form of Aevol were not opened. The lead's reading is at its end.
- 5 Dec 2026: Gerland, Moroz and Hwa 2002 read whole by the lead; one correction added (2 kT a mismatch is argued, 1 to 3 kT is measured).
- 5 Dec 2026: note 88 (the energy cost of a gene by Lynch and Marinov 2015; measured effects of single mutations in single cells; Avida's rates) added, for the law of heredity. Nothing in it was read as raw text by the reader; Banzhaf 2003, Aevol with regulation and Lenski et al. 1999 were not reached. The lead read the main text of Lynch and Marinov 2015 (PMC4697398; its formulas and the figures inside them did not come through as text); his reading is at the note's end.
- 5 Dec 2026: note 89 (Banzhaf's regulatory network, Aevol and RAevol, Lenski et al. 1999, Robert et al. 2018) added, for the law of heredity. Only Knibbe et al. 2007 was read as full text, through a fetch tool; Banzhaf 2003, RAevol's model paper, Lenski 1999 and Robert 2018 were reached as abstracts or not at all. Nothing in it is graded above a candidate. The lead's reading is at its end.
- 5 Dec 2026: note 90 (populations in which only a zone reproduces: colony edges, flows with sources and sinks, source and sink populations; measures of effective size; where Avida and Aevol put a newborn) added, for plan check 9. Read by the lead through a fetch tool: Plummer, Benzi, Nelson and Toschi 2019 only. Its formula for the effective size is for a flow too weak to move the density and is not carried to our world. Nothing else in the note may decide anything until read. The lead's reading is at its end.
- 5 Dec 2026: Knibbe et al. 2007 read by the lead (the article's text through a fetch tool; figures 3 and 5 and the equations not readable). What evolution held in that model is the share of offspring unharmed at one over the offspring of the best organism (0.45 to 0.59 at the one strength of selection tabled). Recorded at the end of note 89. Robert et al. 2018 has an authors' copy on HAL that opens in the browser as a file to save.
- 5 Dec 2026: Robert et al. 2018 read by the lead from that copy (the article's four pages; the supplement not read). Point mutations only, with no selection acting: about 1% lethal, 0.3% cost over 30% of the growth rate, the rest cost 0.31% on average with a heavy tail; constant rates and no interaction. Recorded at the end of note 89.
- 5 Dec 2026: Waples 2016 (Heredity 117:241) and Engen, Lande and Saether 2005 (Genetics 170:941) read by the lead in the browser from the open copies, equations looked at as pictures: Hill's formula for effective size with overlapping generations, the haploid form `Ne = N / (sd2 T)`, the generation length as the mean age of parents of newborn offspring, and the assumptions of each. Neither formula is carried to our world (place and direction pass from parent to daughter). Hill 1972 and Felsenstein 1971 themselves are not read. Recorded at the end of note 90.
- 5 Dec 2026: note 91 (how real surface water moves and turns a cell: Langmuir circulation, shear and the rotation of small cells, the direction of division, mixing times) added, for plan check 11. Almost all of its part on the rolls is from abstracts and search summaries. Read by the lead in the browser: Nayak et al. 2018 only, in the parts on shear and orientation (shear under 0.03 a second where particles line up, over 0.1 where they do not; cells below the smallest eddies feel a laminar shear). The lead's comparison with our world, in generations, is at its end and is his own arithmetic.
- 5 Dec 2026: note 91, second reading by the lead in the browser: Karp-Boss and Jumars 1998 (Limnology and Oceanography 43(8)), first two pages only: a small cell in turbulent water feels a laminar shear and rotates; Jeffery's period for a spheroid of axis ratio r in a shear G, T = (2 pi / G)(r + 1/r), a sphere fastest; spheres agree with it by experiment. Jeffery 1922 itself was not opened. The lead's arithmetic: a round cell turns 6 to 700 times in a generation in real water, and would turn once in about 570 generations in world C's own flow.
- 5 Dec 2026: read by the lead in full in the browser, for law L12's cost of expression: Stoebel, Dean and Dykhuizen 2008 (Genetics 178:1653; PMC2278061). Constitutive expression of the lactose operon without lactose costs 10.28% a generation on glucose and 9.69% on succinate; the cost follows the amount made and is in the making (a protein tagged for breakdown costs the same; with the ribosome-binding site removed the cost is gone). Used as the anchor for the charge on expression (lead's notes of 5 Dec, morning); Dykhuizen 1978, which it cites, was not read.
- 5 Dec 2026: read by the lead in the browser at the source, for law L13's rate of change: Lee, Popodi, Tang and Foster 2012 (PNAS 109:E2774), the rates, the check on selection, small insertions and deletions and the opening of the discussion. Wild-type E. coli: 1.0 mutation in a thousand genomes a generation (0.87 and 1.14 in two sets); small insertions and deletions a tenth of that; without mismatch repair 150 times higher (0.15 a genome a generation). Large changes (duplications, deletions of genes) are not measured in it. Written into research note 87 as the lead's addition.
