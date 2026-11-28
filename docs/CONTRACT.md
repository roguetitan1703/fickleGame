# The contract between a body and its brain (version 2, 29 Nov 2026; written from the code; not frozen)

What a brain is given, what it gives back, and what it may never have. `WORLD-AND-MEASURES.md`
section 6a: this is settled once and then does not change; worlds grow by their settings, not by
changing this page. Version 2 answers the fourth outside review (`research/23-review-four.md`, A1 to
A8 and B7).

Version 2 is the world setting `--contract 2`. It is made for world A with plain readings, and the
judge refuses it otherwise:

`judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt --contract 2 [--watch on]`

Without the setting every run is as before (version 1), so earlier runs can be repeated. The code
is `pen/src/boundary.rs` (what crosses: `Senses`, `Seen`, `Watch`, `OptionSense`, `PartSense`,
`Choice`, `Outcome`, the trait `Mind`); the order of the list of things is `mind.rs` (`nearest`,
`enumerate`). Every place below is written as the code fills it. Where this page and the code
differ, that is a fault.

Words used below. A **cell** is 1 m. A **block** is 8 cells. **Unknown** is written as -1 (the same
coding hardness had in version 1). The animal's **trunk** is the first part of its body (0.35 m
long in the seed body); its **body weight** is the weight of all its parts (6.79 kg in the seed
body).

## 1. Given at each decision (`Senses`)

### 1a. The clock (`tick`)

Reads 0. The world's minute is not given (review A1). How long an act took is given back (2b).

### 1b. The body's readings (`needs`), 8 places

| # | Reading | Unit, range, cap |
|---|---|---|
| 0 | reserve | (fat + energy in the gut + lean tissue above the line below which it dies of hunger) in kJ, over a founder's starting value of the same sum. Lean is counted at 4 kJ a gram, the death line is 0.6 of full lean mass. A founder reads 1.0 (22,519 kJ of fat + 9,778 kJ of lean above the line in the seed body); it reads 0 when fat and gut are empty and lean is at the line. No cap. (`reserve_sum`, review A4) |
| 1 | water missing | litres short over a tenth of the body's reference mass; 0 when not short; the body dies of thirst at 1.5. No cap |
| 2 | damage | 0 unhurt; the body dies at 1. No cap |
| 3 | tiredness | 0 rested to 1; the world keeps it at most 1 (it rises 1/960 a minute while not resting and falls 1/360 a minute resting). A tired body is weaker (strength x (1 - 0.3 t)) and a moving minute costs more (x (1 + 0.3 t)) |
| 4 | cold | heat the body cannot make up, over its resting rate. No cap |
| 5 | fullness | dry matter in the gut over the room in the gut, 0 to 1 (the gut refuses what does not fit) |
| 6, 7 | spare | read 0 |

### 1c. Inner senses (`inner`), 12 places

| # | Sense | Unit, range, cap |
|---|---|---|
| 0 | light | 1 from 06:00 to 18:00, else 0 |
| 1 | inner day length | the body's clock of the year (`World::day_length`), in minutes over 1,440; it runs from 8 to 16 hours in straight lines over the year (see 5) |
| 2 | temperature | degrees where it stands (air plus cover) over 40 |
| 3 | wet | 1 while it is wet from standing in water, else 0 |
| 4 | fullness | the same amount as reading 5, held to 0 to 1 |
| 5 | weight held | weight of everything its parts hold over its body weight |
| 6 | rest without a break | minutes of unbroken rest over 120, capped at 1 |
| 7 | own place east | cells east of where it was born, over 8 (blocks, with fractions) |
| 8 | own place south | cells south of where it was born, over 8 |
| 9, 10, 11 | spare | read 0 |

### 1d. Things perceived (`things`)

Which and in what order: every thing and animal within reach (at most 1 cell away each way), up to
24; then the 8 nearest of the rest within sense range (squared distance at most 144 cells by day,
9 at night); then the nearest water cell in range (the cell underfoot counts). Within reach and
beyond reach each are ordered by squared distance, ties broken by this animal's token for the
thing (review A5). Water is always the last row. A thing a part holds, its own or another's, is
not a row. Dead animals are not rows (a body left by the dead is a thing).

Each row (`Seen`) has a **token** (`token`): a number by which this animal knows the same thing
again. It is the same for one animal through its life, and differs for each animal and each world.

Each row has 16 places (`row`; its first ten are also `props`):

