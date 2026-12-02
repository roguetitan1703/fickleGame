# 43. Third outside audit of the lead, 1 Dec 2026

An isolated agent with the documents, the git history and the raw files, not the lead's
thinking. It ran no simulation and no program of the lead's or the builders'. It read
`RESEARCH-PLAN.md`, `ML-TASK.md`, `research/40`, `41` and `42`, and `LOG.md` from line 9531
(the answer to audit 2) to the end at line 11764, with the earlier entries those lean on. It
checked commit times of `LOG.md` against the times of the files in `lead-dice/out`, recounted
from the animals files and from Builder B's bite rows with its own Python, and read the
builders' recount scripts and output tables. Finished about 11:00 by the machine's clock.
Line numbers are `LOG.md`'s unless said. The log is audited as it stood at commit 729bdba
(10:40:39); anything the lead wrote after that is not covered.

## Faults, most serious first

1. **The log says the place-weight runs were stopped and never ran. They ran, all three,
   and nobody has read them.** 9546-9548 (commit 2857615, 06:56): "The place-weight runs
   (screen 15) were stopped at 06:53 before any had started; none will run."
   `lead-dice/out/progress.txt` and the file times say otherwise: `w-pe1-160` began 07:00:46
   and landed 07:11:19 (633 s), `w-pe01-160` landed 07:22:09 (649 s), `w-pe10-160` landed
   07:26:05 (235 s), then `SCREEN15DONE`. Three year-long runs of 92 animals on a hand-set
   weight, 25 minutes on four threads, in the half hour after the lead told the last auditor
   it had stopped them. The log never names them again. Their predictions and a line were
   written at 9402-9413 and are not scored. By my count (table in section C) the dose 0.1
   meets the first prediction as written (energy in days 41 to 80 up 20%, 72 alive at day
   109, rest 651 and 856 minutes), for which the line says "that dose goes on the whole board
   as an arm"; it also has 17 dead of their own strikes by day 110 against the candidate's 7.
   The third prediction is wrong (at 10 it rests 111 minutes a day). The index still says
   "screen15 queued" (`41`, line 499).
   *Breaks:* rule 1 (wrong predictions kept and scored); rule 5; the mend of audit 2's fault
   2, which exists in words only. Whether the stop failed or was never made I cannot tell.
   *Do:* mark 9546 in place; write the numbers entry for the three runs and score 9406-9411;
   say in the open what happens to the 0.1 dose, since the 06:35 line and the 06:56 rule
   disagree; after any "stopped", look at the process list and at `progress.txt` before
   writing it down.

2. **The rules made after audit 2 for pace are kept to the letter and not in fact. The pace
   is what it was.** From 06:56 to 10:40, 3 hours 44 minutes: about 30 orders to builders
   and checkers, of which about 12 are recounts and 18 are new counts, prints or builds; 13
   runs of the lead's own (three 40-day checks and the three of fault 1 among them); four
   new measuring prints (h10 to h13) and the E2 build; 38 commits. Audit 2 called about 20
   orders in 4 hours 20 minutes a fault. The recounts are to the lead's credit. The 18 are
   the old pace. In detail:
   - "A numbers entry scores and stops; the order goes in a later entry." Nine orders were
     committed in the same commit as the numbers entry they follow, under a new heading with
     the same clock minute: 5f2e651, 3919dc3, e16211f, ebcab65, 2575813, 745a619, a9aa3ba,
     a50ea47, 3433110. A new heading is not a later entry.
   - "No count on a reading less than one entry old." With three builders reporting, an
     entry comes every two to four minutes, so the rule has no force: the reading of 09:34
     (10873) was "an entry old" at 09:38 (11006) because an unrelated entry on E2 fell
     between. At 10:06 it was dropped altogether: one entry holds the reading of the ledger
     and the order of a new print and count from it (11379-11423).
   - An order with no prediction, inside a numbers entry: 11470-11473 asks Builder B for the
     drink's guessed damage; its result is reported at 11676-11707 with nothing to score.
   - An order on a result that had no entry yet: at 10:36 (11650-11655, commit a50ea47) the
     lead orders two 109-day runs from Builder A on its own eight-to-a-world cell ("73 of
     160"), "the entry follows when the third cell is in". The entry came at 10:40.
   - Entries still follow their files by a minute or two, verdict included: `y-e2-160`
     landed 10:02:41, entry committed 10:04:32; `z-mk1-160` landed 10:39:25, the entry that
     scores fifteen predictions and applies the line was committed 10:40:39.
   - 11539-11540 says of Builder A's count "nothing is read from this until [the board
     cells] are in"; 11574 orders a new count on it 22 minutes later, before they were in.
   - Out and unread at the last line: Builder B's autumn strikes, Builder A's two 109-day
     runs, Builder C's kinds of walk (its table landed 10:47).
   *Breaks:* rules 2 and 3; audit 2's fault 3 has come back.
   *Do:* tie an order to the count it rests on, not to the number of entries: no order
   until that count has its second hand and the reading of it is in the log. One open
   question a builder. No entry on a file in its first ten minutes.

