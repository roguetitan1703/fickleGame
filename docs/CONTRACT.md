# The contract between a body and its brain (version 3, 30 Nov 2026: version 2 as frozen on 29 Nov 2026, with one spare place filled on the owner's ruling; written from the code)

**Frozen on the owner's word, 29 Nov 2026**, after the outside reviewer said yes to freezing in
four re-checks running (`research/25-review-six.md`). From here on what crosses between a body
and its brain (sections 1 and 2: every place, its meaning and its size, and the acts) does not
change. Worlds grow by their settings. What may still change, and is said where it stands: what
fills the watching block (1e, below), and the rules for handing a brain in (section 4), which
are not part of what a brain is given.

**Version 3, 30 Nov 2026: one change to the frozen page, on the owner's ruling.** Om ruled on
30 Nov (`RESEARCH-PLAN.md` section 9, ruling 2) that the body's autumn appetite is handed to
the brain as a body reading. Version 3 fills one place that version 2 left spare: place 6 of
the body's readings (1b) now reads how far the body's fat is short of the body's own target.
With it the body's fat clock runs early (below, 1b). Nothing else on this page changes: no
place is added, moved or resized, and no act. Version 2 stays as the setting `--contract 2`,
where place 6 reads 0 as before, so every earlier run can be repeated. Why the clock had to
move before the reading could be handed over is in `LOG.md` (30 Nov, "The autumn appetite
test"): an animal that trusted the clock as first built starved.

What a brain is given, what it gives back, and what it may never have. `WORLD-AND-MEASURES.md`
section 6a: this is settled once and then does not change; worlds grow by their settings, not by
changing this page. Version 2 answers the fourth outside review (`research/23-review-four.md`, A1 to
A8 and B7), and is mended after the fifth (`research/24-review-five.md`, A1 to A5, B4, B5, B9).

**One block is still open: what a brain sees another animal do (1e).** Its size is fixed and will
not change. It reads unknown in the exam (watching is off there). What fills it may still change
until a scripted animal that copies what it sees has shown, with watching on against off, that the
block carries what copying needs. A brain must read it as unknown until told otherwise. Everything
else on this page is meant to last.

Version 3 is the world setting `--contract 3`, and version 2 is `--contract 2`. Both are made for
world A with plain readings, and the judge refuses them otherwise:

`judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt --contract 3 [--watch on]`

For a control, `--contract 3 --contract-off appetite` makes place 6 read 0 again and keeps the
early fat clock.

Without the setting every run is as before (version 1), so earlier runs can be repeated. The code
is `pen/src/boundary.rs` (what crosses: `Senses`, `Seen`, `Watch`, `OptionSense`, `PartSense`,
`Choice`, `Outcome`, the trait `Mind`); the order of the list of things is `mind.rs` (`nearest`,
`enumerate`); what a meeting works out is `meet.rs`. Every place below is written as the code
fills it. Where this page and the code differ, that is a fault.

Words used below. A **cell** is 1 m. A **block** is 8 cells. **Unknown** is written as -1 (the same
coding hardness had in version 1); for a place that holds a choice of values (an act, a part, a
token, yes or no) unknown is "none". The animal's **trunk** is the first part of its body (0.35 m
long in the seed body); its **body weight** is the weight of all its parts (6.79 kg in the seed
body).

## 1. Given at each decision (`Senses`)

### 1a. The clock (`tick`)

Reads 0: the world's minute is not given. That is not the same as having no clock, and a brain may
rebuild one: the minutes each act took are told back (2b) and every founder is born at minute 0, so
a brain that adds them up has the world's minute; light (1c, place 0) gives the hour; and the inner
day length (1c, place 1) gives the date.

### 1b. The body's readings (`needs`), 8 places

