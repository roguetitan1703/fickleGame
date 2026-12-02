# 40. Outside audit of the lead, 1 Dec 2026

An isolated Fable agent at high effort, started 1 Dec 02:05 on Om's word ("Keep going to an
outside reviews auditor fable high to tell you and find your faults or keep you in line").
It was given the documents and the raw files, not the lead's thinking; it ran no simulation.
Its report is below word for word. The lead's answer to it is in `docs/LOG.md` (1 Dec, "The
outside audit").

---

## Five most serious faults

1. **The lead's own fat figure is read from the wrong column.** `lead-dice/per.awk` takes "fat of the living" from the day-40 column. On 109-day files that is the survivors' day-40 fat. A3 without the mend: 18 survivors carry **3,200 kJ** at day 109 (16 of 18 under 5,000), not 35,100. Wrong at LOG 7158-7161 (all four rows), 7607, 7870 and on the new board (8010). Line 7666 explains the gap wrongly ("other worlds"). The mended figure is 26,216, not 29,500; the board changed it to 26,200 with no correction marked. *Do: fix the script, mark each correction, recount every 109-day table.*

2. **"First learners live through the year" and "cures the autumn deaths" oversell.** 6 of 52 reach day 160; four of them hold 1,080 to 1,554 kJ, about one day of lying still. 46 of 52 still die. A3 with the mend: 47 of 62 survivors lose fat from day 80 to 109 (36,200 to 26,200), 25 are below birth fat, 8 under 10,000; they rest 157 minutes a day and move 918. *Do: say "deaths in days 81-109 fall from 42 to 6; the deaths move to the hard season".*

3. **Breeding is leaned on without evidence, and S2's go line is inside noise.** S1's list sits in the candidate at 1.5 standard errors (25 against 17 of 72), level at 109 days, from one line; the lead cancelled the repeats (7355, 7979). A rank agreement over 16 lists has a chance spread of about 0.26, so "over 0.2 on either score at any of three sizes" (7616) passes by luck. Partial data from the running measurement (`restart-a/s2/agree22`, 9 complete worlds, 16 lists): between-list F is 0.75 (days lived) and 0.72 (fat at day 109), so no list signal yet. *Do: replace the line with a between-list against within-list variance split, predicted first; put A3 + water belief + mend, without S1's list, on the board.*

4. **Haste.** Lines 7180 to the end are 26 commits in 3 h 37 min (22:42 to 02:19). Result entries were committed 64 s and 105 s after their files landed (01:18:29 to 01:19:33; 01:37:37 to 01:39:22). The mend was adopted at 01:39:22, before the fourth 40-day run (01:40:49) and the lead's rerun (01:48:03) finished. LOG time labels do not match the commit clock ("1 Dec small hours" is 30 Nov 22:58; "02:30" is 02:19). *Do: no adoption in the entry that first reports a result.*

5. **The board drops ruling 8.** It has no run at 4 or 8 to a world (the bar is at eight), none on held-back worlds, no summer-born long life. All mend evidence is at 2 to a world, spring-born for the long life. *Do: add those columns before "settled".*

## A. Alignment

- **Done:** push test in the sheet (ML-TASK 298-309); S2 harness (`s2.py`: 160 days, change at day 60, two scores, sets A/B/R, fixed lists beside); arm M's line amended before any arm M file existed (23:17:00 against 23:41:56); 109-day reads; twins tool; cleared place record withdrawn.
- **Half:** builder recounts (H4, twins, R3's alive count only); beliefs by selection (slots coded, never bred); three checks (water belief only, 12 animals); three repeats (S1 ended at one line each).
- **Said only:** hours to Om "before a line starts" (7268) became "as it starts" (7354); watching is parked (6955), so rulings 3 and 7 are undelivered; "counted in arm M's print" (7606) has no figure in the log; builders' hours against stop line 2 are uncounted (7584).
- **Step 5 against S2:**
  - "kept only if no other beats it on both" is not met: six are always kept by peeling fronts.
  - The "twelve fresh worlds" are fresh within a generation only, drawn from worlds 1-40.
  - The fat score at day 109 is the lead's reading, not Om's ruling.
  - The luck line is too weak (fault 3).
  - The hours have not been brought to Om.

## B. Recount

All head counts hold.
1. Memory mend: 62 against 18; halves 29/33 and 4/14; 73/68/62 and 71/60/18; deaths in days 81-109 are 6 and 42. The lead's file gives the same counts as Builder B's. The fat cell is wrong (fault 1).
2. Candidate over 160 days: 52/47/42/6 against 52/48/13/0; fat and causes of death hold.
3. Four 40-day runs: 85/65, 69/19, 79/53, 65/10 against 81/60, 59/15, 75/48, 44/2 (alive/thriving).
4. Start list against A3: 62/61 alive, 25/17 thriving.

- **Wording:** "cures" is fair for days 81-109 only; those runs stop at day 109.
- **Sceptic:** the larger memory cures it equally, on 12 animals only. The hopeful first guess (4.0 + 3.0 against the leaf's 2.5) is untouched, so the churn can return wherever new records outrun the room. Mended and unmended lives part by day 3 to 6, so "full from day 21" (7388) is loose.
- **Missing:** the larger memory on 80 animals; 4 and 8 to a world; worlds 47-60; summer-born 160 days; Grazer and Knower at 160 (ordered at 8028, after the headline).

## C. Method

- **(i) Line changed after a result:** the twins bar was shifted one column after the first column read 1.14 and 0.85 against 0.65 (7712-7717); the three-standard-error rule was applied on bred-on worlds (7342).
- **(ii) Thin evidence:** 7343, the heading at 7808, 7889.
- **(iii) Work ordered early:** the port of the mend before arm M was read (7732); the first set-size run on the unmended mind (`agree`, from 00:18) was abandoned.
- **(iv) No prediction:** the set-size measurement (7614-7617); S1's unbred line (7962). H5's "before any count" was written after 0 of 12 at day 160 was known (7746, 7757).
- **(v) No recount stated:** H2b (7372), R0-R2 (7771, whose 22.0% is half the adopting line), push test (7911), S1 unbred (7964).
- **(vi) Builder's design choice:** `s2.py` `front_order` decides who is cut inside a front (worse rank, then better, then name). That is not in the lead's terms (7257-7259).

## D. Direction

Breeding is not the right next step. Every gain so far came from counting a mechanism and mending it (the water belief, the memory); none came from selection. The gap is now sized: the Grazer holds 135,000 kJ at day 109 against the candidate's 37,000, laid down in days 41-80 while the candidate rests. The lead's 02:50 entry (8044 onward) already turns that way; hold it there, and let S2 start only if the variance split shows list signal. Strongest objection: summer laying-up is a matter of drive weights, which breeding tunes and hand-mending does not. S1's bred line did lift summer-born fat animals from 15 to 51 of 92 on bred-on worlds, and the mended mind's wider spread of outcomes may give selection something to hold.

## E. Tell Om plainly

- The unmended survivors at day 109 were nearly dead; fat figures he was given were wrong by about eleven times.
- "Through the year" means six animals, four with a day of fat left.
- Nothing has been tested at eight to a world, his bar.
- Breeding has not been shown to work; the lead cancelled the repeats that would test it.
- The candidate fails the push test (14.5% against 10%).
- S2's hours have not been brought to him.

I did not recount the push test, the twins check or H2b. Scratch folder deleted.
