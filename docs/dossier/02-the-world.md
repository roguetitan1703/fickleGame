# 2. The world

Questions this document answers, and nothing else:

1. How is a world generated? Step by step from the code: what is drawn from the seed, in what
   order, with what ranges.
2. What never varies between worlds?
3. What exactly is the hard season, and does anything announce it?
4. What was deliberately left out of the world, and where is that decision recorded?
5. What exists in the world only because an animal's mind needed it?

Also given, because the other documents need them: the units of space and time, what an animal
can sense and at what range, and the full list of acts an animal can take.

**Words used here.** The **pen** is the small simulated piece of ground in which the project's
animals live; it is a separate program from the older world-map game (`pen/src/`, built program
`fickle-pen`). The pen has two sizes: the **small pen** (48 by 48 cells, no seasons, the oldest
version) and the **big pen** (96 by 96 cells, seasons, cold). **World A** is the big pen with the
160-day year and the settings described below; it is the only world the exam uses. A **world**
in this document means one world A made from one **seed** (a whole number). "World 11" is world A
made from seed 11. The **exam** is the test set for the brain builders in `docs/ML-TASK.md`,
which the record also calls **the sheet**. **Building worlds** are seeds 1 to 40, which builders
may use freely; **held-back worlds** are seeds 41 to 60, which builders are asked not to tune on;
**sealed worlds** are seeds 101 to 130, which the program refuses to run without a special flag.
A **brain** (or mind) is the program that chooses an animal's acts. **Scripted animals** (also
called **tools**) are hand-written measuring animals, not brains: the **grazer**, **thrifty
grazer**, **idler**, **random one**, **sleeper**, **knower** (told the whole world) and the
**finder** (told the world's rules, finds things for itself; **patient** when it limits looking
about to 120 minutes a day, **restless** when it does not; a **told finder** is a finder that is
told the true worth of each food). **Dealt** means drawn afresh for each world from its seed. A
**kind** is one sort of thing (fruit, nut, small stone...), set by a prototype in the code. A
**stand** is a low fruit bush of the "food by rate" setting. The **contract** (`docs/CONTRACT.md`)
is the fixed list of what a brain is given and may do.

---

## The record

Everything in this part is quoted code, quoted documents, or a figure with its source. Figures
worked out by the writer are marked "worked out here" with the sum.

### R1. Units of space and time

| unit | value | source |
|---|---|---|
| cell | 1 metre; animals and things sit on whole cells | `CONTRACT.md` "Words used below": "A **cell** is 1 m." |
| block | 8 cells | `world.rs`: `pub const BLOCK: i32 = 8;` |
| the ground | 96 by 96 cells in the big pen | `world.rs` `World::bare`: `let (gw, gh) = if settings.big { (96, 96) } else { (48, 48) };` |
| tick | 1 minute | `world.rs`: `pub const DAY: i64 = 1440;` (ticks in a day) |
| day | 1,440 ticks | as above |
| year in world A | 160 days | `world.rs`: `pub const CAL_A: Calendar = Calendar { year: 160, starts: [0, 35, 75, 110] };` |
| the exam's run | 320 days (two years) | `ML-TASK.md` section 3: "320 days" |
| walking speed | up to 3 steps a minute, each to one of the 8 neighbouring cells | `world.rs` `move_toward`: `for _ in 0..3 {` over `DIRS` (8 directions) |

The run starts on run day 0, which is year day 0, the first day of spring:
`situations.rs`: `pub const A_START: i64 = 0;` ("from year day 0 (the first day of spring)").

### R2. Which world: the exam's settings

The exam's command (`ML-TASK.md` section 3):

> `judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt --contract 2 --sizes dealt --supply held --shape dealt --ground dealt --dead body --measures on`, 320 days.

What each switch sets in the code (`situations.rs` `settings_a`, `settings_a_food`, `world_a_e15`,
`E15::apply`; `world.rs` constants):

| switch | setting in the code | constants |
|---|---|---|
| `--world a` | big pen, calendar `CAL_A`, start day `A_START` = 0 | `CAL_A` above |
| `--decay on` | `DECAY_A` | `Decay { on: true, hang_max: 5 * 1440, wander_life: 20 * DAY }` |
| `--food rate` | `FOOD_RATE` | `stand_fruit_kg: 0.0112, stands: 120, stand_gap: 5, stand_cycle: 40, stand_bear: 10, stand_every: 80, stand_every_hard: 400, stand_cap: 2, stand_start: 1, tree_every: 480, nut_every: 1440, patches: 12` |
| `--reach on` | `REACH_A` | `Reach { on: true, cap: 24, beyond: 8 }` |
| `--readings plain` | `READINGS_PLAIN` | reserve unit 22,519 kJ |
| `--tired cost` | `TIRED_COST` | `strength: 0.3, moving: 0.3` |
| `--looks dealt` | colour and smell numbers dealt per world | stream `p::LOOKS` |
| `--contract 2` | contract version 2 | `CONTRACT.md` |
| `--sizes dealt` | sizes dealt per kind and per thing | kind 0.7 to 1.4, thing 0.8 to 1.2 |
| `--supply held` | a kind dealt f times larger grows 1/f as many | `World::held_count`, `held_back` |
| `--shape dealt` | width and hanging heights dealt | kind width 0.8 to 1.25, thing 0.9 to 1.1, heights 0.8 to 1.25 |
| `--ground dealt` | ponds placed by the seed | stream `p::GROUND` |
| `--dead body` | a dead animal leaves a body of flesh | `Settings::dead_body` |
| `--measures on` | the measures are kept; they only read | `LOG.md` E17: "the world's fingerprint is the same with them on, off" |

Number of animals: eight in the exam (`ML-TASK.md` section 5 item 1: "Eight animals, two years");
six is also run "and carries no bar".

Every random number in the world comes from a hash of four numbers, (world seed, an id, a tick,
a purpose), not from a running generator (`rng.rs`: `pub fn h4(world: u64, id: u64, tick: u64,
purpose: u64) -> u64`). So each step below has its own stream, keyed by its own id and purpose,
and the order of the steps does not shift any other step's draws. The purposes are named in
`rng.rs` `mod p`: `MAP` 2, `GROW` 10, `NUT` 11, `RAIN` 30, `LEAF` 31, `HOP` 32, `LOOKS` 40,
`CHANGE` 41, `SIZE` 42, `GROUND` 43, `SUPPLY` 44, `SHAPE` 45.

### R3. How a world is generated, step by step

