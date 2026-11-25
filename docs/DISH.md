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

## Spec gaps (each marked `SPEC GAP n` in the code)

| # | Missing or unbuildable | What was done | Alternatives |
|---|---|---|---|
| 1 | What tissues are made of. "Take up tissue X" needs a makeup and an energy. | One rolled "living matter" formula per world (like a compound, 2-6 atoms) shared by all twelve tissues; a tissue's energy is the pool's energy for those atoms plus a build cost per kg per tissue (setting); taking it up returns the build cost. Tissue bulk properties come from the living formula, so all tissues share density and hardness; shell and bone come only from inclusions. | A rolled formula per tissue (more diet variety, far harder to build a body); tissue H by the same h/J formula (sign of the build cost becomes random). |
| 2 | "Sum over pairs" in H. | Pairs of atoms: c_e*c_f for different elements, c_e(c_e-1)/2 for the same. | Pairs of element kinds (c_e*c_f for e<=f). Either keeps loops at zero. |
| 3 | "Every element in at least three compounds" is impossible with few compounds and many elements (sweep). | Best effort, roll continues. | Reject the roll. |
| 4 | Starting stocks and where they sit. | Each element's share spread over the compounds containing it by rolled weights; a compound's amount is set by its scarcest element; leftovers are loose matter. Airy compounds in the air box, the liquid 70% in the pond and 30% in the ground, others dissolved in the pond by their dissolving number, rest uniform in the ground. | Stocks weighted toward low-energy compounds (an "aged" world). This choice decides how much free food lies in the ground (see 8 below in "what looks wrong"). |
| 5 | Running every reaction in every cell is costly; air contact. | Only reactions with speed factor > 1e-4 at 1.3x usual warmth run, daily; the air box joins each cell's ground and liquid at a 1/4096 share. | Every reaction, hourly. |
| 6 | How loose matter (rotted tissue, passed-out elements) becomes compounds. | A share per day settles greedily into compounds, most stable (lowest H-ref per atom) first; the energy difference is heat. | Leave loose matter as a field of its own that helpers could take up. |
| 7 | "Break down by the world's own slow reactions": tissue is not a compound. | One rot rate per day to loose matter. | Treat tissue as a reactant. |
| 8 | Inclusions: "taken up and not broken down" contradicts take-up putting elements in the pool. | An inclusion is kept from what was taken in and NOT taken up, up to the part's share; never built from the pool. | Build from the pool at the cost H-ref. |
| 9 | "Liquid" need and death by "no liquid": no body water in the spec. | Each body holds the world's liquid as a store (share of weight), filled from intake, lost through the surface out of the liquid; death when it runs out. Dry worlds: no need. | Liquid as a body compound in the pool. |
| 10 | Repeat inside a repeated block. | Read as plain. | Nest. |
| 11 | Marks of mirrored and repeated copies. | Copies share the mark of their instruction (so a picture entry learnt on one limb holds for its mirror). | New mark per copy. |
| 12 | "Coarse recipe cluster" is not defined. | Key = (has catcher, has mover, part-count bucket 1/2-3/4+, set of Take-up/Run helper targets with amount >= 0.1 a_half). | Distance clustering on recipes. |
| 13 | Shares of the error kinds. | nudge 60%, shift timing 10%, re-aim 15%, duplicate a run of 1-3 10%, delete 5%. | Any. Note: no error can add an instruction of a kind the recipe lacks. |
| 14 | Unmatched sections in two-parent copying. | Bearer's kept, mate's dropped; failure chance = unmatched share of the union. | Take each side's with half chance. |
| 15 | A part's hardness. | Mass-weighted mean of living matter and inclusions. | Hardest component. |
| 16 | drag_g "low on long framed parts under the body". | Legs = non-root parts with frame >= 30% and longer than twice their width; support = sum(frame share x length)/root length, capped at 1, interpolates drag high to low. Stride = longest leg (or 0.3 x root length crawling) x step rate. | Any. |
| 17 | Swimming "share rising with paddle area". | share = paddle area/(paddle area + front area); paddles = mover-driven parts 3x wider than thick. | |
| 18 | Flying speed is not given. | Same cube-root law with air density and the power left over after staying up; gliding not built. | |
| 19 | Helper amount vs lining. | Helpers act only in a part with lining; amounts of one kind and target in one part add; strength a/(a+a_half). | Scale by lining mass. |
| 20 | Forgetting: "weakest, rarest and oldest" combined. | Drop the lowest conf x (1+tries)/(1+days since used). | |
| 21 | Instinct confidence vs "times tried". | A sketch enters with tries = 5 x confidence. | |
| 22 | Growth speed limit and its order against breeding. | Growth spends only energy above 30% of capacity (a), is tried after breeding (b), and leaves in the pool the elements one brood needs (c). (b) and (c) were added after the seed search found bodies that grew forever and never bred. | Breeding only when fully grown. |
| 23 | Young: what they receive. | young_kg of root tissue built from the parent's pool, half the parent's energy above half its level split evenly, some liquid; no pool. | |
| 24 | A dead body's free energy. | Stays in its store tissue (or root) and goes to whoever takes up store tissue, or to heat as it rots. | Lost at death. |
| 25 | Cells as targets. | The cell the body is on, and the nearest pond cell in sight. Cell features: size 5, still, colour of the dominant compound, feel soft (liquid) or firm (ground). | |
| 26 | Looking ahead when every next step is bad. | Best next score is floored at 0 (doing nothing more). | |
| 27 | Which bodies can signal on which channel. | Sound needs sound-maker; colour needs nothing; smell needs an airy inclusion. All three arrive as the "last sound heard" feature. | Separate features per channel. |
| 28 | Moving in the pond without paddles. | A body heavier than the liquid walks the bottom at ground speed. | Cannot move. |
| 29 | Cost of a signal. | emit_cost hours of resting cost; smell releases 1e-4 mol. | |
| 30 | How surprise "multiplies" the rate. | rate = min(1, max(lr, 1/(tries+1)) x (1 + surprise)), surprise capped at 10. | |
| 31 | Credit "fading, to the two acts before". | After an act with change dD, the entry one act back gets + its last rate x 0.5 x dD, two back x 0.25. | Proper discounted target. |
| 32 | "Being alone" read off the body. | Rises/falls per act, judged from the last look around (anyone that looks like me in sight). | |
| 33 | No act for mating. | Any meeting between two ready mate-breeders, the target's colour matching the actor's preference, makes the actor bear. | A dedicated act (not allowed). |
| 34 | Which part of a target is struck. | Chosen by a hash weighted by part top area. | |
| 35 | Does damage add up? | A part breaks when ONE strike's depth passes its thickness (so a case is "beyond" a weak striker); damage also adds up for the damage need and kills when the root's sum passes its thickness. | Accumulate for breaking too (then every case opens in the end). |
| 36 | Breaking a one-part dead thing. | Splits into two halves along its length. | |
| 37 | Stickiness units in joining. | stickiness x contact area x 1e5 N/m2 >= weight; only dead targets join; the keen-part rule is edge > 0.5 and harder than the target. | |
| 38 | Mouthful of a cell. | Volume = lining surface x intake per hour from the cell's ground (or pond) and the air box at their concentrations. First built per lining volume: wrong scale both ends. | |
| 39 | The pool never empties. | Elements beyond pool_buffer x body formula (plus one brood) pass out as loose matter. | |
| 40 | Watching: what an observer keys the entry by. | Act; the observer's most similar part (similarity >= 0.5); the target and held features as the actor saw them; the observer's own worst need. Only meetings are watched. | Actor's worst need (not visible); observer's own features of the target. Note: the worst-need key means a lesson seen while calm does not apply when hungry. |
| 41 | What a seed-search newborn and a dish founder get. | Root tissue at young_kg, energy 2000 kJ/kg capped at capacity, liquid; empty pool. (A first version gave a pool for doubling: evolution then discarded every helper.) | |
| 42 | Selection in the seed search. | Population 60, best 12 kept, 400 rounds, the game's own copying errors; ranked by young made, then readiness to breed, then energy per kg of starting body. Every starting candidate carries one Need, Habit and Brood and 2-5 helpers, because no copying error can add a kind of instruction. | Run the dish itself as the search. |
| 43 | No act to move when nothing is sensed. | None added; a body that sees nothing can only go to a remembered place. | A "wander" act (not in the act list). |
| 44 | Starting numbers. | 300 light-feeders and 30 movers placed at random. | |
| 45 | Sealed food and stones (proofs 6-8). | Case: hardest compound, thickness the geometric mean of the best bare strike depth and the depth with a stone; stone: second-hardest compound, 3x the striking part's length, a tenth of it wide, edge 0.8. Store-rich 5 g inside. | |
| 46 | Harsh dose (proof 4). | Whatever fits: 2 g of the compound. | |
| 47 | Which worst need the three written entries (proof 6) carry. | Energy. | |
| 48 | Step 6 of a meeting (heat and reaction between what is in contact). | Not run; reactions run in the field and inside lined parts only. | |
| 49 | "Up to about 2000" living things. | A birth beyond 2000 fails (counted). This is a cap (WANTS part 2 item 23) and it shapes the runs: the dish fills in year 1 and then births are limited by deaths. | A crowding cost. |
| 50 | How long an act lasts; what is "salient". | Meetings and signals 1 h, rest 3 h, moves up to 1 h or arrival; only being hurt cuts an act short. | |
| 51 | Free energy store. | One number per body, capacity store tissue x 3000 + weight x 300 kJ/kg; excess is heat. | |
| 52 | Body warmth. | Resting and working costs become heat; loss by 2.2's formula; cold/hot needs are the gap from usual warmth. | |
| 53 | Breaking strength (2.2) has no reader in section 5. | Not computed. | |
| 54 | Marks (5.7). | Compaction and loosening recorded and drawn in the picture; nothing reads them. | |

