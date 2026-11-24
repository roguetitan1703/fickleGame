# Handover (written 24 Nov 2026, before the conversation was compacted)

Read `CLAUDE.md`, then `docs/DESIGN.md`, then `docs/ART.md`. This file is the state of play.

## Who and what

The owner is building Fickle for fun, not commercially: a top-down world sandbox in the spirit of
WorldBox but built from quantities, aiming eventually at animals, minds and their own inventions.
They change direction when shown something better, they are ambitious, and they want honesty about
limits. Earlier prototypes in this conversation (a small-planet town, an isometric civilisation
game) were dropped; do not revive them.

## How the owner wants the lead to work

- Think, design and decide yourself. Delegate the building and running to workers, then read the
  results critically. They were emphatic about this.
- Write expectations down before running anything, so a mismatch shows.
- High standard on visuals from day one. Look at screenshots yourself before showing anything.
- Plain language, short messages, no jargon.

## What exists (all on `main`)

- `core/`: land, water cycle, heat, soil, nutrients, plants as bodies in real units (see LIFE.md, "Plants as built"), fire, dials, brushes,
  lenses, observer names, ledger. Repeatable from a world code.
- `cli/`: `run` (pictures), `check` (report card). Last card: 9 of 10 bars pass on 6 worlds.
- `web/`: browser viewer with brushes, lenses, dials, fork, overview map, and plants drawn one by
  one when zoomed in. Published at https://claude.ai/artifact/RCVoDuMB98S4cGNYZAxLkt (publish
  `fickle.html` made from the `<!--page-->` blocks of `web/index.html`, with `fickle.wasm` as a
  supporting file of type application/wasm).

## The owner's latest feedback (not yet addressed)

1. It cannot be used on a phone: the panels do not collapse.
2. They do not like the visuals at all. They want high-quality pixel art, one authored pattern per
   kind. See `docs/ART.md`.
3. The control panel is a mess. Rebuild it properly.
4. They do not know what to look at. The game must tell them what is happening and what to try.
5. Earlier: winter ice "freezes at the edges and goes back in summer". Unknown whether that is the
   cold pole behaving as designed or an artefact at the map border. The observatory measures it.

## Work in flight

- **Observatory worker** (Sonnet): building `core/src/telemetry.rs`, `fickle observe` and
  `fickle dials` in the main checkout. Spec and the 15 dial expectations are in the conversation;
  the worker's report will list PASS or MISMATCH for each. It commits locally and does not push. A
  snapshot of its unfinished files is on branch `wip-observatory`. When it reports: confirm the
  fingerprint for `run --seed 7 --years 3` is unchanged, read the findings, decide fixes, then push.
- **Pixel art and interface worker**: working in its own worktree on branch `pixel-art`, following
  `docs/ART.md`. Screenshots go to `/home/user/ficklegame/out/pixel/`. When it reports: look at the
  screenshots and reject what is not good enough before merging or publishing.

## Next, in order

1. Review both workers' results. Fix what the observatory shows is wrong.
2. Publish the pixel-art viewer once it meets the standard; add the events feed and "Try this".
3. Make worlds differ more (the same few plant kinds lead in most worlds).
4. Rewrite the regrowth check to measure plant mass.
5. Stage 2: animals.

## Known weak points

Speed (about 800 days a second natively, 1.7 ms a day in the browser); the sea is held level by
rule; no erosion; nutrients washed away leave the world; fire frequency is untuned against anything
real; the published link was tested locally, not on the hosted page or a phone.
