# Check 17 against the plan: after the kind on every second unit

**6 Dec 2026, 18:55. Plan check 16 set this one for after E039 is read. It is read
whole. Counts first.**

## Where the plan says we are

Step 1 of seven. The promise to the owner: before any run in which units change by
themselves, a hand-made slightly better unit is shown to take over.

## Counts

**Laws written as arithmetic: 13 of about 17. Built and merged: 13. Final for one
machine: 12.** Unchanged since check 16.

**Experiments: 39 written, 38 run.** E039 is read whole (four runs, sixteen stretches,
two seeds). E038 is on paper and is not to be run yet.

**The lead's predictions since check 16: 1 right, 6 wrong, of 7.** E039: the checks
right. Wrong as written: the kind's lead at step 126,000, its part of the founders, the
number of runs at 0.9, the rise of its lead, the number living, and a stretch's time.
Four of the six are wrong by one run or one seed, and in three of those four the kind
did more than predicted.

**The engine and the card:** unchanged since check 15 (build B027).

**The machine:** at 14:05 on 6 Dec it ran out of memory (55,768 MB committed of a limit
of 57,029 MB) and both chains stopped; they were carried on at 14:10 from the finished
saves. It has not been restarted since 21 Nov. No memory test yet (it needs the owner's
restart). Free disk at 18:52: D: 2.9 GB, C: 3.5 GB.

**Started since check 16.** Decided there: E039. Not decided there: a reading of what
fills both drives, at the owner's request (nothing deleted by it); the removal of 186 of
the lead's own saves of E036, to make room; one check and two guards added to E039's run
script (the test unchanged).

## Did we do what check 16 decided?

| Decided | Done |
|---|---|
| 1. The promise is not kept; the lead's sentence is withdrawn and told; no self-changing run | Told on 6 Dec, twice. None started |
| 2. E039, with lines and predictions before any run | Done. Its first start was not valid (the lead's mistake, below) and it was run again |
| 3. The reviewer's run is not made now, and is looked at again after E039 | Not made. Looked at again in decision 4 |
| 4. B028 released, to start when a place is free after E039's chains; E038 unstarted | Not started: no place has been free. E038 unstarted |
| 5. The five rules for tests | (a), (b), (c) kept by E039's design; (d) the lead `g` was tried on the unchanged run first; (e) the files were searched for the founders, and not for what is known of the chance that a better kind fixes (below) |
| 6. No further kind, no mechanism | Kept |

## What was found

E039, whole, in `docs/experiments/E039-the-smaller-kind-on-every-second-unit.md`.

1. **All six checks pass** in all four runs.
2. **At step 315,000:**

   | Run | Living | The kind's share of living built matter | Half-world at 252 | Half-world at 0 | Founders with living descendants: the kind, the rest |
   |---|---|---|---|---|---|
   | `H1e` | 4,099 | 0.996 | 1.000 | 0.992 | 16, 1 |
   | `H1o` | 3,470 | 0.601 | 0.636 | 0.567 | 17, 4 |
   | `H2e` | 3,920 | 0.805 | 0.799 | 0.811 | 17, 4 |
   | `H2o` | 4,269 | 1.000 | 1.000 | 1.000 | 17, 0 |

3. **The kind's lead** (the mean log odds of the two complements of a seed) rose from
   step 126,000 to step 315,000 by **+1.305** in seed 1 (+1.200 to +2.505) and by
   **+2.145** in seed 2 (+0.865 to +3.010, with `H2o` held at 0.99 from step 252,000).
4. **By the lines written beforehand:** "takes the world" (0.9 or more in all four
   runs) is not met; "goes on gaining and has not taken the world" (+1.0 or more in both
   seeds) is met. For that outcome the file wrote: "takes over" is neither said nor
   denied, and the runs are carried on and read the same way.
5. **In all four runs** the kind's part of the founders rose from 0.50 to between 0.81
   and 1.00, and the kind holds more than half of the world at every save from step
   105,000.
6. **In one run of the four the kind's share fell after step 126,000.** `H1o`: 0.734,
   0.703, 0.628, 0.601, while its part of the founders rose (0.64 to 0.81). The rest's
   four founding lines hold 0.399 of that world. Seed 1's +1.305 is the mean of a run
   that rose by 3.22 and this one, which fell by 0.61.
7. **In `H2o` no unit of the rest is living from step 294,000.** In no run of E036 or
   E037 did the kind hold more than 0.57 of a world.

## The lead's mistakes since check 16

| Mistake | Found by | What changes |
|---|---|---|
| E039's first start gave the dividing gene the value 160, the size the kind is named for; the kind's value is -13,410. The changed units broke into fragments. 69 minutes of both places were lost | The owner's question "what is happening", then the lead's reading of the records | The run script checks the changed gene before any step; a command's values are taken from the earlier run's script; a chain's first records are read within ten minutes (memory "check a run at its start") |
| The run script went on to the next stretch after a stretch had failed, and emptied one listing | The memory failure at 14:05 | A stretch that does not end is set aside whole and the chain stops; a listing is written beside and moved when whole |
| The owner was told "51.3 GB committed" without being told it is memory and not disk, and was told the page file "had grown" when its size had not been measured before the failure | The owner's two questions | Corrected to him the same day. A machine figure is given with what it measures, and an inference is said as one |
| E039's first line asks for 0.9 or more in all four runs. Note 90 holds Kimura's formula (as Plummer and others 2019 give it) and the finding that this world's breeding population is some tens of units; by both, a better kind starting at a half is not expected to fix in every run. The lead searched the files for the founders and did not carry this to the line | The lead, on reading the result | The line stands as written and is not reworded. What a result under it means is read with that (below). Rule 5e is kept as a search for what is known of the outcome a line asks for, as well as of the thing it stands on |

## Readings

Readings, not findings.

- **What the files hold on the chance of taking over.** Note 90, item 14, from Plummer,
  Benzi, Nelson and Toschi 2019 (read by the lead on 5 Dec, through a fetch tool):
  Kimura's chance that a kind starting at a share `f` fixes is
  `(1 - exp(-sNf)) / (1 - exp(-sN))`, with the effective size where `N` stands. From a
  half that is below 1 unless `s` times the effective size is large. The formula is not
  carried to our world (check 9: here the place is inherited); its direction is. By
  that direction a better kind is expected to take most worlds and not every one.
  E039's four runs do not contradict that, and four are too few to show it.
- **What the lead has not read.** How an advantage of one kind over another is shown in
  real experimental populations: by what measure, from what starting shares, over how
  many replicate populations, and whether fixing in every replicate is asked of it.
  Note 58 says, from secondary pages, that replicate populations moving the same way is
  the evidence used for selection over drift. By rule 9.2 nothing is decided on that
  until a primary source is read.
- Nothing new was read for this check.

## Decided (the lead; Om can overrule)

1. **The promise is not kept.** By E039's file "takes over" is neither said nor denied.
   No run in which units change by themselves starts. Unchanged.
2. **E039 is carried on, as its file wrote before its runs:** `H1e`, `H1o` and `H2e`,
   four more stretches of 63,000 steps, to step 567,000, read the same way. `H2o` is not
   carried on: no unit of the rest lives in it and copying makes no errors, so nothing
   in it can change. A run stops at the end of the stretch at which one kind has no founder
   with living descendants. What is said at step 567,000 is written into E039's file,
   with predictions, before the first stretch starts. **After that the lead does not
   carry these runs further without the owner.**
3. **Both places go to those runs** (`H1o` in one chain; `H2e`, then `H1e`, in the
   other). **B028 starts when the first chain ends.** Check 16's decision 4 stands.
4. **The reviewer's run is not made.** E039 put its question where both kinds stand at
   the founding places, and `H1o` and `H2e` carried on answer more of it.
5. **One reading is ordered now**, since it takes no place on the machine: research
   note 94, on how an advantage is shown and measured in real experimental populations
   and in the systems that evolve programs, and on the chance of fixing from a given
   starting share where the breeding population is small and has structure. The lead
   reads its primary sources before anything is proposed from it. **The promise's
   wording is the owner's.** The lead proposes nothing on it until the carried-on runs
   and the reading are both in, and then says what any proposed line drops.
6. **Disk.** E039's 64 saves kept inside the records are removed (each has its listing
   of units and its genomes; the records, the starts and each stretch's end file are
   kept), and
   the carried-on stretches remove theirs once listed. Nothing else is deleted. The six
   folders of the earlier approach (about 24 GB on D:) wait on the owner's answer.