Read from `World::new_with` and `World::bare_sized` in `pen/src/world.rs`, in the order the code
runs, with the exam's settings. "Land cell" means a cell with no water: `land_cell` draws up to
200 random cells and takes the first with terrain 0, else gives cell (0, 0)
(`for _ in 0..200 { ... } (0, 0)`).

| step | what | how many | drawn from the seed | ranges and constants |
|---|---|---|---|---|
| 1 | Material table A, plus the big-pen rows (leaf, leaf mould, tough stalk, tuber flesh, hopper flesh, comb wall, comb) and the decay row (rotten bitter pulp) | 21 materials | nothing | `materials.rs` `table(false)`, `add_big_rows`, `add_decay_rows` |
| 2 | Bare ground | 96 x 96 cells | nothing | `World::bare` |
| 3 | Looks dealt: every material's colour number shuffled among the materials, and separately its smell number | 21 rows | stream `p::LOOKS`, ids 0 (colours) and 1 (smells) | `deal_looks_on`: "A shuffle from the last row down: row i takes the number of a row drawn from 0..=i. Numbers shared before may be shared after; how many distinct numbers there are stays." |
| 4 | Prototypes of the 17 kinds (fruit, berry, nut, nut kernel, small, medium and flat stone, stick, log, grub, cap, leaf, tuft, tuber, hopper, hive, comb) | 17 | nothing | `build_protos`; sizes in R5 |
| 5 | Two pond centres | 2 | `Draw::new(seed, 0, 0, p::GROUND)` | `let x = 4 + d.below((gw - 8) as usize)` (so 4 to 91 on each axis); the second at least 30 cells from the first: `< 900` on the squared distance is redrawn |
| 6 | The founders' pond (the pond the animals are born near) | 1 of 2 | `Draw::new(seed, 1, 0, p::GROUND).below(2)` | |
| 7 | Each pond's water: the 60 cells nearest its centre; a water cell with any dry neighbour (of 8) is shallow (walkable, drinkable), the rest deep (not walkable) | 2 x 60 cells | nothing | `cells.iter().take(60)`; `w.terrain[i] = if shallow { 1 } else { 2 };` `walkable`: `self.terr(x, y) != 2` |
| 8 | Rock overhangs: a fixed thing of stone, 2.0 m long, 1 x 1 m, 1,000 kg, cover 0.8 | 16 | `Draw::new(seed, 7000 + g, 0, p::MAP)`, a land cell | `BIG_OVERHANGS: u64 = 16`; `COVER_OVERHANG: f64 = 0.8` |
| 9 | Thickets: a fixed thing of wood, 1.5 m long, cover 0.5 | 40 | ids 7100 + g | `BIG_THICKETS: u64 = 40`; `COVER_THICKET: f64 = 0.5` |
| 10 | 24 draws for the old low bushes, made and thrown away "so trees, berry bushes and nut trees keep the cells they have" | 24 draws | ids 1001 to 1024, `p::MAP` | `w.settings.bushes * 4` (bushes = 6) |
| 11 | Stands (low fruit bushes): each on a land cell at least 5 cells from every stand before it; height of fruit 0.3 m, stem 0.6 m tall, cover 0.15 | 120 | one stream, `Draw::new(self.seed, 9000, 0, p::MAP)`, redrawn until it fits | `stands: 120, stand_gap: 5` |
| 12 | Each stand's phase in its 40-day cycle | 120 | `Draw::new(self.seed, 9100 + k, 0, p::GROW).below(40)` | bears on the first 10 days of each 40 |
| 13 | Fruit trees: fruit at 1.2 m, at most 6 hanging, one every 480 minutes, falls after 2,880 minutes hanging, stem 3.0 m, cover 0.3 | 16 | ids 1025 to 1040 (continuing the count of step 10), land cells | `BIG_TREES: u32 = 16`; `add_plant("tree", x, y, P_FRUIT, 1.2, tree_every, 6, 2880, 40.0, 0, 3.0)` |
| 14 | Berry bushes: berries at 0.3 m, at most 4, one every 120 minutes, summer only | 12 | ids 1041 to 1052 | `BIG_BERRIES: u32 = 12`; `fruit_every` = `BIG_FRUIT_EVERY` = 120 |
| 15 | One nut tree beside each pond: of the land cells within 20 cells of the pond's centre, the one whose 7 x 7 drop area (deep water left out) is nearest to 3 tenths shallow water | 2 | nothing (worked from the ponds) | `> 400` squared distance excluded; `(sh as f64 / tot as f64 - 0.3).abs()` |
| 16 | The other nut trees; each drops one nut a day in autumn within 3 cells | 6 | ids 1053 onward, land cells | `BIG_NUT_TREES: u32 = 8`; `nut_every: 1440` |
| 17 | Each plant's growth phase: an offset of 0 to 239 minutes | per plant | `h4(self.seed, 3000 + idx, 0, p::GROW) % 240` | |
| 18 | Starting fruit: a stand bearing on day 0 holds 1, a bare one none; other fruit plants half their cap rounded up (tree 3, berry bush 2); with the supply held, 1/f of each (a whole number by a draw) within the cap | | `p::SUPPLY` | "SPEC GAP 5" |
| 19 | Loose things, each on a land cell | 48 small stones, 32 medium, 32 flat, 32 sticks | ids 2001 to 2144 | `BIG_SMALL_STONES: u32 = 48` etc. |
| 20 | Grubs under each flat stone at the start (1/f of one, a whole number) | up to 32 | `p::SUPPLY` | `flat.birth = Some((P_GRUB, false))` |
| 21 | Logs, each on a land cell, with 3 grubs inside (1/f each) | 12 | ids 2145 to 2156 | `BIG_LOGS: u32 = 12`; "SPEC GAP 6: a log starts with 3 grubs" |
| 22 | Root patches, each with one tuft holding one tuber | 12 | `Draw::new(seed, 8000 + i, 0, p::MAP)` | `patches: 12` (`FOOD_RATE`) |
| 23 | Hives on 6 of the 16 fruit trees, at 0.5 m (times the dealt height factor), each holding comb | 6 | `Draw::new(seed, 8100, 0, p::MAP)` picks trees | `HIVES: usize = 6`, `HIVE_HEIGHT: f64 = 0.5` |
| 24 | The animals: each on a land cell, redrawn up to 2,000 times until within 48 cells of the founders' pond's centre | 8 | `Draw::new(seed, 4000 + ci, 0, p::MAP)` | `> 2304` squared distance is redrawn |

Every thing made by `spawn` (all kinds of step 4: fruit, berries, nuts, stones, sticks, logs,
grubs, tufts, tubers, hives, comb, and later caps, leaves, hoppers) has its size dealt as it is
made (R5). Plant stems, overhangs and thickets are not dealt: they are added directly with fixed
sizes (`add_stem`: `Thing::new(label, tall, 0.3, 0.3, 1000.0, wood)`; `shelter_thing`). Nothing
stops two things sharing a cell; only stands are kept apart from each other.

