# Build plan B013: from make-up to properties (law L9) and division (law L10)

For a builder. Every choice is made here. Where the code cannot follow this plan, or a choice is
missing, stop and report; do not guess. Serves `docs/experiments/E016-from-make-up-to-properties.md`
and `docs/experiments/E017-division.md`. Read, in this order: those two files; laws L9 and L10
in `docs/spec/laws.md` (and the parts of L2, L3, L4 and L6 that read a piece's radius, weight,
stiffness, adhesion, passage, permeability and light numbers); `docs/spec/worked/L9.py` and
`L10.py` (the lead's references); then the engine.

**This build starts only after build B012 (heat) is merged into `pen-a2`.** Build law L9 first,
run E016's tests, commit; then law L10.

## Rules

The rules of B001 hold: work only inside `engine/`; standard library only; no `unsafe`; no
floating point except to print a timing; the GNU toolchain; `--offline`; `overflow-checks = true`
stays. Do not edit `engine/KNOWN-HASHES.txt`, `docs/` or `gpu/`. Do not change what any existing
test asserts. **No existing result may change.**

**The laws are `laws.md`, and `L9.py` and `L10.py` compute them. Port the arithmetic exactly:**
the same operations in the same order, the same shifts; `>>` on a negative number rounds down;
the square root is the whole-number square root (the greatest whole number whose square is not
above). Where a program and `laws.md` differ, stop and report. You do not change a formula or a
constant. **You do not change laws L2 or L3;** if a check of E017 cannot pass without that, stop
and report what happens.

## Changes for law L9

- One new process, `MAKEUP = 512`, **off unless a world turns it on**. It needs `CHEMISTRY`.
- A piece gains, saved in a new section written only when the process is on: its water `sw`
  (default 1,024), and five levels from 0 to 1,024: permeability of the front and of the back
  half, adhesion of each half, sealing.
- With the process on, at the start of each step, before anything else, every piece that has
  built matter (any piece the chemistry acts on) has its radius, weight, stiffness, adhesion of
  each half, passage, permeability of each half, `kt` and its six light numbers set by `derive`
  of `L9.py`. Everything in the step then reads the new values. Paths, places and cover are
  worked from the new radius.
- The constants of `L9.py` are constants of the engine, not saved.
- `fe props A B C [--sw N] [--perm F B] [--adh F B] [--seal N]` prints one line in the form of
  `show` in `L9.py`.
- `cases.rs`: the worlds of `L9.py` by the names in its `CASES` table; `fe case NAME --steps N`
  prints what `python docs/spec/worked/L9.py dump NAME N` prints (note the line `made`).
- `engine/tests/e016.rs`: one test per check 1 to 7 of E016, with exactly its pass lines.

## Changes for law L10

- One new process, `DIVIDE = 1024`, off unless a world turns it on. It needs `MAKEUP`.
- A piece gains, saved in the same section: `divide_at` (0: never) and `share`.
- With the process on, at the very start of each step (before the properties are worked):
  part (a) then part (b) of law L10, exactly as `lifecycle` of `L10.py`, on pieces in the order
  of their numbers. The world keeps the free numbers and the three counts (divided, refused,
  removed), saved.
- A bond of a dividing piece goes to the daughter in whose half its place lies (the sign of the
  place along the axis, as law L3 tells front from back), and the place is written again from
  that daughter's centre: the old place less the daughter's shift along the axis, in the piece's
  own frame. Bonds of a removed piece are removed.
- The world's limit of pieces is fixed when the world is made; at the limit a division is
  refused and counted.
- **The result must not depend on the number of threads,** and two runs must give every piece
  the same number.
- `cases.rs`: the worlds of `L10.py` by the names in its `CASES` table; `fe case NAME --steps N`
  prints what `python docs/spec/worked/L10.py dump NAME N` prints (lines `piece` and `life`).
- `engine/tests/e017.rs`: one test per check 1 to 11 of E017, with exactly its pass lines.

## Run

`cargo +stable-x86_64-pc-windows-gnu test --release --offline --manifest-path engine/Cargo.toml -- --test-threads=1 --nocapture`

Then compare, for every name in `CASES` of `L9.py` and of `L10.py`, `fe case NAME --steps N`
with the Python dump at N = 1, 30 and 700 (strip the line ends Python prints; run the 700-step
dumps one at a time), and report every difference. Then the two measurements named in E016 and
E017, three times each, middle value, with no other bench running.

Before any build, test or bench, look at what `cargo`, `rustc`, `fe` and `fg` processes already
run on this PC: at most two heavy jobs run at once across all sessions. Wait if two are running.

## Git

`git fetch origin`, then `git switch -c engine-1b-makeup origin/pen-a2`. Plain commit messages,
no co-author or "generated with" lines. Push with `git push -u origin engine-1b-makeup`. Never
push to `main` or `pen-a2`. Never use `git stash`.

## Report back, in under 300 words, numbers only

Branch and last commit; pass and fail counts per test file; for a failure the figure got and the
figure expected; the six fingerprints; the comparison with `L9.py` and `L10.py` (same or the
first difference, per case and step); what happened in checks 7 and 8 of E017 (gap between the
daughters and number of bonds at 60 steps); the speed figures; anything not done, and any place
where a program, `laws.md` and this plan disagree.
