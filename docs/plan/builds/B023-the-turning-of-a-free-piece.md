# Build plan B023: the turning of a free piece, in the engine

For a builder. The lead's plan, 5 Dec 2026. It builds part (c) of law L11
(`docs/spec/laws.md`, "L11, part (c)") as the lead worked it in
`docs/spec/worked/L11turn.py`, and serves experiment E030. Every choice is made here. Where
the code cannot follow this plan, or a choice is missing, stop and report; do not guess.

## Rules

Work inside `engine/`, and in `gpu/` only for part 5. Standard library only; no `unsafe`;
no floating-point types in the engine's library; the GNU toolchain (`cargo
+stable-x86_64-pc-windows-gnu ... --release --offline`). Do not edit `docs/`. `cargo test`
stops at the first failing file and `e17_check7_daughters_part` is a known failure: run
with `--no-fail-fast`. The count before this build is 207 passing and that one failure.

**Machine.** Writing code needs no slot. **Run no `cargo` at all until the file
`D:/Work/Delpat/builds/tmp/fickle-lead/r2-out.log` holds the line beginning `R2 RUNS
DONE`** (the lead's card checks need the machine to themselves). Look once every five
minutes; do not look at the process list instead. After that line is there you may build
and test, one `cargo` job at a time. Temp files only under
`D:/Work/Delpat/builds/tmp/b023/` (never on C:), with `CARGO_TARGET_DIR` set there for the
engine; you delete what you make there when done, except the program named at the end.

Branch `engine-1l-turning`, cut from the lead's branch `pen-a2` as it stands in the
lead's worktree (`D:/Work/games/fickleGame/.claude/worktrees/agent-acf5103d36a9a52e5`;
the commit is given in your brief), in your own worktree `.claude/worktrees/b023`.

## What the law says (do not change it)

A world has the turning or has it not. In a world that has it: at a division (law L10,
part (b)), when the piece that divides has no bond at that moment, its axis is first
replaced by a drawn direction; everything else in the division is as now, so both
daughters take that axis and are set along it. A piece that has a bond keeps its axis.
A division that is refused draws nothing and changes nothing.

- The draw: `k = rnd(seed, step, n, 0x5455524E) & 63`, with `seed` the world's seed,
  `step` the world's step as the division code holds it (the same value written as the
  step of the division's event and as the back daughter's step of making), and `n` the
  number of the piece that divides.
- The 64 directions. With the table
  `QUARTER = [1073741824, 1068571464, 1053110176, 1027506862, 992008094, 946955747,
  892783698, 830013654, 759250125, 681174602, 596538995, 506158392, 410903207, 311690799,
  209476638, 105245103, 0]` (17 numbers), and `q = k / 16`, `i = k mod 16`,
  `c = QUARTER[i]`, `s = QUARTER[16 - i]`, the axis `(ax, ay)` is `(c, s)` for `q` 0,
  `(-s, c)` for 1, `(-c, -s)` for 2, `(s, -c)` for 3.

## Part 1: the switch

`engine/src/world.rs`: `pub const TURN: u32 = 4096;` beside the other processes, with a
one-line comment naming law L11, part (c). It is saved with the other processes, so the
saved world's form does not change and a world without it is byte for byte what it was.
`engine/src/save.rs`: a file with `TURN` and without `DIVIDE` is refused on loading, with
a plain message, in the same place and manner as the present refusals of that kind.

## Part 2: the directions

A new file `engine/src/turn.rs` (declared in `lib.rs`): `pub const TAG: u64 =
0x5455_524E;`, `pub const QUARTER: [i64; 17]` as above, and `pub fn direction(k: u64) ->
(i64, i64)` as above (it uses `k & 63`).

## Part 3: the draw, in `engine/src/divide.rs`

In part (b), when `world.processes & TURN != 0`: before the loop over the pieces, mark
which pieces have a bond (one pass over `world.bonds`, at the point where its entries
are already indices into the pieces as they stand). In the loop, for a piece that passes
the three conditions and is not refused, and is not marked: set `world.pieces[i].ax` and
`.ay` to `direction(rnd(seed, world.step, n, TAG))` **before** the daughter is copied
from the parent and before the axis is read for the places. Nothing else in the file
changes. With `TURN` off, no instruction of the present path changes its result.

## Part 4: `fe new-world --turn`

A switch with no value. When given, the world made has `TURN` on; when not given,
nothing about the command or its file changes. `NewWorld` gains one field for it
(`turn: bool`, default `false`); every present maker of a `NewWorld` in the tests gets
the field. `--turn` on a world made without division is an error with a plain message
and no file.

## Part 5: the card program refuses such a world

In `gpu/`, where `fg run` (and any other command that runs a saved world on a device)
has loaded the world: if `TURN` is on, stop with the error `the turning of law L11, part
(c), is not on the card yet` and write no file. Nothing else in `gpu/` changes; do not
run the card's checks (the lead runs them).

## Part 6: tests (`engine/tests/b023.rs`)

Small world for tests 4 to 8: the one `engine/tests/b021.rs` makes in its `np()`, with
its seed and its `divide_at` as that file ended up choosing them.

1. **The table.** The 64 directions are all different; their sum is `(0, 0)`;
   `direction(0)`, `(16)`, `(32)`, `(48)` are `(Q, 0)`, `(0, Q)`, `(-Q, 0)`, `(0, -Q)`;
   for each, `|ax*ax + ay*ay - Q*Q| <= Q`; 31 have `ay < 0`, 31 have `ay > 0`, 2 have
   `ay == 0`.
2. **The draws.** Counting `rnd(1, step, n, TAG) & 63` for `step` 1 to 100 and `n` 0 to
   639: the least count is 919 and the greatest 1,084.
3. **The lead's worked case.** Law L10's case of equal halves as `L11turn.py` makes it
   (a world of 24 by 24 cells, heat law off, no light, one made piece at the centre with
   built matter `(G, G, G)`, usable energy `4 * 10^11`, pools `10^9 + k` for species `k`
   with the heat pool 0, `divide_at` 1, `share` 512; the engine's own maker of law L10's
   case `halves` if there is one, with `TURN` on and the seed set), one step. Seed 1:
   direction 58, axis `(892783698, -596538995)` on both pieces; piece 0 at
   `(818352, 765104)`, piece 1 at `(754512, 807760)`, radius 92,681 both. Seed 2:
   direction 57, axis `(830013654, -681174602)`; piece 0 at `(816108, 762078)`, piece 1 at
   `(756756, 810786)`. If the engine's step at the first division is not the step the
   worked program uses (so that the direction differs), stop and report both values; do
   not change the draw to fit.
4. **Nothing changed by default.** The file made with no `--turn` equals, byte for byte,
   the file the program made before this build (take its fingerprint with the untouched
   program first and write it into the test), and so does the end file of a run of 3,000
   steps from it.
5. **Free pieces take the drawn axis.** The small world with `--turn`, run one step at a
   time for 3,000 steps with events logged: at every division event of step `s` with
   parent `n` and back daughter `m`, after that step both pieces hold
   `direction(rnd(seed, s, n, TAG))`. At least four divisions must happen. The five
   accounts the tests already check for this world do not change.
6. **A piece with a bond keeps its axis.** The same with adhesion 1,024 on both halves of
   every unit (as `b021.rs` sets it): at every division whose parent had a bond before
   the step, both daughters hold the parent's axis of before the step; at every division
   whose parent had none, the drawn axis. Both kinds must occur at least once; if one
   does not occur in 3,000 steps, say so and do not lengthen the run past 6,000.
7. **Repeatable.** The world of test 5 run 3,000 steps on 1 thread and on 4 threads ends
   in the same bytes.
8. **Refusals.** A file with `TURN` and without `DIVIDE` does not load; `fe new-world
   --turn` without division writes no file.

## What to hand back

The commit; the files changed; the count of passing tests and the names of any failing
(expected: 215 passing and the one known failure); for test 3 the figures seen; for test
6 how many divisions of each kind; the built program copied to
`D:/Work/Delpat/builds/tmp/b023/fe-b023.exe`; anything not done. Under 200 words.
