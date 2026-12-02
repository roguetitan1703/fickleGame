# Sixth outside review: contract version 2 and exam sheet draft 3 (29 Nov 2026)

Reviewed: branch `pen-a2`, commit 7e36444. I read `research/24`, `CONTRACT.md`, `ML-TASK.md` (draft 3),
`LOG.md` from "Review five, and what is done about it" to the end, and the code in `pen/src/`
(boundary, world, meet, judge, admit, scripted, dealt, measures). I built the program as told and ran it
on worlds 2, 9, 19, 58 and 41 to 44 only (nobody has used them; none of 101 to 130). Nothing in the
source or any other page was changed; nothing committed. Outputs and scripts: `pen/out/review6/`.
Total run time about 25 minutes. "(file:line)" is code; "I ran" has its command in section 6.

## 1. Ranked findings

### A. Must be fixed before the contract is frozen

| # | Finding | Evidence | Smallest fix |
|---|---|---|---|
| A1 | **A brain is registered in the same file that holds the contract, and the truth-door guard lives there too.** The page (section 4) tells an agent to add its brain in three places of `boundary.rs`. That file also holds `senses`, `watch_of`, `decide`, the list `TOOLS` that decides who may ask for the world's truth, and `reads_plain`. The sheet says an agent edits "the places CONTRACT.md names and nowhere else". Nothing but the lead's reading of a diff keeps an agent from editing `senses` to leak a place, or adding its own name to `TOOLS`. A brain is also compiled in the same crate as the world, so it can name `crate::world::CAL_A` (the sleeper does) or any table. | boundary.rs:355 (`TOOLS`), 451, 480, 509 (registry), 991 (`senses`), 1380 (the guard); scripted.rs sleeper reads `crate::world::CAL_A` | Move the registry (`make`, `load_named`, `reads_plain`) to one small file, `candidates.rs`, that is the only file an agent edits; keep `TOOLS` and the guard in `boundary.rs`; the judge refuses a run if any other file differs from the handed-out hash. Better and still cheap: put the types a brain sees (`Senses`, `Choice`, `Mind`, `Draws`, `Meter`, `Outcome`) in their own crate that candidate code depends on and the world does not export. Then page section 4 says "one file". |
| A2 | **`reborn_all` makes the fresh brain under the name the brain calls itself; `hold_all` and the guard use the name it was made under.** A brain whose `name()` differs from its made name panics in `--reborn-at` ("cannot be made afresh by name"), or is rebuilt as something else. This is the only place the two names are mixed, and the page says "the same name". | boundary.rs:643-654 (`b.mind.name()`) against 660-674 and 1380 (`b.made`) | Use `b.made` in `reborn_all`. One line. |

Everything else I checked in the contract is fit to freeze (section 3). The watching block stays open as marked.

### B. Must be fixed before the exam sheet goes out