| # | Reading | Unit, range, cap |
|---|---|---|
| 0 | reserve | (fat + energy in the gut + lean tissue above the line below which it dies of hunger) in kJ, over a founder's starting value of the same sum. Lean is counted at 4 kJ a gram, the death line is 0.6 of full lean mass. A founder reads 1.0 (22,519 kJ of fat + 9,778 kJ of lean above the line in the seed body); it reads 0 when fat and gut are empty and lean is at the line. No cap. (`reserve_sum`) |
| 1 | water missing | litres short over a tenth of the body's reference mass; 0 when not short; the body dies of thirst at 1.5. No cap |
| 2 | damage | 0 unhurt; the body dies at 1. No cap |
| 3 | tiredness | 0 rested to 1; the world keeps it at most 1 (it rises 1/960 a minute while not resting and falls 1/360 a minute resting). A tired body is weaker (strength x (1 - 0.3 t)) and a moving minute costs more (x (1 + 0.3 t)) |
| 4 | cold | heat the body cannot make up, over its resting rate. No cap |
| 5 | fullness | dry matter in the gut over the room in the gut, 0 to 1 (the gut refuses what does not fit) |
| 6 | fat short of the body's target (version 3; reads 0 in version 2) | (the body's fat target - fat - energy in the gut) in kJ, over the same founder's value that reading 0 is divided by (32,297 kJ on the seed body). Positive when the body holds less than its target, 0 at the target, negative when over it. No cap. The target is a share of full lean mass in fat: 0.11 through the growing year (22,519 kJ on the seed body, which is what a founder is born with, so a newborn reads 0), rising from the longest day to 0.33 (67,557 kJ) when the days pass 12 hours, held there while the days shorten, and back at 0.11 once they lengthen; it moves at most a fifth of that range in a day. (`fat_target`, `new_day`) |
| 7 | spare | reads 0 |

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
24; then up to 8 of the rest within sense range (squared distance at most 144 cells by day, 9 at
night); then the nearest water cell in range (the cell underfoot counts). **Which things beyond
reach are listed, up to eight, is the world's choice and may differ between worlds** (today: the
eight nearest; a world may instead list the ones that stand out most, see 5). Within reach and
beyond reach each are ordered by squared distance, ties broken by this animal's token for the thing.
Water is always the last row. A thing a part holds, its own or another's, is not a row. Dead
animals are not rows (a body left by the dead is a thing).

Each row (`Seen`) has a **token** (`token`): a number by which this animal knows the same thing
again. It is the same for one animal through its life, and differs for each animal and each world.

Each row has 24 places (`row`; its first ten are also `props`):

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
| 14 | how much it stands out | set aside for that amount (`R_STANDOUT`); not built | never: -1 |
| 15 to 23 | spare | -1 | never |

**Touched** means an act of this animal has reached it (review five A5): a strike when the thing
is no higher than the striking part reaches with what it holds; a push, grip or take in when the
thing is no higher than the part's own reach; letting go onto it (the rules have no reach for that,
so it always counts). An act the meeting rules refuse as "above reach" touches nothing, so a fruit
hanging out of reach stays unknown however often it is struck at. Another animal is touched by any
of these acts made on it, a water cell by any act made on it (the rules have no reach for either).

Another animal as a row: length and width are those of its trunk; height is ground height; it is
of flesh (colour, smell and hardness of flesh); weight is its body weight, known once this animal
has pushed it so that it moved; edge and end area read -1 always (the world's rules never read
them: an animal cannot be held). A water cell: 1 cell long and wide, at ground height, still for
the full 60 minutes, wet; hardness of water once this animal has made an act on that cell; weight,
edge and end area -1 always.

### 1e. What another animal is doing (`doing`, the watching block, `Watch`): THE ONE BLOCK STILL OPEN

Every row carries this block, of the same fixed size with watching on or off. With the world
setting `--watch on` (off unless set; off in the exam), a row that is another animal holds the
places below. With watching off, and on every row that is not an animal, every place reads unknown.

