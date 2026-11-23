# Fickle: notes for Claude

Read `docs/DESIGN.md` before changing anything. It holds the laws, layers, stages and the bars each
stage must clear. Update it in the same commit when the design changes.

## How the owner wants work split (said 23 Nov 2026)

- Keep thinking, planning, design and anything with stakes for yourself. Do not hand those to a
  smaller model.
- A smaller model (Sonnet) may be used for cheap mechanical work such as writing out text, and
  only when that is actually more efficient. The cost the owner cares about is output volume.

## Working rules

- The core has no dependencies and must stay repeatable: the same world code and the same inputs
  give the same world. Use `World::rng`, never platform randomness, and avoid `sin`, `exp` and
  similar in the simulation.
- Quantities, not types. Rules read properties, never names. Every trait has a cost.
- After a change to the simulation, run `cargo run --release -p fickle -- check` and look at a
  saved picture (`run --out out`) before calling it done.
- `./build-web.sh` rebuilds the browser version into `web/fickle.wasm` (not committed).
- Write for the owner in plain language. Internal names stay in the code.
