# 93. Outside review of E036 and E037 against the promise (6 Dec 2026)

Plan check 15, decision 5. An isolated session (Fable 5.2, high effort) read, at pen-a2
`20b1f1d`: E031 for the promise, E036 and E037 whole, and plan check 15 last, after its
own findings were written. It was given the documents and the records, not the lead's
reasoning. It re-ran the lead's reading scripts on the existing records and wrote three
of its own. It ran no world and changed nothing.

The first part is the reviewer's report, unaltered. The second is the lead's check of
each claim against the records, made 6 Dec 2026, 10:19, before anything was decided on
it. What is decided is in plan check 16.

## The reviewer's report

**1. WEAKNESS, decisive: "holds half" is one of two territories, not a takeover** (E036
"05:19", "06:06"; E037 "For the promise"). My own reading of the records, not fixed
beforehand: at the last save of every run the world is two territories, near columns 0
and 252, each held by descendants of one or two units of step 63,000. Unchanged seed 2
at 315,000: two units hold 0.325 and 0.298.

- The kind holds half in exactly the three runs whose eighth contains such units: seed 1
  (columns 0 to 4; 0.414 of the world), seed 2 unit 0 (columns 248, 251; 0.468), p2
  (column 1; 0.464).
- In each, an unchanged line keeps the other territory (0.29, 0.42, 0.41). Greatest
  share in any run: 0.566; seed 2's last three saves 0.527, 0.523, 0.527.
- In p1 the kind's lines at columns 245, 248, 498 lost to unchanged lines (0.408 down to
  0.238).
- The kind took a territory its eighth did not take unchanged in 0 of 2 runs.

**2. WEAKNESS: both controls are one history per seed** (E036 "06:06"; E037 lines
46-47).

- The 20 eighths are 20 readings of the same 2 to 4 winning units; "1 of 40" is not
  odds.
- The same-units control fails at unit level: founder 832 holds 0.325 in the unchanged
  run and, equally unchanged, 0.018 or less in p1, p2, p3.
- A fairer figure from existing records: unchanged phase-eighths across all 9 histories
  peak at 0.457 (then 0.433, 0.409, 0.374); none reaches half. Eighths holding a
  territory: unchanged 0.21 to 0.46, the kind 0.48 to 0.57.

**3. WEAKNESS: E036's line is weaker than E031's test and nothing lists how** (E031 "The
reading"; E036 lines 127-130). E031 asked a gain and half at the same save, rising over
three saves, near and far, one continuation.

- At 189,000 no run holds half (0.468, 0.263).
- At 315,000 seed 2's 4.26 and p2's 4.33 are below the 4.82 line.
- Far was never tested.
- Seed 1 is one run on its luckiest eighth; its other three eighths (0.036, 0.007, 0.079
  unchanged) never got the kind.

**4. ERRORS**

- E037 lines 294-297: "gains on the rest in every run made". p3 ends at 0.121 from
  0.122.
- E036 lines 720-724 and the README row: "Yes ... 2 of 2 worlds", unamended after E037
  (3 of 5; 0 of 2 from eighths that fell).
- C015 line 123: 0.298 called "without luck"; it is 5th of 20, so E037 tests its
  question on two runs.
- E037 line 357: "10 to 20 at step 70,000"; the print gives 10 to 17.
- E036 lines 211-214: "more divisions for each passage" given as the way it gains; it is
  the count rising (3,428 - 2,732 + 135 = 831 = 1,106 - 275).
- E036 lines 715-718: "about as far ahead" is -0.19, -0.23, +0.03, -0.15.

**5. SOUND: "gains" over the first 63,000 steps.**

- Slope against the same eighth unchanged is above zero in 14 of 14 smaller-kind runs (8
  eighths, 2 seeds); 160: +14.2 to +34.5 in 5 of 5; 160 above 200 on 5 of 5 matched
  eighths; 395: +0.2.
- By the rule on one run: 2 of 5 each for 160 and 200 (200 in seed 1 by 0.025).
- Seed 2's calls rest on the four-run rule added at 20:31, after the spread was seen and
  before any run ended (commits and logs agree).
- No run with a change that does nothing exists to size the paired slope's noise.

**6. Second reading (E037).** Flaw real: 15 of 15 unchanged pairs below zero. "Does not
tell" is justified. Still claimed and should not be: "only the kind less its unchanged
eighth is free of it" and "better in six runs of seven".

- The lean depends on a group's share, which differs between kind and control (p2 at
  252,000: 0.428 against 0.149).