## Settings

`fickle-kernel settings` prints the table. Values marked `trial` were found by trying; the sentence
says what happened at the first value tried. None was tuned for one world.

| name | value | unit | range | how found | what it is |
|---|---|---|---|---|---|
| elements | 8 | count | 2..16 | set | Number of elements a world has (spec 1.1; lead's addition: a setting). |
| compounds | 24 | count | 4..96 | set | Number of compounds a world has. |
| h_lo | -150 | kJ/mol | -1000..0 | set | Lowest own energy of an element. |
| h_hi | 150 | kJ/mol | 0..1000 | set | Highest own energy of an element. |
| j_lo | -80 | kJ/mol | -1000..0 | set | Strongest pair binding (most negative pair energy). |
| j_hi | 30 | kJ/mol | -100..1000 | set | Most repulsive pair energy. |
| ref_lo | -60 | kJ/mol | -1000..0 | trial | First tried -120: nearly every compound was food. Pool's own energy of an element, low end of its offset from the element's own energy. |
| ref_hi | 20 | kJ/mol | -1000..1000 | trial | High end of that offset. |
| barrier_hi | 200 | kJ/mol | 1..2000 | set | Highest extra barrier rolled for a reaction (uniform from 0). |
| warmth_lo | 8 | kJ/mol | 0.1..100 | set | Usual warmth of a world, low end of the roll (same scale as barriers). |
| warmth_hi | 14 | kJ/mol | 0.1..100 | set | Usual warmth, high end. |
| fast_share | 0.5 | share | 0..1 | set | A reaction counts as fast at usual warmth when warmth^2/(warmth^2+B^2) exceeds this (survey only). |
| flam_barrier | 2 | x warmth | 0.1..100 | set | A barrier counts as low (for flammable) below this many times the usual warmth. |
| volatile_air | 0.6 | 0..1 | 0..1 | set | A compound this airy or more lives in the air box and gives smell. |
| liquid_volatile_max | 0.6 | 0..1 | 0..1 | set | A compound liquid at usual warmth must be less airy than this. |
| atom_kg | 0.015 | kg/mol | 0.001..0.1 | set | Mass of one mol of atoms of any element. |
| atoms_per_cell | 40000 | mol | 1..1000000000000 | trial | First tried 4000: a root drew a ten-thousandth of what one young needs per hour; then 1e6: food taken up from the ground outweighed light a hundredfold. Atoms of matter per cell at the start (all elements together). |
| ground_depth | 0.5 | m | 0.01..10 | set | Depth of the ground layer that things take matter from. |
| pond_depth | 1 | m | 0.01..10 | set | Depth of the pond. |
| pond_share | 0.1 | share | 0..0.5 | set | Share of the dish covered by the pond. |
| k_react | 0.002 | 1/(mol h) | 0..10 | trial | Speed constant k of every reaction in the field. |
| k_react_in_body | 2 | 1/h | 0..100 | trial | Speed of a reaction run by a helper inside a lined part, per hour at full help. |
| spread | 0.02 | 1/day | 0..1 | set | Share of the difference between neighbouring cells that spreads per day (ground slower: x0.1). |
| loose_settle | 0.05 | 1/day | 0..1 | set | Share of a cell's loose matter that settles into compounds per day. |
| rot | 0.03 | 1/day | 0..1 | set | Share of dead tissue that rots to loose matter per day. |
| season_amp | 0.15 | share | 0..0.9 | set | Mild season: light and warmth swing by this share over the year. |
| day_warm_amp | 0.05 | share | 0..0.9 | set | Warmth swing between day and night. |
| light_peak | 500 | W/m2 | 0..5000 | set | Light at noon at mid season. |
| catch_share | 0.25 | share | 0..1 | trial | First tried 0.05: no single-part light-feeder in worlds 3 to 6 lived 30 days on light. Share of light falling on catcher area that becomes stored energy. |
| build_frame | 400 | kJ/kg | 0..1000000 | trial | All build costs first tried 10x higher (4000..16000, like real dry matter): a leaf needed two months to double. Energy to build 1 kg of frame (kept in it; given back to whoever takes it up). |
| build_mover | 800 | kJ/kg | 0..1000000 | trial | Energy to build 1 kg of mover. |
| build_nerve | 1200 | kJ/kg | 0..1000000 | trial | Energy to build 1 kg of nerve. |
| build_store | 1600 | kJ/kg | 0..1000000 | trial | Energy to build 1 kg of store tissue. |
| build_other | 600 | kJ/kg | 0..1000000 | trial | Energy to build 1 kg of any other tissue. |
| store_density | 3000 | kJ/kg | 1..1000000 | trial | Free energy one kg of store tissue can hold. |
| store_base | 300 | kJ/kg | 0..100000 | trial | First tried 200 (with resting cost 3.4): every small thing died in its first night; then 2000, more than store tissue itself. Free energy any kg of body can hold besides store tissue. |
| water_cap | 0.5 | share of weight | 0..5 | set | Liquid a body can hold, as a share of its weight. |
| water_loss | 0.0005 | kg/(m2 h) | 0..1 | trial | First tried 0.002: thin leaves died of thirst within a week. Liquid lost per m2 of surface per hour out of the liquid. |
| rest_b | 0.3 | W/kg^0.75 | 0..100 | trial | First tried 3.4 (warm-blooded animal): no thin leaf could pay for itself. Base resting cost b in b*weight^0.75. |
| upkeep_nerve | 4 | W/kg | 0..1000 | set | Upkeep of nerve tissue. |
| upkeep_mover | 2 | W/kg | 0..1000 | set | Upkeep of mover tissue. |
| upkeep_other | 0.5 | W/kg | 0..1000 | set | Upkeep of lining, cover, catcher, senses, sound-maker. |
| upkeep_cheap | 0.1 | W/kg | 0..1000 | set | Upkeep of frame and store. |
| helper_upkeep | 0.0001 | W per unit | 0..100 | trial | First tried 0.02, then 0.001: a dozen helpers cost a 2 g body ten times its resting cost. Upkeep of one unit of helper. |
| helper_half | 1 | units | 0.001..1000 | set | Helper amount at which its effect is half (a/(a+a_half)). |
| wear | 0.0002 | 1/h | 0..1 | trial | Upkeep of every tissue creeps up by this share per hour of age. |
| push_per_m2 | 200000 | N/m2 | 0..1000000000 | set | Push of a part per m2 of mover cross-section. |
| power_per_kg | 100 | W/kg | 0..100000 | set | Power per kg of mover tissue. |
| drag_low | 0.05 |  | 0..10 | set | Ground drag with long framed parts under the body. |
| drag_high | 1 |  | 0..10 | set | Ground drag with none (crawling). |
| step_rate | 1.5 | 1/s | 0..100 | set | Steps per second; stride speed = leg length times this. |
| pull | 9.8 | m/s2 | 0..100 | set | Gravity. |
| air_density | 1.2 | kg/m3 | 0..100 | set | Density of the air. |
| move_hours_max | 1 | h | 0.1..24 | set | A move act lasts at most this long before the creature decides again. |
| sense_k | 500 | m/sqrt(m2) | 0..100000 | trial | First tried 30: a 1 cm body with a tenth of light-sense saw 40 cm. Sense range = this times sqrt(sense tissue area). |
| heat_k | 200 | W/(m2 unit) | 0..100000 | trial | First tried 0.05 then 10: bodies cooked. Heat lost per m2 per warmth unit of difference in air. |
| liquid_heat | 20 | x | 1..1000 | set | The liquid steals heat this many times faster than air. |
| heat_cap | 0.3 | kJ/(kg unit) | 0.001..10000 | trial | Heat needed to warm 1 kg of body by one warmth unit. |
| lethal_band | 0.6 | share of warmth | 0..10 | trial | Body warmth more than this share away from usual warmth is harmful. |
| lethal_hours | 48 | h | 1..10000 | set | Hours beyond the band before death. |
| heal | 0.002 | m/h | 0..1 | trial | Damage depth healed per hour (costs build energy of frame for the healed volume). |
| pool_buffer | 3 | x | 0..100 | set | A body keeps elements for this many times its own living mass; more is passed out as loose matter. |
| intake | 2 | m3 per m2 of lining surface per h | 0..100000 | trial | Cell matter drawn in per hour per m2 of lining surface. Built first per m3 of lining volume (2000, then 20000): too slow for gram-scale bodies, then absurd for 4 cm ones. |
| harsh_damage | 0.02 | m per (mol x harshness) | 0..100 | trial | Damage depth per mol of harsh matter taken in, times its harshness. |
| run_keep | 0.5 | share | 0..1 | set | Share of energy given off by a run reaction that the body keeps. |
| strike_eff | 0.25 | share | 0.01..1 | set | Share of spent energy that is delivered by a strike. |
| meeting_cost | 1 | x | 0..100 | set | Energy cost of a strike or push, in units of its delivered energy divided by strike_eff. |
| err_rate | 0.03 | per instruction per copy | 0..1 | trial | Chance of a copying error per instruction per copy. |
| instr_cost | 0.01 | kJ | 0..100000 | trial | First tried 2 kJ: a 64-instruction recipe cost 128 kJ per young, more than a gram-scale body holds. Energy cost at birth per instruction. |
| max_parts | 8 | count | 1..64 | set | Dish size: parts per thing. |
| max_instr | 64 | count | 1..1000 | set | Dish size: instructions per recipe. |
| picture_per_kg | 20000 | entries/kg nerve | 0..1000000000 | trial | Picture size = this times nerve weight. |
| picture_max | 48 | entries | 1..10000 | set | Dish size: a few dozen picture entries. |
| others_size | 8 | entries | 0..1000 | set | Size of the table of others. |
| places_size | 8 | entries | 0..1000 | set | Size of the table of places. |
| decide_cost | 2 | kJ per kg nerve | 0..1000000 | trial | Energy of one decision per kg of nerve at depth 0. |
| depth_mult | 3 | x | 1..100 | set | Each level of looking ahead multiplies the cost of a decision by this. |
| discount | 0.8 |  | 0..1 | set | Discount of what looking ahead finds, per step. |
| credit_fade | 0.5 |  | 0..1 | set | Credit given to the act before, per step back (two steps). |
| calm_scale | 0.05 | D units | 0.000001..1000000 | trial | calm = max(0, 1 - worst weighted need / this). |
| watch_in | 0.01 | D units | 0..10 | set | Value given to a watched act whose actor took something in (mildly good). |
| watch_hurt | 0.05 | D units | 0..10 | set | Value given to a watched act whose actor was hurt (bad). |
| unfam_rise | 0.005 | 1/h | 0..1 | set | Unfamiliarity creeps up per hour. |
| unfam_drop | 0.1 |  | 0..10 | set | Unfamiliarity falls by this when a new entry is tried. |
| alone_rise | 0.01 | 1/h | 0..1 | set | Being alone rises per hour with nobody like me in sight. |
| alone_drop | 0.05 | 1/h | 0..1 | set | Being alone falls per hour in company. |
| tired_rate | 0.0005 | per W/kg per h | 0..10 | set | Tiredness rises with power spent per kg. |
| tired_rest | 0.1 | 1/h | 0..10 | set | Tiredness falls per hour of rest. |
| rest_hours | 3 | h | 1..100 | set | A rest act lasts this long unless something salient happens. |
| mate_like | 0.67 | share | 0..1 | set | Share of look features that must match for 'like me' (company) to count. |
| emit_cost | 0.1 | h of resting cost | 0..100 | trial | A signal costs this many hours of the body's resting cost. First tried a flat 0.1 kJ: small things that signalled at random starved. |
| feed_share | 0.05 | 1/h | 0..1 | set | Share of the parent's spare energy given per hour to each young being fed. |
| max_living | 2000 | count | 1..1000000 | set | Dish size: up to about 2000 living things (a birth beyond it fails; reported). |

## State on 24 Nov 2026 (first build)

- Books balance every simulated year (element drift about 1e-13, energy about 1e-10); the same
  world twice is bit-identical (`twice --world 4 --years 1`).
- Seed search: no random recipe out of 2,000 per world was workable; evolution from single parts
  found a light-feeder that breeds within 30 days in worlds 1, 2 and 4, a mover in 3 and 4. Only
  world 4 has both, of codes 2-4 finished (world 1's search did not finish; about 30 minutes of
  a shared machine per world).
- World 4: the dish fills to 2,000 in the first year, almost all movers that feed by taking in
  the ground (its liquid compound is itself food); light-feeders fade from 26 to 1 in ten years;
  mean generation 6 after 40 years, because the 2,000 limit leaves births waiting on deaths.
- The proofs ran on world 4 only, far short of 300 generations; see the worker's report and
  `out/dish/proofs-main-w4.txt`.

## Second build (KERNEL-SPEC section 11), 24 Nov 2026

Built: 48 compounds; the ash step; pool energy = highest energy per atom of any compound holding
the element (take-up never gives energy); breaking down tissue returns `tissue_return` of its
build cost; two vents; tissue smells of itself; harshness scaled; fixed recipe head (brood,
nine needs, habits) and a list of Part, Repeat, Helper, Sketch; the rare new-instruction error;
Keep helpers; helper upkeep 5% of the lining's per a_half; liquid store by volume, lost through
surface and by use; brood pressure (ninth need); move on (tenth act); entries store the change of
each need, weighed against the levels now; four grains; onward value (chains by bootstrapping);
look-ahead budget; watching at four grains feeding the onward value; no population limit (stops
loudly above 50,000); things with no mover and no nerve make no decisions.

New and revised gaps (marked in the code):

| # | What | What was done |
|---|---|---|
| 22d | Paying for building blocks | Take-up is paid only from energy above 30% of capacity, as growth is; paying down to nothing starved every newborn before dawn. |
| 39 (revised) | Pool limit | A helper takes up only while a living element it brings has room in the pool (buffer x body formula plus one brood); the first version took up regardless and threw the surplus away after paying for it. |
| 55 | Where a Keep helper acts | On what any lined part takes in; lays the compound down in its part field, up to the part's room for inclusions (the Part instruction's old inclusion compound is gone, its share kept as room). |
| 56 | Blending grains | weight tries/(tries+3) on the finest grain tried 3+ times, the rest on the next coarser; with none tried 3 times, the finest entry that exists. A part with no part-grain entries borrows a similar part's at half (spec 4.3). |
| 57 | How a thing with no mover and no nerve feeds | Each hour every lined part takes in from its own cell; no choosing, no learning. |
| 58 | What an imagined step does | Spent on the best-scoring options whose entry predicts a world change; replaces the option's onward value by the discounted best known value at the predicted state when higher; each step adds step_cost of a decision's nerve cost. |
| 59 | "Lost by use" for liquid | water_use kg per kJ of upkeep paid. |
| 60 | Drift of "move on" | A sideways nudge of up to a quarter of the heading per hour; no heading: a direction from the hash; turns back at the dish's edge. |
| 61 | Yardstick for harshness | One mouthful = 2 g of the compound (what fits a 1 cm lined part), harshness 0.5: 2 mm, a fifth of a 1 cm lining. A mouthful of ground at mean concentration as the yardstick (first try, 0.5) killed every root within hours. |
| 62 | The ash step | Only the energy-giving direction of a reaction is run; on the dish's totals (compartments ignored); "unaided" = speed factor at least ash_speed (0.01) at usual warmth. |
| 63 | Which reaction feeds the vents | The most energetic energy-giving reaction not run by the ash step, whether or not its reactants were exhausted; two ground cells from the hash; vent_rate per reactant per day. |
| 64 | Tissue smell | Tissue counts with readiness tissue_airy; airy compounds by their own readiness; the largest contributor names the smell. |
| 65 | Like levels (proof 3a) | Four bands of discomfort D at the time (under 0.001, 0.01, 0.1, above). |
| 66 | Generation length | The parent's age in days at each birth. |