The code's comment on step 24, written by the lead (`world.rs`, inside `new_with`):
> "Lead, 27 Nov: big pen founders start within 48 m of the first pond (20 m was tried: too
> crowded, they ate the place bare). Scattered over 96 m, 27 of 120 died of thirst before
> finding water."

### R4. What grows and changes during a run

From `World::tick`, `growth`, `grow_caps`, `things_tick` and `a2_tick` in `world.rs`. Season bits
in the code: spring 1, summer 2, autumn 4, hard season (called winter in the code) 8. Energies are
before sizes are dealt; worked out here as weight x (1 - water share) x 1,000 x kJ per gram of dry
matter, from `build_protos` and `materials.rs` (table below).

| source | what it makes | when | rate | at most | energy of one (worked out here) |
|---|---|---|---|---|---|
| stand (120) | fruit of sweet pulp, 11.2 g, at 0.3 m | every season, on its 10 bearing days of 40 | one per 80 min; one per 400 min in the hard season | 2 hanging | 0.0112 x 0.27 x 1000 x 6.6 = 19.96 kJ (kit check: "a stand fruit 20.000 kJ") |
| fruit tree (16) | fruit of sweet pulp, 100 g, at 1.2 m | spring, summer, autumn (`S_FRUIT: u8 = 1 \| 2 \| 4`) | one per 480 min | 6 hanging | 0.1 x 0.27 x 1000 x 6.6 = 178.2 kJ |
| berry bush (12) | berry of bitter pulp, 50 g, at 0.3 m; harm 0.001 a gram | summer only (`S_BERRY: u8 = 2`) | one per 120 min | 4 | 89.1 kJ and 0.05 damage |
| nut tree (8) | nut: a case 10 g, hardness 8, 3 mm skin, holding a kernel of 50 g | autumn only (`S_NUT: u8 = 4`) | one a day, dropped within 3 cells | none | kernel 0.05 x 0.9 x 1000 x 16.9 = 760.5 kJ |
| trees and nut trees | leaf, 5 g | autumn (`S_LEAF: u8 = 4`) | one per 180 min each (`LEAF_EVERY`) | none | 18.98 kJ |
| flat stone (32) | grub under it | spring to autumn (`S_GRUB`) | one per 2,880 min | 1 under it | 0.03 x 0.34 x 1000 x 18.7 = 190.7 kJ |
| log (12) | grub inside it (bark 1.5 hard, 5 mm skin) | spring to autumn | one per 1,440 min | 6 inside | 190.7 kJ |
| log | cap of pale flesh, 20 g, within 2 m; harm 0.015 a gram | autumn only (`S_CAP: u8 = 4`) | one per 1,080 min | 2 standing | 20 kJ and 0.30 damage |
| root patch (12) | a new tuft (tough stalk, hardness 3, 1 cm skin) holding a tuber of 80 g, once the old tuft is gone | every season (no season test in the code) | 2 days after the old tuft is gone (`TUFT_BACK: u32 = 2 * 1440`) | 1 | tuber 0.08 x 0.25 x 1000 x 14 = 280 kJ |
| hive site (6) | a new hive (comb wall, 1 cm skin, guard 0.08 damage to any act with reach under 0.9 m) holding comb of 100 g | summer only (`S_HIVE: u8 = 2`) | 10 days of summer after the old one is gone | 1 | comb 0.1 x 0.8 x 1000 x 16 = 1,280 kJ |
| the whole ground | a hopper (15 g) on a random land cell; it wanders (0.2 a minute) and moves 2 cells away from an animal within 1 m (0.5 a minute) | spring to autumn (`S_HOPPER`) | one per 60 min | 30 alive | 0.015 x 0.34 x 1000 x 18.7 = 95.4 kJ |
| the sky | rain on a day, starting on a whole hour from 0 to 18, lasting 3 to 6 hours; it wets an animal in a cell whose cover is under 0.3 | every season | chance a day `RAIN_CHANCE: [f64; 4] = [0.4, 0.2, 0.4, 0.3]` (spring, summer, autumn, hard season) | | |

With the supply held, each growing makes 1/f things (f the kind's dealt size factor; a whole
number whose mean is 1/f), and each regrowth wait is f times as long, so that "a kind dealt
larger grows proportionally fewer" (`world.rs` `held_count`, `held_back`). Caps on how many may
hang or lie are not changed. `LOG.md` E26: "with supply held, the comb's energy a day is off by
up to 21% in 10 of 12 worlds, because hives regrow in whole numbers; every other kind is within
5%."

Decay (`DECAY_A`, `materials.rs` `table` and `add_big_rows`): a thing lying on dry ground, not
attached, not in water, not a tuft on its own patch and not a hopper, is removed with its
contents after lying for its material's time: sweet, bitter and rotten pulp 5 days; flesh, grub
flesh, pale flesh, hopper flesh 3 days; nut kernel and nut case 120 days; leaf, leaf mould, tough
stalk, tuber flesh 20 days; comb wall and comb 120 days; stone, wood, bark, tooth and water never.
Sweet and bitter pulp turn to rotten pulp after 1 day on the ground (`ticks: 1440`). Hanging fruit
falls after at most 5 days (`hang_max: 5 * 1440`). A hopper lives 20 days (`wander_life: 20 *
DAY`). A nut case in water softens to hardness 2 over 480 minutes and hardens again over 1,440
out of it (`Soak { material: case, to_hardness: 2.0, wet_ticks: 480, dry_ticks: 1440 }`).

Water: the ponds never change. A drink is at most 0.2 litres (`body.rs`: `DRINK_MAX: f64 = 0.2`).
Standing in water, or in rain under cover below 0.3, makes an animal wet for 60 minutes
(`WET_TICKS: i64 = 60`), and a wet body loses heat 1.5 times as fast (`K_WET: f64 = 1.5`).

Cover and warmth: the cover of a cell is the sum of the `cover` of every thing within 1 cell of
it, at most 0.9 (`COVER_CAP`); the local temperature is the air plus 4 degrees per unit of cover
(`COVER_WARMTH: f64 = 4.0`). Covers: overhang 0.8, thicket 0.5, fruit tree and nut tree stem 0.3,
stand and berry bush stem 0.15, log 0.15, medium and flat stone 0.05, stick and leaf 0.03.