| Place | What | Unknown when |
|---|---|---|
| act now (`now`) | the act it last began, of any sort, by its number (1f) | it has not yet made its first decision |
| act (`act`) | its most recent strike, push, grip, take in or release, for up to 60 minutes after that act began, even while it now rests or walks | no such act began in the last 60 minutes (then every place down to "fed" is unknown too) |
| part (`part`) | the place in its body of the part doing that act | as act |
| minutes since (`minutes`) | minutes since that act began, 0 to 60 | as act |
| on (`on`) | this animal's own token for what that act was aimed at, when this animal perceived it when the act began or perceives it now; the set value "me" (`ME`, the largest whole number the place holds) when the act was aimed at this animal itself | the act had no target, or this animal perceived the target neither then nor now |
| aimed at, as it was (`target`) | the 24-place row of what the act was aimed at, as it was when the act began and as this animal then knew it (offsets from where this animal then stood); it stays after the thing is eaten or broken | this animal did not perceive the target when the act began, or the target was this animal |
| changed (`changed`) | yes or no: the act broke, opened, moved or took in its thing (a release never counts) | as act |
| fed (`fed`) | yes or no: it took a thing into its gut by that act | as act |
| parts holding (`parts_hold`) | 16 places, one per part of its body in order: yes if that part holds something now, else no | beyond its number of parts |
| held by the acting part (`holds`) | the 24-place row, as this animal knows it, of what the part doing that act holds now; its offsets are the other animal's own | that part holds nothing, or act is unknown |
| spare | 8 places | always |

**When a watcher sees an act.** An animal decides and carries out a one-minute act (strike, push,
grip, take in, release) in the same step of the world, before the next animal looks. So a watcher
sees such an act only after it is done: what was eaten or broken is gone by then, which is why the
block keeps the target's row as it was when the act began. Animals are stepped in a fixed order
each minute; a watcher stepped after the actor sees the act at "minutes since" 0, one stepped
before it at 1. A watcher that is resting or walking is asked again only when its own act ends
(up to ten minutes), which is why the block holds an act for an hour.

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

The ten acts of today, by number: 0 approach, 1 retreat, 2 move on, 3 rest, 4 strike, 5 push, 6
grip, 7 take in, 8 release, 9 go to. Go to is never offered; it is the walk the brain may name
itself (2a). Minutes an act runs at most: approach, move on, rest and go to 10; retreat 5; the
rest 1. The brain is asked again only when the act ends; a rest or a walk cannot be broken off.

**What may grow without a new version.** Act numbers up to 15 may appear (new acts are numbered
10 to 15), and part places up to 15. The list of offered acts may grow longer, in a world or in a
later stage, so a brain must not count on its length or on where an act stands in it beyond the
first two. The number of parts may differ between animals (and between an animal and its young),
so a brain must not count on seven parts or on what a place in the body is.

The part (`PartSense`):

| Place | What |
|---|---|
| index | its place in the body's list of parts (0 trunk, 1 jaw, 2 and 3 forelimbs, 4 and 5 hindlimbs, 6 tail in the seed body) |
| sort | reads 0 (a number for the sort meant the same in every world) |
| length | metres |
| strength as a mover | its strength now: at full lean mass the seed body's 0 (trunk) to 0.6 (hindlimb), times lean over full lean at the day's first minute, times (1 - 0.3 tiredness) |
| lined | whether it can take food in |
| holds | the 24-place row of what it holds, every place of 0 to 13 known (`holds_row`; `holds` is its first ten), or none |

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
decision in 50 (chosen by a seeded draw) a copy of the brain is asked again with the named reading
set to 0 and the world counts how often it chooses otherwise.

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
| newly held | the 24-place row of anything a part holds now that it did not hold when the act began, every place of 0 to 13 known (`now_holding_row`), or none |
| share (`share`) | how far the act went as a share of what was needed to change its thing, 0 to 1 or more (1 or more: enough), worked from the amounts the meeting rules already compute: **strike** on a thing, the depth of the blow over the thickness it had to pass (its shell or case, else its whole thickness); **push** on a thing, the force over what moves it (0.6 of its weight with contents, in newtons), or over its hold while it is attached; **push** on an animal, the force over 0.6 of its body weight in newtons; **grip**, the grip's force over the thing's weight with contents in newtons, or over its hold if that is larger while it is attached; 0 for a strike, push or grip that could not reach the thing. Unknown for rest, the walks, take in and release, and where the rules work out no such pair: a fixed thing (pushed or gripped), a strike on another animal, a grip of an animal, a grip by a part that already holds something. Under contract 1 unknown |
| cut short (`cut_short`) | 1 when the act ended short of what it was started for, else 0: an approach that ended not beside its thing, or whose thing left the ground (taken, eaten, gone) or whose animal died on the way; a go-to that ended outside its cell or block, or was aimed off the ground and held at the edge; a retreat or a move on that had a minute with no step (blocked or out of strength). A rest, a take-in and the other one-minute acts read 0; an act that runs its full minutes reads 0, whether it arrived or not (a walk still on its way when its minutes run out is not cut short). One blocked minute marks a whole retreat or move-on cut short, however many minutes it moved. Blocked and target gone read the same (1); the place does not say which. No act can yet be broken off by the brain (see 5) |
| spare (`spare`) | 4 places, unknown |

