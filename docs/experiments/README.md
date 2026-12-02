# Experiments

Each experiment has one file, written and committed before it runs: the question, what is built,
the checks or controls, the predictions, the pass line, what a no would mean. The result is added
to the same file afterwards and nothing above it is changed. See the plan, section 4.

**This table is the measure of progress.**

| # | Step | Question | Written | Verdict |
|---|---|---|---|---|
| [E001](E001-run-tools-and-empty-water.md) | 1a | Can a world of integers conserve exactly, repeat exactly, be saved and branched, and run fast enough? | 2 Dec 2026 | **Yes on one machine** (specification draft 2, engine ca76662): 11 of 12 checks pass; the second-machine check not run. 19 million updates per second per core |
| [E002](E002-spreading-made-faster.md) | 1a | Can the same law be computed several times faster with every result unchanged? | 2 Dec 2026 | **Yes** (engine 7f4f9b0): every fingerprint of E001 unchanged; 150 million updates per second on one core, 7.8 times E001; 447 million on six threads |
| [E003](E003-spreading-on-the-graphics-card.md) | 1a, graphics card | Does the graphics card compute the same law with identical results, and how fast? | 2 Dec 2026 | Not yet run |