Supply measured on the program (`LOG.md` E11, food by rate, worlds 11 to 20, before sizes were
dealt): "open 13,100 to 13,400 kJ a day (paper 12,600), guarded 15,400 to 21,800 (paper 15,600),
hard season guarded 5,940 (paper 5,900)." **Open** food is food that needs no act but walking and
taking in (stand fruit, hoppers); **guarded** food needs something broken, moved or reached first
(fruit above reach, kernels, tubers, grubs, comb) (`supply.rs`: `OPEN`, `GUARDED`).

### R5. What is dealt per world

| what | range | keyed on | code |
|---|---|---|---|
| colour number of each material | a shuffle of the 21 materials' existing numbers | world seed | `deal_looks_on`, stream `p::LOOKS` id 0 |
| smell number of each material | a separate shuffle | world seed | id 1 |
| a kind's mass factor | uniform 0.7 to 1.4 | world seed and kind | `kind_factor`: `0.7 + 0.7 * Draw::new(self.seed, proto as u64, 0, p::SIZE).f()` |
| a thing's own mass factor | uniform 0.8 to 1.2, on top of the kind's | world seed and the thing's number | `thing_factor`: `0.8 + 0.4 * ...` |
| what the mass factor f does | weight (so energy and water held) x f; length, width, thickness and skin x the square root of f; end area x f; hardness, toughness, colour, smell, decay and edge unchanged | | `deal_size` |
| a kind's width against its length | uniform 0.8 to 1.25 | world seed and kind | `shape_kind` |
| a thing's further width | uniform 0.9 to 1.1 | thing's number | `shape_thing` |
| each fixed height at which things hang (fruit 1.2 m, stand fruit and berries 0.3 m, hives 0.5 m) | x uniform 0.8 to 1.25 | world seed, kind and height | `height_factor` |
| how many of a kind each growing makes, and regrowth waits | 1/f and f, by draw | world seed, minute, thing | `held_draw`, stream `p::SUPPLY` |
| pond centres, founders' pond | R3 steps 5 and 6 | world seed | `p::GROUND` |
| every place: shelters, stands, trees, bushes, stones, sticks, logs, patches, hives, animals | R3 | world seed | `p::MAP` |
| each stand's phase, each plant's and log's growth offset | R3 | world seed | `p::GROW` |
| which days rain, and when | R4 | world seed and day | `p::RAIN` |
| where hoppers appear and how they move | R4 | world seed, minute | `p::HOP` |
| where nuts and leaves fall | R4 | world seed, plant, minute | `p::NUT`, `p::LEAF` |

Base sizes before dealing (`build_protos`; length x width x thickness in metres, weight in kg):
fruit 0.05 x 0.05 x 0.05, 0.1; berry 0.015 cube, 0.05; nut 0.04 cube, case 0.01 with skin 0.003;
kernel 0.03 cube, 0.05; small stone 0.05 cube, 0.2, edge 0.3; medium stone 0.10 cube, 1.0, edge
0.3; flat stone 0.30 x 0.30 x 0.03, 6.0; stick 0.8 x 0.02 x 0.02, 0.15; log 1.0 x 0.2 x 0.2, 100,
fixed in place; grub 0.03 cube, 0.03; cap 0.02 cube, 0.02; leaf 0.1 x 0.05 x 0.002, 0.005; tuft
0.1 x 0.06 x 0.06, 0.02, skin 0.01; tuber 0.08 x 0.05 x 0.05, 0.08; hopper 0.04 x 0.02 x 0.02,
0.015; hive 0.2 x 0.15 x 0.15, 0.05, skin 0.01; comb 0.1 x 0.06 x 0.04, 0.1.

**The fruit's mass factor in worlds 1 to 60** (read from `pen/out/review6/dealt_all.txt`, written
29 Nov 04:40 by the program's `dealt` command; the file does not say who ran it, and it was not
rerun for this document; the kind factor depends only on the seed and the kind, so it holds for
the exam settings). Summed by the writer (worked out here from the 60 lines of that file):

| | value |
|---|---|
| lowest | 0.706 (worlds 9 and 21) |
| highest | 1.392 (world 3) |
| mean over worlds 1 to 60 | 1.048 |
| mean over worlds 1 to 40 / 41 to 60 | 1.026 / 1.092 |
| worlds under 0.85 | 13 of 60 |
| worlds over 1.2 | 16 of 60 |

The same factor applies to tree fruit and stand fruit (both use the fruit prototype). Why it
matters, in the record's words: `ML-TASK.md` section 3: "Worlds are still not equally easy: a
larger helping pays a walker better, so a world whose fruit was dealt small is a poor one." And
review six, as entered in `LOG.md`: "Where fruit is dealt small, six thrifty grazers have 2 to 4
alive at day 110 and eight patient finders end with 13,300 to 23,900 kJ; where it is dealt large,
6 of 6 and 53,000 to 64,500."

Distances from birthplace to water (`LOG.md` E29, 12 worlds): "Birthplaces lie 17 to 26 cells
from water on average, up to 43." The `dealt_all.txt` file gives, per world, the founders'
farthest distance from the founders' pond's centre (six animals): 32.0 to 47.9 m over worlds 1 to
60.

### R6. What never varies between worlds

From the code, with the exam's settings. Each line below is a constant or a rule with no draw in
it.

- The size of the ground (96 x 96 cells) and of each pond (60 cells, edge cells shallow).
- The calendar: 160 days; spring days 0 to 34, summer 35 to 74, autumn 75 to 109, hard season 110
  to 159 (`CAL_A`). The run starts on day 0.
- Air temperature by day and hour (R7) and day length by day (R7). Light: 06:00 to 18:00 every
  day of the year (`is_day`: `(360..1080).contains(&m)`).
- Rain's chance a day by season (only which days it falls is dealt).
- How many there are of each thing: 16 overhangs, 40 thickets, 120 stands, 16 fruit trees, 12
  berry bushes, 8 nut trees (2 of them by the ponds), 48 small stones, 32 medium, 32 flat, 32
  sticks, 12 logs, 12 root patches, 6 hives, at most 30 hoppers. (With the supply held, how many
  fruit, nuts, grubs and so on each growing makes does vary, by 1/f.)
- Every rate and season of growth in R4, every cap, every decay time.
- Every material's hardness, energy per gram, water share, digestion time and harm. Only colour
  and smell numbers are shuffled.
- The animal's body (`BODY-NUMBERS.md`: "It holds nothing about any thing in the world"; the seed
  body is the same for every animal in every world).
- The acts and the senses (R8, R9).
- The stems of plants (fixed sizes, not dealt), overhangs and thickets.

`ML-TASK.md` section 3 lists what stays the same as "keys to a thing's kind":

