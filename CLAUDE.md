# Fickle: notes for Claude

Read `docs/HANDOVER.md` first (the goal in full, what failed, the assumptions to question), then
`docs/STORY.md` (how the owner's idea formed, in their words).

Read `docs/DESIGN.md`, `docs/ENGINE.md`, `docs/LIFE.md`, `docs/VERTICALS.md`, `docs/WANTS.md` and `docs/KERNEL.md` with `docs/KERNEL-SPEC.md` (the single design and its worked-out rules; they win where files disagree) before changing anything. It holds the laws, layers, stages and the bars each
stage must clear. Update it in the same commit when the design changes.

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
