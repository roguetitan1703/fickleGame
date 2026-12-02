# Build plan B003: law L1 on the graphics card

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves experiment
`docs/experiments/E003-spreading-on-the-graphics-card.md`. Read that file first.

## Rules

- Work only inside a new folder `gpu/` at the top of the repository. **Do not change anything in
  `engine/`**, nor in `core/`, `pen/`, `cli/`, `lab/`, `web/`, `docs/`.
- **Nothing is fetched from the internet.** No crates from crates.io. Every cargo command carries
  `--offline`. Nothing is installed; no driver or system setting is changed.
- The GNU toolchain: `cargo +stable-x86_64-pc-windows-gnu`.
- `unsafe` is allowed only in `gpu/src/cl.rs`, for the calls into the OpenCL library. Everything
  else calls safe wrappers from that file.
- No floating-point numbers in the kernel or in any result. Floating point may be used only to
  print a timing.
- Before a build or a speed run, count heavy jobs (cargo, rustc, a running test or bench). If
  three or more are running, wait. Run nothing else of yours during a speed run.
- Never put a Windows path with backslashes inside a string literal.

## Files

### `gpu/Cargo.toml`

Package `fickle-gpu-check`, edition 2021, one binary `fg` at `src/main.rs`, its own `[workspace]`
table, one dependency `fickle-engine = { path = "../engine" }`, and
`[profile.release] opt-level = 3, overflow-checks = true`. Add `gpu/.gitignore` with `target/`.

### `gpu/src/cl.rs`: the OpenCL calls

Declare the functions needed from `OpenCL.dll` (`extern "system"`): platform and device listing
and info, context, command queue, program from source, build, build log, kernel, buffers, kernel
arguments, enqueue of the kernel, write and read of a buffer, finish, release.

Linking, in this order: first try `#[link(name = "OpenCL", kind = "raw-dylib")]` (the toolchain
ships `dlltool.exe` in its `self-contained` folder; put that folder on `PATH` for the build if
needed). If that does not link, load `OpenCL.dll` at run time with `LoadLibraryA` and
`GetProcAddress` from `kernel32`. Report which was used.

### `gpu/src/spread.cl`: the kernel, included with `include_str!`

Cells are laid out as in the engine: index `(y * w + x) * k + s`. One kernel instance per cell
`(x, y)`, global size `(w, h)`, looping over species inside. The arithmetic is exactly this:

```c
__kernel void spread(__global const long* in, __global long* out, __global const long* num,
                     const int w, const int h, const int k, const int shift, const long mask)
{
    const int x = get_global_id(0);
    const int y = get_global_id(1);
    const long c  = ((long)y * w + x) * k;
    const long l  = ((long)y * w + (x == 0 ? w - 1 : x - 1)) * k;
    const long r  = ((long)y * w + (x == w - 1 ? 0 : x + 1)) * k;
    const long u  = ((long)(y - 1) * w + x) * k;   /* used only if y > 0 */
    const long d  = ((long)(y + 1) * w + x) * k;   /* used only if y + 1 < h */
    for (int s = 0; s < k; s++) {
        const long a = in[c + s];
        const long nu = num[s];
        long sum = 0;
        long v;
        v = nu * (a - in[l + s]); sum += (v + ((v >> 63) & mask)) >> shift;
        v = nu * (a - in[r + s]); sum += (v + ((v >> 63) & mask)) >> shift;
        if (y > 0)     { v = nu * (a - in[u + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
        if (y + 1 < h) { v = nu * (a - in[d + s]); sum += (v + ((v >> 63) & mask)) >> shift; }
        out[c + s] = a - sum;
    }
}
```

`shift = den.trailing_zeros()`, `mask = den - 1`, as in `engine/src/world.rs`. You may choose the
work-group size and how often to call `clFinish` during a long run. You may not change the
arithmetic. Build the program with no options that relax arithmetic.

### `gpu/src/main.rs`: the program `fg`

A step on the card: set the two buffers as `in` and `out`, enqueue the kernel, swap the two. After
the last step: finish, read the current buffer back into `World::cells`, and set `World::step` to
the number of steps taken, so that `fickle_engine::hash::fingerprint` can be used unchanged.

Commands:

- `fg devices`: every OpenCL platform and device: name, vendor, type, OpenCL version, memory.
- `fg check [--device N]`: the six checks of E003 on device N (default: every device of type
  GPU, one after another). One line per check: `PASS` or `FAIL`, with the fingerprint where there
  is one. Exit code 1 if any check fails.
  - Check 2: the world `c4_world()` of `engine/tests/e001.rs` (96, 64, 2 species, den 1024,
    num 128 and 32, seed 2, `fill_uneven(1_000_000_000_000)`), 500 steps.
  - Check 3: `fickle_engine::expfile::build("../engine/exp/e001.exp")`, 200 steps.
  - Check 4: the three worlds of `e2_same_as_reference` in `engine/tests/e002.rs`; after every
    step read the card's buffer back and compare all cells with `World::advance(3)` on a copy.
    On a mismatch print the step, the cell index and both values, and fail.
  - Check 5: 1024 by 512, 8 species, den 1024, num 128 for every species, seed 5,
    `fill_uneven(1_000_000_000_000)`, 500 steps; against `advance(6)`.
  - Check 6: check 5's card run ten times; all ten fingerprints equal.
- `fg hash --device N`: check 5's card run once; prints the fingerprint only. Run it twice as two
  separate processes for the second half of check 6.
- `fg bench --device N --width W --height H --species K --steps S`: den and num as `fe bench`
  uses them (read `engine/src/bin/fe.rs`). Time only the steps, from the first enqueue to the
  return of the final `clFinish`, and print updates per second (`W * H * K * S / seconds`).
  Separately print the milliseconds to write the world to the card and to read it back.

If the device reports less free memory than a world needs, print that and skip that world.

## Run

Build: `cargo +stable-x86_64-pc-windows-gnu build --release --offline --manifest-path gpu/Cargo.toml`

Then, from inside `gpu/`:

1. `fg devices`
2. `fg check`
3. `fg hash --device N` twice, for each GPU device.
4. Speed, three times each, taking the middle value, for each GPU device:
   - world A: `--width 1024 --height 512 --species 8 --steps 2000`
   - world B: `--width 2000 --height 1000 --species 20 --steps 200`
5. The processor, with the existing `fe bench` (build the engine with its usual command, without
   changing it), three times each, middle value:
   - world B on 6 threads (`--steps 50`);
   - the side measurement: `--species 8` on 1 thread and on 6 threads for `--width 256 --height 128
     --steps 4000`, `--width 1024 --height 512 --steps 200`, `--width 2048 --height 1024 --steps 50`.

## If something does not work

- No device of type GPU is listed, or the kernel does not compile: stop. Report the output of
  `fg devices` and the build log from the device. Do not try another library or route.
- A check fails: do not change the kernel's arithmetic to make it pass. Report the first
  mismatch exactly.

## Git

In your worktree: `git fetch origin`, then `git switch -c gpu-check-e003 origin/pen-a2`. Commit
with plain messages and no co-author or "generated with" lines. Push with
`git push -u origin gpu-check-e003`. Never push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

- The branch and the last commit. Which way of linking was used.
- The lines of `fg devices`.
- For each GPU device: each of the six checks, pass or fail, and the fingerprints of checks 2, 3
  and 5; the two fingerprints of `fg hash`.
- For each GPU device: updates per second for world A and world B; milliseconds to write and to
  read world B.
- The processor: world B on six threads; the six figures of the side measurement.
- Anything not done, and any place the plan could not be followed.
