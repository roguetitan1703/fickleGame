# 44. Fourth outside audit of the lead, 1 Dec 2026

An isolated agent with the documents, the git history and the kept files, not the lead's
thinking. It ran no simulation and no program of the lead's or the builders'. Read:
`RESEARCH-PLAN.md`, `research/43`, `LOG.md` from line 11898 to the end (13520, commit
a3b2fc8, 20:12:49; nothing later is covered), `clock.tsv` and its history, the end of
`research/41`. Recounted from `lead-dice/out` with its own Python. Finished 1 Dec 2026,
20:26 by the machine's clock.

## Faults, most serious first

1. **E2 was put away on a figure that chance and the choice of day decided, in a cell where
   fewer animals died.** "E2's rest of the board", 19:49. The line stops on "dead of own
   strikes 2 standard errors up"; it got +11, 2.07. My recount of `y-e2-8` against
   `t-m-cand-8`: +11 (2.07) with the cut at day 110, 111 or 112; +9 (1.83) at day 108 or
   109; +10 (1.81) at day 115 or later. In the same cell all deaths by day 110 are 92
   against 105 (13 fewer, 2.0), hunger deaths 26 fewer (4.6), and 20 animals against 9 are
   alive past day 130. At four to a world 3 live the year against 0 and 11 against 3 are
   alive past day 150. The first cell of the "two" (worlds 1 to 46) is also 2.07 and falls
   to 1.5 with the cut at day 112. *Breaks:* audit 3's fault 3 again. *Mend:* D1; say in
   the log that the stop rests on 0.07 and one cut.

2. **The 20:12 reading states as shown what arm P's board does not carry.** "Arm P's board
   read against the log", 20:12.
   - "The picks' strikes are what kills": arm P also cut the brain's own strikes by three
     quarters (5,006 to 1,143, one hand) and all strikes from 16.07 to 3.05 a day. The
     board shows that removing four fifths of all strikes removes those deaths, not whose
     strikes. "The test is passed" (20:10) is said of a test that, after the 18:48 first
     sight, could hardly fail: the 18:02 rule on fault 7, broken as at 18:13 (owned 19:14).
   - "How many would have lived the caps ... all of them": no count of cap bites under
     arm P exists.
   - "The lives saved are several times the loss": in the lead's files, at eight to a
     world 4 animals are alive past day 130 against the candidate's 9 and none past 140;
     at four, 18 against 23 past day 140; living the year 0 and 0, 1 and 0. Days lived
     rise by 7.2 an animal at eight (4.1 standard errors) and 14.6 at four (4.5). Lives
     are lengthened by one to two weeks; none is saved. The entry says this "is not read".
   - "Food marked made falls by four fifths" rests on one hand, 12 animals and a flag whose
     meaning "is not checked". The board's own day rows hold it, uncounted: days 1 to 40,
     335 to 79 kJ a day at two, 259 to 70 at four, 189 to 82 at eight (my count).
   *Mend:* mark the four lines; count made food and days lived from the board.

3. **A remedy was ordered before its cause was counted where the deaths are.** "Ordered from
   Builder A: arm P", 18:23:45. The one count at four and eight (audit 3's fault 5) was
   ordered at 18:13:37 and had not landed; arm P rests on autumn at two to a world, 14
   animals, two candidate deaths, which the reading four seconds earlier lists against
   itself. The rule "the cause is counted before a remedy is ordered" was written at 18:34,
   eleven minutes after, in an entry that tells Om the cause was named in "sixteen
   minutes". At 19:57 the lead read the cause at four as the cap; at 20:12 the count at
   eight was cut to six worlds. *Mend:* finish that count or say the cause at eight rests
   on an arm's outcome.

4. **The commit-order rule is kept by seconds, the ten-minute rule by a timer.** Second
   hand, reading and order: 18:23:36, 18:23:41, 18:23:45; 18:13:04, :09, :37; 20:12:45,
   :49. Entries on the lead's files follow landing by 10 min 42 s (`y-e2-4`), 10 min 53 s
   (`y-e2-6180b`), 10 min 48 s (`p-armp-8`; the clock gives the lead's count as 20:09, the
   file landed 19:59:57). `screen21.sh`, "after its four-to-a-world cell met the line",
   was written 18:21:29, two minutes after `y-e2-4` landed: the decision is made from
   the builder's count inside the wait. And the wait made the 19:57 reading: `p-armp-4`
   had landed at 19:52:51 and Builder A's count of it at 19:52:58. *Breaks:* rule 2 of
   18:02 in substance; audit 3's fault 2 again. *Mend:* a reading waits for a landed
   file that bears on it.

