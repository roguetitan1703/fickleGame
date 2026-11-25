# Handover (25 Nov 2026)

Read this first, then `docs/STORY.md` (how the idea formed, in the owner's words, with the detail
discussed on the way), then `CLAUDE.md`. This file replaces the handover of 24 Nov.

The owner's instruction for the next session, in their words: it "needs to tear apart the
approach and see the problems and fix them instead of working under the same bad assumptions".
So this file states the goal in full, what exists, what failed, and which of the lead's own
assumptions are suspect. **Do not start by ordering another round of the dish.** Start with
section 5.

## 1. The goal, in detail

Fickle is the owner's personal project: a top-down world sandbox, watched like WorldBox, built
from quantities and laws instead of scripted types.

What the owner wants, in their words and in order of weight:

1. **"A simulation which reaps results and situations that you and me can't think of, and would
   be surprised."** Surprise is the product. A world that only does what its designer listed is
   a failure even if it runs well.
2. **"New discoveries can self-record."** The game itself notices what is new and writes it
   down, so the owner does not have to watch every hour.
3. **"A game that is made such way that it can self-evolve, and I think this is the true novelty
   now."** New traits and new things come up by themselves and get labelled afterwards.
4. **Creatures that are not NPCs.** "I don't want to build NPCs which follow something. I want
   to build some algorithm that brings up innovation in how we model our characters, and their
   thinking and how they interact their own bodies." A creature should find uses for its own
   body, learn, copy others, and in time make things.
5. **The long arc:** creatures placed on the world become a civilisation: hunt, camp, sleep,
   towns, cities, inventions. Nobody scripts the steps.
