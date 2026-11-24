# The dish as built

The small standalone program that builds KERNEL-SPEC sections 1 to 5 and 7 at the dish size of
section 8 (crate `kernel/`, binary `fickle-kernel`). Built by a worker from the lead's spec;
every place where the spec was silent or could not be built as written is marked `SPEC GAP n`
in the code and listed below. Numbers from runs are in `out/dish/` (main checkout) and in the
worker's report.

## Commands

| Command | What it does |
|---|---|
| `roll --world N` | The rolled chemistry in words: elements, compounds with worked-out properties, the liquid, energy-giving reactions with barriers, what is flammable, incomes on offer. |
| `survey --worlds 100 [--sweep]` | Per world: reactions, energy-giving ones, spread of H, share fast at usual warmth, liquid, incomes. `--sweep`: elements {2,3,4,6,8,12,16} x compounds {1.5,3,6}x, 50 codes each. |
| `seed-search --world N [--budget B] [--kind lf/mover]` | Random recipes grown and tested, then evolution from single parts. |
| `seeds --n 12 --max-code 60` | Finds (and caches in `out/dish/seeds/`) world codes where both ways of life were found. |
| `run --world N --years Y [--out PREFIX] [--set k=v]` | Yearly table and a picture per year. |
| `log --world N --years Y --out FILE` | The meeting log of spec 7 as tab-separated lines. |
| `picture --world N --year Y --out FILE.png` | Top-down picture: pond blue, ground darker where trodden, things as dots sized by weight, coloured by recipe cluster, dead matter dark. |
| `twice --world N --years Y` | Runs the same world twice and compares a hash of the whole state. |
| `proofs [--only 1,2,..] [--worlds 10] [--max-years Y]` | The ten proofs, each printing the lead's expectation first. |
| `settings` | The settings table. |

## What is built, file by file

- `rng.rs`: every random number is a hash of (world code, id, tick, purpose); cube root by
  Newton steps; weight^0.75 as sqrt(sqrt(w))^3.
- `chem.rs` (spec 1): elements, pair energies, compounds (counts 0..3, 2..6 atoms), H, reactions
  found by listing equal element sums of one- or two-compound sides, barriers, bulk properties as
  atom-weighted means, smell, flammable, the world's liquid, incomes on offer. Element and
  compound counts are settings (2..16, 4..96).
- `field.rs` (spec 8): 64x64 cells of 10 m; ground and liquid compounds per cell; one air box;
  loose matter per cell; light and warmth with a mild season (triangle and parabola shapes, no
  sin); daily reactions, spreading, settling.
- `recipe.rs` (spec 3): the seven instructions with ancestry marks; expansion to a plan; copying
  errors (nudge, shift timing, re-aim, duplicate a run with new marks, delete); two-parent copying
  by marks.
- `world.rs` (spec 2): things as trees of parts; worked-out properties; moving in three media;
  growth, breeding, death, rot; books checked every year (elements and energy, fail loudly).
- `mind.rs`, `act.rs` (spec 4, 5): needs and discomfort; perception as feature bundles; the
  picture; choosing with curiosity and looking ahead; learning with credit to the two acts before;
  others, places, watching, signals; meetings (reach, strike, grip, take in, release and joining,
  marks).
- `seed.rs`: the seed search. `sim.rs`: dish set-up, yearly table, pictures, recipe text.
  `proofs.rs`: the ten proofs. `png.rs`: a stored-deflate PNG writer.

## Spec gaps

See the worker's report for the full list with alternatives; each is marked in the code.

## Settings

`fickle-kernel settings` prints the table (name, value, unit, range, how found, sentence). Values
marked `trial` were found by trying; the sentence says what happened at the first value tried.