5. **Orders outside the rules.** (a) Builder B's print for harmful take-ins (clock c023,
   19:17) has no entry in the log, no prediction, and rests on a count then on one hand
   (second hand 19:53, reading 19:57): a new build named "no count". Set aside at 20:12
   with one check not done; the next count runs on it. (b) Builder A's c024 (20:10) is
   called "a recount" and asks for new figures (the gain a generation to be expected) with
   no prediction; S2's terms are to be written on them. (c) The split by random pick was asked at 18:00; its predictions were
   committed at 18:02:12, seven seconds after `q67-out.txt` was written (they scored
   wrong; I do not think it was seen).

6. **S2 was given a start time before its terms and before the lead's own line on S1 can
   be read.** "Om: start the training now", 19:03; clock c019: "starts when the laptop
   frees (c014) or a PC slot does", by 02:00. The 18:13 line says that if neither repeat of
   S1 holds, "no further round starts"; each repeat must first be run on worlds 61 to 80
   and counted twice. The entry does not tell Om in one sentence that his order overrides
   a start line that was not met.

7. **The clock's expected times are not a measure.** The lead's own rows (c001 to c009)
   carry expected times that no order stated; the file was first committed at 19:04:00,
   after c001 had landed at 18:53. Builders' rows are honestly marked "not given".
   Nothing since has landed late: early by 3 to 82 minutes, most by 20 or more, arm P's
   verdict by 70, on runs known to take 4 to 20 minutes. No column shows waiting:
   `p-armp-160` was given 18:47, began 19:38:54, landed 19:48:28. "The lead reports to Om
   which part took the most" (19:03) is not done.

8. **The 20:12 correction of the 19:57 reading is honest on point 1 and not complete.** It
   says plainly that point 1 was "wrong as a cause". But the 19:57 entry carries no mark
   where it stands; its point 2 ("a drain, not the blow") is left standing; and the new
   reading overshoots the other way (fault 2).

9. **The index stops at line 12,153 (18:03).** Predictions of 18:10, 18:13, 18:23, 18:30
   and 20:12 were written past it. "Arm P" already names another arm there (lines 149 to
   203, 619 to 629).

10. **Small.** Times ahead of the clock twice (19:15 for 19:14; 20:13 for 20:10), both
    owned. "`screen22.sh` is stopped" (19:10) does not say what the process list showed.
    "Two cells of four" (19:49): five were run. The E2 program's line at every walk,
    promised out at 18:02, wrote 437 MB again; E2's four runs took 4,001 seconds, arm P's
    three 1,262. Owed from 18:02, not given out: the 610's recount, random picks apart.
    Om was told the builders stood still "from 10:54"; the 18:02 entry says 11:20.

## Answers