6. **Creatures are seeded, not evolved from nothing,** with evolution continuing after. The
   owner agreed to this on 24 Nov ("seeding a starting creature is good, and you can still
   factor in added evolution").
7. **It must be interesting to watch.** The owner said: "I'm feeling it to become boring, I'm
   not able to see how I could make it interesting for me." Anything that takes weeks with
   nothing new on screen works against the project.
8. **The owner's picture of the process:** very many things are tried, by chance, mistake and
   watching, over thousands of years; a few persist; this repeats; new things come out and some
   die out. They asked that the design be converged "in one go" and not "one logic at a time".

Parked by the owner for later: magic, mystery, thinking plants.
Target machine: a PC. A phone gets a smaller world.

The full list of wanted and unwanted behaviours is `docs/WANTS.md` (130 wanted, 30 not wanted,
twelve tests). The owner has not yet marked it up.

## 2. How the owner wants the work done

- The lead (the strongest model) does the thinking, design and judging. Workers only build and
  run. "You do the thinking work. Don't ask an agent to do the thinking work."
- The lead draws the pixel art (`web/art.js`), designs the interface, judges every screenshot.
- "dg" means delegate the execution.
- Expectations are written before a run; results are reported as pass or mismatch with numbers.
- Plain language for the owner. Internal names stay in code.
- No pull requests unless asked. Never use the old `cutroom` repository.
- The owner's email and personal details never go to outside services.
- Commits end with the two attribution lines. A worker branch whose commits name another model
  is squash-merged under the lead's own message.
- **Usage matters.** On 25 Nov the owner asked why so much was being used. Long sessions and
  repeated full rounds are the cause. Keep sessions short, trials small, and look before running.

## 3. What exists and works

Repository: `roguetitan1703/fickleGame`, `main`. Game published at
https://claude.ai/artifact/RCVoDuMB98S4cGNYZAxLkt (Version 10), from a page plus `fickle.wasm`
plus `art.js`.

- **The world engine** (`core/`): real units, balanced books for water, heat and nutrients,
  groundwater, generated land with ten controls, about 190 settings. Checks: `fickle check`,
  `fickle verify`.
- **The page** (`web/`): pixel art at six zoom levels, "This world" and "Next world" tabs,
  experiments, rain and wind views, staged world making.
- **First creatures** (`core/src/animals.rs`): twenty fixed numbers and named actions. They put
  life on screen with cards and a chronicle. They are scaffolding, not the goal.
- **The recorder** (`core/src/discover.rs`, `lab/`): ten detectors, an archive and a museum.
  It finds about 527 things per world; 8 of the top 25 are statistical artefacts and the rest
  read as alarms, not as events a person cares about.
- **Design documents:** `DESIGN.md` (laws), `ENGINE.md`, `LIFE.md`, `VERTICALS.md`, `WANTS.md`,
  `KERNEL.md` (the single design), `KERNEL-SPEC.md` (its worked-out rules, sections 1 to 16).

Known weak spots in the live game, measured: hunters die out within three years in all ten
worlds tried; herds pile into one square; wind is one direction for the whole map; "Dry the
world" lowers rain only 8 to 10%; nutrients creep up; burnt area depends on map size; making a
world takes 27 to 60 seconds on a slow phone; a fire setting with its maximum below its minimum
crashes (`core/src/plants.rs:303`).

Branches not merged: `plants` (plant bodies, parked), `dish` (below), `fast` (one rejected
commit).

## 4. What was tried for the real goal, and how it went

The single design (`KERNEL.md`): one process, try-keep-copy-vary, running on four materials
(heredity, learning, custom, made things); a chemistry rolled per world; bodies as trees of
parts made of twelve tissues; recipes that grow bodies; a mind that learns what its acts do.
To prove it, a small separate program, **the dish** (`kernel/` on branch `dish`), with ten
proofs to pass before any of it enters the big world.

Six builds in two days. None reached the ten proofs.

| Build | What the lead changed | What happened |
|---|---|---|
| 1 | First spec | Both ways of life in 1 world of 4; movers ate the ground; 54 gaps in the spec |
| 2 | Spec section 11 | Life in 0 of 30 worlds: the lead over-corrected three rules |
| 3 | Section 12: rule-made first ancestor | Light-feeders in 34 of 100; dishes exploded or died of thirst |
| 4 | Section 13: light shared, drinking free | Life in 97 of 100; 9 of 31 dishes passed 50,000 living |
| 5 | Section 14: one record stands for many bodies | Built right; 7 of 8 expectations missed |
| 6 | Section 15: four corrections | Four worlds tried; 2 of 9 expectations passed |

What is solid from all that: the books balance exactly through every rule; life starts from a
fixed rule-made ancestor in almost every rolled chemistry; results no longer depend on how
finely bodies are sampled; one world holds a steady population.

What was never reached: a dish that fills up and is limited by light; anything using its mind
(bodies have room for 7 to 16 remembered lessons and fill 0 or 1); custom; tools. **Nothing in
two days of this work produced anything the owner could watch.**

Numbers and per-world results are kept in `docs/results/dish/` (the `out/` folder is not in
git). The builder's gap list is `docs/DISH.md` (copied from branch `dish`).

## 5. The assumptions to tear apart

These are the lead's, not the owner's. Each was acted on without being tested. The next session
should decide each one on purpose before building anything.

1. **"Built in one go" was read as "one program holding everything from the first day".**
   The owner asked for one converged *design*. The lead made one *test* in which chemistry,
   bodies, heredity, minds and sampling all had to work together before any could be seen
   working. Six failures were six different faults hiding each other. One design can still be
   proved in pieces that share its rules.
2. **The dish drifted into evolving life from nothing.** The owner decided creatures are
   *seeded*. Sections 12 to 15 instead spent four builds getting a first ancestor to arise and
   hold its numbers unaided. That was not asked for and is the hardest possible starting point.
   Hand-made starting creatures and plants, built from the same parts and recipes, would test
   the things the owner cares about (bodies, minds, custom, tools) directly.
3. **Rolled chemistry sits under everything.** Because every world's chemistry differs, no
   constant can be tuned once: a third of worlds have no liquid, energy margins vary a
   hundredfold, and a rule that works in world 4 kills world 14. It may belong later, on top of
   one known chemistry that is first shown to work.
4. **Plants and animals were made one system of individuals.** Elegant on paper. In practice a
   patch of ground holds millions of small light-feeders, which forced the late and fragile
   "one record, many bodies" scheme. The existing engine already holds plants as cover per
   patch. Whether plants need to be things at all in the first version is open.
5. **Scale was never chosen.** Ten-metre patches, one-hour steps and centimetre bodies were
   picked separately. The mismatch between them caused builds 4, 5 and 6. Pick the creature
   the owner wants to watch first (animal-sized, moving, with a mind) and size the world to it.
6. **No budget was worked by hand.** Every expectation was a guess about a population. Nobody
   wrote one body's income and costs for one day on paper and checked the program against it.
   Do this before any run.
7. **Rounds were too big and read from summaries.** Up to 100 worlds per round, hours each,
   judged from tables. Every failure would have shown in one world watched hour by hour.
8. **The proofs about minds were put behind ecology.** Proofs 3 to 8 (a creature discovers its
   body, one lesson lasts, play, custom spreads and dies, tools) do not need a self-sustaining
   food web. They need a body, a mind, food that is simply provided, and other creatures to
   watch. They could have been tried on the first day and are the part the owner finds novel.
9. **Evolution's arithmetic was not checked.** A new kind starting as one body reached at most
   333 bodies in two years. Whether enough trials fit in the time a person will wait is a
   calculation to do, not a hope.
10. **The recorder was left behind.** "Discoveries self-record" is goal number 2, and its
    output has not been improved since it was found to read as alarms.
11. **Nothing reached the screen.** The live game is unchanged since Version 10 while the
    owner had already said it was becoming boring.

## 6. A suggested way to restart (the next lead should judge this, not obey it)

- First, on paper only: re-read section 1 and section 5, and write a one-page plan the owner
  can react to. No worker until the owner has seen it.
- Consider proving the mind first: a handful of hand-made creatures with real bodies and the
  section 4 mind, in a small pen with provided food, shown in the game page so the owner can
  watch a creature learn its own body. That is the novelty they named.
- Keep the dish code as a parts bin (bodies from parts, recipes, the meeting rules, balanced
  books). Do not keep its order of work.
- Give the recorder its redesign: one event from many alarms, what led to what, in terms a
  person cares about.
- Whatever is built next should put something new in front of the owner within a day.

## 7. Where things are

- `main` and `dish` are pushed. `out/` is not in git and will be lost with the machine; what
  matters from it is copied to `docs/results/dish/`.
- No worker is running.
- Still owed in the live game: the items listed at the end of section 3, sleeping and resting
  poses, a night look.
