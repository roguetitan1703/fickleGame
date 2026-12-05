# Build plan B024: the genome and its network, in the engine

For a builder. The lead's plan, 5 Dec 2026. It builds law L12 (`docs/spec/laws.md`, "L12")
as the lead worked it in `docs/spec/worked/L12.py`, and serves experiment E032. Every
choice is made here or in those two files. **Where this plan and `L12.py` differ, `L12.py`
is right: stop and report the difference.** Where the code cannot follow the plan, or a
choice is missing, stop and report; do not guess.

## Rules

Work inside `engine/`, and in `gpu/` only for part 8. Standard library only; no `unsafe`;
no floating-point types in the engine's library; the GNU toolchain (`cargo
+stable-x86_64-pc-windows-gnu ... --release --offline`). Do not edit `docs/`. `cargo test`
stops at the first failing file and `e17_check7_daughters_part` is a known failure: run
with `--no-fail-fast`. The count before this build is 215 passing and that one failure.

**Machine.** Your brief names a file and a line to wait for before any `cargo` job; look
once every five minutes and do not look at the process list instead. After it, one `cargo`
job at a time. Temp files only under `D:/Work/Delpat/builds/tmp/b024/` (never on C:), with
`CARGO_TARGET_DIR` set there for the engine; you delete what you make there when done,
except the program named at the end. Python is there to run the lead's program
(`python L12.py static`, `grow`, `burden`, from `docs/spec/worked/`); do not change it.

Branch `engine-1m-genome`, cut from the lead's branch `pen-a2` as it stands in the lead's
worktree (`D:/Work/games/fickleGame/.claude/worktrees/agent-acf5103d36a9a52e5`; the commit
is in your brief), in your own worktree `.claude/worktrees/b024`.

## What the law says (do not change it)

Read the law's page from "What is fixed for a world" to "At a division", and `L12.py` from
its head to the end of `class World`. In short:

- A pattern is 16 bits. `strength(p, q)` is 1,024 shifted down two places for each bit in
  which `p` and `q` differ, and 0 from six bits on.
- 13 readings and 11 acts, in the order of `READS` and `ACTS`, each with a pattern placed
  from the world's seed by `place(seed)`.
- A gene: a basal level `th`; up to 4 sites, each a pattern and a weight from -1,024 to
  1,024; a product with a pattern, a strength of making `mk` (0 to 65,535) and a rate of
  decay `dk` (0 to 1,024). A genome: an ordered list of 1 to 64 genes.
- A unit with a genome holds, for each gene, the part `P` of its built B that is that
  gene's product.
- **The tick**, at the start of every step whose number is a multiple of 32, before
  anything else in the step, for every piece that has a genome, in the order of the
  pieces' numbers: `network()` of `L12.py`, line for line. It sets the piece's nine drives
  to reduce, build and break down, whether its division is on, and its share at division.
- **At a division** each `P` is shared as `(P x share) >> 10` to the front daughter and the
  rest to the back; both daughters carry the parent's genome; division is off in both
  until the next tick.

The numbers `TICK`, `COST_EXP`, `DIV_ON`, `MK_DIV`, `DK0`, `LOG0`, `PLACE` and `SPARE` are the ones
at the head of `L12.py` as it stands at the commit in your brief. Give each a named
constant with a one-line comment.

## Part 1: the switch

`engine/src/world.rs`: `pub const GENOME: u32 = 8192;` beside the other processes, with a
one-line comment naming law L12. A world without it is byte for byte what it was, in its
file and in every result. `engine/src/save.rs`: a file with `GENOME` and without
`CHEMISTRY`, `MAKEUP` and `DIVIDE` is refused on loading with a plain message, in the
place and manner of the present refusals of that kind.

## Part 2: the arithmetic (`engine/src/genome.rs`, declared in `lib.rs`)

`bits`, `strength`, `ilog`, `place`, `shares`, `remake` and the gene, as `L12.py` has
them. `place` returns the 13 and the 11 patterns and how many times it drew again. All
whole numbers; where `L12.py` shifts a number that may be below zero (`tot >> 6` in
`express`), the result rounds down, as Rust's `>>` on a signed number does. Check each
product of two numbers for its width: `P x 1024`, `free x e` and `B x e` need 128 bits or
a proof that 64 hold them; say in a comment which.

## Part 3: what a world and a piece hold

- The world holds a table of genomes. A piece holds which genome it carries (or none) and
  its `P`, one number for each gene of that genome. Pieces that carry the same genome
  name the same entry of the table. The layout is yours; a card will later hold the table
  once and a number on each piece, so keep it flat.
- The world holds the 24 patterns (or works them from its seed on loading; they are never
  saved if they are worked).
- The world holds two totals, as `L12.py` does: `spent` (usable energy turned to heat by
  remaking products) and `cut` (ticks at which a unit could not pay for all of it).
- The saved file gains what is needed for these only when `GENOME` is on, after everything
  it holds now. A piece that is removed gives up its entry; a place in the pieces that is
  used again starts with no genome.

## Part 4: the tick

Where the engine begins a step: if `GENOME` is on and `step % 32 == 0`, run the network
for every piece with a genome before any other law of that step. The readings are taken
from the piece and its cell as they stand then (`readings()` of `L12.py`: mind that the
volume is `(T x sw) >> 10` with `T` the sum of the three built amounts, that a pool of 0
reads 0, and that the warmth is law L8's factor for the piece's cell, halved, or what
`warm_cell` gives when the heat law is off). The cost goes from the piece's usable energy
to the heat of its cell, in the account where law L5 puts the heat of building.

The nine drives it sets replace the piece's own, the three drives to oxidise are left as
they are, and the piece's size for division and its share are set as `network()` sets
`divide_at` (1 when on, 0 when off: law L10 reads 0 as never) and `share`.

## Part 5: division

In `engine/src/divide.rs`, for a piece with a genome that divides: the front daughter
(the piece that keeps the number) takes `(P x share) >> 10` of each product and the back
daughter the rest; the back daughter carries the same genome; both have division off
until the next tick. A piece without a genome divides as now.

## Part 6: the starting genome and the commands

- `start_genome()`, `spare()`, `th_for()` and `give()` of `L12.py`, as a function of the
  world's seed and patterns. The dividing gene's basal level is what `th_for(DK0, DIV_ON)`
  returns (-14,411 at the commit in your brief); write it as that number with a comment
  naming `th_for`, and test that the function gives it.
- `fe new-world ... --genome start`: every unit placed gets the starting genome and its
  `P` by `give()`, its nine drives 0 and division off until the first tick (which is at
  step 0, before anything else). `GENOME` is on. With `--genome`, `--divide-at` must not
  be given (an error, no file); without `--genome` nothing about the command changes.
- `fe genome FILE`: prints the 24 patterns with their names; each genome of the table
  (for each gene: `th`, the sites, the product's pattern, `mk`, `dk`) with how many pieces
  carry it; then one line for each piece with a genome: its number, its genome, and its
  shares in 1,024ths as `shares()` gives them. Tab-separated, one header line for each of
  the three parts. A file without `GENOME`: one line saying so.
- `fe units` keeps its columns in their places. Nothing is added to it.
- `fe change` gains `--gene-th K,V`: in each listed unit that has a genome, the basal
  level of gene `K` (counted from 0) becomes `V`. The unit then carries a genome of its
  own kind: one new entry of the table for all the units changed in one command, and
  their `P` are left as they are. Refused, with no file, when a listed unit's genome has
  no gene `K`, when `V` is outside -32,768 to 32,767, or when the world has no `GENOME`.
- `totals.tsv` of a recording gains two columns at its end, `spent` and `cut`, only when
  `GENOME` is on. `run.txt` names the process `genome`.
- The engine's maker of law L10's case `growing` gains a way to make the same unit by its
  genome (as `growing(genome=True)` of `L12.py`), with an optional change to the genome
  for tests 6 and 7. How the tests reach it is yours.

## Part 7: tests (`engine/tests/b024.rs`)

The expected figures are in `docs/spec/worked/L12-figures.txt`, which is what `python
L12.py all` printed at the commit in your brief. Copy each figure a test needs into the
test; do not read the file from the test.

1. **Strength.** By bits that differ, 0 to 7: 1024, 256, 64, 16, 4, 1, 0, 0. Over all
   65,536 patterns against the pattern 0: 6,885 have some strength and 697 have 16 or
   more.
2. **The placed patterns.** Seeds 1, 2 and 3: drawn again, the least distance in bits and
   the number of pairs with some strength, as the figures file gives them; and for seed 1
   the 24 patterns themselves equal what `place(1)` of `L12.py` returns (print them once
   with Python and write them into the test).
3. **Logarithms.** `ilog` of 315,000,000,000, 157,500,000,000, 100,000,000,000 and
   268,435,456, as the figures file gives them.
4. **The tick's arithmetic on a bare genome.** `settle()` of `L12.py` for the starting
   genome without its dividing gene, growing and not growing, and for each of the changes
   the figures file lists under it: the same shares and the same six drives.
5. **The growing case by its genome.** Law L10's case `growing` with the unit made by its
   genome, 2,000 steps: the pieces and the built matter at steps 500, 1,000, 1,500 and
   2,000, the step and the size of each division, the drives and the shares of the unit
   of lowest number at the end, `spent` and `cut`: all equal to the figures file's lines
   for "by its genome". If the first division is at another step, stop and report the
   expression of the dividing gene and the shares at the ticks before it, from both
   programs; do not change the arithmetic to fit.
6. **A gene that drives nothing.** The same with a tenth gene (`useless` in `L12.py`'s
   report), as the figures file's line: the same figures.
7. **The three spare genes silenced** (`lean` in the report), as the figures file's line:
   the same figures. And the bright case by its genome (four times the light), as its
   line.
8. **The accounts and the bounds.** In test 5's run, at every step: the accounts the
   tests of law L10 check for this case do not change; at every tick no `P` is below 0
   and the sum of a piece's `P` is not above its built B.
9. **Nothing changed by default.** The file `fe new-world` makes with no `--genome`
   equals, byte for byte, the file the program made before this build (take its
   fingerprint with the untouched program first and write it into the test), and so does
   the end file of a run of 3,000 steps from it. Use the small world of
   `engine/tests/b023.rs`.
10. **A world of units with genomes.** That small world with `--genome start` in place of
    its `--divide-at`, 3,000 steps with events logged: at least four divisions happen;
    after each, the two daughters' `P` add up to the parent's of before the step, gene by
    gene; every piece with a genome names a genome in the table; the accounts hold.
11. **Repeatable.** Test 10's world run 3,000 steps on 1 thread and on 4 ends in the same
    bytes.
12. **Saved and loaded.** Test 10's world run 1,000 steps, saved, loaded and run 2,000
    more ends in the same bytes as 3,000 steps run in one go. The save is taken at a step
    that is not a multiple of 32.
13. **Refusals.** A file with `GENOME` and without `DIVIDE` does not load; `--genome
    start` with `--divide-at` writes no file; `--genome` with any other name writes no
    file.
14. **Two genomes in one world.** Test 10's world at step 0, changed with `fe change
    --every 2 --phase 0 --gene-th 7,0` (the first gene that drives nothing is silenced in
    every second unit), run 3,000 steps: the table holds two genomes; every piece carries
    the genome of the unit of step 0 it descends from; at step 3,000 no changed unit holds
    a share of gene 7 above 86 and at least one changed unit holds a working share of 130
    or more, while every working share of every unchanged unit is 127 or 128; the
    accounts hold; 1 thread and 4 threads end in the same bytes. If no changed unit
    reaches 130, report the greatest working share seen and do not lengthen the run.

## Part 8: the card program refuses such a world

In `gpu/`, where a saved world is loaded to run on a device: if `GENOME` is on, stop with
the error `the genome of law L12 is not on the card yet` and write no file, in the place
and manner of the refusal of `TURN`. Nothing else in `gpu/` changes; do not run the
card's checks (the lead runs them).

## What to hand back

The commit; the files changed; the count of passing tests and the names of any failing
(expected: 229 passing and the one known failure); for tests 5, 6 and 7 the figures seen
beside the figures file's; the widths chosen in part 2; the time of 3,000 steps of test
10's world with and without `--genome` (one run each, seconds); the built program copied
to `D:/Work/Delpat/builds/tmp/b024/fe-b024.exe`; anything not done. Under 250 words.

## Accepted, 5 Dec 2026, 13:18 (the lead's own run)

The first builder wrote the code and never compiled it; a second builder merged pen-a2
(with build B025), compiled it with no error and ran the tests. The lead read the tick,
the sharing at division, the order in the step and the card's refusal against the law
and ran all engine tests himself: **234 pass and the one known failure**
(`e17_check7_daughters_part`); the 14 tests of `b024.rs` pass. Tests 5, 6 and 7 equal
`L12-figures.txt` on every figure. Branch `engine-1m-genome`, 6462b70.

Two tests were changed by the second builder, and both changes are accepted:

- **Test 4.** `settle()` of `L12.py` runs 3,000 ticks with whole numbers of any size;
  the built B passes what 64 bits hold. The test runs 1,000 ticks. Checked by the lead
  with `L12.py`: every figure of that part is the same after 1,000 ticks, and after 200.
- **Test 14. The plan was wrong, not the engine.** The plan asked that "at step 3,000
  every working share of every unchanged unit is 127 or 128". Step 3,000 is 24 steps
  after a tick, the parts are fixed between ticks and the built B is not, so a unit that
  lost built matter since the tick reads 129. The test reads the shares as the tick
  makes them (the tick applied to a copy of the world at step 3,000): 127 or 128 in
  every unchanged unit, 138 the greatest working share of a changed one. Experiment
  E032's check 11 has the same fault as written and gets a dated addition before its
  run.

Found by the lead in the review and left as it is for now: `fe change --gene-th` given
together with `--cols` changes the gene in every K-th living unit of the whole world,
not of the columns. Nothing uses the two together yet; whoever needs it first has it
refused or made to follow the columns.

Not measured on a quiet machine: the time of the tick (3,000 steps of the small world:
24.1 and 24.3 seconds without a genome, 24.1 and 24.1 with, another run sharing the
machine).