**D1.** Not fit. It is a label for the largest source over a life, not what killed (by the
lead's own count, pale flesh is 8.09 of 13.57 in the last five days). It counts one cause
among competing ones: an arm that starves fewer leaves more to die of something else. It
turns on the day cut. A line should read: all deaths (alive at fixed days, days lived),
paired by world; damage as a rate, booked a day an animal alive, by source; a count by
cause never alone.

**D2.** Energy was fair to watch and wrong as a stop of equal rank; but "alive at day
109" is not the outcome either (fault 2). Without the energy leg the letter gave "on".
Form: (1) one outcome named first: days lived to day 160 and living the year, with the bar
cell named; (2) stop only on the outcome, 3 in one cell or 2 in two, and holding with the
cut moved five days; (3) every other measure is a flag that sends the arm to one named
count, never a stop; (4) written before: what is done when gain and harm fall in different
cells; (5) how many cells, since "2 in any one of three" comes by luck about one time in
fifteen.

**D3.** Yes, as a trial of whether selection works, not as training whose list is kept.
Terms: 37 worlds or more a set; a control line bred the same way keeping lists at random;
the best lists rescored on a second set; an end test on worlds never bred on (not 47 to
60), paired against the start list; fixed generations and hours; one line is "a trial",
three a result (plan). Written before generation one: the mind and which numbers vary
(the candidate kills itself by its picks; breeding must not be asked to patch that); the
gain a generation expected at that trust and whether the end test can see it (if not, no
start); the number for "order on one set foretells the other"; the stop line; S1's two
repeats read first; one sentence to Om that the start line was not met.

**D4.** Kept honestly in what it records, with fault 7. The largest waste on the record is
not turnaround (counts 3 to 6 minutes, runs 4 to 20): it is work ordered and not used. By
the ledger ten of twelve arms were put away in a day; tonight two boards (about 95 minutes
of runs) ended in two stops on measures the lead then doubts; Builder C's 100 minutes
were cut; Builder B's 45-minute print set aside; one run void. Next: the queue.

## Checked and found in order

- Every cell I recounted equals the log: E2 at eight, at four, worlds 61 to 80; arm P at
  two, four, eight (alive, thriving, deaths by cause, fat, energy days 1 to 40, standard
  errors). The files hold the worlds and animals their labels say.
- Both lines and all board predictions were committed before their runs began; both were
  applied as written; scoring is not kind.
- No world above 46 in a new file but the 61 to 80 column and the void run.
- Hand-ins say what the recounter had seen; W1 to W6 recounted.

## Not checked

Builders' row files and scripts; the count at four beyond its two hands; the ledger; S1's
repeats; the code of arm P; `ML-TASK.md`; what Om was told outside the log. In the scratch
folder I read names and times only, and deleted my five scripts.

## Second look: S2's terms of 20:19 (1 Dec 2026, 20:37 by the machine's clock)

Read: the 20:19 entry and the log after it to line 13967 (commit 74babf4). No run. The
arithmetic is mine, on the log's figures (one list on one world: 20.0 days lived; what
truly differs between lists: 3.2).

**The acceptance and the retest.** The acceptance is in line with what I found. The
retest's line is not in one thing: "on" puts the arm "in the mind S2's trial breeds", and
S2 scores at two to a world, where the seen file has the pick-harm arm at 10 living the
year against 20 (2.7 standard errors down), read as a flag only. Before it enters S2's
mind it needs a cell at two to a world on worlds it has not run (61 to 80), under the
same line.

**Honest as written.** The start line "is not called met"; fresh worlds every generation;
kept lists scored again on new worlds; gain read only on R and the end test; three
repeats; fixed length; the start held for S1's repeats, this answer and Om's yes.

**(a) Sizes.** Not a fault. Six of sixteen on 28 worlds is a screen; what is kept rests on
42, which meets my 37. Keep 14 + 14 + 14.

**(b) The luck line over the generations.** A fair reading: one generation cannot say.
Write in two things: if the true agreement is the 0.28 to 0.34 measured, it still stops a
sound line roughly one time in five or six (my rough sum); and what is done when one
score fails alone.

**(c) The pool.** Better than worlds 1 to 40, for the reason given. The dry run on worlds
1 to 16 touches the end-test worlds: the terms must say its lists are thrown away.

**(d) The end test cannot see the gain.** One standard error is 4.2 days (I get 4.17), so
the bar is 8.4; the lead predicts +2 to +13. At the middle a line clears the bar about
four times in ten; at +2, one in fifteen. At the lead's own "about even", "none of three"
comes one time in eight when breeding works as predicted, and "one of three", the
likeliest outcome, has no verdict. The start list was bred on 40 of the 46 worlds. A pass
can be believed; a fail shows nothing. Required: the end test on about 200 reserved pool
worlds (one standard error about 2.0; under an hour a list), worlds 1 to 46 beside it;
and a verdict written for none, one, two and three lines.

**(e) Hours.** The sums are right (2.7 hours a generation, 97 for six lines). With a
control beside each line: 170 to 195. Run kind (i) three times with controls before any
line of kind (ii): 85 to 97 hours, and the first question (does selection work at all)
gets its repeats first.

**(f) The control.** Yes, that is the one I meant. Compare each generation: the mean of
all sixteen bred lists less the mean of all sixteen control lists on the shared A and B
worlds, by world. Neither sixteen was chosen on those worlds and the start mark's noise
drops out: one standard error about 1.5 days a generation (if the lists' noise on a world
is independent; the dry run can show it), against 4.2. Write the trial's line on that
difference over generations 4 to 6, at 3 standard errors, and set each final list against
its control's as well as the start list.

**Missing against step 5.** Which of the 62 numbers vary, with the pick chance and any
slot that cannot act held fixed; what each kept list's animals do, printed beside its
parent (the entry says harm is not printed); single animals' scores; which kept list is
"the first"; whether the sizing test had the day-60 change that half of S2's worlds have.
