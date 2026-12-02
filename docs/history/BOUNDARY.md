# The boundary between body and mind (specification, 27 Nov 2026)

Step 1 of `PROGRAMME.md` section 8. Written by the lead. The builder may choose data layouts and
names inside these rules; the builder may not add, drop or change what crosses the boundary. A
gap or contradiction found while building is reported, not filled.

## Why

Six candidate brains must be measured on the same body, in the same world, on the same seeds
(`PROGRAMME.md` section 6). Today the table mind reads and writes the world directly
(`mind::decide(w: &mut World, ci)`), keeps its state in `Creature` (`pic`, `ease`, `hope`,
`relief`, `pending`) and cannot be swapped. The boundary is one interface behind which any mind
plugs in. It is also what saving an animal's mind and the later test-bench use need.

## Decisions already made

1. **The table mind is not moved behind the boundary.** It stays exactly as it is, as the old
   path, and is only the floor for comparison. Rejected: porting it, because it is 1,500 lines
   entangled with the world and we mean to retire it; the effort buys nothing we keep.
2. **A creature has either the old mind or a boundary mind**, chosen when it is made. Both
   kinds can live in the same pen at once.
3. **A mind never sees the world.** It gets `Senses`, gives a `Choice`, and later gets the
   `Outcome` of that choice. No world reference, no thing ids, no labels, no material or
   prototype numbers, no positions of other things except as sensed.
4. **The world does the bodily part for boundary minds**: sensing, listing what the body can
   do now, carrying out the act over its minutes, and measuring what changed.
5. **The act log is written by the world**, for both kinds of mind, so it cannot differ by mind.
6. **Exact repeatability holds.** Any chance a mind uses comes from seeded draws handed to it.

## What crosses

```
Senses
  tick            minute of the world (for the mind's own timing only)
  needs[n]        one number per need, 0 (comfortable) to 1; n is given by the body, not fixed
                  in the interface (today 7: energy, water, damage, tired, alone, cold, full)
  inner[m]        inner senses, a documented fixed order of amounts:
                  light (1 day, 0 night); minutes of daylight today / 1440; felt temperature
                  in degrees / 40; wet (0 or 1); gut fill 0..1; weight held / body weight;
                  minutes rested without a break / 120 (capped at 1); own x / 8 and own y / 8
                  as a count of 8 m blocks from where it was born (a sense of its own path,
                  allowed as an inner sense by RESEARCH.md section 5)
  things[k]       up to 9: the 8 nearest things and creatures in sense range, then the nearest
                  water in range, in that order. Each:
                    token        a number that stays the same for the same individual thing
                                 while the animal lives, and says nothing else about it
                    props[...]   amounts as sensed, a documented fixed order:
                                 length / own trunk length; distance in cells (the larger of
                                 the two offsets); offset east and offset south in cells;
                                 height minus own bare reach, in metres; minutes since it last
                                 moved, capped at 60, / 60; colour number; smell number;
                                 hardness if this animal has touched it, else -1; wet (0 or 1)
                  A creature is sensed with the same props as any thing. Nothing marks it as
                  a creature.
  options[j]      everything the body can do now. Each:
                    act          one of the primitive acts (today 0..9)
                    part         which part does it, or none; with that part's own amounts:
                                 its mark number, length, strength as a mover, lined or not,
                                 and the props of what it holds, if anything
                    target       an index into things[], or none
                  The list is exactly what `mind::enumerate` gives today, plus: go to a
                  remembered block, as an option the mind may always choose by naming a block
                  offset (dx, dy in blocks from where it stands).

Choice
  which           an index into options[], or go-to-block (dx, dy)
  cause           why, for the act log: the need that weighed most (or none); a kind (0 inborn,
                  1 learned, 2 trying something out, 3 carrying on, 4 other); a strength

Outcome           (handed to the mind at its next decision)
  minutes         how long the act took
  need_change[n]  each need after minus before
  energy_in       kJ taken in; water_in in litres; damage taken
  target_changed  whether the thing acted on broke, opened, moved or was taken in
  now_holding     props of anything newly held, else none
```

```
trait Mind
  name()                                  a short name for reports
  decide(senses, last_outcome, draws, meter) -> Choice
  save() -> bytes ; load(bytes) -> Mind   the whole state of the mind
  size_bytes()                            for the cost table
```

`draws` gives seeded numbers that depend only on (world seed, creature index, tick, a stream
number the mind passes). `meter` is a counter the mind adds to in its inner loops (one per
multiply-add or table read); the world also times each `decide` in nanoseconds for reports
only. Timings never feed back into the world.

Watching others (the hook for copying) is left out on purpose. It is specified when that rung
comes. Leave room for a second method on the trait; do not invent it.

## The act log

One row per finished act, for every creature of either kind of mind:

tick the act began; creature index; mind name; act; part mark (or none); the target's props as
sensed when chosen (or none); the needs before; the needs after; minutes; energy in; water in;
damage; target_changed; the cause given (for the old mind: need none, kind 4, strength 0).

Kept in memory and written to a file when `--acts FILE` is given (one line per row, plain
text, comma separated, a header line). Without the flag nothing is kept, so normal runs do not
slow down or grow.