> "hardness is exact per material; weight and end area over length squared are exact per kind;
> the heights kinds hang at do not overlap; width over length falls in bands by kind; only stones
> have an edge of 0.3; water's size is the same; the calendar is the same; a nut tree stands by
> each pond."

Against the code, two of these need saying (worked out here, not measured): stand fruit and
berries both hang at a nominal 0.3 m (`place_stands`: `add_plant("low bush", x, y, P_FRUIT, 0.3,
...)`; berry bushes `add_plant("berry bush", x, y, P_BERRY, 0.3, ...)`), each multiplied by its
own factor of 0.8 to 1.25, so both fall between 0.24 and 0.375 m across worlds and either may hang
higher in a given world. And the flat stone has edge 0 (`Thing::new` sets `edge: 0.0`; only the
small and medium stones are given `edge = 0.3`).

### R7. The hard season

**Days.** Year days 110 to 159: run days 110 to 159 in year one and 270 to 319 in year two
(`CAL_A`). Fifty days. The code calls it winter; the documents call it the hard season.

**Temperature.** Each season's mean belongs to its middle day, with straight lines between
(`Calendar::day_mean`). Middle days 17, 55, 92, 135 (kit check `world_a_calendar_check` requires
`mids == vec![17, 55, 92, 135]`); means `SEASON_MEAN: [f64; 4] = [12.0, 22.0, 10.0, 2.0]`. Within a
day the air is the mean minus 6 at 05:00 and plus 6 at 15:00, straight lines between
(`DAY_SWING: f64 = 6.0`; `body.rs` `air_shape`).

**Day length**, which the animal senses (R8, inner sense 1): straight lines from 960 minutes on day
55 down to 480 on day 135 and back up (`Calendar::day_length`; kit check: "day length at
midsummer 960, at midwinter 480"). It falls by 6 minutes a day from day 55 to day 135 (worked out
here: 480 / 80 days).

Worked out here from those formulas:

| year day | season | day mean, degrees | coldest hour (05:00) | day length, minutes | inner sense 1 (minutes / 1,440) |
|---|---|---|---|---|---|
| 0 | spring, first day | 7.95 | 1.95 | 630 | 0.4375 |
| 55 | summer, middle | 22.0 | 16.0 | 960 | 0.667 |
| 75 | autumn, first day | 15.51 | 9.51 | 840 | 0.583 |
| 92 | autumn, middle | 10.0 | 4.0 | 738 | 0.513 |
| 100 | autumn | 8.51 | 2.51 | 690 | 0.479 |
| 109 | autumn, last day | 6.84 | 0.84 | 636 | 0.442 |
| 110 | hard season, first day | 6.65 | 0.65 | 630 | 0.4375 |
| 135 | hard season, middle | 2.0 | -4.0 | 480 | 0.333 |
| 159 | hard season, last day | 7.71 | 1.71 | 624 | 0.433 |

(Sums: day 110 is 18 days into the 43-day line from 10 to 2 degrees: 10 - 8 x 18/43 = 6.65; day
length at day 110 is 720 + 240 x (1 - 2 x 55/80) = 630.) Under cover the local temperature is up
to 3.6 degrees higher (0.9 x 4).

**What changes on day 110** (R4 table, read against the season bits):

| | autumn (days 75 to 109) | hard season (days 110 to 159) |
|---|---|---|
| stand fruit | one per 80 minutes while bearing | one per 400 minutes while bearing (a fifth) |
| tree fruit | grows | stops |
| berries | none (summer only) | none |
| nuts | 8 trees drop one a day each | none dropped; nuts already lying stay up to 120 days |
| leaves, caps | grow | stop |
| grubs (logs, flat stones) | regrow | stop regrowing; those already inside or under stay |
| hoppers | one an hour while under 30 | none made; each lives 20 days, so the last are gone by about day 129 (worked out here: made at most on day 109, plus 20) |
| tufts (tubers) | regrow 2 days after gone | the same (no season in the rule) |
| hives | no regrowth after summer | no regrowth |
| rain chance a day | 0.4 | 0.3 |
| water | ponds unchanged | unchanged |

Worked out here, before sizes are dealt: the autumn nuts are 8 trees x 35 days = 280 nuts x 760.5
kJ = 212,940 kJ of kernels; tubers give 12 patches / 2 days x 280 kJ = 1,680 kJ a day. Spread
over the 50 hard-season days that is 4,259 + 1,680 = 5,939 kJ a day, which is E11's measured
"hard season guarded 5,940". Stand fruit in the hard season: about 30 of 120 stands bear at once
(10 days in 40), each 1,440 / 400 = 3.6 fruit a day x 20 kJ = about 2,160 kJ a day for the whole
ground, against 10,800 in the growing seasons (E12: "Stands could grow 10,800 kJ a day").

The record states two different paper figures for hard-season guarded food. `HAND-DAY.md`
section 3: "4,700 a day in the hard season (about 390 per animal)". `LOG.md` E11: "hard season
guarded 5,940 (paper 5,900)". `LOG.md` review four, E18 prediction, repeats 4,700.

What the hard season asks of a body, as the record now states it. `ML-TASK.md` section 3: "The
hard season asks nothing of a fat body: lying still through it is right, and the animals that live
rest about 21 hours a day. It is not a test, and no figure of the exam is read from the hard season
alone." `LOG.md` review five: "The hard season in this world is a fifty-day fast, with or without a
fat limit, and nothing an animal does in it is examined." `LOG.md` review four: "A body may hold
163,775 kJ of fat: 133 days of rest against a 50-day hard season." `LOG.md` review five, E23
prediction: "Lying still for 50 days costs about 64,500 kJ; a body has 9,778 kJ of lean above the
death line, so it needs about 55,000 kJ of fat on day 110."

**Does anything announce it?** There is no event, message or sense that marks day 110 by itself.
What an animal can sense that changes before it, from the code:

| signal | sensed by | starts changing | days before day 110 | what it reads on day 110 |
|---|---|---|---|---|
| day length | inner sense 1 (`boundary.rs` `inner`: `w.day_length(w.tick / DAY).0 / DAY as f64`) | falls every day from day 55 | 55 | 0.4375, a value it has on no other day between day 55 and day 135; the same value on day 0 while rising |
| temperature | inner sense 2 (local temperature / 40) | falls from day 55 (22 degrees) to day 135 (2 degrees), no step at day 110 | 55 | day mean 6.65 degrees, with the hour and cover on top |
| food in view | rows of things (R8) | at day 75 berries stop and nuts, leaves and caps appear; at day 110 those stop and stand fruit slows | 35 | |
| the body's coat | not sensed by a brain; a body rule | coat target falls once day length is under 720 minutes, from day 96 (worked out here: `ct = 1.0 - COAT_DROP * s`, `s = (D_C - d) / D_W`, `D_C` = 720) | 14 | target 0.88 |

