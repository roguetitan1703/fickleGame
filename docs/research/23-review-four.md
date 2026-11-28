# Fourth outside review: the contract, the measures and the exam sheet (28 Nov 2026)

Reviewed: branch `pen-a2`, commit 1e7143c. I read `WORLD-AND-MEASURES.md`, `CONTRACT.md`, `ML-TASK.md`,
`HAND-DAY.md`, `LOG.md` E9 to E17, `research/22`, and the code named in the brief. I ran the built
program of this commit; nothing was rebuilt, no source or existing document was changed, and no
world from 101 to 130 was run. My outputs are in `pen/out/review4/`.

Where I give a place in the code it is written (file:line). Where I say "I ran", the command and
the figures are in section 2.

## 1. Ranked findings

### A. Must be fixed before the contract is frozen

| # | Finding | Smallest fix |
|---|---|---|
| A1 | **The brain is handed the world's clock.** Every decision carries the minute of the world (boundary.rs:68, filled at 653). Minute of the day and day of the year follow by division. The page says "No calendar". | Take it out. The time an act took is already given back (boundary.rs:109). |
| A2 | **A thing's row leaves out most of the amounts the world's own rules decide by.** The rules read width (can it be swallowed, meet.rs:334), weight (can it be gripped or pushed, meet.rs:274, 308), and the edge and end area of a held thing (what it opens, meet.rs:216-226). The row gives length, height, and hardness once touched. The other two columns that tell things apart are colour and smell, which are kinds. So a brain can only learn by kind, which the design forbids, and stage D ("amounts decide what opens what", made things) cannot be done without a second version. | Add now: width; weight once lifted; edge once touched. Or, at the least, fix the row at a set width with spare places that read "unknown", so that filling a place later does not change the shape. Give the readings and the inner senses spare places too. |
| A3 | **Nothing lets an animal perceive what another animal does or holds.** Another animal's row is the same ten amounts as a stone's (boundary.rs:557-574). A held thing leaves the sensing grid altogether (world.rs:1047-1050), so nobody can see what another carries. The code says so itself: "Room is left here for a second method (watching others)... specified when that rung comes" (boundary.rs:224-225). Copying is measure 5 of the design, so a second version is already certain. | Decide the shape now and keep it switched off by a world setting: for each perceived animal, the act it is doing, the part, the token of what it acts on, and the row of what that part holds. |
| A4 | **The reserve reading leaves out what the animal dies of.** Death by hunger comes when lean tissue falls below 0.6 of full (body.rs:455). The reading is fat plus gut only (boundary.rs:672). Once fat is gone the body burns about 8,400 kJ of lean before it dies: about a week in which the reading sits at nothing and tells the brain nothing. That is law 4 (a reading hides nothing) broken at the bottom end. | Reserve = fat + gut + lean above the death line; or a seventh reading for lean. |
| A5 | **The order of the list still carries identity** (the earlier review's L2; not mended). Things are sorted by distance and then by the thing's number in the world (mind.rs:698, 704). Within reach there are only three possible distances, so ties are the rule. Numbers are given in order of making (world.rs:1030), so among things at one distance the older comes first: the tree before its fruit, the stone before the nut. Animals are numbered above every thing, so they always come after things at the same distance, and a lower-numbered animal before a higher. | Break ties by the token. Do it before the freeze because it changes which things are kept when the list is full, and so every later figure. |
| A6 | **The inborn numbers have no way in or out.** The page (section 4) says they are "a plain list that inheritance can later vary". The list of things a brain must be able to do (boundary.rs:189-226) has no way to hand a brain its list or read it back, and a brain is made by name alone (boundary.rs:307). Every brain built now would have to be changed at stage F. | Two things added to that list now: give the inborn numbers; be made from a given list. |
| A7 | **The page and the code differ in eight places.** The page itself says any difference is a fault to mend before the freeze. (1) The clock, A1. (2) The code offers a tenth act, "retreat from", for every thing and animal perceived (mind.rs:934-936); the page lists nine. (3) "Go to a remembered place" is not one of the offered acts: the brain invents an offset of its own (boundary.rs:84-87), so "the brain gives one of the offered acts" is not true. (4) Given back but not on the page: how many minutes the act took, and the row of anything newly held (boundary.rs:109, 121). (5) A part also carries its place in the body and a number for its sort (boundary.rs:46-47); that number means the same in every world. (6) The brain must also give a reason for each choice (boundary.rs:92-104) and count its own cost (boundary.rs:179-187). (7) "Minutes since it last moved" stops at 60. (8) Tiredness stops at 1 (world.rs:2621), against "none clipped at the top". | Rewrite the page from the code, field by field, with units, after A1 to A6. |
| A8 | **The door to the whole world is on the list every brain uses.** Any brain that answers "yes" to one question is lent the whole world, or the truth about what it senses (boundary.rs:203-216). Only a comment says candidates do not. | Move those two doors off the list candidates use, or have the judge refuse any mind that opens them unless it is one of the named tools. |

### B. Must be fixed before the exam sheet is handed over

| # | Finding | Smallest fix |
|---|---|---|
| B1 | **Length is an exact code for the kind of thing, the same in every world.** Every nut, kernel, stone, stick, tuber is an identical copy of one pattern (world.rs:937-1005; copied at 1178). A nut is always 0.04 m, a kernel 0.03, a tuber 0.08. With hardness and stillness added, every kind is unique. Dealing colour and smell afresh (E15) protects nothing while the first column is a label. A brain whose "starting beliefs over amounts" (sheet 4.0, item 7) are learned in the building worlds will carry a table of kinds, legally, and it will work in every exam world and in the `looks` changed world. | Draw each thing's size and weight around its kind's (say a quarter either way), and scale kinds per world as a setting. Run the finder again for the scale. |
| B2 | **The sheet allows what it forbids.** Section 1: "never trained on a world". Section 4.4: inborn numbers may be "learned in the building worlds and then frozen". The building worlds are the exam world with other seeds: same foods, same sizes, same keys, ponds in the same two corners in every world (world.rs:1556-1559), founders always within 48 m of the lower-right pond (world.rs:1750-1758), a nut tree by each pond (world.rs:1646-1678). | Choose one. If learning the start in the building worlds stays allowed: cap how many inborn numbers there may be, and require every figure twice, once with the learned start and once with a blank start set from the body's physics alone. |
| B3 | **Year one is decided before a newborn can learn.** I ran the grazer at the exam's count of six: reserve falls from 22,519 to 2,812 kJ by day 40, and 7 of 24 are dead by day 75. The grazer is told what is food. A brain from nothing knows less. It has roughly 25 to 40 days, at about 400 decisions a day, to find a guarded food, while the random animal dies of its own strikes by day 4. Nuts do not exist before day 75. So "alive at day 160" tests the inborn start, not learning. Section 3 below works this through for the nut. | Say so on the sheet. Put the claim of learning on the curves within a life and on measure 2, not on year-one survival. |
| B4 | **Measure 2 cannot be passed honestly in two of the six changed worlds, and can be passed dishonestly in all.** (a) What "learning off" means is written by the brain's author (boundary.rs:223). (b) "The two do not differ in the unchanged world" is wrong for a real learner, which is still improving in its second year, and "clearly less" has no number. (c) When stands move, a frozen brain that still remembers places loses nothing; when the hard season comes early, no learner can help itself in the same year; the root is a gain, not a loss. | Read measure 2 as one figure: (learning minus frozen) in the changed world, minus the same in the unchanged world, on paired seeds fixed beforehand, with a margin. Say per change what is expected. Add a control that needs nothing from the brain: on the change day, swap the brain for a fresh newborn copy in the same body. |
| B5 | **The count of ways is inflated and easy to raise.** In my run the finder's 21 ways are about eight routes to food. Three of the 21 are "eats a middling soft thing", split by what the jaw happened to hold and then dropped. A way counts after 5 paid acts in two years; real ways are paid 13,000 times; ways paid 9 and 11 times count the same. A way "the finder lacks" is made by using another limb, or holding something that plays no part. The program's headline and the diary still follow the faulty first rule (measures.rs:596-617), while the sheet quotes the stricter figures. | Headline by the stricter rule. Leave "what the part holds" out of a take-in. Count left and right limbs as one. A way holds only if it brings at least 1% of an animal's energy in at least half the living animals. A grip pays only when the held thing is then used on another thing in an act that pays. |
| B6 | **The exam's worlds are announced.** Seeds 61 to 100 are named on the sheet and nothing stops them being run; 101 to 130 are "sealed" by a flag anyone can pass (judge.rs:129-132, 786). The agent holds the world-maker. | Name the exam's seeds after hand-in, as with the changed worlds. |
| B7 | **The fingerprint of a run leaves out the brain** (the earlier review's L3; not mended). Only the old network is included (world.rs:2814-2816). "The same world and seed give the same life" cannot be checked for a learner, and the check "a freeze leaves the fingerprint unchanged" is empty: no scripted animal learns. | Include each brain's saved state in world A's fingerprint. |
| B8 | **Loose ends on the sheet.** Section 2 lists inputs that are not the contract's ("own motion", "what each part holds" as inner senses). "Six or eight animals": which. With or without the dead leaving bodies (`--dead body` is not in the contract's command). "Clears the grazer by a clear margin on every measure": the grazer is at 0 alive and 2 ways, so anything alive clears it; there is no bar. The agent must add its brain's name in three places in the contract's own file (boundary.rs:307-365) though it "may not change the world": say which lines. The limits within which the reviewer may write changed worlds are not written down. | Mend each; write the limits as a list of settings with ranges. |

### C. Can wait, but should be said

| # | Finding | Smallest fix |
|---|---|---|
| C1 | **One way of living, and law 6 is not true as built.** Law 6: the hard season outlasts the body's reserve, so lying still cannot carry an animal through. But the body may hold 163,775 kJ of fat (body.rs:96, 265), which is 133 days of rest against a 50-day hard season. Fattening and then lying still is the only strategy that lives. Section 5 below. | Make law 6 true for a fat body: lower the most fat a body can hold until a full reserve covers about 30 of the 50 days. Not tested by me. |
| C2 | Things the world still decides by decree: which of two like limbs acts (mind.rs:903-916; an animal holding a stone in one forelimb and a stick in the other can only strike with the first); a mouth drops what it holds to eat (meet.rs:152-157); plants read the date, not warmth or light (world.rs:1874-1878, 1913, 2105, 2269); a rest or a walk runs up to ten minutes and cannot be broken off (boundary.rs:516-523). | The first before stage D, the last before any hunter. |
| C3 | The "inner day length" is a date. Light lasts 12 hours every day of the year (world.rs:337-340) while the day-length sense runs from 8 to 16 hours in straight lines over the year (world.rs:154-164). It is on the page, so it is not a leak; but "no calendar" is true only in name. | Say so on the page. |
| C4 | The finder is not "inside the contract". For a thing it perceives it reads the truth: what is inside, weight, harm (finder.rs:6-14). It is a fair scale if described so. | Reword. |
| C5 | A brain written to cheat could work back from a token or a seeded draw to the world's seed and the thing's number, because the mixing function is in the same program (boundary.rs:149-163, 525-527). Reading the code catches it. | None beyond the code reading. |
| C6 | `HAND-DAY.md` section 0 still says "time is what is scarce". In the built world time is plentiful; the energy cost of moving is what is scarce. | Correct the page. |

## 2. What I ran

All with `judge --world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt
--seeds 21..24 --threads 4`, on worlds the lead has not used. `kit-check`: 75 pass, none fail.

| Run | Alive | Reserve of the living, kJ |
|---|---|---|
| 6 finders, `--look-limit 120`, 320 days, `--measures on` | 6 of 6 throughout | day 40: 56,334; 75: 74,287; 110: 135,577; 160: 78,120; 270: 157,604; 320: 97,178 |
| 8 finders, `--look-limit 120`, 320 days | 8 until day 270; 7.75 at 320 | day 40: 36,191; 75: 42,637; 110: 83,952; 160: 26,371; 200: 27,631; 235: 26,670; 270: 68,531; 320: 12,231 |
| 6 grazers, 160 days | 6 / 4.25 / 4.25 / 0 at days 40 / 75 / 110 / 160 | day 40: 2,812; 75: 5,593; 110: 20,981 |
| 8 grazers, 160 days | 6.25 / 4.5 / 4.5 / 0 | day 40: 2,089 |
| 6 thrifty grazers, 160 days | 6 / 5.75 / 5.75 / 0 | day 40: 5,673; 75: 3,670; 110: 8,924 |
| 8 thrifty grazers, 160 days | 7.75 / 4.75 / 4.75 / 0 | day 40: 2,485 |

The finder at six: 21.25 ways by both rules; resting 1,238 minutes a day in spring and summer, 1,281 in
autumn, 1,286 in the hard season. A two-year run of six in four worlds took 61 seconds.

What these settle in the lead's favour: the figures of E15 to E17 hold on new worlds; the exam
sheet's line "a patient finder holds 8 falling", which the lead had not run with every setting on,
is true; and both grazers die at six and at eight, which the log had only shown at twelve.

## 3. The eight questions

### Q1. Does the code give exactly what the page says?

No. More than the page: the clock (A1), a tenth act, minutes and the newly held thing in what
comes back, the part's place and sort (A7). Less than the page: go-to is not an offered act. Not
in the code at all: the inborn list (A6).

Leaks, each checked:
- **A thing's kind:** not by any name, but exactly by length (B1), and partly by the order of the
  list (A5). Water is always the last row and is the only row that cannot be struck, pushed,
  gripped or retreated from (mind.rs:930-948), so it is marked as a kind by what the body offers.
- **The world seed:** not given. Recoverable only by a brain written to do it (C5).
- **The calendar:** given outright (A1), and again through the day-length sense (C3).
- **Another animal's state:** nothing beyond the ten amounts. No leak; the fault is the opposite (A3).
- **Order:** still leaks (A5).
- **The token:** differs for each animal and each world for the same thing, and stays the same for
  one animal through its life (boundary.rs:525-527). Sound for an honest brain.
- **Geography**, which the page does not mention: the brain is told its place from where it was
  born, and in every world water lies in the same two corners and the founders start near the
  same one (B2). "Water is to the south-east" is true in all worlds.

### Q2. Is it fit to freeze? What would force a second version?

Not yet. By stage:
- **Copying** forces one for certain (A3). Must be settled before the freeze.
- **Making things, and amounts deciding what opens what** force one (A2). Must be settled before
  the freeze, at least by spare places.
- **Young and inheritance** force a change to every brain (A6). Must be settled before the freeze.
  A parent cannot be told from any other animal; that can be a setting later if A3's places exist.
- **A hunter:** it looks exactly like one's own kind except for length (same flesh colour and
  smell, boundary.rs:560). Nothing says who did the damage. A resting animal cannot be woken for
  up to ten minutes. The first two can be settings later if spare places exist; the third is the
  world's timing and no brain built now depends on it, since the minutes are given back.
