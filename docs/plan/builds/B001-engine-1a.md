# Build plan B001: the engine, part 1a (run tools and empty water)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves experiment `docs/experiments/E001-run-tools-and-empty-water.md`
and law L1 in `docs/spec/laws.md`.

## Rules

- Work only inside a new folder `engine/` at the repository root. Touch nothing else: not the root
  `Cargo.toml`, not `docs/`, not `core/`, `pen/`, `cli/`, `lab/`, `web/`.
- Do not read or copy anything from `core/`, `pen/`, `cli/`, `lab/` or `web/`. The owner has decided
  the new engine is not based on existing code.
- No dependencies: the standard library only. No `unsafe`. **No floating-point numbers anywhere**
  (no `f32`, no `f64`, not even for timing).
- Build and test with the GNU toolchain; the default one cannot link on this PC:
  `cargo +stable-x86_64-pc-windows-gnu test --release --manifest-path engine/Cargo.toml -- --test-threads=1`
- Before building, check that fewer than two heavy jobs (cargo, rustc, node, chrome, blender) are
  already running on the PC. If two are, wait.

## Files

`engine/Cargo.toml`

```toml
[package]
name = "fickle-engine"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"

[[bin]]
name = "fe"
path = "src/bin/fe.rs"

[workspace]

[profile.release]
opt-level = 3
overflow-checks = true
```

`engine/.gitignore`: one line, `target/`.

`engine/src/lib.rs`: `#![forbid(unsafe_code)]` and the modules below.

### `engine/src/rnd.rs`

```rust
pub fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
pub fn rnd(seed: u64, a: u64, b: u64, c: u64) -> u64 {
    mix(mix(mix(mix(seed) ^ a) ^ b) ^ c)
}
```

### `engine/src/world.rs`

- `pub struct Params { pub width: u32, pub height: u32, pub species: u32, pub den: u64, pub num: Vec<u64>, pub seed: u64 }`
  Valid when `width >= 1`, `height >= 1`, `1 <= species <= 16`, `den > 0`, `num.len() == species`,
  and `8 * num[s] <= den` for every `s`. `Params::validate() -> Result<(), String>`.
- `pub const SPREAD: u32 = 1;`
- `pub struct World { pub params: Params, pub step: u64, pub processes: u32, pub cells: Vec<i64> }`
  `cells` has length `width * height * species`; the amount of species `s` at column `x`, row `y`
  is at index `(y * width + x) * species + s`. Row 0 is the top.
- `World::new(params) -> Result<World, String>`: all cells zero, `step = 0`, `processes = SPREAD`.
- `World::fill_uneven(&mut self, fill_max: u64)`: each cell gets `rnd(seed, x, y, s) % fill_max`.
- `World::put(&mut self, x, y, s, amount: i64)`: sets one cell.
- `World::total(&self, s) -> i128`, `World::min(&self) -> i64`.
- `World::advance(&mut self, threads: usize)`: one step.
  - If `processes & SPREAD == 0`: cells unchanged.
  - Otherwise, for every cell and species, reading only the old cells:
    `a = old[idx]`; for each neighbour that exists (left `(x + width - 1) % width`, right
    `(x + 1) % width`, up if `y > 0`, down if `y < height - 1`):
    `f = (num[s] as i128 * (a as i128 - old[n] as i128)) / den as i128` (Rust integer division,
    which rounds toward zero); `sum += f`. Then `new[idx] = (a as i128 - sum) as i64`.
    When `width` is 1 the left and right neighbours are the cell itself and contribute zero; when
    `width` is 2 they are the same cell counted twice. Both are intended.
  - Threads: split the rows into `threads` contiguous bands, band `i` holding rows
    `i * height / threads .. (i + 1) * height / threads`; use `std::thread::scope`; each band
    writes only its own part of `new` and reads `old` shared. `threads == 1` runs inline.
  - Then `step += 1`.

### `engine/src/save.rs` and `engine/src/hash.rs`

- The bytes of a state, in this order, all little-endian: the four bytes `FKW1`; `width` u32;
  `height` u32; `species` u32; `den` u64; each `num[s]` u64; `seed` u64; `step` u64; `processes`
  u32; then every cell as i64 in index order.
- `save(world, path)` writes exactly these bytes. `load(path)` reads them and validates.
- `fingerprint(world) -> u64`: FNV-1a 64-bit over exactly these bytes (offset basis
  `0xcbf29ce484222325`, prime `0x100000001b3`).

### `engine/src/expfile.rs`