3. **The two lines judged today were written in single animals with no spread, and the
   second has no stop for deaths.** Both were applied as written; I found no bending.
   - E2 (10808-10813): on with 17 or fewer early deaths, stopped at 20 or more. It got 19.
     Paired by world against the candidate, the difference in early deaths is +6 with a
     standard error of 6; the band between "on" and "stopped" is half a standard error
     wide. Which of the three outcomes came was chance. "Between, the lead counts the causes
     before deciding" has no rule for what the causes must show, and the order that follows
     (11340-11343) already names a further count after this one.
   - The part at 1 (11164-11169): "alive at day 109 of 74 or more" at two to a world, got
     73; the paired difference from the candidate is -7 with a standard error of 5. And the
     line can only put the part away on energy under 1,600 at eight, which the lead's own
     prediction, written beside it, put out of range (1,650 to 1,900). No number of deaths
     stops it. So an arm that
     loses 73 of 160 to its own strikes "is not put away either" (11753-11756), and more runs
     of it were ordered before the entry that reports the failure. E2's line had a stop for
     deaths and "no third form without a new count"; this one has neither, and 11672-11674
     already speaks of designing another form.
   *Breaks:* the plan's own lesson (step 2's line was reworded "with Om's yes" because it
   sat inside the spread); the lead's rule at L7171 (three standard errors, or two sets of
   worlds that agree); audit 2's fault 10 in a new form.
   *Do:* write every line as a difference from the candidate on the same worlds, with its
   standard error beside it; give the part at 1 a stop for deaths now, before Builder A's
   runs are read; give E2's "between" an exit.

4. **Arm E2 was built on a reading that the hand-in it read already spoke against, and on a
   count whose second hand was announced and then dropped.** The reading of 09:04 says "both
   suspects hold on these counts" (10506-10511). The same hand-in (10414-10452) showed arm
   E's guessed damage of a strike higher than the candidate's (505 against 296), and five of
   the lead's nine predictions on it were wrong, all five about strikes. The lead owns
   this an hour later (11305-11308). E2's "counted reason" (10784-10791) rests on Builder B's
   W1 to W6, "one hand". At 10870-10871 Builder C "is given a recount of Builder B's W1 to
   W6"; five minutes later (11006) Builder C is given the ledger instead. No recount of W1
   to W6 exists (no folder for it under `speed/`), and the log does not say it was dropped.
   The strike half of E2's reason then failed on the board (15 dead of their strikes, as
   under arm E).
   *Breaks:* rule 6; and the label "reading, not counted" did not stop a build on it.
   *Do:* a reading names the figures in its own source that go against it before anything
   is ordered on it; the W recount is done or marked as not done.