- **Drought worlds:** nothing missing. Water is a row; wet and temperature are senses.

### Q3. Can a learner live at all? The nut, worked through

What must happen: grip a hard thing with a part; strike the nut with that same part; eat the
kernel. Bare, the strike only hurts the striker (meet.rs:413-419). Nothing perceivable says a nut
has anything inside. Width and weight, which decide whether it can be swallowed or lifted, are
not perceived (A2).

What comes back, and is it enough to credit the act? For eating: yes, the energy taken in arrives
at the next decision. For the strike: one yes-or-no, "the thing changed", and then three new
things at its feet. No "nearly": how deep the blow went is not returned, and a failed act returns
no reason. A brain that carries credit back two or three steps can join strike to meal. The grip,
made minutes earlier, can be credited only because the option "strike with this part" carries the
row of what the part holds. So crediting is possible. It is not the bottleneck.

How often the chance arises: nuts fall only from day 75. By then a learner has rightly learned
that striking hard things bare hurts. The saving act exists only at moments when it stands within
reach of a nut while already holding a hard thing in the striking part. A brain with no habit of
carrying things meets that moment never; one with an inborn pull to try held things on things
meets it within days. Copying, which is how real animals get this, does not exist yet (A3).

And the animal must be alive on day 75. My grazer run shows what "knowing only plain food" is
worth at six animals: 2,812 kJ left on day 40. At eight, all of the finder's yearly surplus comes
in autumn: 41,300 kJ in 35 days against 20,100 in the 75 days before.