The contract says plainly that day length is a date: `CONTRACT.md` section 5: "The inner day
length is a date in all but name: light lasts 12 hours every day, while the inner day length runs
from 8 to 16 hours in straight lines over the year, so it tells the day of the year." And
`ML-TASK.md` section 3 lists "the calendar is the same" among the keys every world shares. The
sleeper (a scripted floor animal) is built on exactly this: `LOG.md` E23 to E25: "it grazes as
the thrifty grazer until the first day its day-length sense reads below the value of the first day
of the hard season".

A changed world of the kind `early` moves the hard season 20 days sooner in the year of the
change (`EARLY_DAYS: i64 = 20`; `World::cal_at`), and "an early season moves temperature and day
length with it" (`LOG.md` E16, lead's decision). It is not used in the exam (review four, as
entered in `LOG.md`: "The early hard season is dropped from measure 2").

### R8. What an animal senses, and at what range

From `CONTRACT.md` version 2 ("written from the code; FROZEN 29 Nov 2026") and checked against
`mind.rs` `nearest` and `boundary.rs` `inner`.

**Range.** Things, animals and water are perceived within a squared distance of 144 cells by day
(12 cells) and 9 at night (3 cells) (`mind.rs` `nearest`: `let r2 = if day { 144 } else { 9 };`).
Day is 06:00 to 18:00 all year, whatever the day length.

**Which things.** "every thing and animal within reach (at most 1 cell away each way), up to 24;
then up to 8 of the rest within sense range ...; then the nearest water cell in range (the cell
underfoot counts)." Ties in distance are broken by this animal's own token for the thing. A thing
a part holds is not a row. A thing's contents are not shown until it is opened.