A text file of `key = value` lines; `#` starts a comment; blank lines ignored; an unknown key is an
error. Keys: `width`, `height`, `species`, `den`, `num` (comma-separated, one per species), `seed`,
`fill` (`zero` or `uneven`), `fill_max`, and `put = x,y,s,amount` (may repeat).
`parse(path) -> Result<(Params, fill, fill_max, Vec<put>), String>` and
`build(path) -> Result<World, String>`.

### `engine/src/gate.rs`

`check(path) -> Result<String, String>`: runs `git ls-files --error-unmatch <path>` and
`git status --porcelain -- <path>`. Passes only if the first succeeds and the second prints
nothing. On pass returns the output of `git hash-object <path>`, trimmed.

### `engine/src/picture.rs`

`write_ppm(world, s, path)`: a binary PPM (`P6`), `width` by `height`, grey level
`amount * 255 / max` (integer; all zero if `max == 0`).

### `engine/src/bin/fe.rs`

Arguments parsed by hand.

- `fe gate --exp F`: prints `committed <hash>`, or a message and exit code 1.
- `fe new --exp F --out S`: gate first (refuse if it fails), then build and save.
- `fe run --in S --steps N [--threads T] [--off spread] --out S2`
- `fe hash --in S`: prints `fingerprint <16 hex digits>`, `step <n>`, one `total <s> <amount>` per
  species, and `min <amount>`.
- `fe picture --in S --species s --out P`
- `fe bench --width W --height H --species K --steps N --threads T`: builds a world with
  `den = 1024`, every `num = 64`, `seed = 1`, `fill_uneven(1_000_000_000_000)`; times `N` steps
  with `std::time::Instant`; prints `updates_per_second <n>` computed in integers as
  `W * H * K * N * 1_000_000_000 / elapsed_nanoseconds`.

### `engine/exp/e001.exp`

```
# E001, check 12: the fixed world for the second machine
width = 32
height = 16
species = 2
den = 1024
num = 128,32
seed = 7
fill = uneven
fill_max = 1000000000000
```

### `engine/tests/e001.rs`: the checks

| Check | World | Assert |
|---|---|---|
| c1, c2 | 64 by 48, 3 species, `den` 1024, `num` 128,64,16, seed 1, uneven to 1e12; 1,000 steps, 4 threads | After every step each `total(s)` equals its starting value, and `min() >= 0` |
| c3 | 1 wide, 3 high, 1 species, `den` 8, `num` 1; `put(0,0,0,80)` | After one step the column is 70, 10, 0; after two, 63, 16, 1 |
| c4 | 96 by 64, 2 species, `den` 1024, `num` 128,32, seed 2, uneven to 1e12; 500 steps | Fingerprints equal for 1, 2, 3, 6 and 12 threads |
| c5 | The c4 world, 4 threads | 300 steps, save, load, 200 steps: fingerprint equals 500 steps straight |
| c6 | The c4 world with `processes = 0`; 100 steps | Cells equal the starting cells; `step == 100` |
| c7 | 16 by 8, 1 species, `den` 8, `num` 1, seed 3, uneven to 1,000,000 | Run until a step changes no cell, at most 2,000,000 steps. It must stop. Then every pair of neighbours differs by less than 8. Print the step at which it stopped |
| c8 | 8 by 4, 1 species, `den` 8, `num` 1; `put(7,1,0,8000)`; one step | Cells (0,1), (6,1), (7,0), (7,2) hold 1000 each; (7,1) holds 4000; total 8000 |
| c9 | Any world | Save, load, save: the two files are byte-identical |
| c10 | | No file under `engine/src` contains `f32` or `f64` |
| c11 | | `gate::check` fails for a new uncommitted file in `engine/exp`, and passes for `engine/exp/e001.exp` once that is committed |
| c12 | `engine/exp/e001.exp`, 200 steps, 1 thread | Fingerprint equals the value in `engine/KNOWN-HASHES.txt`. Run once to get the value, write it there as `e001 <16 hex digits>`, then assert it |

Commit `engine/exp/e001.exp` before running c11 and c12.

## The speed measurement

After the tests pass: `fe bench --width 1024 --height 512 --species 8 --steps 200 --threads T` for
`T` = 1, 6 and 12, three times each. Report the middle value of each three.

## Git

In your worktree: `git fetch origin`, then `git switch -c engine-1a origin/pen-a2`. Commit there
with plain messages and no co-author or "generated with" lines. Push with
`git push -u origin engine-1a`. Never push to `main` or `pen-a2`.

## Report back, in under 200 words, numbers only

- The branch and the last commit.
- Each check c1 to c12: pass or fail. For c7 the step at which it stopped. For c4 the fingerprint.
  For c12 the fingerprint.
- The three speed figures.
- Anything not done, and any place the plan could not be followed.