7. **No further kind is built or scanned, and no mechanism is added.** Unchanged.

## Counted, as the plan asks at every decision point

Revisions of the specification since check 16: none. Versions of the starting genome: 5,
unchanged. Hand-made units tried for the promise: 5 kinds, unchanged. Searches over a
parameter to meet a criterion: none new. Code changes after a no: none. E039 is carried
on once, in the way its file wrote before its runs; decision 2 ends that.

## Against the vision

Only the world and the unit are built, and nothing scores a unit. In four worlds where
both kinds stood at the places that found the world, the smaller kind's part of the
founding lines rose in every one; it holds all of one world and 0.996 of another, 0.805
of a third and rising, and 0.601 of the fourth and falling. As a reading: selection
among the few units at the founding places acts, and with so few lines chance is large
beside it. Step 2 would start a change from one unit, not from half of them. E039 does
not test that, and its file says so.

## What Om should know

- **E039 ended at 18:48 and all its checks pass.** The unit made to divide smaller ended
  with 99.6%, 60%, 80% and 100% of the living matter in the four worlds.
- **By the test written beforehand the result is "goes on gaining, has not taken the
  world".** Your promise is not kept yet, and the test does not deny it either.
- **One of the four worlds went the other way** after its first stretch: 73% down to
  60%.
- **Next, as the test's file said before the runs:** three of the runs are carried on
  for the same length again, on both places of this PC, about four and a half to seven
  and a half hours. After that I bring you the result and do not extend it again by
  myself.
- **My mistakes today:** a wrong value at the first start (69 minutes of both places
  lost, found when you asked), and telling you the page file "had grown" without having
  measured it.
- **Six of my seven predictions were wrong as written.**
- **D: has 2.9 GB free.** I remove 1.5 GB of my own saves of today's runs. The six old
  folders (about 24 GB) wait on your yes.
- **`main` is still behind**; the push hook refuses.

## Next plan check

After E039's carried-on runs are read, or at the owner's word, whichever is first.
