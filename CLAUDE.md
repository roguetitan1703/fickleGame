# Fickle: notes for Claude

Read `docs/vision/README.md` first. It is the index of the current statement of what Fickle is
(owner, 2 Dec 2026). Then read `docs/vision/1-purpose.md`, `8-concepts.md` and `7-open-questions.md`:
the purpose, what is already understood, and what is not. Read the other vision files when the work
touches them, and keep to the rules in the index when changing any of them.

The current documents are five folders: `docs/vision/`, `docs/plan/` (the steps, and in
`plan/checks/` where the work stands against them), `docs/spec/` (the choices that are ours;
`laws.md` holds each law as arithmetic), `docs/experiments/` and `docs/research/`.
`docs/README.md` says what each holds.

Everything in `docs/history/` (HANDOVER, STORY, DESIGN, ENGINE, LIFE, VERTICALS, WANTS, KERNEL,
KERNEL-SPEC, LOG and the rest, and research notes 19 to 45) describes the earlier approach and the
code written for it. The owner decided on 2 Dec 2026 that the vision is **not based on** that
work. Those files are history: read one to learn what was tried, never to decide what to do.

The same holds for the existing code (`core`, `pen`): it is not a basis for the vision. The working
rules below apply when that code is touched.

## How the owner wants work split (said 23 Nov 2026)

- Keep thinking, planning, design and anything with stakes for yourself. Do not hand those to a
  smaller model.
- Delegate the execution. The owner said plainly (24 Nov 2026) that the lead should command the
  creative direction and the logic and not work like a labourer: write the spec, the expected
  results and the checks yourself, hand the building and running to a smaller model (Sonnet),
  then read the numbers and decide. The cost the owner cares about is the lead's output volume.
- The creative side is the lead's own work, not a worker's (said 23 Nov 2026: "I want the creative
  side of Fable, not any worker"). The lead draws the pixel art (`web/art.js`), designs the
  interface and judges every screenshot. Workers build the engine that shows it and run things.
- Design choices are never a worker's (owner, 24 Nov 2026: "you do the thinking work, don't ask an agent
  to do the thinking work"). Rules, formulas' shapes, what a body or mind is made of: the lead
  writes them down first. A worker may pick data layouts and tune marked constants.
- Give a worker the decisions already made, what it must not change, and what to report back.
  Ask for numbers, not interpretation.

## Seeing what happened

The lead must be able to see events, metrics over time and by area, and infer loops and problems
without watching the screen. Use `fickle observe` and `fickle dials` (see `core/src/telemetry.rs`)
and write expectations down before running, so a mismatch is visible.

## Working rules

- The core has no dependencies and must stay repeatable: the same world code and the same inputs
  give the same world. Use `World::rng`, never platform randomness, and avoid `sin`, `exp` and
  similar in the simulation.
- Quantities, not types. Rules read properties, never names. Every trait has a cost.
- After a change to the simulation, run `cargo run --release -p fickle -- check` and look at a
  saved picture (`run --out out`) before calling it done.
- `./build-web.sh` rebuilds the browser version into `web/fickle.wasm` (not committed).
- Write for the owner in plain language. Internal names stay in the code.
