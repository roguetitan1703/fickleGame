# Experiments

Each experiment has one file, written and committed before it runs: the question, what is built,
the checks or controls, the predictions, the pass line, what a no would mean. The result is added
to the same file afterwards and nothing above it is changed. See the plan, section 4.

**This table is the measure of progress.**

| # | Step | Question | Written | Verdict |
|---|---|---|---|---|
| [E001](E001-run-tools-and-empty-water.md) | 1a | Can a world of integers conserve exactly, repeat exactly, be saved and branched, and run fast enough? | 2 Dec 2026 | **Yes on one machine** (specification draft 2, engine ca76662): 11 of 12 checks pass; the second-machine check not run. 19 million updates per second per core |
| [E002](E002-spreading-made-faster.md) | 1a | Can the same law be computed several times faster with every result unchanged? | 2 Dec 2026 | **Yes** (engine 7f4f9b0): every fingerprint of E001 unchanged; 150 million updates per second on one core, 7.8 times E001; 447 million on six threads |
| [E003](E003-spreading-on-the-graphics-card.md) | 1a, graphics card | Does the graphics card compute the same law with identical results, and how fast? | 2 Dec 2026 | **Yes** (program 9228392): the GTX 1650 and the processor's own graphics part both give the processor's fingerprints exactly. 1.3 billion updates per second with 8 species in a cell; between 0.6 and 7.9 billion depending on that number. Follow-up: with each species in its own block of memory, 9.6 billion at any number of species, same fingerprints. Two predictions wrong |
| [E004](E004-pieces-of-matter-in-water.md) | 1b | Does law L2 (pieces of matter: weight, the water's resistance, contact) do in the engine what was worked by hand, repeat exactly, and run fast enough? | 2 Dec 2026 | **Yes on one machine** (engine b056cc7 with one correction): all 16 checks pass with the figures worked by hand; identical to the lead's separate program in 13 comparisons; 3.8 million piece updates per second on one core with seven neighbours each |
| [E005](E005-the-processor-with-species-apart.md) | 1a | Does the processor gain from holding each species in its own block of memory, and from keeping its threads running? | 2 Dec 2026 | **Yes for the layout** (programs 61a5843, 19f0011): 1.1 thousand million updates per second on six threads, twice the engine, identical results; with overflow checks put back the gain stays. Six threads give 3 times one, not the 4 predicted |
| [E006](E006-the-engine-with-species-apart.md) | 1a | Can the engine take that layout and kept threads with every result unchanged? | 2 Dec 2026 | **Yes, with one fault to fix** (engine c20bbb5): every fingerprint unchanged; files saved before the change load and save byte for byte; about 1,000 million updates per second on six threads, twice before. A run would hang, not stop, on an error in one thread |
| [E007](E007-bonds-between-pieces.md) | 1b | Does law L3 (bonds between pieces, and turning) do in the engine what was worked by hand, with forces equal and opposite, and repeat exactly? | 2 Dec 2026 | Not yet run |
| [E008](E008-one-world-on-two-cards.md) | 1a, graphics card | Can one world be computed by the two graphics parts together, identically, and faster than one? | 2 Dec 2026 | **Identical: yes. Faster: no** (best cut 14 to 22% below the GTX 1650 alone; the exchange costs 0.7 ms a step and the second part can add at most 16 to 19%) |
| [E009](E009-pieces-and-the-water.md) | 1b | Does law L4 (matter in the way of what spreads, and exchange between a piece and the water) give the figures worked by hand, conserve exactly, and close a ring of touching pieces completely? | 2 Dec 2026 | Not yet run |
| [E010](E010-pieces-on-the-graphics-card.md) | 1a, graphics card | Does a graphics card compute law L2 (pieces of matter) with results identical to the engine, with nothing leaving the card during a run, and how fast? | 2 Dec 2026 | Not yet run |