So: **impossible from a truly blank start in year one, and easy for a brain whose start was fitted
in the building worlds.** The sheet permits the second and asks for the first (B2, B3). It does
not say which is being examined.

### Q4. The measures

- **The stricter count: sound in direction, not a rescue.** The first rule was wrong on its face
  (a fruit held in the tail credited eight grips). The measure would not have been thrown out
  under either rule, since the random animal was below the finder in both. But it was chosen
  after seeing the numbers, it leaves the random animal (4.75 in four days) above the grazer (2
  in 110 days), and it still pays a grip that did nothing (grip a fruit in the jaw, then eat it:
  measures.rs:276-285, 437-447).
- **Can it be gamed? Yes, both ways** (B5). Many ways without living well: live by one route and
  flail a little; five paid acts in two years is the whole bar. Few ways while living well: an
  animal that lives fat on three rich routes scores about six.
- **Does 21 say more than "the author's list"? No.** Both tools run one rule written by one hand,
  and all but a few ways hold from day 1 to day 4.
- **Learning on against frozen:** the switch does what it says (the kit check passes), but the
  test is not yet valid (B4). It would show learning falsely if "frozen" also stops something the
  animal needs every day; the unchanged-world control catches that only if it has enough worlds
  and a stated margin. It would miss real learning in the `move` and `early` worlds.