State: the seed search by item 22 found both ways of life in none of world codes 1 to 30 (a
light-feeder in 3, 5, 10; a mover in 2). The proofs could not run. See the worker's report.

## Sections 12 to 14 (third to fifth builds), 24-25 Nov 2026

Section 14: one record stands for a count n of identical bodies. Field exchanges, heat, light,
water and death matter are multiplied by n; crowding sums catcher area x n; a seed laid by hand
and a young record hold the recipe's full count N = max(1, round(cover x 100 m2 / footprint));
breeding keeps bodies (parents + born - dead, checked exactly); meetings pair p = min(n_a, n_b)
bodies and split off the rest; a record dies whole; the loud stop counts records; reports give
records and bodies. A record with n = 1 runs exactly as before (same numbers).

| # | What | What was done |
|---|---|---|
| 67 | Workable light-feeder | Alive after the trial, has made young, more than half its energy from light. |
| 68 | Living dish for mover trials | The 4x4-cell block of the filled dish with most living light-feeders, cut out with field and things (air box at its share). |
| 69 | Anchor bodies | "Thin part, half catcher" = 5x5 cm, 1 mm, catcher 1/2, lining 1/4, frame 1/4; "newborn" = 1 cm cube with equal tissue shares; light over a mid-season day; no wear. |
| 70 | Pool energy of an element not in living matter | Its own energy h (it only passes through). |
| 71 | Harshness reactions | Barriers rolled like any other reaction; the fastest one counts. |
| 72 | Selective lining | Keep helpers count for every lined part; Run helpers draw their reactants; a compound drawn for take-up alone is limited to the pool's room. |
| 73 | Build days for a compound bringing several living elements | Its cost shared per living atom. |
| 74 | The ancestor | "Small round" = 1 cm cube; helper amount = a_half; default head: breed at half store, one young of the part's weight, not fed, alone; needs comfortable at 0.2, weight 1; learning 0.2, curiosity 0.01, no look-ahead, trust 0.5, no mate preference. |
| 75 | Height | The root lies on the ground (its thickness up); other parts stand along their length; top = root thickness + longest chain of lengths. |
| 76 | Soaking in from the ground | Share by mass of the cell's ground compounds. |
| 77 | Search outcome not in the list | Alive with young but no source above half: "alive with young, mixed feeding". |
| 78 | Footprint (14.2) | Summed top area (length x width) of the full-grown parts. |
| 79 | Some bodies of a record breed | Costs taken from the shared state in proportion parents/n; the rest given back. |
| 80 | Size of a failed young record | The parent recipe's full count (at most the bodies still to place). |
| 81 | Feeding young records of another count | g per young body; the parent's bodies share the cost by the count ratio. |
| 82 | Joining a held thing to a target | Only when both records hold the same count. |
| 83 | Cost of a strike when p < n_a | The acting record pays in proportion p/n_a, as it gains. |
| 84 | The split-off record | Not held, no young to feed; a case's contents split in proportion. |
| 85 | Young root built with changed tissue shares | The parent pays the difference from what it paid at its own shares (an old leak that n made visible). |
| 37 (completed) | Joining | Only dead things join, the held one as well as the target (a living held thing joined lost its life's matter). |

Two book leaks found with n large and fixed: a living held thing joined into a dead target, and a
dead part split off a record with count 1 instead of the record's count.

State on 25 Nov 2026 (section 14 dishes, out/dish5): light-feeder dishes 36: 12 alive at year 5,
9 passed 50,000 records, 3 stopped at 40 minutes (17, 21, 29), 8 within a factor of three over
years 2-5, crowding above 0.2 in 2. Ground-feeder dishes 61: 50 dead within two years, 5 alive at
year 5; of the 16 vent-fed, 1 alive (world 30, one record at a vent). Cover check (world 4):
year 1 bodies 9.51 M at 1.0 against 2.98 M at 0.25; the 0.25 run stopped at year 1.6 after 3 h
(movers multiply records). Cost: 5 microseconds per record per hour for light-feeders without
nerves (world 29, 43,000 records), 100-200 with movers. Summaries: out/dish5/summary-lf.txt,
summary-ground.txt.

## Section 15 (records corrected), 25 Nov 2026

Built: N by energy (cover 0.25 x the year's mean light caught on one cell / the adult's resting
cost plus upkeep); hunger and thirst thin a record (the unpaid share of the hour's cost dies, at
least one body, as a dead record); like joins like once an hour per cell (same recipe, weights
within 2x, counts together at most N; dead records of one recipe without the weight test); young
of a record of more than one body spread over the four edges (share 1/20 each); copying errors
come as one record of one body; starting populations are laid as bodies over cells. With N = 1
and no copying errors the run repeats section 14's exactly.

| # | What | What was done |
|---|---|---|
| 86 | The adult body for P_body | Every part at full size with the recipe's tissue shares, no inclusions, no wear. |
| 87 | Rounding of the bodies that die of hunger or thirst | Nearest whole number, at least one; the dying pay nothing that hour and are split off dead at its end; all of a record dying ends it as before. |
| 88 | Which records join | Not held, not holding, nothing inside, the same part list; taken in world order within a cell, each joining the first earlier one it fits; the joined record keeps the place, mind, line and history of the one with more bodies. |
| 89 | The changed single | One of the laying's m bodies; the copy is redrawn until it holds an error (at most 100 tries); chance per young = 1 - (1 - err_rate)^(draws in one copy). Crossing with a mate stays per young record as in 14.3. |
| 90 | throw | 1 m, the mean distance along one axis of the present landing (uniform within 2 m); counts over an edge rounded by chance; the dish's edge keeps its share; records staying land as before but inside the cell; records thrown over an edge land anywhere in that cell. |
| 91 | The list of cells | Distinct cells drawn from the world's hash, any cell; bodies shared evenly, each cell's cut into records of N. |

State on 25 Nov 2026 (section 15 dishes, out/dish6): world 4 steady (5.0 to 8.3 M bodies, 1,222
records at year 5, starving 62% of deaths); world 14 alive when stopped at year 2.1 (0.2 M bodies,
12,893 records); worlds 29 and 58 passed 50,000 records at hours 852 and 635: a full record's
laying has m in the tens of thousands, so min(1, m x rate) = 1 and every laying adds one
single-body record with a new recipe, which joins nothing (world 58 at hour 500: 13,851 recipes
for 26,326 living records). Cover check (world 4, year 3): 7.30 M at 0.25, 6.78 M at 0.0625.
