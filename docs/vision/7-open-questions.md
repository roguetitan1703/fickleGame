# 7. Open questions

**Every question, undecided choice and tension, in one place, each with an identifier.** Nothing leaves
this file by being forgotten. A question is closed only by evidence or by Om's decision, and then it
moves to the resolved list at the end.

Other files refer to these by identifier and do not restate them.

## A. The central unknowns

| # | Question | Why it matters | What is known |
|---|---|---|---|
| **Q1** | Can a unit's function be given by physical properties with no list of types? | Without it, nothing outside our vocabulary of functions can arise | Not shown. In every study of sensor evolution read, the quantity sensed could not vary. A route is Argued (67) |
| **Q2** | Can feeding, harm and defence follow from properties of tissue alone? | Without it there is a written rule of who consumes whom | Not shown. Every simulation fixed a food class, a kill rule or a size-ratio formula (68) |
| **Q3** | What does it cost to run developing, behaving organisms at the numbers selection needs, and can it be exactly repeatable at that speed? | Selection needs thousands breeding over many generations | Nobody reports it. Largest neural-agent world about 60,000 on one data-centre graphics processor, not repeatable (65). A second search found no cost figure for developing many-celled organisms with a network in each unit, and no artificial-life system that states bit-for-bit repeatability. Identical results across machines are Demonstrated for two floating-point physics engines under stated restrictions (72). So the cost has to be measured by us. First figure (E001, 2 Dec): spreading of one dissolved species costs one update per cell per step, at 19 million updates per second on one core and 83 million on six, in integer arithmetic not yet made fast. Made fast with identical results (E002): 150 million on one core, 447 million on six threads, where memory and not computation is now the limit (an inference; E003's side measurement did not settle it). On the graphics card (E003): this PC's GTX 1650 and the processor's own graphics part both give the processor's result bit for bit, so exact repeatability survives on a card for this law; 1.3 billion updates per second with 8 species held in a cell, and between 0.6 and 7.9 billion as that number goes from 16 to 2. With each species in its own block of memory the card gives about 9.6 billion at any number of species, 17 times the processor on six threads, with the same result. Moving the amounts to the card and back costs more than a step. One world divided between this PC's two graphics parts gives identical results at every cut but is slower than the GTX 1650 alone (E008: best cut 14 to 22% below; the exchange at the join costs 0.7 ms a step and the second part can add at most 16 to 19%), so on this PC the second part is given a separate world; two cards of equal speed are not tested |
| **Q4** | How few units can an organism have and still differentiate and form arrangements that do something? | Sets the cost of everything | Precedents run from 10 to 1,000 units, all with listed unit functions (67) |
| **Q5** | How robust is development to mutation? | If most changes break the body, there is nothing to select | One informal test: of 32 mutants about 5 not viable, judged by eye |
| **Q6** | What delimits one organism, and what counts as its reproduction, when units can attach, separate or merge? | The recorder cannot count organisms or births without it | Biology has criteria but no validated measure. Every simulation set it by rule (68) |

| **Q30** | By what test, applicable by someone outside the project, does a unit with "no types" differ from a list of sensor types written as numbers? And what observation could an engine with listed sensors not produce? | Without it Q1 and Q2 can be answered yes by wording alone | Raised by the outside review of the plan (73). Seven tests are proposed in `docs/spec/01-tests.md`; none is tried. The second half has no answer that can be proved: a listed engine could be written afterwards to reproduce any one observation |
| **Q31** | Can evolution in our world change its chemistry? Genes in nature code for molecules, so new substances and new reactions arise. In the specification genes only regulate a fixed set of transformations and eight fixed compounds | Much of the variety of single-celled life is chemical. Om, 2 Dec: is the design biased toward physics? | Raised by Om and accepted by the lead. A chemistry in which new substances are composed was not chosen: no study found shows it gives more than a fixed one, and its cost multiplies with each level (71, K39). Open |

## B. Choices that are ours to make, and are not made

A proposal for each of Q8, Q10, Q11, Q12, Q13 and Q15, and for Q20, Q3 and Q30, is written in
`docs/spec/` (2 Dec). Each stays open here until Om agrees its choice.

| # | Choice | What depends on it | What is known |
|---|---|---|---|
| **Q8** | What holds the mutation rate in a useful range? | Too low ends evolution; too high destroys heredity | An evolvable rate fell far below the useful level in one digital system (68) |
| **Q9** | How large is each world, and how are geological and biological time joined? | Whether "a planet" survives as more than a name | Not known. A planet is ten million metres across and an organism about one |
| **Q10** | Which quantities propagate, and which substances and elements exist? A fixed list, or a generative chemistry? | The number of possible senses equals the number of quantities; limitation by elements needs more than one | Channels listed in 61. A generative lowest layer is Argued to be needed for openness (67). Read into (71): no matched comparison of a generative chemistry with a fixed list was found, so that it gives more sustained novelty is Not shown; nor was any system found in which organisms made and used a substance the designers had not listed. A closed list of ten species did give membranes, self-maintaining cells and division. The same authors who argue for a generative layer also argue that building many levels from the bottom costs exponentially more with each level (K39). Real ecological models track carbon, nitrogen and phosphorus in inorganic, living, dead and dissolved pools |
| **Q11** | The format of the genome and of the network in each unit | Each known format biases what appears | Ten alternatives discussed 2 Dec. Control by the same network that builds the body is reported harder to evolve (54) |
| **Q12** | How are reproduction from one parent and from two both made possible without our choosing (D7)? | Chapters 11, 13 and 22 | Read into (70). In nature one lineage often does both and changes mode on a cue of stress or crowding; exchange of genetic material can be separate from reproduction, as in bacteria. In every simulation opened, exchange between two genomes was an operation written by the designers, and only how often it was used evolved. Exchange arising from lower-level rules: Not shown. So "possible" will mean a capability we give the unit; which capability (fusion of two units, or passing segments on contact) and whether a reduction step is needed are undecided |
| **Q13** | How harsh is the world? | Too easy stops evolution; too hard ends it | Small changes in cost moved one system from no extinction to total (46). Setting it is tuning by us |
| **Q14** | How much signalling and plasticity does the first unit have? | Whether learning has to arise or only to grow | Proposed: acquired change is held as state, not as changed network (lead, 2 Dec) |
| **Q15** | How faithful must mechanics and the geometry of light be for arrangement to matter? | Chapter 8 | More fidelity also offers more simulator errors to exploit (65) |

## C. Joining the scales

| # | Question | What is known |
|---|---|---|
| **Q16** | Does a body carried as a few regions behave in the large world as the full body does? | Not tested anywhere. Reduction to one object loses function that depends on arrangement (69) |
| **Q17** | How often must full detail be consulted, and does keying a cache on measured responses work? | No general rate is known (69). Untested. Om, 4 Dec: the cache comes later; it is not designed now and nothing built now waits on it |
| **Q18** | How are producers represented across a planet, where individuals are impossible? | Aggregation has documented errors (65) |

## D. Evolution in our world

| # | Question | What is known |
|---|---|---|
| **Q19** | What keeps selection moving without going in circles, and what prevents one lineage excluding all others? | Arms races are reported to cycle (49). Coexistence mechanisms are known in nature (60) |
| **Q20** | What turns generations over: ageing, disease, being consumed? | Ageing and disease are not among the things built |
| **Q21** | How much does our format of development bias what appears? | Bias is real; absence of a form cannot by itself show it (68) |
| **Q22** | Will multicellularity stall at clumps? | Laboratory and digital experiments mostly did (56, 67) |

## E. Measurement

| # | Question | What is known |
|---|---|---|
| **Q23** | What do our measures return in a world where nothing evolves, or where only drift acts? Is there a measure of novelty that needs no prior list of kinds? How is form compared in a space nobody defined? | No such measure has been validated (49, 64) |
| **Q24** | How are adaptation, exploitation of simulator error, drift and developmental bias told apart? | Replay records give one instrument for exploitation (5.6) |
| **Q25** | How many replicate worlds make a finding? | At least twenty advised; five can give a false positive (65). The figure of twenty comes from reinforcement learning; none was found for evolutionary simulations. Twenty against twenty cannot tell an origin in fewer than five worlds from none (73) |

## F. Not yet discussed

| # | Question |
|---|---|
| **Q26** | What does a person watching see and do, and why would they return? |
| **Q27** | Could a simulated organism have moral standing, and what do we decide in advance? |
| **Q29** | Is the order of chapters right? Being consumed may be what drives units to stay together, making chapters 5 and 6 one step; fast signalling may arise before body form. |

## G. Tensions inside the vision

These are not questions with an answer. They are pairs of things we want that pull against each other.

| # | Tension |
|---|---|
| **T0** | **The main one.** Interaction at the level of units, of organisms and of the planet cannot all be computed at once. |
| T1 | No rule toward an outcome, yet we choose the physics, the format and what is placed at the start. |
| T2 | Open-ended, yet computed: openness is by combination and arrangement within fixed physics. |
| T3 | Two-way coupling of organisms and environment, yet processes switched off. |
| T4 | Unspecified, yet legible: the less we specify, the harder it is to see and explain. |
| T5 | Plasticity lets bodies evolve, yet can hide traits from selection or be lost. |
| T6 | What is placed at the start must be able to live, yet leave room. |
| T7 | A world too easy stops evolution; too hard ends it. |
| T8 | One history is not evidence; twenty cost twenty times as much. |
| T9 | Physics faithful enough for structure to matter also offers more errors to exploit. |
| T10 | Many individuals and many generations, yet detailed organisms. Part of T0; the cost is Q3. |
| T11 | A planet, yet organisms about a metre across, in space as well as in time. Part of T0; see Q9. |

## Resolved or corrected

| Date | What | Outcome |
|---|---|---|
| 2 Dec 2026 | Should the brain be trained toward surviving? | No. We conduct a simulation; nothing is trained (D2) |
| 2 Dec | Are starting animals designed by us? | No (D4) |
| 2 Dec | One parent or two? | Not ours to choose (D7); how is Q12 |
| 2 Dec | Stand-ins for parts of the engine, or processes on and off? | On and off (D9) |
| 2 Dec | Is the organism problem one problem? | No: an information part and a physical part (5.6) |
| 2 Dec | Has anyone simulated organisms of tens of units? | Yes, often (67). The lead had said no |
| 2 Dec | Has differentiation among identical units ever evolved? | Yes, for abstract digital cells (67). The lead had said no |
| 2 Dec | Is a separate genome necessary for heredity without limit? | Argued, not established (68). The lead had said necessary |
| 2 Dec | Are instinct and learning one set of connections? | No: shared outputs, separate inputs (53) |
| 2 Dec | Q28: the plan of building, and how we work | `docs/plan/README.md`, agreed by Om; reviewed when a mistake is found or the work is stuck |
| 4 Dec | Q7: what is placed at the start | One self-reproducing unit, and nothing else alive (Om, 4 Dec: "start with one self-reproducing unit"). Its starting state is written in `docs/spec/08-what-is-placed.md` and fixed when step 2 builds the unit |

## Change log

- 2 Dec 2026: created from `docs/VISION.md` draft 2 sections 11-13 and everything left open in the
  discussion. Q12 and Q29 are new.
- 2 Dec 2026: Q3 updated from note 72. Q30 added and Q25 updated from the outside review (73).
- 2 Dec 2026: Q12 updated from note 70.
- 2 Dec 2026: Q10 updated from note 71.
- 2 Dec 2026: Q31 added on Om's challenge; Q30 updated for the seven tests.
- 2 Dec 2026: Q3 updated from E003 (the graphics card).
- 2 Dec 2026: Q3 updated from E008 (one world divided between the two graphics parts: identical, not faster on this PC).
- 4 Dec 2026: Q7 moved to the resolved list on Om's word (one self-reproducing unit). Q17: Om's word that the cache comes later.
