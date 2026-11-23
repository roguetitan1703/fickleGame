# Fickle

A world built from quantities, not types. Nothing in the simulation is a "forest" or a "desert":
each cell holds height, water, heat, soil moisture and nutrients, and each kind of plant is eight
numbers. Rivers, dry sides of mountains, snow lines, forests and fires are what those add up to.

Status: stage 1 (land and plants). Animals and minds are not built yet. See `docs/DESIGN.md` for
the laws, the stages and the bars each stage has to clear.

## Layout

| Folder | What it is |
|---|---|
| `core/` | The simulation. No dependencies, no graphics. The same world code always replays to the same world. |
| `cli/` | Runs worlds with nobody watching, saves pictures, and scores worlds against the stage's bars. |
| `web/` | The browser version: brushes, lenses, dials and fork. |
| `docs/` | The design. |

## Run it

You need Rust (https://rustup.rs).

```sh
# Grow one world for 60 years and save a picture through every lens (PPM files in out/).
cargo run --release -p fickle -- run --seed 7 --years 60 --out out

# What if the sun were stronger and the air had no oxygen to burn with?
cargo run --release -p fickle -- run --seed 7 --years 60 --sun 1.3 --oxygen 0.1

# Grow several worlds unattended and print the report card.
cargo run --release -p fickle -- check --worlds 8 --years 50

# Build and serve the browser version, then open http://localhost:8080
rustup target add wasm32-unknown-unknown
./build-web.sh
python3 -m http.server -d web 8080
```

## In the browser

- **See**: switch lens to view the same world through heat, moisture, nutrients, the air, plant
  height, or plant kinds.
- **Hand**: brushes change quantities. Raise or lower ground, add or drain water, add heat or cold,
  strike lightning, feed the soil, change the ground material, plant a kind, clear plants.
- **Dials**: the star's strength and radiation, oxygen, sea level, strength of seasons. They can be
  turned while the world runs.
- **Fork**: split the world into two identical copies, change one thing in one of them, and watch
  them drift apart side by side.
- **Look**: click a cell to see every quantity there, what grows, and what is holding it back.