5. **The deaths by own strikes are being chased arm by arm, and two builders were on side
   questions; the lead's files show one question.** Dead of their own strikes by day 110, two to a world, worlds 1
   to 46, 92 animals (my count, section C): candidate 7; arm E 15; E2 15; the part at 1 16;
   the place weight at 0.1 (unread, fault 1) 17; the spent-energy weight put back 11 (the
   07:00 table at 9631-9641 gives no deaths by cause). Every change that makes the animal
   eat or move more about doubles them. The candidate itself loses 19 of 80 at four to a
   world and 29 of 160 at eight, and the log held "half die in autumn of their own strikes"
   on 30 Nov. The 10:40 entry sees three arms (11758-11762) and sends the question to two
   builders arm by arm. Meanwhile:
   - Builder C spent most of 07:53 to 10:47 on the hungry walk and the random picks: four
     prints and six counts, on a thread the lead closed in words twice ("does not conclude ... the
     thing to mend next", 9782-9788; "the lead stops counting around it", 10178-10184),
     reopened as "another thing" (10353-10355), sized at "about a tenth" of the gap
     (10896-10900), saw come back to its starting point ("the question goes back to why rest
     outvalues going", 11255-11257: known since 30 Nov, forced cure of no use at eight), and
     then extended again (11400-11407).
   - Builder B was sent after "why E2 drinks less" (11183-11194): two counts and a third
     question left open (11704-11705), on an arm whose thirst deaths fell (3 against 6); the
     second count was asked for in the entry where the lead wrote that drinks do not measure
     thirst (11470-11476).
   One figure already in the log bears on the strikes and is not used: by the 09:58 table
   (11206-11212), 9.5% of 48,872 random picks and 3.0% of 257,014 other choices are strikes,
   so about 4,600 of 12,350 strikes in days 1 to 80, near two in five, are random picks,
   which weigh nothing, the damage the body carries included. That is my arithmetic on the
   lead's table, one hand. Whether the strikes that kill are random picks has not been
   counted for the candidate, though the kept h12 rows mark every pick.
   *Do:* make "what are the strikes that kill the candidate, at four and eight to a world"
   the one count, on the candidate first and the arms second; close the walk thread and the
   drink thread in words.

6. **The push test ruling (ML-TASK 4.2, LOG 10098-10117), asked for by name.** My reading: a
   fair fixing as far as it went, and not a goalpost moved today; but it is not yet fixed
   tightly enough to hold when an arm comes near the line.
   - *Per thing.* Fair, and against the candidate: 14.5% became 23.6%, and "arm E would
     pass" was withdrawn.
   - *Full-gut bites left out of the line's figure.* Not a new favour. The count as first
     designed on 30 Nov, before the candidate was measured, set "a dud of a material that
     has paid before (fruit out of reach, a full gut)" apart with no line (4866, 4884-4886);
     the program's class for it holds 8,509 of the candidate's 28,294 bites. The figure with
     them in is printed beside, and the lead sent the ruling to audit itself. But: it was
     made after both figures were seen; the reason given ("a thing that did not fit a full
     gut five times is not known to give nothing") is about the thing's history, and the
     count that was made cleans only the present bite. From Builder B's bite rows I get, per
     thing, five earlier bites with nothing gained, days 14 to 40:
     23.6% (6,498 of 27,527) with every bite in;
     13.5% (2,838 of 21,101) with present full-gut bites left out, as ruled;
     12.6% (2,661 of 21,101) if full-gut refusals are also not counted as earlier tries;
     **9.8% (2,702 of 27,527)** if every present bite stays in and full-gut refusals are
     only not counted as earlier tries, which is the lead's stated reason read literally.
     The last passes the line. The sheet's words do not say which of these is meant. And of
     the 2,838, 943 are bites at things above reach, the other half of 30 Nov's class; the
     same argument would take them out next.
   - *"The line covers bites only."* The 30 Nov line was "under 10% for every kind of act"
     (4881), provisional. The ruling says no line stands for strikes, pushes and grips
     "until an act that frees food is counted as a gain". Builder C's count in the entry
     before already counts freed food as a gain and was recounted: candidate 12.1%, 31.4%,
     28.8%; Knower 0, 0, 2 of 280 (9959-9965). So three failing cells were set aside though
     a sound count existed. It changes no verdict today. It matters for the part at 1, whose
     mark is 26 pushes and 29 grips a day on wood that holds nothing (11619-11620).
   - *Random picks.* The sheet says "made by its own sums (random picks counted apart)". No
     count has set them apart. For bites that is under 2%; for strikes about two in five.
   - *The 10% line itself* was set on per-material figures of the known offenders and has
     not been measured per thing on any of them. The candidate's figures are 12 animals on
     six worlds.
   *Do:* write into the sheet exactly which bites are in the top, the bottom and the
   history; print all four figures above for every arm; count the full-gut bites as a
   figure of their own with the Grazer's 0 beside it (the animal is given its gut's
   fullness as a reading, so a bite into a full gut is not blameless); set a line for
   strikes, pushes and grips on Builder C's count with random picks apart, or say why not.

7. **One stop line today could only confirm.** 10592-10593: the reading of 09:04 is wrong
   "if the pulls to the untried are not the largest part at half or more". The cases were
   picked knowing (F9) that at 169 of the 229 the tried part's guessed damage was the lower,
   so damage is against the untried part there and cannot be the largest part in its favour:
   at least 73% was certain before the count. It came out 178 of 229 and the lead wrote
   "met" (10712-10714). The parts of that count that could have failed did: the untried
   part's sum higher at 60%, not over 80%; damage smaller than the pulls at 45%, not over
   70%; and the chosen strike was not the highest sum at 112 of 229. The lead scored those
   honestly, and wrote that the first prediction was "not a test"; it did not see the same
   of its line.
   *Do:* withdraw "met"; before a line is written, ask what result would fail it and
   whether the way the cases are picked allows that result.

8. **Some "two hands" are less than two.**
   - The table of the 610 (305 random picks of 306, 10830-10835) is one hand's: the lead's
     recount order gave Builder B another set (11066-11069). The lead said so and left it.
     The wider set agrees in kind; the cell in the 09:33 heading is still Builder C's alone.
   - Builder B's recount of S7 to S10 found two of its columns "by the shares the log
     gives" (its script's own header, `restart-b/recount-cs/s789.py`) and read entries
     holding the lead's predictions (10559-10561). Only the second is in the log.
   - Every recount today is a second count of one hand's rows. The new print columns that
     findings turn on (the random-pick mark, the world's rule at an approach's end, the
     parts of a sum) are checked only by their author's self-checks.
   - The board tables of E2 and of the part at 1 were the lead's alone. I recounted them:
     they match (section C).
   *Do:* redo the 610's recount on its definition; say in the log which recounts saw the
   first count.

9. **A six-world figure is quoted where the 46-world figure sits in the lead's own file.**
   "The dud bites it cures (14.5% to 5.3%)" (10791) is worlds 41 to 46, 12 animals. From
   `v-e-160`, arm E's share on worlds 1 to 46 is 8.6% (16,125 of 188,628); E2's is 7.2% and
   is printed with two empty cells beside it (11282). The candidate's has never been counted
   on 46 worlds: its board files hold no such rows.
   *Do:* fill the row; run the candidate once with the count on.

10. **Small.**
    - The 10:40 heading says "more living the year at two and four to a world": at four it
      is 0 and 0 (11723).
    - The marks "corrected 1 Dec 09:25" (9204, 9259, 9637, 9858) were committed at 09:21:11.
    - The index (`41`) stops at line 9498. It still gives the autumn figures with the wrong
      span (287-289), "screen15 queued" (499) and the push line "per kind of act" (422-423).
      The lead's rule sends it to this page before every prediction.
    - 30 Nov's "place 62 does nothing the spread can show" is now contradicted on the mended
      mind at two to a world (+9% on six worlds, +12% and +21% on the board); 11138-11141
      left the cause open and it was not closed when Builder A's two-to-a-world figure came.
    - The E2 program wrote a line at every walk again: 1 GB, 1,492 s (11268-11269). Audit 2
      named the same for arm E.
    - The plan's gate figures (energy in days 21 to 40 against 3,400; harm in days 1 to 3;
      water short at day 3) are still on no row. Energy in days 21 to 40 at two to a world,
      my count: candidate 2,835; E2 2,827; the part at 1 3,275; Grazer 4,178.

## A. Checked and found sound

- **No prediction after its result.** E2's predictions and line: commit a3cfc0d 09:22:12;
  Builder B's first sight 09:36; the lead's file 10:02:41. The part at 1: commit 2575813
  09:42:44; first file 10:14:55. Four to a world: 43f50d9 07:30:04; first file 07:31:49.
  Builders' counts follow their orders in commit order throughout. E2's line was written
  before any sight of E2, which mends audit 2's "not blind".
- **No prediction reworded.** Of the lines added by each of the 38 commits since 2857615,
  all stand word for word at the end of the file but nine, and those nine carry marks in
  square brackets and nothing else (spans, 169 to 205, thriving 1 to 0).
- **The lines were applied as written.** E2's early deaths are 19 by the lead's cut (a
  death day of 110 or less) and by day 111, and 18 by day 109; no cut gives 20. The part at
  1 fails two legs of three.
- **Scoring is honest.** I checked about 45 of roughly 80 scored predictions against their
  ranges. None is scored kindly. Misses by one animal are called misses; "not a test" and
  "not scorable as written" are said where true.
- **Readings are set apart and withdrawn in words** when a count goes against them (the
  strike reading at 11305; the drink guess at 11464-11465; "a third as much" at 10137).
- **Old wrong lines are marked where they stand** (audit 2's fault 8), checked in git.
- **Recounts were done** for S11, S12, F5, F6, E1 to E5, F1 to F4, K6 to K8 (tallies), S13,
  the push test per thing, the walk endings (twice), F9, S7 to S10, the first tries, F8,
  the ledger, and the lead's own four-to-a-world and weight-put-back tables. Builder B's
  recount found the lead's span fault and the lead marked eight tables and made the rule.
- **The season table is now counted from day rows** (`season.awk`); my day-row figures
  agree with every cell.
- **Nothing was adopted.** No file of the lead's from today holds a world above 46 (20
  files checked). Builder B's two stray runs are as Builder B reports them; I could not
  check files that were deleted.
- **Audit 2's smaller points:** four to a world is on the board; the Knower's 163,775 is
  explained; the index was searched and cited before the orders on place 62 and on the
  random picks.

## B. Audit 2's ten faults, as they stand

1. Readings in headings: mended in the main. Headings give counts; three carry a
   conclusion (11478, 11598, 11709), one of them wrong in a cell.
2. The repeated screen: **not mended in fact** (fault 1 above).
3. Orders faster than understanding: **back** (fault 2).
4, 5, 6. Withdrawn, corrected, rescored: mended.
7. Worlds 61 to 80: rule stated; not used today.
8. Marks in place: mended. S1's two repeats still owed.
9. One-hand counts: mended for most; W1 to W6 and the 610 are not (faults 4, 8). The push
   test has its ruling (fault 6).
10. Verdicts without a line: every verdict today had a line; the lines are the fault now
    (faults 3, 7).

## C. Recount

All from `lead-dice/out` with my own script (animal rows for marks and deaths, day rows for
the seasons). "Early" is dead of thirst or injury with a death day of 110 or less.

**Arm E2 on worlds 1 to 46 (log 11272-11282).** Every cell matches.

| | candidate, log; mine | arm E, log; mine | E2, log; mine |
|---|---|---|---|
| alive at day 40; thriving | 92; 74 and 92; 74 | 90; 79 and 90; 79 | 90; 73 and 90; 73 |
| alive at day 80; day 109 | 86; 80 and 86; 80 | 83; 68 and 83; 68 | 85; 73 and 85; 73 |
| fat of the living at day 109 | 42,570; 42,570 | 58,330; 58,330 | 52,939; 52,939 |
| living the year; their fat | 20; 2,943 and the same | 45; 5,327 and the same | 36; 5,652 and the same |
| early: thirst; strikes; comb wall | 6; 7; 0 and the same | 8; 15; 1 and the same | 3; 15; 1 and the same |
| after day 110: hunger; other | 57; 2 and the same | 16; 7 and the same | 33; 4 and the same |
| energy a day, four spans | 2,954; 2,445; 3,988; 908 | 3,004; 2,598; 3,993; 925 | 2,932; 2,523; 3,789; 900 |
| minutes moving, four spans | 464; 338; 808; 400 | 429; 308; 679; 382 | 441; 307; 675; 378 |
| dud bites, the program's count | not in the files | 8.6% on worlds 1-46 (log: none) | 7.2%; 7.17% |

The energy and minutes rows are mine and equal the log's in all 24 cells. E2's strike
deaths: days 77.3 to 109.5, the worlds as listed at 11301-11302.

**The part at 1 (log 11715-11730).** Every cell matches. Part at 1, log and mine:

| | two, worlds 1-46 | four, worlds 1-20 | eight, worlds 1-20 |
|---|---|---|---|
| alive at day 40; thriving | 90; 81 | 79; 35 | 148; 1 |
| alive at day 80; day 109 | 83; 73 | 69; 59 | 80; 46 |
| fat of the living at day 109 | 51,737 | 30,466 | 9,216 |
| living the year | 30 | 0 | 0 |
| early: strikes; thirst; hunger; comb wall | 16; 2; 0; 1 | 17; 3; 1; 0 | 73; 6; 34; 1 |
| energy a day, days 1-40; 41-80; 81-109 | 3,305; 2,956; 4,071 | 2,537; 2,523; 3,744 | 1,827; 2,161; 3,346 |
| handling, days 1-40; 41-80 | 227; 182 | 220; 203 | 209; 254 |
| resting, days 41-80 | 841 | 799 | 680 |

The candidate's columns beside them (two, four, eight) also match in every cell. Strike
deaths by 20 days at eight, part at 1: 11, 28, 28, then 6 by day 110 and 3 more by day 119.

**Four to a world (log 9850-9859, with the corrected spans).** Matches: candidate 77; 18;
65; 53; 20,473; 0; deaths 3, 3, 19, 2. Grazer 80; 41; 79; 71; 56,719; 5. Knower all 80, 79
of them at the fat limit. Autumn by day rows 3,521 and 768; 3,348 and 384; 4,373 and 61.

**The weight put back (log 9631-9641).** Matches. Not in the log's table: 11 dead of their
own strikes by day 110, 4 of thirst, 2 on the comb wall.

**The three runs the log says never ran (fault 1).** Two to a world, worlds 1 to 46.

| | candidate | place weight 0.1 | 1 | 10 |
|---|---|---|---|---|
| alive at day 40; thriving | 92; 74 | 92; 78 | 90; 49 | 51; 0 |
| alive at day 80; day 109 | 86; 80 | 83; 72 | 81; 70 | 4; 0 |
| fat of the living at day 109 | 42,570 | 48,302 | 26,933 | none |
| living the year | 20 | 27 (20 under two days of fat) | 0 | 0 |
| early: strikes; thirst; other injury | 7; 6; 0 | 17; 3; 0 | 13; 1; 2 | 3; 0; 10 |
| energy a day, days 1-40; 41-80 | 2,954; 2,445 | 3,362; 2,938 | 3,781; 3,516 | 2,980; 3,092 |
| minutes moving, days 1-40; 41-80 | 464; 338 | 582; 440 | 949; 806 | 1,191; 1,239 |
| minutes resting, days 1-40; 41-80 | 804; 992 | 651; 856 | 305; 478 | 111; 29 |

**Differences from the candidate, paired by world (46 worlds), with standard errors.**

| | living the year | strike deaths by day 110 | early deaths | alive at day 109 |
|---|---|---|---|---|
| arm E | +25 (5.1 s.e.) | +8 (2.1) | +11 (2.2) | -12 (2.3) |
| E2 | +16 (3.1) | +8 (2.1) | +6 (1.0) | -7 (1.2) |
| the part at 1 | +10 (2.5) | +9 (2.3) | +6 (1.2) | -7 (1.5) |
| place weight 0.1 | +7 (1.6) | +10 (2.5) | +7 (1.3) | -8 (1.5) |

**The push test per thing**, from Builder B's bite rows: the four figures in fault 6. The
first two equal Builder C's and the checker's.

## D. What the lead most needs to hear

1. **Your log holds a statement about your own machine that is false, and three year-long
   runs you do not know you have.** The rest of today's record I could trust because the
   files agreed with it. This one they do not. Read the runs, score them, and mark the
   line. One of them is a fourth arm with more food and twice the strike deaths.

2. **Since audit 2 the animal has not changed; the measuring has.** Two arms were tried. E2
   has 36 living the year against 20 at two to a world (3 standard errors) and was never run
   at four or eight. The part at 1 is the first thing to move food at eight to a world
   (+19% and +25%) and has 1 of 160 thriving and none living the year there. Both, and two
   more arms in your files, die of their own strikes at about twice the candidate's rate,
   and the candidate dies of them at four and eight already. That is one question. You have
   it out as two, arm by arm, while most of Builder C's morning went on walks and part of
   Builder B's on drinks, which you yourself wrote were not the thing to mend.

3. **Your new rules count entries and headings, so they bind nothing at this speed, and
   your lines count single animals, so chance decides them.** Tie orders to recounted
   counts. Write lines as differences with their spread, with a stop for harm in each. And
   pin the push test's count to the word before an arm comes near 10%: on today's candidate
   four fair-sounding readings give 23.6, 13.5, 12.6 and 9.8.

I wrote nothing in the repository but this file, ran no program of the pen, and used no
world above 46. I made four small scripts and some lists in the scratch folder and deleted
them, with the Python cache folder my scripts made there. That folder turned out to be the
lead's own; I opened none of the lead's files in it.
