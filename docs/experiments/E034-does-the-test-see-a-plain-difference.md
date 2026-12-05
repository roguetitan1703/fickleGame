# E034. Does the test see a plain difference, and how does a unit's success answer to its drives?

**Written 5 Dec 2026, after plan check 12 and before any run. Ordered by that check's
decision 2. Step 1; it serves the promise to the owner (a hand-made better unit shown to
take over before any run in which units change by themselves). No new code: the engine
and the commands of build B025.**

## Why

Experiment E031 set a unit with a tenth more of its six drives, and one with a tenth
less, against the hand-made unit in world C with the turning. None of six runs was told
apart from the same units left unchanged. Two things are missing before anything else
is tried:

- **A control.** The test has never been shown a unit that plainly differs. Until it
  calls one, "not told apart" may be the test's own blindness.
- **The answer to the drives over a wide span.** A tenth either way moved the time
  between divisions by a few parts in a hundred. Half and double say whether success
  rises with the drives, is flat, or has its best near where the hand-made unit sits.

## The question

**Set beside the hand-made unit in the same world, is a unit with half its drives called
a loss by the rule; and what does a unit with double its drives do?**

## The runs

From E030's run T1 (seed 1), the save of step 63,000: 2,237 living. The near listing of
E031: every second living unit of columns 0 to 41, 210 to 293 and 462 to 503 (323 of 646).
The listed units are given all six drives (the three to reduce and the three to build)
at the stated level; nothing else is changed. 63,000 steps on 4 threads, a record every
100 steps, a save every 7,000. The unchanged run is E030's own.

| Run | All six drives | Command, after `fe change --in ... --cols 0,41,210,293,462,503 --every 2 --phase 0` |
|---|---|---|
| N1h | 64 | `--red 64,64,64 --syn 64,64,64` |
| N1d | 256 | `--red 256,256,256 --syn 256,256,256` |

The lead's script is E031's (`e031-run.sh N1h T1 near 64` and `N1d T1 near 256`); the
runs lie beside E031's in the lead's folder.

## What is read

As E031: the share of the living descended from the listed units at each save, by
number and by built matter, beside the same units in the unchanged run; the 16 other
choices of as many units and their spread; the time between divisions of the listed
kind and of the rest. Added by plan check 12: **the slope of the log odds** of the
kind's share against the same units unchanged, for each 1,500 steps (one time between
divisions), with the spread of the 16 choices in the same unit.

## The checks, and the reading

E031's checks 1 to 4 with their pass lines (the accounts; the list against the saved
world; the drives against descent at every save; the listing against the columns).
Check 5 of E031 (the byte-for-byte repeat with this program) passed on 5 Dec and is not
run again.

E031's rule, unchanged: a gain is a share, as a part of what the listing began with,
above `m + 3 s` and above the greatest of the 16 unchanged choices; a loss is one below
`m - 3 s` and below the least. For this listing: the unchanged listing ends at 0.320 of
the living; **a gain is a share above 0.435 and a loss one below 0.204.**

## Predictions, written before any run

The lead's. What is carried is named; the lead's last six predictions of this kind were
wrong, and that is why the outcomes below are written for every case.

| What | Predicted | Carried from |
|---|---|---|
| Checks 1 to 4 | pass | E031's six runs |
| N1h (drives 64): the share at step 126,000 | **under 0.10: a loss** | E031: a ninth less drive lengthened the time between divisions by 2% to 6% and gave -3.6 and -6.3 parts in a thousand a generation near. The worked case with nothing short gives a time in inverse proportion to the drive. Half the drives is taken to lengthen the time by a quarter at the least |
| N1h: the time between divisions of the listed kind over the rest's (median) | 1.25 or more (unchanged: 0.985) | the same |
| N1d (drives 256): the share at step 126,000 | **0.20 to 0.42: not a gain** | E031: a tenth more drive gave +2.0 and -0.3 parts in a thousand near and 0% to 3% less time. Law L12's worked figures by hand: where light is short, drives of 171 end 3.6% lower in built matter than 128, and two thirds of the divisions are in rows where the store runs short |
| N1d: the time between divisions over the rest's | 0.90 to 1.02 | the same |
| The world's living matter at step 126,000 | N1d within 1% of 201,737; N1h within 3% | E031: within 0.2% in six runs; half the drives in a seventh of the living may leave light unused for a while |
| Cost, as a lower bound | 29 minutes a run with nothing else on the machine | E031's runs alone |

## What each outcome would mean

- **N1h a loss; N1d not a gain.** The test sees a plain difference. A unit's success
  rises with its drives up to about where the hand-made unit sits and not beyond: the
  drives are not where a better unit is to be had. Then what each unit holds in its
  pools is printed (a small build) to find which step is short, before any other
  difference is chosen.
- **N1h a loss; N1d a gain.** The test sees a plain difference, and success rises with
  the drives over the whole span; a tenth was too little for a run of this length. Then
  the size of difference the test can see is read from the three levels, and a unit of
  more drive is set near and far in both seeds as the test promised to the owner. The
  owner is told that "slightly better" was too slight for this test and by how much.
- **N1h not told apart.** Either the test is blind or the lead's picture of the unit is
  wrong (the drives of the units that breed are not in use). Nothing else is run until
  it is known which: first the drives the listed units hold at each save and the amounts
  they reduce and build are read from the records.
- **N1h a gain, or a check fails.** The listing or the build is wrong; nothing is read.
- **N1d a loss.** More drive costs more than it gives here (energy spent on reducing
  what is not then built). Read with N1h: the best is between; the same next step as the
  first outcome.

## What this does not answer

Whether a better unit takes over from far (not run here). What limits a unit, unless
the second outcome holds. Anything about units with genomes.

## Machine time

Two runs of about half an hour, one after the other, beside the card's checks.