At its first decision, and at the first decision after it is made afresh (4), it is told nothing.

## 3. What a brain never has

- No name, kind or label of anything; no material, no prototype, no number of a thing in the
  world. The sort of a part reads 0. Colour and smell numbers are dealt afresh in every world.
- No reward. What counts as good or bad is the brain's own to form from the readings, starting
  from its inborn numbers.
- Nothing about a thing it does not perceive: not what is inside a thing, not where food or water
  is beyond its senses, not where other animals are beyond its senses. Weight, edge and end area
  only once its own body has met the thing.
- No clock given (but see 1a: it may count one).
- Nothing of the measures, the judge, the scripted animals' workings, the world's seed, or which
  world it is in.
- Not the whole world, and not the world's truth about what it senses. Under contract 2 a mind
  that asks for either (`reads_world`, `reads_truth`) is refused by the judge before the run, and
  the world asks again at every decision (`boundary::decide`): if a mind asks at any decision and
  the name it was **made under** (not the name it gives itself) is not one of the scripted
  measuring tools (knower, finder, finder-learns, grazer, thrifty grazer, idler, sleeper; `TOOLS`), the run stops with a
  message that names it (review five A4); the judge's refusal before the run reads the made name too.
  **A tool's name cannot be re-pointed:** every tool is made and loaded by its name in `boundary.rs`
  (`make_tool`, `load_tool`), and `brains.rs` is asked only for names that are not on `TOOLS`, so a
  tool's name written in `brains.rs` has no effect (the re-check of review six). The tools are never
  candidates. They also read the world's minute. They are a scale, not brains inside this contract.
  The judge's `--told new|old` (LOG.md E28) applies to the finder only; it changes nothing any other
  mind reads (finder-learns judges from its own copy of the materials and ignores it).

## 4. What a brain must be (the trait `Mind`)