**What each thing shows** (a row of 24 places): length, distance, offset east, offset south,
height (above the ground, minus the animal's own bare reach), minutes since it last moved (capped
at 60), colour number, smell number, wet or not, width: always. Hardness, edge and end area: once
this animal has touched it. Weight: once this animal has lifted or moved it. Place 14 ("how much
it stands out") is "not built"; places 15 to 23 are spare.

**The body's readings** (6 used of 8): reserve, water missing, damage, tiredness, cold, fullness.
**Inner senses** (9 used of 12): light (1 from 06:00 to 18:00), day length (minutes / 1,440),
temperature where it stands (/ 40), wet, fullness, weight held, unbroken rest (minutes / 120,
capped), own place east and south of its birthplace in blocks of 8 cells.

**Not given:** the world's minute ("Reads 0"), any name or kind, any reward, anything beyond its
senses, which world it is in. **What another animal is doing** (the watching block) is off in the
exam and reads unknown (`CONTRACT.md` 1e).

Colour and smell numbers in material table A before dealing (`materials.rs`), for reference: 21
materials share 14 colour numbers (0 to 13) and 14 smell numbers. `LOG.md` E39: "No two foods
share a look in any of the 12 worlds, and no food shows two looks."

### R9. The acts

`CONTRACT.md` 1f: "The ten acts of today, by number: 0 approach, 1 retreat, 2 move on, 3 rest, 4
strike, 5 push, 6 grip, 7 take in, 8 release, 9 go to. Go to is never offered; it is the walk the
brain may name itself (2a). Minutes an act runs at most: approach, move on, rest and go to 10;
retreat 5; the rest 1. The brain is asked again only when the act ends; a rest or a walk cannot be
broken off."

Strike, push, grip, take in and release are made with a named part of the body (trunk, jaw, two
forelimbs, two hindlimbs, tail in the seed body; only the jaw can take in). Drinking is a take-in
aimed at the water row. Go to walks toward an offset of up to 64 blocks each way, for up to 10
minutes. The list of offered acts and the number of parts may grow without a new contract version
("Act numbers up to 15 may appear").

### R10. What was deliberately left out, and where it is recorded

| left out | where the decision is recorded, in its words |
|---|---|
| A hunting animal (any predator) | `WORLD-AND-MEASURES.md` section 3: "A hunting animal needs a brain of its own and waits until a mind is living in the world." Section 9: "no hunting animal yet". |
| Drought, scarce water | `HAND-DAY.md` section 4: "**Water** as now in this first world. Drought belongs to the world family." |
| A family of worlds that differ in ground, water, season length and which foods exist (laws 9 to 11) | `WORLD-AND-MEASURES.md` law 10 and section 8, stage D. In the code the calendar, the foods and all counts are constants (R6). |
| What opens what decided by amounts, checked by a random prober (law 9) | `WORLD-AND-MEASURES.md` section 3 ("After a mind has been seen living in the first world"); `HAND-DAY.md` section 3: "Which thing is guarded by what stays as it is in stage A; law 9 ... replaces it in stage D." |
| Birth, inheritance, young, ageing, torpor | `WORLD-AND-MEASURES.md` section 8, stage F; `BODY.md` section 3: "**Part B, specified later, not built now:** growth from birth, breeding and milk, ageing, torpor." |
| Made things | `WORLD-AND-MEASURES.md` section 8: "later: Making things". |
| A hard season that outlasts a fat body's reserve (law 6) | Wanted in `WORLD-AND-MEASURES.md` law 6; not built. `LOG.md` review five: "Law 6 will be made true from one sum worked on paper ... in the world family." |
| A limit on how much fat a body holds | `LOG.md` E22: "not adopted for the exam world"; "It stays in the program as a setting and goes to the world family (stage D)". That finding was later withdrawn as a finding about the world (`LOG.md` review five: "E22 shows only that 0.2 is on the wrong side of a cliff."). The setting stays off in the exam. |
| Watching others in the exam | `CONTRACT.md` 1e: off unless set, "off in the exam". |
| Listing the things that stand out, instead of the 8 nearest | `CONTRACT.md` section 5: "Om's design (things that stand out, a tilt from the animal's state, fading of what never matters) is not built." |
| A given clock | `CONTRACT.md` 1a: "Reads 0". |
| Loneliness as a reading | `HAND-DAY.md` section 5: "**Loneliness is removed** as a reading." |
| Changes of the kinds `looks`, `move`, `root` and `early` in the exam | `LOG.md` E28 (`looks` and `move` "not examined until a tool can show the procedure sees them"), E31 ("`root` is dropped from the exam's changes"), review four ("The early hard season is dropped"). |
| A chemistry rolled per world | `HANDOVER.md` section 5, assumption 3: "It may belong later, on top of one known chemistry that is first shown to work." |
| Magic, mystery, thinking plants | `HANDOVER.md` section 1: "Parked by the owner for later". |
| Dung | Not a decision; recorded as found: `LOG.md` E16: "food leaving the gut undigested leaves the world (there is no dung)". |

### R11. What was added after an animal failed without it

The question asks for additions made "because a brain needed it". The record holds three kinds:
additions made while the old "table" mind was the animals' brain (26 Nov, before world A);
additions made after a scripted measuring animal failed (28 to 29 Nov, world A); and changes made
after the two brain builders (Agent A and Agent B, 29 to 30 Nov) argued or failed. The old table
mind was a brain; the scripted animals are not.

**(a) While the old table mind was the brain, big pen, 26 Nov.** Commit dates are from `git log`
(time zone +0530); the lead's comments in the code say "27 Nov" for the same changes.

| added or changed | commit, date | reason as written | in force in the exam world? |
|---|---|---|---|
| Hard-season mean temperature 2 degrees (was -2) | bf1e72e, 26 Nov ("run starts in summer, fruit in spring, ... founders near water") | `world.rs`: "Lead, 27 Nov: winter was -2. A bare creature then burned more in a winter than the most fat it can carry." | Yes (`SEASON_MEAN` is used by `CAL_A`) |
| Fruit grows in spring as well | bf1e72e, 26 Nov | `world.rs`: "Lead, 27 Nov: fruit also grows in spring; a spring with only grubs fed a fifth of what 12 creatures eat." | Yes for fruit trees (`S_FRUIT`); stands bear in every season anyway |
| A run starts on the first day of summer | bf1e72e, 26 Nov | `world.rs`: "Lead, 27 Nov: a run starts on the first day of summer. Starting in spring starved every founder by day 6." | No: world A starts on day 0, the first day of spring (`A_START: i64 = 0`) |
| Founders born within 48 m of a pond | bf1e72e, 26 Nov | `world.rs`: "Lead, 27 Nov: big pen founders start within 48 m of the first pond (20 m was tried: too crowded, they ate the place bare). Scattered over 96 m, 27 of 120 died of thirst before finding water." | Yes (within 48 cells of the founders' pond) |
| Cover reaches 1 m around a thing | fc3e571, 26 Nov ("rules corrected after tracing single creatures") | `world.rs` `cell_cover`: "a creature that approaches a thing stops beside it, so no creature was ever under the tree it walked to. A tree, a rock or a heap now shelters whoever is within 1 m." | Yes |
| Shelters made things that can be sensed | fc3e571, 26 Nov | `world.rs` `shelter_thing`: "these were marks on the ground that no creature could sense, so none could walk to one. Each is now a thing like a tree: sensed, approached, and sheltering whoever is within 1 m of it." | Yes |
| Fruit three times as often (`BIG_FRUIT_EVERY` 120, was 320) | fc3e571, 26 Nov ("summer fruit at the design's three times") | `world.rs`: "320 offered about what 12 creatures burn (they took in 1,850 kJ a day each and burned 2,130, in summer). The design asks for three times that" | Only for berry bushes; fruit trees and stands follow food by rate (`tree_every: 480`) |
| Hives at 0.5 m (was 0.8), guard reach 0.9 m (was 0.6), a guard hurts only when the act reaches | 0174a78, 26 Nov | Lead's report in the session transcript: "The hive rule hurt anyone who tried a hive even when it was out of reach: 19 deaths. Corrected: harm only when the act reaches; hives at 0.5 m, guard reach 0.9 m." | Yes (height then dealt 0.8 to 1.25) |
| A guarded thing hurts only while it holds contents | 1e92d30, 26 Nov | Lead's report: "Of the 2,422 stings in the second pass, 1,834 came from empty pieces of hives already opened. With a hive hurting only while it holds comb, hive deaths fell from 45 to 2." | Yes |
| 96 root patches, a new tuft 2 days after (was 48 and 3 days) | 0174a78, 26 Nov | `world.rs`: "Lead, second pass: 48 patches and 3 days gave only 427 kJ per creature a day; now 96 and 2 days." | The 2 days, yes; the count is 12 under food by rate (`patches: 12`) |
| 16 rock overhangs (was 6), 40 thickets (was 8), cover under every tree | 3b591dd, 26 Nov ("Pen A2 fourth pass") | Lead's report: winter "still fails: 9 of 120 creatures were alive after the first winter"; expectations "winter nights in cover at least 1.5 times summer; at least 100 of 120 alive after the first autumn; at least 15 after the first winter". | Yes |

**(b) After a scripted measuring animal failed, world A, 28 to 29 Nov.**

| added or changed | entry, date | reason as written | in force? |
|---|---|---|---|
| Reach: an animal perceives and can act on every thing within 1 cell (up to 24), then 8 beyond | `LOG.md` E13, commit 04d3349, 28 Nov | E12: "**a body can act only on the eight nearest things it senses.** Standing beside a nut among dropped tools, nut cases and other animals, the knower cannot touch the nut. ... No brain could have done better." | Yes (`REACH_A`) |
| Ties in the list of things broken by the animal's own token, not by the thing's number in the world | `LOG.md` review four (A5) and E21, 28 to 29 Nov | E21: "the old order kept the oldest things (the tree, the stones, old litter) and dropped the newest (fresh food). Every finder figure since E14 was depressed by that." | Yes (contract 2) |
| The "cut short" place of what an act is told back made true | `LOG.md` E27 to E30, commit 620293a, 29 Nov | E27, found while running the table animal: "The place in the contract that says an act was cut short is never set: it reads 0 always". | Yes |
| The harm of a poisoned bite in the exam's changed world set per bite: 0.15, then 0.05 of the damage that kills | `LOG.md` Agent A's pages and E39, E40, 29 Nov; commits 4436940, 31900c9 | Agent A (a brain builder): "*Item 2 can fail a brain that is right by the body's own books.* ... If a bite costs less than its energy is worth, eating on is the right choice and the item marks it wrong." Then E39: "0.15 is the lead's mistake in the other direction: it turns a test of learning into a test of learning at the first bite." | Yes (`HARM_BITE: f64 = 0.05`), for the changed world of item 2 only |

Not added because something failed, but by outside review, to stop a brain from reading kinds
off fixed numbers: sizes dealt (E19, review four B1), the ground dealt (E20), the supply held
(E24, review five B1), shape and heights dealt (E25, review five B2), looks dealt (E15).

**(c) After the brain builders' brains failed, 29 to 30 Nov.** Their first results, `LOG.md` 29
Nov: "Agent B, one year, 12 worlds, physics-only list: 0 of 96 alive at day 160; 6 at day 40. Half
die of thirst by day 4, half of hunger about day 16." "Agent A, 30 days, 12 worlds: 36 of 96 alive
with its own list ..., 6 of 96 with the physics-only list." The response recorded was not a world
change: "The inborn list is set by selection on survival". Nothing was added to the world after
these results, by `LOG.md` and by `git log -- pen/src/world.rs` (last commit to the world code:
31900c9, E40, 29 Nov). An earlier worry about newborns and water ended without a change: E29:
"My worry was wrong; the world does not need changing for this." The last entry, E41 (30 Nov),
asks whether the world needs food that one act can open ("is the world too thin without it? Not
known"); its run was cut off with no numbers (`docs/dossier/00-README.md`).

### R12. Where a document and the code disagree

The code is what runs.

| document says | code says |
|---|---|
| `ML-TASK.md` section 3: "the heights kinds hang at do not overlap" | Stand fruit and berries both hang at 0.3 m before dealing, each times its own 0.8 to 1.25 (R6) |
| `ML-TASK.md` section 3: "only stones have an edge of 0.3" | True of small and medium stones; the flat stone has edge 0 |
| `judge.rs` comment on `A_MARKS = [40, 75, 110, 160, ...]`: "the ends of the first year's spring, summer, autumn and hard season" | Spring ends after day 34 (`CAL_A` starts summer on day 35); day 40 is the sixth day of summer |
| `HAND-DAY.md` section 3: hard-season guarded supply "4,700 a day" | `LOG.md` E11 measured 5,940, "paper 5,900"; worked out here from the code's rates: 5,939 (R7) |
| Code comments: "Lead, 27 Nov" on the 26 Nov changes | `git log`: bf1e72e, fc3e571, 0174a78, 3b591dd all dated 2026-11-26 (+0530) |
| `ML-TASK.md` section 3: "birthplaces lie about 20 cells from" water | `LOG.md` E29: "17 to 26 cells from water on average, up to 43"; the code allows up to 48 cells from the founders' pond's centre |

---

## Reading

What the writer makes of the record above. This is opinion.

1. **The world is mostly fixed and lightly shuffled.** Fifty-odd constants set every count, rate,
   season and decay time, identical in every world. What changes from seed to seed is where
   things are, how big each kind is (within a factor of two), how the looks are numbered, and
   where the two ponds lie. Worlds 1 to 60 are one world rearranged, not sixty kinds of world.
   The design document wanted a family of worlds (drought, no winter, other foods); none of that
   exists yet.

2. **The hard season is announced, by a calendar the animal carries.** Nothing happens on day
   110 that an animal could not have seen coming for 55 days: the inner day length falls by 6
   minutes every day from day 55 and reads 0.4375 on the first day of the hard season in every
   world. A brain that reads one number against a threshold can know the date exactly. The
   record says so itself (contract section 5; the sleeper is built on it). Whether that is a fair
   signal (animals do read day length) or a leak (the same number in every world) is not decided
   anywhere in the record.

3. **The hard season tests little.** By the record's own words it is "a fifty-day fast". A fat
   animal lies still; the food left (autumn's nuts, tubers, a fifth of stand fruit) is not
   needed by an animal that banked enough. What decides the second year is banking fat in the
   110 growing days, which is mostly the inborn start.

4. **Many of the world's numbers were set to rescue the old table mind.** The milder winter, the
   spring fruit, founders near water, cover reaching 1 m, shelters that can be sensed, more
   shelters, lower hives: all on 26 Nov, all for an old mind's survival, and nearly all still in
   the exam world. They were not re-derived when world A was built from the hand-worked day. The
   hand-worked day itself says its season lengths and helping sizes are "authored".

5. **After world A, the world was changed for measuring animals, not for brains.** Reach and the
   token tie-break came from the knower's and finder's failures; dealt sizes and shapes came from
   reviewers. When the real brains failed (thirst by day 4, hunger by day 16), the world was left
   alone and the inborn list was selected instead. That is consistent with the rule written in
   review four ("a miss is first read as a statement about the world"), read the other way: the
   lead judged these misses to be the brains'.

6. **Two small claims on the exam sheet are wrong by the code** (the hanging heights of stand
   fruit and berries overlap; the flat stone has no edge). Neither has been measured as harmful.
   They matter only to a brain that keys a table on them, which the lead says it will look for.

---

## Not known

| question | why it is not known | what would answer it |
|---|---|---|
| Which 22 worlds were admitted at eight animals in E26 | `LOG.md` E26 says "22 of 22 worlds are admitted" without listing them | The E26 admit output (`pen/out/e26/` in the builder's copy `agent-a2b84d7d1eec6c047`), read for its seed list |
| Whether worlds 41 to 60 are all admitted by the admission test | Never run as a set in the record; the outside reviewer ran 41 to 44 | `admit --seeds 41..60 --animals 8` |
| The exam's twelve seeds | Chosen by an outside reviewer after hand-in; not yet chosen | The reviewer's choice |
| How often, over worlds 1 to 60, a brain could tell stand fruit from berries by hanging height | Worked out here only as overlapping ranges; never measured | Read `height_factor` for both kinds over 60 seeds (a set-up only, no run) |
| Whether the day-length signal is meant as fair or as a leak | No decision on it in the record; the contract only states it | An owner's or lead's ruling |
| Who ran `pen/out/review6/dealt_all.txt`, and on which commit | The file has no commit or author line | The session transcripts for 29 Nov around 04:40 |
| Whether any world's `land_cell` ever fell back to cell (0, 0) after 200 failed draws | Never checked | A set-up count over seeds 1 to 60 |
| The supply per kind with the supply held and shape dealt, per world, over worlds 1 to 60 | E26 checked 12 worlds ("every other kind is within 5%"; comb up to 21% off) | The `supply` command over seeds 1 to 60 with the exam's flags |
| The exact energy in the world at the start of each hard season under the exam's settings, per world | Only E11 (before sizes were dealt) and the writer's sum | The ledger (`--ledger on`) read at day 110 on the exam's settings |
| Why the 26 Nov changes were kept when world A was built | No entry weighs them again | A reading of the world A design pages for a decision; none was found in `HAND-DAY.md`, `WORLD-AND-MEASURES.md` or `LOG.md` E10 to E13 |
| Whether animals not told the rules can reach the hard season with enough fat in any world | No brain inside the contract has yet lived to day 160 (`LOG.md` Agent A's pages: "every animal alive at day 320 so far reads the world's truth") | The builders' 160-day runs on held-back worlds |
