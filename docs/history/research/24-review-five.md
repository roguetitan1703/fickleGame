# Fifth outside review: is the contract fit to freeze, and the exam sheet fit to hand out (29 Nov 2026)

Reviewed: branch `pen-a2`, commit 4a50497. I read `research/23`, `LOG.md` from review four to the
end, `CONTRACT.md` (version 2), `ML-TASK.md`, `WORLD-AND-MEASURES.md`, and the code named in the
brief. I ran the built program given to me; nothing was rebuilt, no source or existing page was
changed, nothing was committed, and no world from 101 to 130 was run. My runs are on worlds 31 to
34, which nobody has used; the outputs are in `pen/out/review5/` and are listed in section 9.

One caution about the program I was given: its file is dated 00:13 and the commit 00:56. Its own
checks (`kit-check`: 93 pass, none fail) include the checks of the merged program, so I took it
to be the merged program. The lead should confirm.

Where I give a place in the code it is written (file:line). A figure with "I ran" has its command
in section 9. Where something is arithmetic and not a run, I say so.

## 1. Ranked findings

### A. Must be fixed before the contract is frozen

| # | Finding | Evidence | Smallest fix |
|---|---|---|---|
| A1 | **The places for watching another animal cannot carry what copying needs.** (a) A watcher never sees an act before it is over: an animal decides and carries out a one-minute act in the same step, before the next animal looks. A thing that was cracked open or eaten is gone by then, so the place that says what the act was aimed at reads "unknown" exactly when the act succeeded. Watching an animal eat tells you "it ate something", not what. (b) Only the thing held by the part that is acting is shown. An animal walking or resting with a stone in its forelimb shows nothing, and held things are not in the list at all. (c) "It is aiming at me" reads the same as "it is aiming at something I cannot see". (d) Nothing says what the act did (opened, fed, hurt). (e) A one-minute act can be seen during one minute only, by a watcher who happens to be deciding in that minute; a rest runs ten minutes and cannot be broken off, so a resting animal sees about one act in ten. (f) No animal has ever used these places. The one check shows only that they are filled. | world.rs:2531-2543 (decide, then carry out, in one step); meet.rs:63 and 652 (a broken or eaten thing leaves the world); boundary.rs:827-830 (the token is given only if the watcher still perceives the thing); boundary.rs:832-835 (only the acting part's holding); CONTRACT.md 1e, row "on" (self counts as unknown); kit.rs:2650 (the only check) | Add to the block now: the row of the thing acted on **as it was when the act began** (16 places, as the watcher knows it); a set value that means "me"; whether the act changed its thing and whether the other animal took food in; how many minutes ago the act began; whether each of its parts holds something; four spare places. Then prove the shape before freezing it: one scripted animal that copies what it sees, run with watching on and off (this is measure 5's own test). If that is not wanted now, freeze everything else and write in the contract that this one block may still change and that a brain must read it as unknown until told otherwise. |
| A2 | **There is no room left where room will certainly be needed.** What a brain is told after an act has no spare places. The watching block has none. The list of acts is closed at ten. A thing's row has two spare places, but the world's rules already read at least four amounts of a thing that the row does not carry: how thick its shell is (this, not hardness alone, decides whether a blow opens it), how firmly it is attached, how strongly it is guarded and how far the guard reaches. | boundary.rs:150-166 (what is told back), 59-64 (watching block), CONTRACT.md 1f (ten acts); meet.rs:187-197 (guard), 268-269 and 313 (attachment), 363 and 387 (a blow opens a thing when it goes deeper than the shell is thick); row is 16 places, boundary.rs:40 | Costs nothing today: the row to 24 places; four spare places in what is told back (one is wanted at once: how far a blow went, as a share of what was needed, so that "nearly" exists); say in the contract that act numbers up to 15 and part numbers up to 15 may appear, and that the list of offered acts may grow longer. |
| A3 | **The page itself says the next step needs version 3.** Section 5, first point: Om's way of perceiving (things that stand out, a tilt from the animal's state, fading) "would change what a brain is given, so it is a new version of this page". Then "frozen for good" is false on the page that freezes it. | CONTRACT.md 223-225 | Decide which is meant. It can be a world setting if the contract says now: which things beyond reach are listed, up to eight, is the world's choice and may differ between worlds; and one of the new spare row places is set aside for "how much it stands out". |
| A4 | **The door to the world's truth is still on every brain, and the lock is weak.** The judge asks a fresh copy of the brain, once, before the run, whether it wants the truth, and compares the name the brain gives itself with a list. During the run the world asks the brain again at every decision and obeys the answer with no check. A brain that says "no" when new and "yes" later is given the truth. | boundary.rs:292-303, judge.rs:842-848 (asked once, by its own name); boundary.rs:1152-1161 (asked at every decision, not checked) | Two lines in the place where the world asks (`boundary::decide`): under contract 2, if a brain asks for either door and the name it was **made under** is not a tool, the run stops. |
| A5 | **Four places where the page and the code still differ.** (1) To run at all, a new brain must be written into three places of the contract's file, not one: where a brain is made, where it is loaded, and the list of brains allowed with plain readings; left off that list, the world stops. The page names the first only. (2) "Touched" is set by any act tried on a thing, including one that could not reach it. So hardness, edge and end area of a fruit hanging out of reach become known by striking at the air, while weight needs a real lift. (3) The timing of watching (A1a) is not on the page. (4) "No clock" needs one honest sentence: the minutes of each act are told back, every founder is born at minute 0, so a brain that adds them up has the world's minute; light gives the hour and the inner day length the date. | boundary.rs:384, 413, 442 and world.rs:1617; meet.rs:106-113; CONTRACT.md 1a, 3, 4 | Write (1), (3), (4) on the page. For (2) either mark a thing as touched only when the act reached it, or say on the page that trying is enough. |