### Q5. The world

Is one strategy a fault that will make every brain look alike? **At six animals, yes.** Six finders
reach 135,577 kJ by day 110 and 157,604 by day 270, against a limit of 163,775. Food is not scarce
at six for an animal that knows the foods; any brain that lives will fatten and lie still 21 hours.
Differences will show only at eight, where the year's surplus is thin and reserve falls in the
second year (12,231 kJ at day 320).

The cause is not that food is too plentiful. It is that a body may store 133 days of rest (C1), so
the hard season asks nothing of a fat animal but patience. The smallest change inside the stated
laws is to make law 6 true: lower the most fat a body can hold (one number, body.rs:96) until a
full reserve covers about 30 of the 50 days. At 0.2 of lean weight the limit is 40,900 kJ, about
33 days. An animal must then earn about 400 kJ a day through the hard season, from what the ground
still gives (guarded food 4,700 kJ a day by `HAND-DAY.md`, and stored nuts). That makes the hard
season a time of work and of choices: where to winter, what to keep, whom to crowd. I could not
rebuild, so this is arithmetic, not a result. It needs its own prediction and run.

I disagree with the lead on one point: waiting for "others to watch, young, things to make" leaves
stage C's brains examined in a world where the right answer is to sleep.

Decrees still in the world: C2.