- Six of seven is four of five eighths.
- p1's +40.2 comes from a dying control.

**7. SOUND.**

- About 40 figures match the prints; re-runs of `e036ctl.py` (both seeds), `e036on.py`
  and `e037mix.py` (p2) reproduce.
- The scripts compute what the files say.
- No pre-run line changed after results (git diff).
- Genome equals descent at the last save of all 7 carried-on runs, which E036's check 5
  left unread.

**Smallest further evidence.** The three half-holding runs carried on, line fixed
beforehand: does the kind take the second territory?

**Honest today.** A unit dividing at 160 gains in every run over its first 63,000 steps.
It reached half in 3 of 5 runs, only where its starting units stood where the water
parts, and never above 0.57. "Takes over" is not shown.

**Against C015.**

- Agree: "gains firm, takes over thin"; the mistakes table.
- Disagree: "kept by the test written beforehand" (not E031's test); "once in 40";
  finding 4, which rests on the failing control (E037: +2.39, +0.36, -0.17).

**Not checked:** the engine, the accounts, first-stretch readers re-run, `e036noise.py`,
worked figures, division times, C014.

## The lead's check of each claim, 6 Dec 2026, 10:19

The reviewer's two scripts for founders were read and re-run by the lead on the same
records (prints not kept in the repository; the lead's own count is
`fickle-lead/gen/c016founders.py`, prints `e036/c016-founders-g1.txt` and `-g2.txt`).
"Founder" means a unit living at step 63,000; its line is all its living descendants.

| Claim | The lead's check | |
|---|---|---|
| 1. Two territories, each held by one or two founders | Unchanged seed 2, step 315,000: founders 832 (column 251) 0.325, 498 (column 1) 0.298, 69 (column 502) 0.110, 677 (column 252) 0.108; two hold half. Founders with living descendants: 116, 62, 36, 23 at steps 126,000, 189,000, 252,000, 315,000 of 2,221. Seed 1, step 252,000: 596 (column 251) 0.280, 560 (column 0) 0.202, 544 (column 4) 0.125; 34 founders left of 2,194. Bands where one founder's line holds 0.9 or more: 17 of 24 and 12 of 24 | holds |
| 1. The kind holds half in the three runs whose eighth holds such founders | S160 seed 1: its founders at columns 2, 0, 4 hold 0.187, 0.170, 0.057; unchanged 596 holds 0.292. S160 seed 2, unit 0: founders 832 and 1048 (columns 251, 248) hold 0.311 and 0.157; unchanged 69 holds 0.419. p2: founder 498 (column 1) holds 0.464; unchanged 677 holds 0.409 | holds |
| 1. In p1 and p3 the kind's founders lost | p1: unchanged 69 and 1048 hold 0.305 and 0.259; the kind's best 0.084 (column 498). p3: unchanged 677 and 498 hold 0.378 and 0.365; the kind's best 0.033 | holds |
| 2. Founder 832 holds 0.325 unchanged and little in p1, p2, p3 | 0.018 in p2; not among the seven greatest in p1 or p3. Who holds the territory at column 252 differs run to run among the same few founders (832, 677, 1048), all unchanged in those runs | holds |
| 2. "1 of 40" is not odds | The 20 choices of an eighth in one seed are 20 cuts of one history, in which two to four founders decide every large share. E036 said the eighths overlap; it did not say this | holds |
| 2. Unchanged phase-eighths across 9 histories peak at 0.457 | Not checked by the lead | not checked |
| 3. E036's line is weaker than E031's test | E031 asked: a gain by the rule, the share above a half, rising over the last three saves, near and far, both seeds, at step 126,000 or 189,000. E036's line was "comes to hold half in both seeds", written before E036's runs; it does not say what it drops. At step 189,000 the 160 kind held 0.468 (seed 1) and 0.263 (seed 2) | holds |
| 4. E037 "gains on the rest in every run made" | p3's kind: 0.122 at step 63,000, 0.121 at step 315,000. The sentence is wrong for the whole length | holds; corrected |
| 4. E036's verdict and README row unamended | So | holds; dated addition |
| 4. C015 called 0.298 "without luck" | 5th of 20 | holds; dated addition |
| 4. E037 "10 to 20 at step 70,000" | The print: 10 to 17 | holds; corrected |
| 4. E036 "more divisions for each passage" as the way it gains | Divisions less passages to not living is the change in the number living; a ratio above 1 says the number rose and nothing more | holds; dated addition |
| 4. E036 "about as far ahead" | -0.19, -0.22, +0.03, -0.15 (the reviewer's -0.23 is -0.22 by the file's figures): three of four fell | holds; dated addition |
| 5. Slope above zero in 14 of 14 smaller-kind runs | The five 160 runs: the kind's share rose over its first 63,000 steps in each (0.124 to 0.276 and 0.190; 0.128 to 0.251; 0.121 to 0.163; 0.122 to 0.292). The 14 not recounted by the lead | partly checked |
| 6. Second reading: two claims to drop | The lean depends on the group's share, and the kind's share and its control's differ; six runs are four eighths of five | holds; corrected |
| 7. Genome equals descent at the last save of 7 runs | Zero units disagree at every save the lead re-ran (steps 126,000, 210,000, 252,000, 315,000 of the five 160 runs) | holds |

**Found by the lead while checking, a reading made after the results and not a test:**
the kind's part among the founders that still have living descendants.

| Run | Step 126,000 | 189,000 | 252,000 | 315,000 | The same eighth unchanged, last save |
|---|---|---|---|---|---|
| S160, seed 1 | 24 of 122 | 18 of 52 | 13 of 24 | | 3 of 34 |
| S200, seed 1 | 19 of 115 | 14 of 52 | 13 of 26 | | 3 of 34 |
| S160, seed 2, unit 0 | 18 of 117 | 14 of 57 | 12 of 27 | 10 of 15 | 4 of 23 |
| S200, seed 2, unit 0 | 20 of 117 | 15 of 53 | 13 of 30 | 12 of 18 | 4 of 23 |
| S160, seed 2, p1 | 22 of 115 | 19 of 55 | 14 of 29 | 9 of 16 | 4 of 23 |
| S160, seed 2, p2 | 17 of 122 | 12 of 56 | 11 of 26 | 7 of 14 | 1 of 23 |
| S160, seed 2, p3 | 28 of 121 | 19 of 59 | 14 of 30 | 10 of 19 | 4 of 23 |

An eighth holds about 280 founders of 2,200 at the start (0.125). In all seven runs the
kind's part of the surviving founders rises at every save, to 0.50 to 0.67 at the last.
The 16 unchanged eighths of the two seeds hold 1 to 9 of 34 and 1 to 4 of 23 at the
last save (0.26 at most). So a founder of the kind keeps living descendants far more
often than an unchanged one, in the runs where the kind's share of matter ends low (p1,
p3) as in those where it ends high. What it does not say: that those lines hold much
matter, or why they last (a line of smaller units has more units for the same matter).

**Already known and not carried into E036's test by the lead:** E026 found that all the
living descend from about 80 units standing where the surface water parts; research note
90 gave the known effect (Plummer and others 2019: with a place where water parts, the
population that selection works with is the organisms within a short length of it, and
one that moves further off has almost no chance of fixing); plan check 9 decided to
count the breeding population. E036 gave the kind to every eighth living unit of the
whole world and asked whether it came to hold half the world. That asks mostly whether
the eighth holds the few founders at the two places.