### B. Must be fixed before the exam sheet goes out

| # | Finding | Evidence | Smallest fix |
|---|---|---|---|
| B1 | **"Sizes dealt" also deals the food supply, by up to twice, and this is what broke world 21.** A kind's size factor (0.7 to 1.4) multiplies the weight of every item of the kind, and so its energy; the number of items is not changed. So a world whose fruit drew 0.7 has half the fruit energy of a world that drew 1.4. Eight patient finders, fat at day 320, against the world's fruit factor: 0.784 gives 9,343 kJ; 1.076 gives 61,128; 1.165 gives 80,976; 1.381 gives 104,945. World 21, the one that collapsed in E22, drew 0.706, almost the lowest the range allows. | world.rs:341-349, 1253-1255, 1401-1403; I ran `dealt` on 21..24 and 31..34 and eight patient finders on 31..34 | When a kind is dealt larger, grow proportionally fewer of it (or more slowly), so that each kind's energy per day stays what the hand-worked day says. Then run the scale again. Until then the scale at eight measures the draw. |
| B2 | **A thing's kind can still be read off its row in every world.** Dealt sizes scale length and width together, so width over length is exact per kind (a stick 0.025, a log 0.2, a tuber 0.625, a leaf 0.5, a hive 0.75), visible from afar and untouched. Height is exact per kind (tree fruit 1.2 m, bush fruit 0.3 m, a hive 0.5 m). Hardness is exact per material in every world (stone 20, nut case 8, and the poisonous cap alone at 0.3). Only stones have edge 0.3. End area over (length x width), and weight over (length x width), are exact per kind. A nut tree stands by each pond in every world. The calendar is the same in every world and the inner day length reads it. Sixty-four numbers hold such a table with room to spare. | world.rs:341-349 (length and width by the same root); 1741-1745 and 76 (heights); materials.rs:111-128; world.rs:1004-1010 (edge); 1747-1783 (nut tree by each pond) | Deal the shape as well (width against length a fifth either way per world and per thing), deal the heights, and scale hardness per world by one factor that keeps the order. These are world settings, not contract changes. Or keep them and say on the sheet that these are known keys the lead will look for. |
| B3 | **The floor is not at nothing, and the sheet's sentence about year one is no longer true.** In the exam world six grazers (eat what is near and can be eaten as it is, drink, rest) are 22 of 24 alive at day 110 with 30,232 kJ of fat, more than they were born with. Six thrifty grazers: 23 of 24 alive with 40,472 kJ, and 67,744 in the richest world. All die in the hard season, in the richest world on days 146 to 155, a few days short of spring. They die because they keep walking in a season where walking earns nothing (C1). So "an animal that starts with nothing cannot live its first year" is wrong as it stands: plain food carries an animal 110 days. And the true floor is an animal that eats plain food and lies still when the days grow short; nobody has run it. By my arithmetic it lives in rich worlds (section 5). | I ran grazer and thrifty grazer at six, worlds 31..34 | Add that animal ("sleeper": the thrifty grazer, resting from the day the inner day length falls below its autumn value) to the scale. Correct section 8 item 1 of the sheet. If the sleeper lives at six, the sheet must say that "alive" at six is worth nothing by itself. |
| B4 | **Exam item 2 is a harness, not yet a test.** Not written anywhere: what quantity is compared (animals alive? fat? energy taken in?); how many pairs of worlds; the margin; the day of the change; what result is expected from the newborn-copy control, and for each kind of change. What "learning off" means is still written by the brain's author; an author can make the frozen copy stall at anything unfamiliar, which looks like learning in exactly the changed world. And at six animals nobody dies under any change even for the tools (LOG E16), so only fat can move. What I measured: wiping eight finders' memory on day 170 (the control, on a tool that does not learn) moves fat at day 320 by +400 to +6,200 kJ per world and costs one animal of 32; raising the finder's patience from 120 to 130 minutes moves it by under 1,300 kJ per world. A margin has to clear those. | ML-TASK.md section 8 item 3; boundary.rs:267 (`set_learning` is the author's); I ran the control and the patience pair | Write: the quantity (I suggest energy taken in per animal-day over the 60 days after the change, and animal-days lived, both; fat is too slow); at least twelve paired worlds; the margin, set at twice what the same procedure gives for a scripted tool; the change day. Add a freeze the author does not write: at the first minute of every day after day D the world puts the brain back to the state it saved on day D (saving and loading are already in the contract). Say per change what is expected. |
| B5 | **"At most 64 inborn numbers, every figure twice" cannot be checked as written.** The judge takes a list of any length. Nothing obliges a brain to take its numbers from the list; constants written in its code are inborn numbers by another road. "A start set from the body's physics alone" is not defined, so two honest agents will build different ones. The sheet's own design for agent B has a fixed random piece of thousands of numbers: are those inborn? | judge.rs:793-804; boundary.rs:274 (a brain may ignore the list); ML-TASK.md 4.0 item 4, 4.2, 8 item 1 | The judge refuses a list longer than 64. Rule: a brain's code holds sizes and nothing else; every other number comes from the list or from the seeded draws, and numbers drawn do not count. The physics-only start is defined on the sheet as a list of what it may use (the body's own lengths, strengths, costs and death lines; nothing about any thing in the world). The lead checks by handing a shuffled list and seeing the animal change. |
| B6 | **There is no pass mark.** "The bar is the scripted scale on the same worlds" names a ruler, not a line on it. Section 4.5 accepts a result that clears the bar "on every measure it claims", so an agent may simply not claim item 2. | ML-TASK.md 4.5, 8 item 5 | Write the line: for example, at eight animals as many alive at day 320 as the restless finder on the same worlds; item 2 above its margin; and item 2 is required, not optional. |
| B7 | **The scale needs an admission test per exam world.** At eight the restless finder is all or nothing by world: 8 alive, 7, 1, 0. Twelve patient finders, which the lead had not run: all 12 alive at day 110, then 12, 5, 2 and 0 at day 160. Eight patient finders end between 9,343 and 104,945 kJ. One number per rung ("holds eight with about 55,000") hides that the world decides. | I ran restless at eight and patient at twelve | After B1: an exam world is admitted for the count N only if N patient finders all live two years, the grazer and the sleeper die, and the restless finder loses at least two. Read a brain only against the tools on the same world. Drop twelve from the scale or call it what it is: the count at which the patient habit fails. |
| B8 | **Loose ends on the sheet.** Section 5 item 3 still quotes the withdrawn counts (finder 21, random about 5) on the page that is handed out. Section 1 still says "never trained on a world" while section 8 allows a start set by any means. The limits within which the reviewer may write changed worlds are still not written (review four B8), and all six kinds of change are open to the agent, so a start can be fitted to them. "The places CONTRACT.md names" are not named there (A5). Section 3 says the finder's hard-season gap to the all-knowing animal "is room for a brain"; a brain inside the contract knows less than the finder, not more. | ML-TASK.md 5.3, 1, 8.2, 8.7, 3 | Mend each. |
| B9 | **The count of ways can still be raised by changing limbs.** The count keeps the part as a column (jaw, forelimb, hindlimb, tail, trunk). An animal that cracks nuts with a stone held now in the jaw, now in a forelimb, now in the tail scores a new way for the strike and for the grip each time, each easily worth 1% of its energy. Also the weight bands are fixed in grams while sizes are dealt: a hopper (15 g, dealt 8 to 25 g) and a cap fall on both sides of the 20 g line, so one habit counts as two ways in some worlds. | measures.rs:281-285 (part kept), 106-114 (bands in grams) | Print the count twice: as now, and with the part left out. Read it only against the finder on the same world. |

### C. Can wait, but should be said

| # | Finding | Smallest fix |
|---|---|---|
| C1 | **In the exam world the hard season asks for nothing at all, with or without the fat limit.** Section 5. | Say it on the sheet in those words. Work the hard-season day on paper before stage D. |
| C2 | **The fat-limit trial tested one side of a cliff with a number nobody derived.** Section 5. | Section 5. |
| C3 | When more than 24 things are in reach, the cut is now by token. The token is fixed for life, so the same things lose every tie for the same animal: a lasting blind spot per animal in crowded places, not fresh chance each time. | Say so in the contract's known limits. |
| C4 | The decrees review four listed (which of two like limbs acts; a mouth drops what it holds to eat; plants read the date; a rest cannot be broken off) are all still there, now listed on the page. The last one also limits watching (A1e). | Before stage D and before any hunter, as the page says. |
| C5 | `WORLD-AND-MEASURES.md` is out of date: "nothing built", four scripted animals, the old counts of ways, law 6 stated as true. It says it wins over `ML-TASK.md`. | Bring it up to date or remove the sentence. |
| C6 | The patient finder's patience (120 minutes of looking a day) is a number set by hand, and the scale's top rung at eight stands on it. On my worlds 120 and 130 give the same result, so it is not touchy there. | None now. |

## 2. Review four's findings, one by one

Checked in the code, not on the page. "Answered" means the code does it.

| # | Was | Now | Where |
|---|---|---|---|
| A1 | The clock is handed over | **Answered.** The minute reads 0. A brain can still count (A5 item 4), which is fair. | boundary.rs:896 |
| A2 | The row leaves out amounts the rules read | **Partly.** Width, weight once lifted, edge and end area once touched are in, with two spare places. Shell thickness, attachment and guard are still out, and they are more than two (my A2). | boundary.rs:772-791 |
| A3 | Nothing shows what another animal does | **Partly.** The places exist and are filled when the setting is on. Their shape cannot carry copying (my A1). | boundary.rs:817-837 |
| A4 | Reserve leaves out lean tissue | **Answered.** | boundary.rs:930-943 |
| A5 | List order carries identity | **Answered.** Ties go by token. I repeated the lead's isolation on new worlds: version 1, and version 2 with only the order switched back, give the same figures to the last digit; version 2 gives eight finders 17,000 kJ more at day 160. | mind.rs:698-716; my runs c1, c2off, c2 |
| A6 | No way in or out for inborn numbers | **Answered.** A brain is handed a list at its making and can give it back. The world itself never reads it back yet; only a check does. | boundary.rs:268-283, 536-543 |
| A7 | Page and code differ in eight places | **Mostly.** All eight are mended on the page. Four smaller differences remain (my A5). | |
| A8 | The door to the whole world is on every brain | **Partly.** Refused once, before the run, by the brain's own name (my A4). | judge.rs:842-848 |
| B1 | Length is a label | **Partly.** Sizes are dealt. Shape, height and hardness are still exact labels (my B2), and dealing sizes changed the food supply (my B1). | world.rs:341-349 |
| B2 | The sheet allows what it forbids | **Partly.** Decided on the page (cap of 64, every figure twice). Not enforced, not defined (my B5). Section 1 unchanged. | |
| B3 | Year one decided before a newborn can learn | **On the page only, and the fact has changed.** Under the mended list order plain food carries a grazer to day 110 with more fat than it began with (my B3). | |
| B4 | Measure 2 cannot be passed honestly, can be passed dishonestly | **Partly.** The newborn-copy control is built and works (I ran it). The early hard season is dropped. "Frozen" is still the author's. Quantity, margin, number of worlds and what is expected per change are unwritten (my B4). Review four's point that a frozen brain loses nothing when stands move, and that the root is a gain, is not taken up. | world.rs:1937-1949; boundary.rs:548-559 |
| B5 | The count of ways is inflated | **Answered as asked.** Strict rule only; what the jaw held is left out of a meal; like limbs count once; 1% of the animal's energy; two animals; a grip pays only through use. One road to inflate it remains (my B9). | measures.rs:13-21, 196-206, 270-272, 464-477, 555-556 |
| B6 | Exam worlds are announced | **Answered** by procedure: named after hand-in. The flag is unchanged and harmless given that. | ML-TASK.md 8.2 |
| B7 | The fingerprint leaves out the brain | **Answered.** Every brain's saved state and the plant timers are in it. | world.rs:2928-2951 |
| B8 | Loose ends | **Partly** (my B8). Six and eight, and the dead leaving bodies, are settled. | |
| C1 | Law 6 false; one way of living | **Not answered.** Tried, not adopted. Section 5. | |
| C2 | Decrees | **Not answered,** listed on the page. | CONTRACT.md 237-239 |
| C3 | Inner day length is a date | **Answered** (said on the page). | CONTRACT.md 230-232 |
| C4 | The finder is not inside the contract | **Answered** (reworded). | CONTRACT.md 191-195 |
| C5 | Seed could be worked back from tokens | **Answered** as far as it can be (said; code reading). | |
| C6 | "Time is scarce" | **Answered.** | HAND-DAY.md 22 |

## 3. The contract page against the code, and what still leaks

I went through sections 1 and 2 of the page against the code that fills each place. Apart from
A5, they agree: the readings (8), the inner senses (12), the row (16), the order of the list, the
order of the offered acts, the choice, what is told back.

The things I was asked to look at hard:

- **The part's place in the body (its index).** The same in every world, but it is the animal's own
  body, so it is not a leak. It will stop meaning the same once bodies are inherited with changes;
  the contract should say a brain may not count on seven parts.
- **The act numbers.** The same in every world; they are the body's own vocabulary. Not a leak.
  The fault is that the list is closed (A2).
- **"Still for".** Capped at an hour. A plant or a stone reads 1, a hopper reads low, a thing just
  fallen reads its age. Honest amounts.
- **Height.** A leak of kind: three fixed values in every world (B2).
- **The spare places.** Read 0 or -1 always. Nothing leaks.
- **What is told back.** Energy taken in is exact; with weight known it gives the food's energy per
  gram, which is exact per material. It arrives after the meal, so it is knowledge earned.
- **The draws.** They depend on the seed, the animal and the minute. A brain cannot read the
  minute out of them without writing code to undo the mixing; review four's C5 stands.
- **Hardness.** Exact per material in every world, and unique for stone, nut case and the
  poisonous cap (B2). It is an amount the rules read, so a brain should have it; but as built it
  is a name tag once touched.
- **Width against length.** Exact per kind in every world, without touching (B2).
- **Identity through order.** Gone from the list of things. The offered acts follow that list.
- **The seed, which world it is.** Not given.
- **The calendar.** The minute is not given. The inner day length is the date (said on the page),
  and the calendar is the same in every exam world, so it is a key that means the same
  everywhere. A start of a few numbers can hold "when the days are this short, lie still"; that
  is fair for an animal, but it is inborn, not learned, and the "twice" rule must show it.

## 4. Is version 2 fit to freeze for good? Stage by stage

| Stage | As a world setting filling places that exist? | What would force version 3 |
|---|---|---|
| Copying by watching | **No, not as built.** | The block's shape (A1). It has no spare places. |
| Young and parents | Mostly. A newborn can be made with a list; lengths are given against the animal's own trunk and readings against a founder of its own size, so a different body reads sensibly. Who is kin can go in a spare row place. | Bearing, feeding or carrying young are new acts, and the list of acts is closed at ten (A2). |
| Inheritance of body and inborn numbers | Yes for the numbers. For bodies, yes if the contract says the number of parts may differ. | Nothing else. |
| Made things that last and are used again | Yes, if a made thing differs in amounts the row has (edge, end area, length, width, weight, hardness). | A thing whose worth lies in its shell or its fastening (A2: no place for these). The decree that the world picks which of two like limbs acts must go first; mending it only lengthens the list of offered acts, which is fine if the contract says the list may grow. |
| Amounts decide what opens what | Half. The strike is already worked from amounts. | The amount that decides opening (shell thickness) is not in the row, and nothing tells a brain how near a blow came. Both need places that do not exist (A2). |
| A hunting animal | No. | "It is aiming at me" cannot be told (A1c). Harm done by another animal arrives only as a change in the damage reading, with no place for who did it. A rest cannot be broken off; when that is mended a brain must be told its act was cut short, and what is told back has no place for it. |
| Drought worlds | Yes. | Nothing. |
| Om's richer perception | The page says no (A3). It can be yes with one sentence and one reserved place. | |

**Is the watching block the right shape for copying to be learnable at all?** No. The two events
an animal most needs to see, another animal eating a thing and another animal breaking a thing
open, are exactly the two in which the thing has left the world by the time anyone can look, so
the block says "unknown" for it. What remains visible is "it struck something while holding a
hard thing". That may be enough for an animal to try holding hard things more often. It is not
enough to learn what to strike or what to eat. And nobody knows, because nothing has tried.

So: version 2 is close to a contract for the stage C exam. It is not a contract for good. With
A1 to A5 done it has a fair chance of lasting through stage F; a hunter will still test it.

## 5. The fat limit (LOG E18, E22)

**What the lead did.** Tried a limit of 0.2 of lean weight (40,944 kJ). Wrote before the run:
adopt it only if at least 5 of 6 patient finders live two years in six of eight worlds. They did
not; it was not adopted; the sheet says a fat animal can sleep through the hard season.

**Was the rule kept?** Yes, to the letter.

**Was the decision sound?** Not as a test, for three reasons.

1. **The rule was written beside a prediction that it would fail.** The same entry predicts "six
   patient finders, 1 to 4 alive at day 160 and 0 to 2 at day 320" and then sets the bar at 5 of
   6. A rule whose own author expects it to be missed decides nothing; it records a decision
   already taken.
2. **The number 0.2 has no derivation.** It is review four's "about 30 of the 50 days", which
   that review called arithmetic, not a result. The lead then wrote "I am not allowed a second
   value: 0.2 came from paper". It did not come from the hand-worked day. Holding to it was
   discipline about an arbitrary number.
3. **It sits just on the wrong side of a cliff.** I wrote a prediction first: at 0.25 (51,180 kJ)
   the fat plus the lean above the death line last about 50 days at the finder's rate, so four to
   six of six finders live, with almost no fat left at day 160. Then I ran it. Six patient
   finders: **6 of 6 alive at days 160 and 320 in all four worlds**, with 2,009 to 4,101 kJ of fat
   at day 160. Eight: 8 of 8 at day 160 in all four worlds; 7, 8, 6, 8 at day 320. By the lead's
   own rule a limit of 0.25 passes on these four worlds. At 0.2 (E18) they died on days 151 to
   160, the last days of the season. One step of 0.05 turns "nobody lives" into "everybody
   lives".

I am not saying adopt 0.25. That would be the tuning the lead rightly refuses. I am saying E22
does not show what the log says it shows.

**What the runs do show, and the log does not say.** Take the finder's hard-season day from my
run of six: 1,293 minutes resting, 11 handling, 136 moving; 280 kJ taken in; fat falling 1,263 kJ
a day. Moving costs three times resting and handling twice, so the day costs as much as 1,723
minutes of rest; that makes rest 0.895 kJ a minute, a day of lying still 1,289 kJ, and the
looking about 254 kJ. **The finder spends about 254 kJ to find 280.** Its hard-season search is a
wash. An animal that did nothing from day 110 to day 160 would wake with the same reserve. Under
the limit the day is the same to the minute (1,293 resting, 135 moving, 261 kJ). (This sum is
rough: it leaves out the small extra that tiredness and cold add, and takes all 280 kJ as usable.
Both make the search look better than it is.) So:

- In the exam world the hard season is a fifty-day fast. Nothing an animal does in it is
  examined, limit or no limit. The limit only decides whether the fast is survivable.
- The log's reading, "the food is there, but an animal that only knows what it has perceived
  finds half of it; that gap is real room for a brain", is not supported. The all-knowing animal
  takes more because it is told where everything is. A brain inside the contract knows less than
  the finder. The room, if there is any, is in storing food beside the place it winters (a nut
  keeps 120 days), which no tool does.
- The grazers do not die of ignorance of rich food alone. They die because they go on walking
  through a season where walking earns nothing (my B3).

**Is the exam still informative at six and eight?** At six, "alive" tells one thing: did the
animal put on roughly 55,000 kJ by day 110 and then stop moving. The finder has three times that
by day 110. At eight it tells the same thing with less slack, and the slack is set mostly by the
world's fruit draw (B1). Item 2 at six can move only fat (B4). So the "lives" item is a weak
entry ticket, which is what `WORLD-AND-MEASURES.md` always said it should be; the sheet should
stop presenting the scale's rungs as a ranking.

**A principled change, from paper.** Law 6 is one sentence about two numbers: what a full body
holds, and what the hard-season ground gives to an animal that works it. Neither was worked on
paper for the hard season. The sum is short. Lying still costs about 1,290 kJ a day, 64,500 for
the season. A full body under a limit L holds L plus 9,778 kJ of lean above the death line. The
law needs L + 9,778 below 64,500 by a stated margin, and it needs an animal of the finder's class
to be able to earn the difference **net of the walk**. Today the finder's net is about 26 kJ a
day, so no limit below the cliff can be lived, and any limit above it changes nothing. The
change that makes the law true is therefore on the supply side: hard-season food dense enough
that a looking minute earns more than it costs (today it earns about 2.1 kJ and costs about 1.8
more than resting), with the limit then set from the same sum. That is two numbers from one
equation, worked before any run. It belongs to stage D, as the lead says. What must not happen
is that the exam sheet calls the present hard season a test of anything.

## 6. The scale (LOG E22)

Sound in its arithmetic: every figure I re-ran on new worlds agrees with the log. Six patient
finders 6 of 6 with 104,656 kJ (log: about 100,000). Eight: 8 of 8, 64,098 (log: 55,000, one
world collapsing; mine has one world at 9,343). Restless at eight: 4.5 alive at day 160, 4.0 at
320 (log: loses half). Grazers: none alive at day 160. Ways: finder 12.75 to 13.25, grazer 2.

Not sound enough to read a brain against, for four reasons:

1. **It is one number per rung where the world decides.** B7. Restless at eight is 8, 7, 1, 0.
   "Loses half" describes no world.
2. **The spread between worlds is the fruit draw.** B1.
3. **The floor is too low.** B3. The rung that matters, plain food plus lying still in the hard
   season, is missing.
4. **Every rung reads the world's truth and the clock.** The pages now say so. It means no rung
   is a mark a brain can be expected to reach by learning; the distance from a brain to the
   patient finder is partly knowledge the contract forbids. The scale tells you where a brain
   stands. It cannot tell you whether a brain failed.

Twelve patient finders, which the log lists as not run: all alive at day 110 with 16,460 to
68,353 kJ, then 12, 5, 2 and 0 of 12 at day 160. The patient habit's limit lies between eight
and twelve, and at eight one world in four is already near it.

Steadiness, which is in the scale's favour: changing the finder's patience from 120 to 130
minutes moves fat at day 320 by under 1,300 kJ in any world; 120 and 121 give the same run.

## 7. The exam sheet: can it be passed without a brain that learns?

- **"Lives", at six: probably yes.** Plain food, water, and lying still when the days shorten.
  The first two can be a small table on the keys of B2 (narrower than the mouth, soft, low
  down); the third is one inborn number on the inner day length. By the arithmetic of section 5
  this lives in the richer worlds. Not run: no such tool exists (B3).
- **"Uses its body": yes,** by changing limbs (B9).
- **"Learns": the frozen copy can be made to stall** at the unfamiliar (B4). The newborn-copy
  control does not catch that; it answers a different question (is what was learned before the
  change worth anything after it). The world-made freeze in B4 would catch it.
- **A start fitted in the building worlds within 64 numbers: yes,** and the cap is not enforced
  and the control start is not defined (B5).
- **Fitting to the changed worlds: possible.** All six kinds are open, and the reviewer's room to
  write new ones is not written down (B8).
- **Is "every figure twice" checkable?** Not today (B5).
- **Would two honest agents build different things?** Yes, at: what counts as an inborn number;
  what the physics-only start is; what "frozen" switches off; what quantity item 2 compares;
  whether item 2 is required; where the pass line is.
- **Is item 2 valid as built?** The two switches do what they say. Freezing reaches every brain
  at the first minute of the day; the newborn copy is made with the same name and the same list,
  keeps the body and what the world keeps for it, is told nothing at its first decision, and a
  freeze on the same day reaches the fresh brain (world.rs:1937-1949). I ran the control on
  finders: it runs, and it moves a tool that does not learn only a little (B4). As a test it
  waits on B4's five unwritten things.

## 8. Method since review four

**Better than before.** The lead read misses as statements about the world; built version 2 with
a switch for each part, so the one part that mattered could be found; found it (the list order),
and I confirm it on new worlds. Predictions were written before runs and the misses are logged
as misses. The earlier scales were withdrawn in so many words.

**Bundling.** Version 2 was built as eight changes in one commit, and E22 runs the limit on a
program that also has sizes and ground dealt. The switches rescue the first. The second matters:
sizes dealt changed the food supply (B1), which nobody saw, and E22's "one world collapses" was
logged as a harsh world and passed to this review as an open question. E19 had the clue: with
sizes dealt the six finders' reserves ran from 70,000 to 106,000 across worlds, where with only
the ground dealt (E20) they ran from 100,300 to 103,200.

**A tool changed after a miss?** No. This time the tools were left alone.

**Claims the runs do not support.**
- "By the rule written before the run: not adopted" as a finding about the world (section 5).
- "That gap, 280 against 560, is real room for a brain" (section 5).
- "World 21 is harsh for several kinds of animal at once (the dealt sizes fall badly)" as chance.
  It is the fruit factor at the bottom of its range, by construction (B1).
- "An animal that starts with nothing cannot live its first year" on the sheet (B3).
- E21: "every finder figure since E14 was depressed by that". True at eight. At six the two
  versions differ by 4%.

**The pattern still there.** The lead kept the world and wrote the limit off, by a rule that was
never going to pass. It is not blaming the tool; it is the mirror of it: letting a tool that
reads the truth, and whose patience was set by hand, hold a veto over a law of the world.

## 9. What I ran

All with `judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks
dealt --contract 2 --sizes dealt --ground dealt --dead body --measures on --days 320 --seeds
31..34 --threads 4`, plus what the row says. The patient finder is `--mind finder --look-limit
120`. One run at a time; each took 60 to 80 seconds.

| File | Run | Alive at days 110 / 160 / 320, per world 31, 32, 33, 34 | Fat of the living at day 320, kJ, per world |
|---|---|---|---|
| f6 | 6 patient finders | 6 each throughout | 104,596; 108,562; 98,512; 106,954 |
| f8 | 8 patient finders | 8 each throughout | 61,128; 104,945; 9,343; 80,976 |
| f12 | 12 patient finders | 12 each / 2, 12, 0, 5 / 2, 8, 0, 5 | 123,856; 2,428; none; 109,414 |
| r8 | 8 restless finders (no look limit) | 8 each / 2, 8, 0, 8 / 1, 8, 0, 7 | 127,069; 21,971; none; 14,708 |
| g6 | 6 grazers | 6, 6, 4, 6 / 0 / 0 (fat at day 110: mean 30,232, from 13,472 to 58,586) | |
| t6 | 6 thrifty grazers | 23 of 24 / 0 / 0 (fat at day 110: mean 40,472, from 12,271 to 67,744) | |
| f8b | 8 patient, look limit 121 | the same as f8 in every figure | |
| f8c | 8 patient, look limit 130 | 8 each throughout | 61,146; 103,702; 10,610; 81,742 |
| f8reborn | 8 patient, `--reborn-at 170` | 8 each / 8 each / 8, 8, 7, 8 | 61,962; 105,372; 15,534; 82,148 |
| f6cap25 | 6 patient, `--fat-limit 0.25` | 6 each throughout | 1,925; 4,235; 2,146; 3,198 (day 160: 2,009 to 4,101) |
| f8cap25 | 8 patient, `--fat-limit 0.25` | 8 each / 8 each / 7, 8, 6, 8 | 1,641; 2,435; 1,553; 1,897 |
| c1, c2off, c2 | 8 patient, 160 days, no measures: `--contract 1`; `--contract 2 --contract-off order`; `--contract 2` | 8 each in all three | fat at day 160, mean: 38,917; 38,917; 56,161 |
| dealt31, dealt21 | `dealt --seeds 31..34` and `21..24` | fruit factors 1.076, 1.381, 0.784, 1.165 and 0.706, 1.346, 0.932, 0.993 | |
| kit | `kit-check` | 93 pass, none fail | |

Predictions I wrote before running, and how they came out. Grazers at six all dead by day 160:
right, but I did not expect them fat at day 110. Restless at eight loses about half: right on
average, wrong as a description (all or nothing). A look limit of 121 against 120 would move
some world's fat by a fifth: wrong, the two runs are the same; the tool is steadier than I
thought. The fat limit at 0.25: four to six of six alive with under 6,000 kJ at day 160: right
(six of six).

Not run, and said as arithmetic only: the "sleeper" of B3; anything about hard-season supply.

## 10. Verdict

**Freeze the contract now: no.** It is near. A2, A3, A4 and A5 are an hour or two between them
and none needs a decision that is not already made. A1 needs the lead's own decision: either
give the watching block the places it lacks and prove it with one scripted copier, or freeze
everything else and mark that block as the one part still open. Either is acceptable. Freezing
it as it stands, unseen by any animal, is not.

**Hand out the exam sheet now: no.** Two expensive agents would be measured on a scale whose
spread between worlds is an accident of the fruit draw (B1), against a floor that is too low
(B3), with a learning test that has no quantity and no margin (B4), under a cap on inborn numbers
that nothing counts (B5), and with no line that says "passed" (B6). B1 needs a rebuild and a
rerun of the scale; B3 one new scripted animal; B4 to B8 are writing. After that, and one more
short look by someone outside, it can go.