| # | Amount | Unit, range | Known |
|---|---|---|---|
| 0 | length | over own trunk length | always |
| 1 | distance | cells, the larger of the two offsets | always |
| 2 | offset east | cells, + east | always |
| 3 | offset south | cells, + south | always |
| 4 | height | metres above the ground minus own bare reach (the reach of its longest moving part, 0.3 m beyond the part's length) | always |
| 5 | still for | minutes since it last moved, capped at 60, over 60 | always |
| 6 | colour | a number dealt afresh in every world | always |
| 7 | smell | a number dealt afresh in every world | always |
| 8 | hardness | the material's hardness as it is now (wet or dry) | once this animal has touched it; else -1 |
| 9 | wet | 1 or 0 | always |
| 10 | width | over own trunk length | always |
| 11 | weight | its weight with what is inside it, over own body weight | once an act of this animal has really lifted or moved it (a grip that took hold, a push that moved it; a failed attempt tells nothing); else -1 |
| 12 | edge | 0 (blunt) to 1 (sharp) | once touched; else -1 |
| 13 | end area | square metres (the area it strikes with when held) | once touched; else -1 |
| 14, 15 | spare | -1 | never |

"Touched" means this animal has made an act on it: strike, push, grip, take in, or let go onto it.

Another animal as a row: length and width are those of its trunk; height is ground height; it is
of flesh (colour, smell and hardness of flesh); weight is its body weight, known once this animal
has pushed it so that it moved; edge and end area read -1 always (the world's rules never read
them: an animal cannot be held). A water cell: 1 cell long and wide, at ground height, still for
the full 60 minutes, wet; hardness of water once this animal has made an act on that cell; weight,
edge and end area -1 always.

### 1e. What another animal is doing (`doing`, the `Watch` block)

Every row carries this block; the shape is the same with watching on or off. With the world
setting `--watch on` (off unless set), a row that is another animal holds:

| Place | What | Unknown when |
|---|---|---|
| act | the act it last began (one of the ten of 1f, by its number) | it has not yet made its first decision |
| part | the place in its body of the part doing that act | the act has no part (rest, approach, retreat, move on, go to) |
| on | this animal's own token for the thing or animal that act is aimed at | the act has no target, or this animal does not perceive that target now (this includes the case where the target is this animal itself) |
| holds | the 16-place row, as this animal knows it, of what that part holds now; its offsets are the other animal's own | the part holds nothing |

With watching off, and on every row that is not an animal, every place reads unknown (none for
act, part and on; -1 in all 16 places of holds).

### 1f. The acts the body offers now (`options`)

Each offered act (`OptionSense`) names the act, the part that would do it (or none), and the row
it is aimed at (an index into the list of things, or none). In this order:

1. rest (no part, no target), always first;
2. move on (no part, no target), always second;
3. release with no target, one for each sort of part with a part that holds something;
4. then for each row in the list's order: approach, if it is more than 1 cell away; retreat, if it
   is a thing or an animal (never water); and if it is within 1 cell, for each sort of part: strike
   and push (with the part of that sort that holds something, else the first of that sort), and
   grip (the first empty part of that sort), when the row is a thing or an animal and the part can
   move; take in (an empty part of that sort, else the first, which lets go of what it holds),
   when the part is lined; release onto it, when a part of that sort holds something.

The ten acts, by number: 0 approach, 1 retreat, 2 move on, 3 rest, 4 strike, 5 push, 6 grip,
7 take in, 8 release, 9 go to. Go to is never offered; it is the walk the brain may name itself
(2a). Minutes an act runs at most: approach, move on, rest and go to 10; retreat 5; the rest 1. The
brain is asked again only when the act ends; a rest or a walk cannot be broken off.

The part (`PartSense`):

| Place | What |
|---|---|
| index | its place in the body's list of parts (0 trunk, 1 jaw, 2 and 3 forelimbs, 4 and 5 hindlimbs, 6 tail in the seed body) |
| sort | reads 0 (review A7: a number for the sort meant the same in every world) |
| length | metres |
| strength as a mover | its strength now: at full lean mass the seed body's 0 (trunk) to 0.6 (hindlimb), times lean over full lean at the day's first minute, times (1 - 0.3 tiredness) |
| lined | whether it can take food in |
| holds | the 16-place row of what it holds, every place known (`holds_row`; `holds` is its first ten), or none |

## 2. What the brain gives back, and what it is told

### 2a. The choice (`Choice`)

One of:

- **an offered act** (`Which::Option`), by its place in the list of 1f;
- **a walk toward an offset** (`Which::GoTo`): east and south from where it stands, in blocks (8
  cells to 1, with fractions), each held to -64 to 64. The cell aimed at is its own cell plus 8
  times the offset, rounded to the nearest cell (halves away from zero) and held inside the
  ground. It walks toward that cell for up to 10 minutes and stops within 1 cell of it.

With it, **a reason** (`Cause`), for the act log and the reasons check: which reading weighed most
(an index into the readings, or none), what kind of reason (0 inborn, 1 learned, 2 trying
something out, 3 carrying on, 4 other) and how strongly (a number). In judged runs, at one
decision in 50 (chosen by a seeded draw) a copy of the brain is asked again with the named reading set to 0 and the world
counts how often it chooses otherwise.

And **its cost** (`Meter`): the brain adds one for each multiply-add or table read in its inner
loops. The world adds the counts up for the cost table; it changes nothing in the world.

### 2b. What it is told at its next decision (`Outcome`)

| Place | What |
|---|---|
| minutes | how many minutes the act ran |
| change | each reading's change over the act, 8 places (after minus before) |
| energy in | kJ that entered the gut |
| water in | litres that entered the gut |
| damage | the harm the act did to its own body |
| changed | whether the thing acted on broke, opened, moved or was taken in (letting go never counts) |
| newly held | the 16-place row of anything a part holds now that it did not hold when the act began, every place known (`now_holding_row`), or none |

At its first decision, and at the first decision after it is made afresh (4), it is told nothing.

## 3. What a brain never has

- No name, kind or label of anything; no material, no prototype, no number of a thing in the
  world. The sort of a part reads 0. Colour and smell numbers are dealt afresh in every world.
- No reward. What counts as good or bad is the brain's own to form from the readings, starting
  from its inborn numbers.
- Nothing about a thing it does not perceive: not what is inside a thing, not where food or water
  is beyond its senses, not where other animals are beyond its senses. Weight, edge and end area
  only once its own body has met the thing.
- No clock: the minute reads 0 (but see 5 for the inner day length).
- Nothing of the measures, the judge, the scripted animals' workings, the world's seed, or which
  world it is in.
- Not the whole world, and not the world's truth about what it senses. A mind that asks for either
  (`reads_world`, `reads_truth`) is refused by the judge under contract 2 unless it is one of the
  scripted measuring tools (knower, finder, grazer, thrifty grazer, idler), which are never
  candidates (review A8). The tools also read the world's minute. They are a scale, not brains
  inside this contract.

## 4. What a brain must be (the trait `Mind`)

- **Made by name**, with no other argument (`boundary::make`), and **given its inborn list at its
  making** (`set_inborn`, a plain list of numbers; a brain with none ignores it). The judge's
  `--inborn FILE` (one number per line) hands the same list to every animal.
- **Gives its inborn list back** as a plain list (`inborn`; empty for a brain with none), so that
  inheritance inside the world can later vary it.
- **Decides** (`decide`) from what 1 gives, with the outcome of 2b and the seeded draws: numbers
  that depend only on the world's seed, this animal, the minute and a stream number the brain
  names (`Draws`). All chance comes from them.
- **Saved and loaded** (`save`, `load`): its whole state, beginning with its name. Under contract
  2 the world's fingerprint holds every brain's saved state (and the timers of root patches, hives
  and root spots), so that a brain that is not repeatable shows (review B7).
- **Repeatable**: the same world and seed give the same life. Only + - x / sqrt min max abs; no
  outside libraries.
- **Learning switched off** from a given day (`set_learning(false)`, the judge's `--freeze-at D`,
  for the frozen copy of measure 2). A brain that does not learn does nothing.
- **Made afresh**: with the judge's `--reborn-at D` (any world, not only contract 2), at the first
  minute of run day D every living animal's brain is replaced by a fresh one made exactly as at
  birth: the same name, the same inborn list, learning on. The body, the act in progress and what
  the world keeps for the animal (where it was born; what it has touched, gripped or pushed) are
  unchanged. A freeze on the same day reaches the fresh brain.
- **Reports its size** in bytes (`size_bytes`), for the cost table.

## 5. Known limits of version 2, kept on purpose and to be revisited only as a measured change

- Perception beyond reach is "the eight nearest". Om's design (things that stand out, a tilt from
  the animal's state, fading of what never matters) is not built. It would change what a brain is
  given, so it is a new version of this page with its own before-and-after runs, not an edit.
- Colour and smell are bare numbers though they are kinds. A brain should treat them as unordered.
- A thing shows nothing of its contents until it is opened.
- The six readings are the lead's choice of what a body reports. They are the body's physics, and
  each now has a cost in the body; they are still a choice.
- The inner day length is a date in all but name: light lasts 12 hours every day, while the
  inner day length runs from 8 to 16 hours in straight lines over the year, so it tells the day
  of the year.
- When more than 24 things lie within reach the list is cut, by distance and then by token, so
  which of them a brain is shown is chance. With the old order (oldest first) this cut alone
  halved what a finder could store (`LOG.md` E21). A body cannot attend to everything; the
  number 24 is a choice.
- A rest or a walk runs up to ten minutes and cannot be broken off; of two like limbs the world
  chooses which acts (the one that holds something, else the first). Both are the world's
  decrees, to be mended before a hunting animal and before made things.
- Water is always the last row, and it is the only row that cannot be struck, pushed, gripped or
  retreated from, so the offered acts mark it.
- The token and the seeded draws are made by a mixing function that is in the same program. A
  brain written to cheat could work back from them to the world's seed and a thing's number in the
  world. Only reading the brain's code catches that.