- **Made by name**, with no other argument, and **given its inborn list at its making**
  (`set_inborn`, a plain list of numbers; a brain with none ignores it). The judge's `--inborn
  FILE` (one number per line) hands the same list to every animal; **the judge refuses a list of
  more than 64 numbers** (review five B5), and a list holding a number that is not a number.
  **Each number is rounded by the judge to the nearest multiple of 1/256 (halves away from zero)
  and held within -8 and 8** before the brain is given it (review six); the brain is given the
  rounded list. `--inborn-shuffle SEED` hands the list over in an order shuffled by a seeded draw
  of that seed, so the lead can see whether a brain really reads it. `--inborn-zero on` hands over
  a list of zeros of the same length. `--inborn-scale F` multiplies every number by F, then rounds
  and holds it as above.
- **Written into three places to run at all**, all in one file of their own, `pen/src/brains.rs`
  (review six A1): where a brain is made by name (`make`), where it is loaded by name from what it
  saved (`load_named`), and the list of minds allowed with plain readings (`PLAIN`, one name a line;
  `reads_plain` reads it); a mind left off that list is refused under `--readings plain`, so under
  contract 2 it cannot run. A brain's module is declared in `brains.rs` too (`pub mod NAME;`, its
  file `pen/src/brains/NAME.rs`), so registering a brain only adds lines.
  **`brains.rs` is the only existing file a brain's author may edit, and only by adding lines; a
  brain's own code goes in new files.** The list of who may read the world's truth (`TOOLS`) and the
  tools themselves stay in `boundary.rs` and are not the author's to edit. A brain's new files reach
  the world only through `crate::boundary`.
  **The hand-in check** (`fickle-pen handin-check --base REV`, against the revision handed out)
  prints a FAIL line and exits with a failure for each of: a file that existed at REV and changed,
  except `pen/src/brains.rs`, where any removed or changed line fails and added lines pass; in every
  new `.rs` file under `pen/`, any `super::`, `self::`, `include` macro of any kind (`include!`,
  `include_str!`, `include_bytes!`), any attribute with `path` anywhere in it, any `cfg_attr`, any
  `mod` line (a brain is one file; `brains.rs` declares it), any `extern` (`extern crate` included),
  `unsafe`, `env!`, `option_env!`, any `std::`, `core::` or `alloc::` path whose next part is not one
  of `cmp`, `mem`, `fmt`, `vec`, `ops`, `iter`, `convert` (so no `std::fs`, `std::process`,
  `std::env`, `std::net`), or the word `crate` followed (after any whitespace) by anything but
  `::boundary` (`pub(crate)` passes); and any new file outside `pen/src` that is not a document
  (`.md`, `.txt`, `.pdf`). Quoted strings, characters and comments are not read. A hand-in with a
  FAIL line is not run. **This check helps the lead's reading of the code; it is not a wall.** A
  pattern search over source can always be got round, and the lead reads every new file.
- **Gives its inborn list back** as a plain list (`inborn`; empty for a brain with none), so that
  inheritance inside the world can later vary it.
- **Decides** (`decide`) from what 1 gives, with the outcome of 2b and the seeded draws: numbers
  that depend only on the world's seed, this animal, the minute and a stream number the brain
  names (`Draws`). All chance comes from them.
- **Saved and loaded** (`save`, `load`): its whole state, beginning with its name. Under contract
  2 the world's fingerprint holds every brain's saved state (and the timers of root patches, hives
  and root spots; with watching on, the act each animal's watching block shows; with a hold, the
  state held), so that a brain that is not repeatable shows.
- **Repeatable**: the same world and seed give the same life. No outside libraries. A brain, like
  the world, may use only + - x / sqrt min max abs; x / (1 + |x|) is the squashing function to use.
- **Learning switched off** from a given day (`set_learning(false)`, the judge's `--freeze-at D`,
  for the frozen copy of measure 2). A brain that does not learn does nothing. This freeze is the
  brain author's to write.
- **Two measuring hooks with default bodies** (docs/research/33, brief 1; no existing brain changes, nothing a brain
  is given changes): `freeze_learning()`, called once at the first minute of the run day D given to the judge's
  `--freeze-learning-at D` (0 is before the first decision), for every animal: from then on nothing the brain has
  learned about what an act is worth or does may change (what it has perceived where may go on being written); and
  `explain() -> Vec<OptionWhy>`, called by the decision recorder (`--decisions-out`) right after a decision, only for
  recorded animals: for each option it can speak of, `option` (index into the options of that decision), `total`
  (the number it chose by), `terms` (name and value of each part), `trials` (earlier completed trials of that kind it
  counts) and `source` (0 nothing, 1 inborn, 2 the slow learner, 3 memory). Both default to nothing.
- **Held by the world** (review five B4), a freeze the author does not write: with the judge's
  `--hold-at D` (any world, not only contract 2), at the first minute of run day D the world saves
  every living animal's brain with the contract's `save`; at the first minute of every later day it
  loads that saved state back into the brain (`load`, by the name the brain was made under). Within
  a day the brain runs and learns as it likes; each morning it is put back. The body, the act in
  progress and what the world keeps for the animal are unchanged. With `--resave on` (the second
  re-check of review six; off unless set) every brain is saved and loaded every morning from day D
  on (with no hold, from `--resave-at D`): the brain as it is from the save just made that morning,
  a held brain from day D's save, at the same point of the minute; so being loaded tells a brain
  nothing. A held brain can still see that the calendar moved on while its own state did not.
- **Made afresh**: with the judge's `--reborn-at D` (any world), at the first minute of run day D
  every living animal's brain is replaced by a fresh one made exactly as at birth: the same name
  (the name it was made under, not the name it gives itself),
  the same inborn list, learning on. The body, the act in progress and what the world keeps for
  the animal (where it was born; what it has touched, gripped or pushed) are unchanged. A freeze
  on the same day reaches the fresh brain; a hold on the same day saves the fresh brain.
- **Reports its size** in bytes (`size_bytes`), for the cost table.

## 5. Known limits of version 2, kept on purpose and to be revisited only as a measured change

- Which things beyond reach are listed is the world's choice (1d); today it is the eight nearest.
  Om's design (things that stand out, a tilt from the animal's state, fading of what never matters)
  is not built. It fits this page as a world setting: it chooses which rows are listed and fills
  place 14 of the row (how much it stands out); nothing else changes.
- Colour and smell are bare numbers though they are kinds. A brain should treat them as unordered.
- A thing shows nothing of its contents until it is opened. How thick its shell is, how firmly it
  is attached and how strongly it is guarded are not given as amounts; a brain learns them from the
  share an act reached (2b) and from the harm it took.
- The six readings are the lead's choice of what a body reports. They are the body's physics, and
  each now has a cost in the body; they are still a choice.
- The inner day length is a date in all but name: light lasts 12 hours every day, while the
  inner day length runs from 8 to 16 hours in straight lines over the year, so it tells the day
  of the year.
- The appetite reading (place 6, version 3) is the lead's schedule, chosen on a measurement
  and not on a body's physics: a told animal that eats only while the reading is above 0 lives
  two years at eight to a world (92 of 96 alive at day 320 on worlds 1 to 12, against 93 for
  the same animal eating freely), and under the first schedule (rising only once the days are
  under 12 hours) 44 of 48 starved. The top of 0.33 is the body's own number from before. While
  the days still shorten in the first half of the hard season the reading stays above 0 though
  there is nothing to eat; after the shortest day it falls below 0. A brain is not told any of
  this; it is given the number.
- When more than 24 things lie within reach the list is cut, by distance and then by token. A
  body cannot attend to everything; the number 24 is a choice. The token is fixed for an animal's
  life, so the same things lose every tie for the same animal: in crowded places each animal has a
  lasting blind spot of its own, not fresh chance each time. With the old order (oldest first) this
  cut alone halved what a finder could store (`LOG.md` E21).
- A rest or a walk runs up to ten minutes and cannot be broken off; of two like limbs the world
  chooses which acts (the one that holds something, else the first). Both are the world's
  decrees, to be mended before a hunting animal and before made things. "Cut short" (2b) already
  says when a move stopped short of where it was aimed; when the first is mended it will also say
  when an act was broken off.
- Water is always the last row, and it is the only row that cannot be struck, pushed, gripped or
  retreated from, so the offered acts mark it.
- The token and the seeded draws are made by a mixing function that is in the same program. A
  brain written to cheat could work back from them to the world's seed and a thing's number in the
  world. Only reading the brain's code catches that.
- For diagnosis only, `--contract-off` turns named parts of version 2 back to version 1: clock,
  rows, reserve, order, sort, and touch (a thing touched by any act made on it).
