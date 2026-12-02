# Build plan B011: the whole step on the graphics card, stage A

For a builder. Serves `docs/experiments/E014-the-whole-step-on-the-graphics-card.md`. This plan
covers **stage A only** (laws L1 and L4 with pieces that do not move). Stages B and C get their
own orders after the lead has checked stage A. Where the code cannot follow this plan, or a
choice is missing, stop and report; do not guess.

Read, in this order: E014; laws L1 and L4 in `docs/spec/laws.md`; `docs/spec/worked/L4.py`;
`engine/src/water.rs` and the L4 parts of the engine; then `gpu/` (how E003 and E010 were built:
`spread.cl`, `pieces.cl`, `pcs.rs`, `cl.rs`, and `fg all-checks`).

## Rules

- Work only inside `gpu/`. Do not edit `engine/` or `docs/`. `unsafe` only in `cl.rs`, as now.
  No crates from the internet; `--offline`; the GNU toolchain.
- **No floating point in any kernel.** 64-bit integers. Division rounds toward zero, as the
  law says. Port the arithmetic of the engine exactly: the same operations in the same order.
- The engine is the reference. A result counts only if the card's saved bytes equal the
  engine's.
- **Nothing moves between the card and the processor during a run;** one read-back at the end.
- Every amount written in a step is a function of values at the start of the step. A sum into
  a cell from several pieces is made with atomic integer adds or by gathering; never with a
  floating-point sum.
- Fixed limits are checked on the card and a run stops with an error if one is passed.
  Nothing is dropped.
- Existing commands and `fg all-checks` keep working and keep passing.

## What to build

- Kernels for: the two factors of each cell (part a of L4) from the pieces' positions;
  spreading with those factors; the cell of each of a piece's eight places, the count of places
  in each cell and its shift; exchange between each piece's pools and the water (part b), with
  both limits and both counters.
- The data layout is yours: note 77 advises each property in its own array.
- `fg water-check --device D`: every case of `engine/src/cases.rs` that belongs to E009 and has
  no moving piece, for the number of steps its test uses, comparing saved bytes and the two
  counters with the engine's; one line PASS or FAIL per case; added to `fg all-checks`.
- `fg water-bench --device D --pieces N --species K --steps S`: the heap world of
  `fe bench-pieces --heap --exchange` with the pieces held still; steps per second, the engine's
  figure on 6 threads in the same session, and the share of a step in the factors, spreading
  and exchange.

## Run

Build with `cargo +stable-x86_64-pc-windows-gnu build --release --offline` in `gpu/`. Then
`fg water-check` on device 0 and device 1, each twice; `fg all-checks`; `fg water-bench` for
100,000 pieces and 16 species, 100 steps, three times each device, middle value.

Before any build, check or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs at once across all sessions; another builder is building
in `engine/`. Do not run a bench while another bench runs.

## Git

`git fetch origin`, then `git switch -c gpu-whole-step-a origin/pen-a2`. Plain commit messages,
no co-author or "generated with" lines. Push with `git push -u origin gpu-whole-step-a`. Never
push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 250 words, numbers only

Branch and last commit; PASS and FAIL counts of `water-check` per device and run; for a failure
the first case, step and cell that differ; the result of `fg all-checks`; the bench figures;
the limits you fixed; anything not done.