## Two minds to prove the boundary (no design content)

- `still`: always chooses rest.
- `random`: chooses evenly among options[] with a seeded draw.

## Choosing minds on the command line

`--minds NAME` gives every creature that mind; `--minds table:6,random:6` mixes them in order
of creature index. Default: every creature has the old table mind, and nothing changes.

## It is done when (the builder runs these and reports the numbers)

1. **Nothing changed for the old mind.** Before touching code, record `state_hash` for seeds 1
   to 5 at the end of: the small pen at 5 days and 30 days, and the big pen at 20 days. After
   the change, with default flags, all fifteen hashes are identical.
2. **Repeatable.** `--minds random`, big pen, 20 days, seeds 1 to 3: each run twice gives the
   same hash. The same for `--minds table:6,random:6`.
3. **The log is whole.** With `--acts`, rows for boundary creatures equal their decisions made;
   every row's needs-after equal the next row's needs-before for that creature within 0.001,
   except across a death.
4. **No leak.** `Senses`, `Choice` and `Outcome` and the code that fills them hold no label,
   no material index, no prototype index and no world thing id. The token is a number made by
   hashing the thing's id with the creature's own index and the world seed.
5. **No slowdown.** The big pen, 12 old minds, 20 days: time within 3% of before.
6. **Save and load.** A `random` mind saved and loaded mid-run gives the same hash at the end
   as the unbroken run.
7. `cargo run --release -p fickle -- check` still passes (the big world is untouched).

Report: the fifteen hashes before and after; the timings; rows and decisions counted; for
`random` and `still` in the big pen over 20 days on seeds 1 to 3, how many are alive at the end
and mean minutes per act; any place where this specification was unclear or impossible.

## Not to be touched

The table mind's rules; the world's rules and constants; `core/`; `web/`; `WORK-STATE.md`.

## Settled after the build and its review (27 Nov 2026)

Built in 883e7c6. An independent reviewer reproduced the hashes and read the code. The lead's
rulings on what the two found:

1. **A creature can be told by its smell and colour** (flesh), since no other thing is made of
   flesh. Accepted: that is a sensed amount, as it is for a real animal. "Nothing marks it as a
   creature" means no flag and no kind number, and that holds.
2. **Colour and smell together nearly name a material.** Accepted; the specification allows it.
3. **Outcome's damage is the harm the act itself did** (guard included). Cold, blows from
   others and healing show only in `need_change`. `need_change` covers everything that
   happened to the body over the act's minutes, caused by the act or not; a mind has to learn
   through that, as an animal does.
4. **Needs-after is read when the next decision is made.** Nothing of the animal's own body
   changes in between; only another's blow can. Kept. Check 3 as built therefore proves that
   rows are in sequence and complete, not that the measuring is right; the body bench
   (`BODY.md` section 9) is the check on the measuring.
5. **To fix:** on a release, `target_changed` is false. A go-to-block offset is held to 64
   blocks either way before use. Saved bytes begin with the mind's name. The `random` mind
   counts its decisions, uses the count as its stream number and saves it, so the save-and-load
   check carries real state. A command that does not honour `--minds` or `--acts` stops with a
   message when given either.
6. **Kept as built:** an option index out of range stops the run, so a faulty mind is loud.
   The choices the builder listed for water, held things, other creatures, draws and cut-short
   acts stand as built.
7. **Known and left:** a removal between ticks would count one minute too many; table minds do
   not watch boundary minds' acts (to be settled with the watching hook).
8. **Go-to-block, corrected 27 Nov after the test set showed no mind could use it.** The
   offset (dx, dy in blocks) is counted from the cell the animal stands in: the point 8 cells
   away for each block of offset, held inside the ground. The animal goes to the block holding
   that point. A mind's own sense of place and its go-to now use the same measure.
9. **Go-to, corrected again 27 Nov; item 8 is withdrawn.** Item 8 still failed at the edges of
   the ground: a point held inside the ground could fall in the block the animal already stood
   in, and the act did nothing (97 stuck runs). The fault is the block itself: a mind senses
   its own place as a fine amount, and was made to ask for a coarse one. The rule now: the
   go-to option takes an offset (dx, dy) in the same measure as the mind's sense of its own
   place (blocks of 8 cells, with fractions). The target is the cell at that offset from where
   the animal stands, held inside the ground. The animal walks toward that cell for up to 10
   minutes and the act ends when it is within 1 cell of it. An offset shorter than 1 cell ends
   after one minute without moving. No grid of blocks is part of what crosses the boundary.
   The table mind's own go-to is not touched.

10. **What an act changed is taken before the ceiling (27 Nov).** `Outcome.need_change[n]` is
    the change in need `n` with the need held to 0 from below but not to 1 from above. What
    is sensed (`Senses.needs`) stays between 0 and 1. As built, a starving animal that ate
    was still at 1.0 and the outcome said nothing had changed, so no mind could learn that
    food answers hunger once it was starving (`CANDIDATES.md` section 13). The old table
    mind does not read this and is not changed by it.