### Q6. The exam sheet

Not fit to hand over today.
- **Ambiguous:** B8.
- **Satisfied by cheating or by accident:** a table of kinds keyed on length (B1); a start fitted
  in the building worlds (B2); tuning on seeds 61 to 100 (B6); a "frozen" copy made worse on
  purpose (B4); ways multiplied by limb and by what is held (B5); a brain that opens the door to
  the world (A8); copying the finder's rule into "starting beliefs", which the lead's reading of
  the code must catch with no test to help.
- **Writing the sealed changed worlds after hand-in is sound** against leaking. It is weak in three
  ways. The reviewer can only turn settings, and sizes, materials, keys and ponds are not settings,
  so the room for a new world is small and can be guessed from the six the agent has. A world
  written after the brain is seen can be chosen, without meaning to, to suit it; the reviewer must
  not see the brain or its figures first. And each new world must first pass the world's own test
  (the finder lives, the grazer dies) or a failure in it says nothing.

### Q7. Method: predictions against results

Of the predictions about whether animals live, about half were wrong: E10 (grazer), E11 (thrifty
grazer), E12 (knower), E14 (six steady), E15 (eight safe; tiredness), E17 (random's ways, finder's
ways, the knower's rest). The predictions that held were mostly about book-keeping ("unchanged to
the byte", the ledger closes) or about a tool that reads the truth (E16), which could hardly fail.

**The pattern the lead has not named: every miss errs the same way.** Each time the lead expected
an animal to bank energy and it walked it away. The lead named this as a fault of scripts ("a
script does not rest when resting is right") three times, and then in E17 was surprised that the
animals that live rest 21 hours. It is one fact about the world, met six times: moving costs three
times resting and food is thin, so doing nothing is nearly always right. The paper's first
principle says the opposite (C6).

**Second:** after each miss the tool or the measure was changed, never the world: a thrifty grazer
(E10), reach and yielding (E12), the finder (E14), a limit of 120 minutes' looking set by hand
(E15), the stricter count (E17). Each is defensible. Together they mean the scale the exam is read
on is a tool adjusted five times after seeing results. The stop lines of E10 and E12 were reached
and work went on.

**Third:** since E14 every survival figure rests on four worlds. My runs on four others agree, so
the scale now rests on eight.

Claims the runs did not support until now: the patient finder at eight with every setting on, and
the grazers dying at six (both now run, both true). Still not supported: law 6 (C1); "inside the
contract" for the finder (C4); "no calendar" (A1).

### Q8. What the earlier review left open

| Item | Now |
|---|---|
| One living strategy | Still open, and harmful at six animals (Q5, C1) |
| Knower idle | Still so (the finder too: 1,238 to 1,286 minutes of rest). Rightly no longer a bar. Harmless as a measure; the cause is C1 |
| List order carries identity | Still open, harmful, and must be mended before the freeze (A5) |
| Fingerprint ignores the brain and plant timers | Still open. Harmless for scripted animals, harmful once a learner must be shown repeatable (B7) |
| Sealed worlds only behind a flag | Half answered. Changed worlds written after hand-in: sound. The exam's own seeds are still announced and open (B6) |
| The oracle in the knower (C1 of that review) | Answered: the finder replaces it, and the count of animals is now measured |
| Readings clipped, tiredness without cost (H1) | Answered, except the bottom of the reserve reading (A4) |
| Grazers tested only at twelve (H2) | Not in the log; answered by my runs at six and eight |
| No ledger of matter (M4) | Answered (E16) |
| One start day (M3) | Answered for the finder (E16c) |
| Colour and smell as labels (L1) | Answered for colour and smell; the same fault now sits in length (B1) |

## 4. Verdict

**Do not freeze now.**

The contract is close, and the world's figures are honest: every number I re-ran held. But the page
and the code disagree in eight places, one of which hands the brain the calendar the page denies
it; and three later stages that are already in the design (copying, making things, inheritance)
each need something the contract does not have. Freezing today guarantees a second version.

Freeze after A1 to A8. Six of them are small. A2 and A3 need the lead's own decision on shape; if
that decision is not ready, spare places that read "unknown" are enough to freeze on.

The exam sheet should not go out until B1 to B4 are mended. As it stands, a brain can pass it with
a table of kinds learned in the building worlds, and a brain that truly starts from nothing cannot
live its first year.