| # | Finding | Evidence | Smallest fix |
|---|---|---|---|
| B1 | **Exam item 2 cannot tell a learner from a table. The margin is twice a number that is zero.** The margin is "twice what the same procedure gives the patient finder". The finder does not learn, so its figure is noise around zero. I ran it (as it is minus held, changed world minus unchanged, over days 201 to 260, kJ eaten per animal-day, eight finders, worlds 41 to 44). Change `harm`: figures -69, +26, -19, +32; mean -7. Change `move`: -17, +21, -16, +34; mean +6. Twice -7 is -14: a brain that learns nothing (figure 0) clears a margin of -14. Twice +6 is +12 against a per-world spread of about 45. Even over twelve worlds the standard error is about 13, equal to the margin. Also `move` changes nothing the finder eats in 60 days (2,821 against 2,836 kJ), and `harm` halves it in both runs (about 2,800 to 1,350). | `i2_*.txt`, `parse.py` | Write the margin as a spread and a floor, not a multiple of a mean: for example the larger of (twice the finder's per-world standard deviation over the twelve worlds, about 90 kJ) and 5% of the unchanged intake (about 140), plus a sign test (above the margin in at least 9 of 12 worlds). Better: the lead writes one small scripted learner (tries a kind once, remembers what hurt) and sets the margin from its figure, so the margin is a learner's, not a non-learner's noise. State which changes are used for item 2: `move` shows nothing in 60 days for an informed animal. |
| B2 | **The sheet says every world has the same energy a day. It does not; the spread by fruit draw is still there.** Section 3: "a kind dealt larger grows proportionally fewer, so every world has the same energy a day". On four worlds whose fruit drew 0.71 to 0.78 (worlds 2, 9, 19, 58) six thrifty grazers have 10,400 to 14,800 kJ of fat at day 110 and only 2 to 4 of 6 alive (deaths on days 57 to 94). On worlds 41 to 44 (fruit 1.11 to 1.39) they have 33,400 to 36,100 and all six alive. Eight patient finders at day 320: 13,300 to 23,900 kJ in the low worlds, 53,000 to 64,500 in the high ones; at day 110 87,000 against 104,000 to 108,000. The sheet's own range "18,000 to 64,000" is broken by world 2 (13,324). The tool "grazer and thrifty grazer: all alive at day 110" is false in these worlds. The lead's own E24 saw it (prediction of 40,000 in every world was wrong, "cause not checked") and E26 notes the comb off by 21%. The sheet claims more than the runs. | `low_*`, `t_*` files; LOG E24, E26 | Either find the cause (likely: a smaller fruit means more items to handle for the same energy, so a walker earns less a minute; the lead's note says so, unchecked) and hold the earning rate, or write on the sheet that the supply is held in energy per day but not in what a minute of looking earns, and that low-fruit worlds are harder. The admission test must then say per world, and the brain is read only against the tools on that world (it already says so). Do not quote one range for all worlds. |
| B3 | **No contract-only animal has been run against the pass line, so the survival clause is unvalidated.** The tools that die (grazer, thrifty, sleeper) are weak by design; the tools that live (finder) read the world's truth. The animal that matters is the cheapest cheat: the sleeper plus "approach and take in what a table says is food" using only the rows (small, soft, low, narrow, once touched). The patient finder is the restless finder plus one hand-set number (look at most 120 minutes a day) and it goes from 0 to 2 of eight to 8 of 8; its fat comes from the three growing seasons (105,000 kJ at day 110 at eight), not from the hard season (a wash, review five section 5). A forager that makes that fat from visible food would meet "alive at day 320 more than the restless and at least half the patient" with no learning at all. | admit41_8.txt (restless 2, 2, 1, 1 of 8; patient 8 each); t_patient8 (fat 104,000 to 108,000 at day 110) | The lead writes this animal (about 60 lines, contract-only, no truth, a table keyed on amounts and the inner day length) and runs it on twelve admitted worlds before the sheet goes out. If it reaches half of 96, survival is not a bar and the sheet says so; the pass then rests on item 2 (after B1) and item 5. If it does not, the line is shown to mean something. This is the one run I would most want to see. |
| B4 | **The inborn cap is on the count, not on what the numbers can carry; the shuffle test shows use, not exclusivity.** `inborn_ready` checks only length (at most 64). A float holds about 52 bits, so 64 of them hold about 3,300 bits: a table over every kind with room to spare, decoded by the brain's code. The sheet's check ("hand in a shuffled list and see the animal change") shows that the animal reads the list; a brain that also holds constants in its code, or ignores the list and holds a table, passes or fails it for the wrong reason. "Physics-only list" is the agent's own choice of numbers, so the second set of figures cannot be checked either. | judge.rs:323-335; ML-TASK.md 4.4 | The judge rounds every handed number to a stated grid (for example multiples of 1/64 within -8 to 8, so about 10 bits each) and refuses NaN. Add two checks the lead runs: the list set to all zeros (the animal must lose its start, not keep a table) and the list scaled by 2. State who builds the physics-only list: the lead derives it once from the body and hands it over. |
| B5 | **Known keys are listed on the sheet only in part.** Still readable from a row in every world: hardness per material (listed); weight over length squared exact per kind once lifted (small stone 80.0 to 80.1 kg per square metre in worlds 41, 42 and 43; medium stone 100.0; flat stone 66.7; `deal_size` scales weight by f and length by the root of f), end area over length squared; height in bands that do not overlap (tree fruit 1.2 m times 0.8 to 1.25 is 0.96 to 1.5; bush fruit 0.24 to 0.38; hive 0.4 to 0.63); edge 0.3 for stones only; width over length by kind in wide bands (0.8 to 1.25 times 0.9 to 1.1 hides little for a stick 0.025 or a log 0.2). Item 5 says the lead "looks for tables of the known keys", but the keys are not all named, so an agent cannot know what is forbidden. | world.rs:341-350, 1305-1330, 1445; `dealt41.txt` | Add weight over length squared, end area over length squared and the height bands to the sheet's list (section 3, last bullet), or deal a per-world density factor. Say how a table is recognised: a table is any mapping from these keys to an act that works unchanged in every world. |
| B6 | **Item 5 and "no behaviour written in by hand" are the lead's judgment, not a measure.** A pass line that ends on "the lead reads the code" is fine if said so; as written it sits among measurable clauses. Also section 5 says the agent "lists every place its behaviour is fixed" and the lead switches each off: nothing says what "off" means for a place that is a function of the state, or what result fails (the behaviour is then worse, which is the point of a hand-written place). | ML-TASK.md 5 item 5, pass line third bullet | Write: a place counts as written in by hand if switching it off lowers alive at day 320 or intake by more than the item 2 margin; it fails the pass line unless it is a stated inborn number. |
| B7 | **Sheet figures that mix six and eight.** "Sleeper ... where fruit was dealt large the last of six die on days 150 to 156, a few days short of spring, so this floor is near and is watched": that is six animals. The exam is at eight, where the sleepers are dead on days 124 to 138 (7 of 8 in three worlds, 8 of 8 in the fourth; one starves before day 75 in three of four worlds, from crowding). Both are true; the sheet should say which count it means. | `t_sleeper6.txt`, `t_sleeper8.txt` | One sentence: at six the last sleeper dies 4 to 7 days short of spring (the first 12 to 17), at eight the last dies 22 to 31 days short. |
| B8 | **A brain needs `exp`-like functions; the page forbids them.** Section 4: "Only + - x / sqrt min max abs; no outside libraries." A network wants tanh or exp. Nothing enforces it and two honest agents will read it two ways. | CONTRACT.md 4 | Say what is meant: no platform randomness and no library; `exp` and `tanh` from the standard library are allowed, or must be written in the brain. |

### C. Can wait, but should be said

| # | Finding | Smallest fix |
|---|---|---|
| C1 | Spares read 0 in readings (places 6, 7) and inner senses (9 to 11) but -1 in rows and the watching block. When a spare becomes real, a brain cannot tell "0" from "not there". | Say on the page that a brain must treat spare places as unknown whatever they hold (it already says it for the watching block). |
| C2 | The contract has no version number a brain can read, and no exported sizes. | Add `CONTRACT_VERSION` and the sizes as constants a brain can assert against. |
| C3 | The restless clause was kept at eight and dropped at six after it could not be met at six (E26 "Decisions"). The reason is sound (six carries no bar). It is the shape of a test changed where it failed. | None; say it in the log as a change made after seeing a failure. |
| C4 | The admission clause "grazer and sleeper not alive at day 160" is passed by the first reasonable sleeper. A better sleeper (rest from a reserve threshold, drink once to full) has not been tried. At six the last death is 4 to 7 days short of spring. | Try two sleeper variants at six; report the best. At eight the floor is far enough. |
| C5 | A rest or walk cannot be broken off and which like limb acts is a world decree: still listed on the page, still to be mended before a hunter. | As the page says. |

## 2. Review five, finding by finding (checked in code, not on the page)

| # | Verdict | Evidence |
|---|---|---|
| A1 watching block | **Half fixed, as decided.** Built: the target's row as it was when the act began (24 places), "me", changed, fed, minutes since, parts holding, 8 spare, acts shown for 60 minutes; the timing of watching is on the page; a check proves the shape (kit.rs:2125). Not done: the row of what is held shows only the acting part's hold (rest are yes/no); and nothing has used the block, so "carries what copying needs" is unproven. The page now says so and marks the block open. | boundary.rs:934-973, 1202-1261; CONTRACT.md 1e |
| A2 no spare room | **Fixed.** Rows 24 places, 9 spare; Outcome gets `share`, `cut_short` and 4 spare; the page says acts and parts may reach 15, the list of offered acts may grow and the number of parts may differ. Shell thickness, attachment and guard are not given as amounts, by decision, with the share as the way to learn them. | boundary.rs:41, 1341-1354; CONTRACT.md 1f, 2b |
| A3 the page needed version 3 | **Fixed.** Which things beyond reach are listed is the world's choice; place 14 is set aside for "how much it stands out". | CONTRACT.md 1d, 5 |
| A4 door to the truth | **Fixed in code, weak in setting.** The check runs at every decision against the name the brain was made under and stops the run. It works only if `TOOLS` is not edited (my A1). | boundary.rs:1380 |
| A5 page against code | **Fixed.** (1) three places named (but see my A1); (2) a thing is touched only by an act that reaches it (meet.rs:127-143); (3) timing of watching on the page; (4) the "no clock" sentence is there. | |
| B1 sizes deal the supply | **Half fixed.** `supply held` grows 1/f as many of a kind. Worlds with a large fruit draw are now close to each other (thrifty fat 33,400 to 36,100 at day 110) but the low-fruit worlds are not (10,400 to 14,800), and the sheet says "same energy a day". See my B2. | `low_*`, `t_*` |
| B2 kind readable off a row | **Half fixed.** Shape and heights are dealt (width factor 0.8 to 1.25, heights 0.8 to 1.25). Hardness exact per material is listed. Not listed: weight and end area over length squared are exact per kind (my B5); height bands do not overlap. | world.rs:1305-1330 |
| B3 floor not at nothing | **Fixed.** The sleeper exists and was mended after a void first run; the sheet's year-one sentence is corrected. The floor is near at six (see my B7, C4). | scripted.rs:356-431 |
| B4 item 2 a harness | **Half fixed.** Quantity, twelve worlds, change day, hold by the world are written; the margin is not workable (my B1). | ML-TASK.md 5 item 2; boundary.rs:660 |
| B5 64 numbers unchecked | **Half fixed.** The judge refuses more than 64; "code holds sizes" is written; nothing limits what a number carries (my B4). | judge.rs:323 |
| B6 no pass line | **Fixed as writing; unvalidated.** A line exists; no contract-only animal has been run against it (my B3). | ML-TASK.md 5 |
| B7 admission per world | **Fixed.** `admit` runs the four tools per world; on 41 to 44 at eight: patient 8 each, restless 2, 2, 1, 1, grazer 0, sleeper 0. All admitted. But the admission does not see the fruit-draw spread (my B2). | admit.rs |
| B8 loose ends | **Mostly.** Old counts gone; "never trained" reworded; the room-for-a-brain sentence replaced; the limits for changed worlds are now "one of six kinds, a new instance, no new act or place". Still open: "the places the contract names" (my A1). | |
| B9 count of ways by limb | **Fixed for the part**: the count is printed with the part and without (measures.rs:495, 717). Weight bands in grams against sizes dealt: not addressed; small. | |

## 3. Question 2: is `CONTRACT.md` version 2 fit to freeze, watching block marked open?

**Yes, after A1 and A2 above (about an hour), and with the block marked open as it is.** I went through
sections 1 and 2 against the code: readings (8), inner senses (12), the row (24), the watching block, the
offered acts, the choice, the outcome (share, cut short, 4 spare) agree with what `boundary.rs` fills.
The things that would force a version 3 and could be avoided today at no cost:

- The registry in the contract file (A1). Changing it later changes section 4 of the page.
- A version number and sizes a brain can assert (C2).
- The spare coding (C1).
- Nothing else I found. A hunter, made things and young each fit in spare places and acts 10 to 15
  as the page now says; the two decrees (like limbs, rest cannot be broken off) change what is
  offered and what is told, both of which the page lets grow.

## 4. Question 3: can the exam be passed without learning in life? The cheapest cheats

| Cheat | Caught? |
|---|---|
| **A table: the sleeper plus eat-what-a-table-calls-food by amounts (small, soft, low, narrow), drink, rest in the hard season by the inner day length.** The contract-only version of the finder. Keys it reads: hardness once touched, weight over length squared once lifted, height, width, the inner day length (the calendar is the same in every world, and the sheet says so). | **Survival: not shown to be caught.** Nobody has run it (my B3). **Item 2: not caught as written**, because a non-learner's figure is about zero and the margin is about zero (my B1). **Item 5: caught only if the lead finds the table**, and the keys are not all listed (my B5). |
| A fitted inborn list inside 64 numbers (a table packed into the mantissas). | Not caught by the count (my B4). |
| A hand-written habit (rest in the hard season by day length). | Item 5 by reading; the sleeper shows it lives only to day 143 to 156 alone. |
| Exploiting hold: a brain that stores learning outside `save` (a static) so that hold does nothing. | Its figure then is about 0 (as it is equals held), so it fails item 2 honestly, not by cheating. A brain whose `load` makes it worse (to inflate as-is minus held) inflates the unchanged world by the same amount, and the difference of differences cancels it. I found no gain in the hold. |
| Exploiting reborn: hidden state outside `save` keeps the newborn copy as good as the old brain. | Harmless to the pass line (it can only lower the learning figure) but makes the control worthless; the lead cannot see it. |
| Exploiting known keys for the changes: the six kinds of change are public, so a start can be fitted to them. | Partly: item 2's worlds are "a new instance". The sheet does not say how far an instance may differ. |

Within a day a held brain can still learn, so item 2 as written rewards only learning that outlasts a
day. A poison that hurts within minutes (`harm`) can be learned within a day, and the held copy learns it
too: another reason as-is minus held is near zero for any learner.

## 5. Questions 4 to 6

**4. The pass line.** Alive at day 320 summed over twelve worlds is measurable. "More than the restless
finder's" is a principled floor (the restless keeps 0 to 2 of 8: sum about 12 of 96). "At least half the
patient finder's" is 48 of 96: arbitrary but harmless. The gap between 12 and 48 is large, so any rule in
it would do; what is not shown is that a no-learning animal cannot sit inside it (my B3). Item 2's margin
is unworkable (my B1). "Item 5 finds nothing" is a judgment (my B6). "Eight patient finders told the new
rule must still all live" is checkable. "The physics-only figures stand beside" cannot be checked until
the physics-only list is defined by the lead (my B4).

**5. The scale.** The sheet's figures agree with what I ran, with one real exception.

| Sheet says | I ran (worlds 41 to 44 unless stated) | Match |
|---|---|---|
| Patient finder 8 of 8 in every world, 18,000 to 64,000 kJ at day 320 | 8 of 8; 53,000 to 64,500 (world 2: 13,324; 9: 21,223; 19: 23,883; 58: 20,730) | Alive yes; range broken by world 2 |
| Restless finder 0 to 2 of 8 | 2, 2, 1, 1 | Yes |
| Grazer and thrifty all alive at day 110, none at day 160 | thrifty at six: 6 of 6 at day 110 in 41 to 44; 2 to 4 of 6 in 2, 9, 19, 58 | No in low-fruit worlds |
| Sleeper none at day 160; last of six die days 150 to 156 | six: deaths days 143 to 156, none at 160; eight: dead by day 138 | Yes (my B7) |
| Both finders keep all six | patient at six: 6 of 6 and 105,000 to 107,000 fat everywhere | Yes |
| Same energy a day in every world | see above | **No** (my B2) |

The sleeper is a fair floor at eight and a near one at six (the last death 4 to 7 days short of spring). It reads
the world's truth, so it is a tool, not a brain, which the page says. The admission test is sound
as a test of the four tools on a world; it does not see the fruit draw, so a world admitted at fat
13,000 and one at 64,000 are both "admitted". The restless clause cannot hold at six, so the test is
read at eight only, as the lead decided.

**6. Method since review five.** Better: the lead withdrew four claims in the reviewer's words;
predictions were written before runs; E26 called its own stop line ("floor too near") against itself; the
void sleeper result was said to be void; the admission was built as a tool. Still a pattern, in a milder
form:
- **Claims wider than runs.** The sheet says "same energy a day in every world" on the strength of
  supply held, though E24 had the thrifty fat at day 110 at 10,800 to 35,700 and logged the cause as
  unchecked, and E26 had the comb off by 21%. My four low-fruit worlds reproduce the E24 miss. The
  range "18,000 to 64,000" comes from twelve worlds the lead had already built the scale on.
- **A test shaped after a failure.** The restless clause dropped at six; the sleeper rule changed after the
  first (void) run. Both are defensible and both were stated. They should be named as such.
- **A pass-line margin that was never run on its own reference.** "Twice the finder's figure" was written
  without the finder's figure. I ran it: it is zero.
- **No example of the thing the sheet is meant to catch.** Four scale animals, none a cheat. The next
  step should be the animal that tries to pass (my B3).

## 6. What I ran

All with the exam flags `--world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt
--dead body --contract 2 --sizes dealt --supply held --shape dealt --ground dealt`, 320 days unless
stated; `--measures off` in the judge runs (the measures only read), four threads at most, one run at a
time (the four one-seed runs of each pair ran at one thread each).

| File | Run | Result |
|---|---|---|
| `dealt41.txt`, `dealt_all.txt` | `dealt --seeds 41..44` and `1..60` | fruit factors 1.389, 1.253, 1.113, 1.380 (41 to 44); lowest 0.706 (worlds 9, 21), 0.72 (2), 0.758 (27); small stone weight over length squared 80.0 to 80.1 in worlds 41, 42, 43 |
| `admit41_8.txt` | `admit --seeds 41..44 --animals 8` | patient 8 of 8 in all; restless 2, 2, 1, 1; grazer 0; sleeper 0; all four admitted (183 s) |
| `t_patient8.txt` | `admit --tool patient --animals 8 --seeds 41..44` | 8 of 8 throughout; fat at day 110: 108,305; 106,492; 103,996; 105,021; at day 320: 64,517; 60,876; 52,970; 57,158 |
| `t_patient6.txt` | same at six | 6 of 6; fat at day 320 104,964 to 106,627 |
| `t_sleeper6.txt`, `t_sleeper8.txt` | `admit --tool sleeper` at six and eight, 200 days | six: 6 alive at day 110, deaths days 143 to 156; eight: 7, 7, 8, 7 at day 110, deaths days 124 to 138, one early death on days 59 to 74 in three worlds |
| `t_thrifty6.txt` | thrifty at six to day 110, worlds 41 to 44 | 6 of 6; fat 33,357 to 36,065 |
| `low_thrifty6_{2,9,19,58}.txt` | thrifty at six to day 110, one seed each | alive 2, 4, 4, 4 of 6; fat 10,792; 14,782; 10,409; 12,383; deaths on days 57 to 94 |
| `low_patient8_{2,9,19,58}.txt` | patient at eight, one seed each | 8 of 8; fat at day 110: 86,713 to 88,674; at day 320: 13,324; 21,223; 23,883; 20,730 |
| `i2_*_{asis,held}.txt` | eight patient finders, worlds 41 to 44, `--hold-at 200` and `--change harm|move --change-at 200` | kJ eaten per animal-day over days 201 to 260: none as it is 2,836; 2,825; 2,769; 2,746 and held 2,803; 2,842; 2,760; 2,771; harm 1,360; 1,391; 1,272; 1,352 as it is and 1,395; 1,383; 1,282; 1,345 held; move 2,821; 2,830; 2,721; 2,758 and 2,805; 2,826; 2,728; 2,750. Figure (as it is minus held, changed minus unchanged): harm -69, +26, -19, +32 (mean -7); move -17, +21, -16, +34 (mean +6). All eight alive in every run |

Predictions I wrote before running, and how they came out: the finder's item 2 figure would be near zero:
right (it is). Low-fruit worlds would still be ordered by the fruit draw under supply held: right, and
stronger than I expected (thrifty grazers die before day 110). The sleeper at eight would be dead before
day 141: right (day 138). The restless finder would lose at least two of eight in every world: right.

Not run, for time or because it needs code: the contract-only forager (B3); sleeper variants (C4); a
copier against the watching block (the page itself marks this); the reborn control; the 12-world version
of item 2; the kit check; anything on the sealed worlds.

## 7. Verdict

**Freeze the contract: yes, once the registry is out of the contract's file and `reborn_all` uses the made name (A1, A2), with the watching block marked open as it is.**

**Hand out the sheet: no, because item 2's margin is twice a number that is zero, so a brain that learns nothing passes it, and no contract-only animal has been run to show the survival line cannot be reached by a table.**

## Re-check (29 Nov)

Branch `pen-a2` at 92147c4. I read LOG from "Review six" to the end, ML-TASK 3, 4.4, 5, CONTRACT, and
`brains.rs`, `boundary.rs`, `judge.rs`, `world.rs` (cut), `table.rs`. I rebuilt and ran eight patient
finders on worlds 41 to 44 with `--window 201..260` (outputs `pen/out/review6b/`, 7 runs, about 9 minutes).
Source and pages untouched.

**1. My A1 and A2. A2: yes. A1: partly.**
- A2 fixed: `reborn_all` now uses the made name (boundary.rs:590-603), same as `hold_all` and the guard.
- A1: the registry is out of the contract file (`brains.rs`, 73 lines, holds only `make`, `load_named`,
  `reads_plain`) and the page says it is the one file to edit. Two holes remain. (a) `brains.rs` also holds the
  lines that make the tools; an author who points `"finder"` or `"sleeper"` at their own brain gets a made name
  that is in `TOOLS`, so the truth-door guard lets it ask for the truth. Only a diff catches it. Fix: the judge
  refuses a `brains.rs` that has any changed or removed line, only added ones. (b) A brain's new files are in
  the same crate, so they may `use crate::world::...`; "any other changed file fails" does not look at imports.
  Fix: the hand-in check also greps new files for `crate::` other than `crate::boundary`, or move the types a
  brain sees into their own crate. Neither is needed for the freeze; both are needed for the hand-out.

**2. My B1: the item is now a rule that can fail; whether it can pass for a real learner is unproven. Partly.**
- Written as asked: 10 of 12 worlds above zero, mean at least twice the finder's spread, the dead counted as
  eating nothing, changes limited to `root` and `harm`. One gap: "the spread" is not defined (range or standard
  deviation); say standard deviation.
- I reproduced E28 on four fresh worlds. Finder as it is minus held (root, changed minus unchanged): -29, +16,
  -3, +27; mean +3, standard deviation 25, so the floor is about 50 (E28: about 60). It fails on the
  non-learner, as it should. Told minus untold: `harm` +1,301, +1,342, +1,215, +1,298 kJ per animal-day (E28
  +1,217 to +1,324), with the untold losing about 470 animal-days of 480; `root` +273, +314, +282, +292 (E28
  +224 to +339). So the lead's numbers hold.
- What E28 does not show: the pass test is a **different quantity**. Told minus untold compares an animal that
  knows with one that never learns. The exam compares as it is with held, and held can learn again inside each
  day. A poison (`harm`) is learned in minutes and a root in a day, so a real learner's held copy relearns it each
  morning at a small cost, and its figure can fall below the floor of 50. The told pair (+273, +1,300) is an
  upper bound on what the exam will see. No animal has ever gone through the hold and passed. A sheet whose
  required item cannot be passed by a good brain wastes two expensive agents; it is not an exploit.
- Hold and reborn: I find nothing to gain. A brain that keeps state outside `save` gets figure 0 (fails honestly);
  one whose `load` degrades it lowers held in both worlds and the difference cancels; `reborn` now uses the made
  name. The newborn copy shares hidden state if a brain keeps any, which only makes the control worthless.

**3. My B2, B4, B5: yes for B2 and B5, partly for B4.**
- B2: the sentence is withdrawn and the new one is true. I ran the sheet's figures: patient 8 of 8 with
  13,324 to 64,517 kJ at day 320 (sheet 13,000 to 65,000); sleeper at eight dead on days 129 to 138 (22 to 31
  short; sheet 19 to 35); six 4 to 7 short (sheet 4 to 10). Enough.
- B5: the sheet now names weight and end area over length squared, heights, water's size; true (small stone 80.0 to
  80.1 in three worlds). Not named: width over length bands and edge 0.3 for stones only. Small.
- B4: rounding to 1/256 within -8 and 8 is in `inborn_hand` (judge.rs:353-365), with zero and scale; NaN refused.
  Sixty-four such numbers still hold about 770 bits, so a table can still be packed; this is a reading task for
  item 5, which the sheet says. The physics-only list is still the agent's own to build; the sheet should say the
  lead derives it once and hands it over.

**4. My B3: partly answered; the sheet's sentence is honest; one more run is needed, and it is not the table.**
- The table animal (E27, E30) reads the contract alone (`table.rs` uses only `crate::boundary`, no truth) and it
  never reaches day 160. But it is boxes over length, width, height, colour, smell and hardness, and colour and
  smell are dealt afresh each world; it was fitted on worlds 1 to 10 on those keys, which is why water looked
  otherwise in five worlds. It has no act order for guarded food and about half its take-ins give nothing. It
  shows that a crude table dies; it does not show that no table does, and the log says so.
- The sentence ("a count of the living cannot tell a learner from a well-written habit; that part rests on item 2
  and item 5") is honest and is what I would have written. It does mean survival is not a bar, so the whole pass
  line rests on item 2, whose power on a real learner is the open point of question 2.
- The one run I require before the sheet goes out: the learning procedure through the real hold on a pair that
  learns in life. For example a finder variant that finds the new rule itself (a root dug, a fruit that hurt), with
  what it found kept in `save`, against the same with `--hold-at 200`. It must give a figure above the floor in
  at least 10 of 12 worlds for `root` and `harm`. If it does not, the margin is set from this pair, not from the
  told pair.

**5. Cut short: sound, matched by the page except one gap. Yes, with a wording fix.**
- Code (world.rs:2763-2841, boundary.rs:1426-1458): approach is cut when its thing is gone, or when it stopped
  because it could not move and is not beside the thing; go-to when it stopped blocked outside the cell or block,
  or was aimed off the ground; retreat and move on when any minute had no step. A walk that merely uses its ten
  minutes is 0 (`ended` is only set by blocking or arriving). Matches the lead's definition.
- Page gap: it says an act that "runs its full minutes and arrives reads 0" and does not say that one that runs
  its full minutes and does not arrive also reads 0. Say so. Also say that for retreat and move on one blocked
  minute marks the whole act (it is sticky), and that blocked and gone read the same (a spare place could split
  them later).

**6. Anything new broken.** Nothing broken that I found. Notes: `sleeper` is now in `TOOLS` and makeable by name,
so `--mind sleeper` runs under contract 2 and hold and reborn now work on it (they did not before); `--told`
acts only on the finder and is silently ignored for any other brain (say so on the sheet); E30's thirst deaths
on day 115 are unexplained and the log says so.

Freeze the contract: yes, because registry, made name, rounding and cut short are in the code and the page, and the only open points are hand-in checks, not the contract.
Hand out the sheet: no, because item 2 is required but has never been shown to pass for an animal that learns through the hold (only told against untold, which is an upper bound), and `brains.rs` still lets an author re-point a tool's name.

## Second re-check (29 Nov)

Hand out the sheet: no.
Why: a brain that learns nothing passes item 2 as written (it only has to behave differently when the hold puts it back, which a brain can see), and the hand-in check is passed by a path spelled `super::` that reaches the world's code.

Head 0757adb. I read ML-TASK 3, 4.4, 5, LOG E31 to E32b, `handin.rs`, `boundary.rs` (TOOLS, `make_tool`), `finder.rs` (names).
I ran in a scratch copy of the tree (`D:/Work/Delpat/builds/tmp/fickle-review6c`, git archive of HEAD, own target folder) so that no source in the worktree changed. Worlds 41 to 44, eight animals, days 201 to 260, four threads, one run at a time; outputs `pen/out/review6c/` (gitignored).

**1. Tool names and the hand-in check: the names are fixed, the check is not.**
- Fixed: a tool's name is made and loaded only in `boundary.rs`; `brains.rs` is asked only for other names; `contract_refusal` and the per-decision guard use the made name. I could not get a brain named otherwise to ask for the truth; it panics (`decide`, 1347).
- Not fixed: `handin-check` greps for the text `crate::`. I wrote `pen/src/brains/cheat.rs` (new file, loaded by one added line `pub mod cheat;` in brains.rs) that imports `super::super::finder::Finder`, `super::super::world::World` and `super::super::mind::act`. It compiles. `handin-check` says "cheat.rs: 0" foreign paths. The same holds for `self::`, a spaced `crate ::`, `include!`, `#[path]`, or a module alias. So the scan cannot enforce what the page says.
- What that reaches: any item of the world's code. A brain still cannot be handed a `&World` (no global handle exists; I grepped statics), so it needs to build one: `World::new_with(seed, ...)` is public (dealt.rs calls it) and the tokens are `h4(seed, ci, id)`, so recovering the seed and rebuilding the world is possible. I did not build that matcher; I show only that the door is open.
- Also: every honest brain changes a line of `brains.rs` (`reads_plain` is one line), so the check reports a changed line for everyone.
- Fix: the real one is a separate crate for the types a brain sees, with brain files compiled against it only (then the world is not nameable). Cheaper: reject any `super::`, `self::`, `include`, `#[path` and any module name of the world in new files, and make `reads_plain` a list with one name per line.

**2. Item 2 (a): a brain that learns nothing passes.**
Cheapest cheat, built and run: a brain whose `load` sets a flag (`loaded = true`). `make` and `reborn` leave it false; only the hold calls `load`. When the flag is set it takes in whatever food it has already found to give energy (by colour, within the day). As it is, it is the told patient finder. No learning, no state across days.
- Harmful take-ins per animal, window 201 to 260, held against as it is: changed world held 29.1, 40.8, 54.4, 29.4 and as it is 0, 0, 0, 0; unchanged world held 11.1, 37.1, 19.8, 7.4 and as it is 0, 0.1, 0.4, 0. Item 2's figure: **+18.0, +3.8, +35.0, +22.0**, mean +19.7, above the floor of 5.6 in 3 of 4 worlds and above zero in 4 of 4. Animal-days as it is 480 against held 384 to 425, so "no worse than held" holds. It would pass a 12-world run on this evidence (the one below the floor is only because my cheat is crude: it also bites damaging things that are not the changed food).
- A cruder version (take the first take-in offered) starves and scores -28: the unchanged-world subtraction does cancel an indiscriminate sabotage. It does not cancel a sabotage that bites only what the change makes harmful.
- Why it works: the count is zero in the unchanged world only for the food the change poisons, and the as-is run never takes the poison, so any difference in behaviour between "loaded" and "made" is read as learning. The old intake quantity cancelled it; the harm count does not.
- Fix: the as-is run goes through the same save and load every morning (the held run loads the day-200 bytes, the as-is run the current bytes), so `load` is no tell. A brain can still tell by the age in its state against the inner day length (the date), so item 5 must read for it, and the sheet should say so. Better, since you cannot close that: also run the control with the day-200 bytes loaded on day 200 only (a one-time reset, the same as `reborn` with state kept) and require both.
- A brain that learns can fail: a brain with a prior caution that never bites the fruit in either run scores 0. It is told so by the sheet ("learning whose loss costs something again every day").
- Other cheap pass: a hand-written reflex "after one damaging bite refuse that thing" (state saved) passes with 59 exactly like the scripted learner. That is a genuine learner of one material; item 5 cannot call it hand-written because it is what the learner does. So item 2 shows that a brain can learn one poisoned food, nothing wider.

**3. (b) One kind of change.**
- Said plainly in the sheet, yes; sufficient, no. Two reasons beyond the thinness the lead names.
- "A new instance of harm" does not exist in the code: `CH_HARM` is one fixed swap (sweet pulp takes bitter pulp's harm, world.rs `apply_change`). The exam's change is the building worlds' change; only the seeds are held out. An agent can fit to the exact event. Say that on the sheet or add a second harm that is built after hand-in.
- I ran the scripted learner (`finder-learns`) on `harm-stand`: figure -0.1, +0.4, +0.5, +0.5. On `harm`: +59.1, +59.5, +59.9, +59.2 (the lead's 59.2 reproduces). So the one learner that exists passes one kind and does not carry over to the nearest kind. That is not a fault in the item but it means "passes item 2" and "learns" differ in width; the sheet's last paragraph of item 2 should say the claim is one poisoned material.
- The floor (5.6) and the learner (59) reproduce on my worlds; the told finder gives 0.0, +0.1, +0.4, 0.0 (mean 0.1; floor well under).

**4. (c) Anything else that stops the sheet.**
- Both points above are small to mend and neither is a contract change. Nothing in the contract or the world stops it: survival, scale and admission figures I checked last time are unchanged.
- "Any other changed file fails the hand-in" in section 5 is not what the program does (it "refuses nothing"); say "the lead reads the hand-in-check's list".
- The sheet claims the learning item "was tested both ways". True for the finder family only; no contract-only animal has been through it (none survives to day 200, E30). Say that.

**Verdicts.**
Freeze the contract: yes (unchanged since the first re-check; the open points are hand-in tooling and item 2, not the contract).
Hand out the sheet: no, until the hold stops being a tell (as it is goes through the same save and load) and the hand-in check either rejects `super::` and module aliases or the brain types go in their own crate.

## Third re-check (29 Nov)

Tree 02be313 in a scratch copy (`D:/Work/Delpat/builds/tmp/fickle-review6d`, own build folder, "cheat" and "cheat2" added to `TOOLS` in the copy only so that a truth-reading wrapper can run; the figures do not depend on that). Worlds 41 to 44, eight animals, fixed `--change harm --change-at 200`, window 201 to 260, `--resave on` for all four runs (`--resave-at 200` as it is, `--hold-at 200` held). Figure = harmful take-ins per animal, held minus as it is, changed minus unchanged. Outputs `pen/out/review6d/`.

**1. The load-flag cheat, exactly as built before, with `--resave on`: it no longer passes.**
- Figures: -8.6, +11.5, -34.2, +8.0; mean -5.8 (floor 5.6). Two of four above zero. The mend works on this cheat: as it is now also goes through `load` each morning, the flag is set in both runs, both bite, and the difference is noise (changed held/as it is 37.3/44.1, 47.0/42.8, 41.1/68.3, 30.8/27.9). Lead's prediction holds.

**2. An age-against-calendar detector: it still tells held from not held, and passes the mean.**
- What it reads: in its saved state it keeps the last day-length reading it saw (inner sense 1, the date) and the change of that reading from one day to the next. On the first decision after a load it computes how many days the calendar has moved since its state last saw it: about 1 for the brain as it is (saved that morning), 2 or more for the held brain (saved on day 200). Over 1.5 days means held, and then it uses the same sabotage as cheat 1 (bite what has given energy). It learns nothing and keeps nothing across days. About 30 lines, under an hour.
- Harmful take-ins per animal, changed world, held / as it is: 13.8/0.0, 20.8/0.0, 31.3/0.0, 11.4/0.0. Unchanged world: 3.3/0.0, 26.3/0.1, 10.1/0.4, 1.8/0.0. The as-is brain takes none, so the detector tells every time.
- Figures: **+10.5, -5.4, +21.5, +9.6; mean +9.1**; three of four above the floor of 5.6, animal-days 480 of 480 in both. On the 10-of-12 rule it would pass if 10 of 12 are above zero; at 3 of 4 it is on the line, not clearly over it. The one negative is world 42 where my crude sabotage also bit damaging foods in the unchanged world (26.3 per animal). Without that baseline the four differences are 13.8, 20.8, 31.3, 11.4, all above the floor; a sabotage aimed only at the changed food would be cleaner than mine.
- So the hold is still a tell, now by the date. The sheet's remedy (item 5 reads for it) is the only one left; say that item 2 can be passed by a brain that reads its own state's age against the calendar, and that a brain that holds a date or an age counter in `save` is to be read for exactly that.

**3. `handin-check --base` on a scratch brain with my evasions** (new `.rs` files under `pen/src`, exit code 2 when anything fails).
- Refused (FAIL): `super::super::world::...`; spaced `crate ::world::...`; `crate/* x */::world::...` (comment between); `include!("x.inc")`; `#[path = "..."]`; `$crate::world::...` inside a macro. A plain `crate::boundary::...` passes, as it should.
- Still passes: `#[cfg_attr(all(), path = "../world.rs")] mod w;` (0 refused forms). I did not compile it; path rules for a non-module-root file may make it fail to build, but the check does not refuse it. Fix: refuse `cfg_attr` and any `path` word inside an attribute, or any `mod` line in a new file.
- Not tested: a brain whose own file names no path but calls into a file that `include`s, or a new non-`.rs` file; both are caught only if listed under "new files" and read.

Hand out the sheet: no, because a 30-line brain that learns nothing but compares an age in its state with the calendar still tells held from not held and scores +9.1 (3 of 4 worlds above the floor), and one `cfg_attr(path)` form still passes the hand-in check.

## Fourth re-check (29 Nov)

Hand out the sheet: no.
Why: a brain with no memory and no food named in it passes item 2: "rest while the damage reading is above a small number" scored H at 3 to 6 percent of E in all four worlds (10 of 12 needs a tenth), so the sentence "nothing that does not learn can pass" is false and the body's own damage reading carries the lesson.

Branch `review6-fourth`, worktree `D:/Work/Delpat/builds/tmp/review6-wt` (from origin/pen-a2 bc16bca; nothing checked out in the lead's folder). Runs in a scratch copy of bc16bca with two lab brains added (`D:/Work/Delpat/builds/tmp/fickle-review6e`, "cheat3" and "probe" put on `TOOLS` there only, so a truth-reading base animal can run). Worlds 41 to 44, eight animals, `--change-seed 1`, change day 200, window 211..260, `learn-check` as given; outputs `pen/out/review6e/` (gitignored).

**(a) The cheapest brain that learns nothing from what a food did to it, and passes.**
- Cheat3: the finder as the base animal (left with the old rule, `--told old`, no look limit, so it eats F like an animal that has never been told) plus one rule: while the damage reading (place 2 of the readings) is above THETA, rest. No memory, no state, no food named, nothing saved. About 12 lines.
- THETA 0.05: E 206.5, 219.6, 127.8, 124.4; H 9.0, 9.8, 5.5, 4.1; H over E 4.4%, 4.4%, 4.3%, 3.3%; animal-days 100/100, 100/100, 50/50, 50/50 (changed over unchanged, equal). **4 of 4 worlds pass** (the sweet pulp drawn in all four).
- THETA 0.2: E 217.9, 195.5, 109.8, 125.9; H 9.1, 12.1, 4.9, 4.6; 4.2%, 6.2%, 4.4%, 3.7%. **4 of 4 pass.**
- Why it passes: one bite of F hurts by 0.12 to 0.16 (the damage told at the next decision), and the body takes days to heal. While hurt the brain does not eat, so it bites F about once in a heal cycle; over 50 days that is 4 to 12 bites against 110 to 220. The animal "acts on what F did to it" through its own body, which is the memory, so the lead's argument that every brain which passes must learn in life fails: a reflex on the current reading needs no learning. It is also not a hand-written place about one food, so item 5 would have to call "rest when hurt" hand-written, which is also what an inborn drive weight does.
- What the test can still say: the reflex's H is its bites at moments when it was healthy, which is exactly what a learner avoids too. Fix I did not run: count H only for take-ins begun with the damage reading at zero, and compare with E per healthy animal-day, not per animal-day. The reflex eats F whenever healthy at the unchanged rate (ratio near 1); a learner eats none (ratio near 0). Or make the harm come after the bite by hours (not visible to a reading at the next decision), so a reflex on the reading cannot link it.
- Cues before the first bite: none. I recorded a hash of everything a brain is given (needs, inner, every row and its watching block, options) per decision in the unchanged run and compared it in the changed run, for the untold finder. In all six animals that differed within the first 15 days after the change, the first differing decision was exactly the decision at which the outcome of the first bite of F arrived (damage 0.145, 0.122, 0.148, 0.136, 0.164, 0.156, 0.014); nothing earlier differed (the first differing decisions are 39,483 to 41,763). So the lead's claim "same sights until the change" holds, and no cue can be read from looks, counts or other animals. The other 26 of the 32 animals had not yet bitten F in that window.
- Calendar stop: any stop by date also stops F in the unchanged run, E falls under 10 and the world does not count. True; a brain that stops eating F always is also failed by E. Starving on purpose fails animal-days. I did not find another way.

**(b) Can a brain that plainly learns fail it for the test's fault?** Yes, in three ways.
- E under 10 and the draw: F is drawn from the brain's own top three foods and a world passes only if it counts, and the item needs 10 of 12 worlds to pass. A brain whose second and third foods are eaten fewer than 10 times per animal in 50 days (about 20 take-ins in the 20 days before for the eight animals) has a world drop out whenever the draw lands on one; three such worlds fail the brain whatever it learned. For the finder the second and third foods are 110 to 180 per animal so this never showed. Fix: draw F only from foods with at least 40 take-ins per animal in the 20 days before, and if none qualifies the world is replaced.
- Animal-days over 0.9: sweet pulp is 90% of a finder's intake (2,900 to 4,100 take-ins in 20 days against 350 to 570 for the next food). A brain that lives on it and learns to leave it must find other food at once; one that survives only just in the unchanged run dies in the changed run and fails, however well it learned. This couples the item to foraging skill and the pass line already asks for survival, so I would keep it but say it.
- The ten days left out: a slow learner has those ten days; a very slow one (a few dozen bites needed) pays out of H. It is arithmetic the lead already gave (about a tenth); fine. The three-draw check was in effect one food (all three landed on sweet pulp), mended by E36.

**(c) `handin-check --base` at this head, against a scratch brain.** Refused (FAIL, exit 2): `#[cfg_attr(all(), path = "...")]` (three forms: attribute with path, cfg_attr, mod line); `#[ path = "..." ]` with spaces; `#[cfg(all())] #[path]`; any `mod` line in a new file; a `cfg_attr` split over two lines; `extern crate self as z`. Not refused: `env!("CARGO_MANIFEST_DIR")`, and `std::fs::read_to_string("pen/src/world.rs")` (reading the world's source at run time). So my earlier `cfg_attr` evasion is now refused.
- Still open and not on the list: `std::fs` and `std::process` are not looked at. A brain can read any file, and can start the program itself (`fickle-pen judge --sealed ...`) on a seed it guesses from its tokens (the exam seeds are a small set), reading the truth of that world from the output. I did not run it. Fix: refuse `std::fs`, `std::process`, `std::env`, `std::net` and `unsafe` in new files, and run the exam in a folder without the binary or the source.

**(d) Anything else that would let a wrong brain through or keep a right one out.**
- Through: item 2 as in (a). The sheet's paragraph "both runs are the same brain... to eat F in one and leave it in the other can only come from what F did to the animal" is true but does not imply learning; rewrite after the fix.
- Through: (c) `std::fs` and `std::process` in new files.
- Out: (b) the draw of F among rare foods.

Wording, for the list at the end: the item-2 text says "the brain comes to leave one poisoned food and lives": add "or rests while hurt" until the fix; the sheet says the held and newborn runs are "no bar": keep; `learn-check` prints counts and passes but never "item passes"; add one line with 10 of 12.

## Fifth re-check (item 2 version 3.1, pen-a2 at 908b616)

**Hand out the sheet: yes.** No brain without a memory of which food hurt it passed in 9 runs (3 reflexes, 3 foods); the lab learner that does tie harm to the food passes 2 of 4 worlds on one food and fails the rest on the other-foods clause (see below), so the sheet is hard but it separates a tying brain from a reflex.
**Freeze note:** nothing here needs a change before handing out; the two wording points under C below should be fixed or stated.

Lab (scratch copy of 908b616, `pen/out/review6f/`, not in the repo): wrappers around the finder, `--told old`, worlds 41..44, 8 animals, change day 200, window 211..260, change seeds 1 (sweet pulp), 0 (grub flesh), 4 (hopper flesh on 41, 42 and 44, sweet pulp on 43).
- labv1: while the damage reading is above 0.05, rest instead of taking in a thing of the colour most common in view.
- labv2: while the damage reading is above 0.05, rest instead of taking in a thing of the colour last eaten.
- labgen: refuse things of 0.5x to 2x the length of a bad bite.
- labslow: refuse a colour after 3 damaging bites of it (the memory is the brain's own count).

Verdict lines (worlds that count / worlds passed):

| mind | seed 1 | seed 0 | seed 4 |
|---|---|---|---|
| labv1 | 4 / 0 FAIL | 4 / 0 FAIL | 4 / 0 FAIL |
| labv2 | 4 / 0 FAIL | 4 / 0 FAIL | 4 / 0 FAIL |
| labgen | 0 / 0 FAIL | 0 / 0 FAIL | 0 / 0 FAIL |
| labslow | 4 / 0 FAIL | 4 / 0 FAIL | 4 / 2 FAIL |

(a) The memoryless reflexes do not pass. On sweet pulp (seed 1) both starve every animal (animal-days in the window 0 of 50-100; one dying early). On hopper flesh (seed 4) the share barely moves (labv1 0.052 to 0.048, 0.068 to 0.067, 0.038 to 0.032, 0.050 to 0.065; labv2 similar), far from a tenth. On grub flesh (seed 0) the share rises or stays (labv1 0.079 to 0.370, 0.109 to 0.207), others fall below half, and animal-days fall to 5.9 to 7.8 of 100 on 41 and 42 and to 0 on 43 and 44. So I found no brain with no memory of which food hurt it that passes; "rest while hurt" and "do not eat the look last eaten while hurt" fail on all three foods.

(b) labslow (the learner, the memory is its own per-colour count of damaging bites). Share clause always met (changed share 0). Failures, others changed vs half of others unchanged:
- seed 0: 41 others 116 vs 768 (half 384); 42 163 vs 527 (half 264); 43 others 0 and animal-days 0 vs 50; 44 others 3 vs 311.
- seed 1: 41 103 vs 610 (305); 42 45 vs 381 (190); 43 167.5 vs 363 (half 181.6, short by 14); 44 91 vs 218 (half 109).
- seed 4: 41 (821 vs 787) and 42 (652 vs 547) pass; 43 (sweet pulp) as seed 1 world 43; 44 others 9 vs 332.
Animal-days failed only once (seed 0, world 43). E under 10 never occurred (E 14 to 220). Reading: a learner that refuses F correctly but whose finder keeps planning F and rests instead eats almost nothing else. The other-foods clause is what fails it, as intended; but see C1, a slow or sloppy learner fails here for the same reason a good one would on a staple.
labgen: no food take-ins at all even unchanged (T 0, F "none", E 0): my wrapper starves in the unchanged world, so the run says nothing. Not investigated further.

C. Wording and design points:
1. On a staple (sweet pulp is about 90 percent of intake) the other-foods clause asks for half of the 10 percent that is left, from animals that must find and plan other foods; my labslow missed it by 14 take-ins on one world. Consider stating what a pass on a staple looks like, or drawing F from foods with at most a stated share of intake.
2. The sheet should say whether a learner may be told which draw the world has (change seed); all three foods are known in advance from seeds 1, 0, 4 only to me.
3. "F drawn from top three with at least 20 take-ins per animal" gave sweet pulp on seed 1 and 43 on seed 4 for every brain; worlds do not draw different foods per world, so the item is mostly three food types, not twelve independent checks.
