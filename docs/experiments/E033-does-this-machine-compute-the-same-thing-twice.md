# E033. Does this machine compute the same thing twice?

**Written 5 Dec 2026, before any run. Not a test of a law: a test of the machine every
result so far was computed on (the Victus: Ryzen 5 5600H, GTX 1650 as device 0, the
processor's own graphics part as device 1).**

## What was seen

Twice on 5 Dec the card's checks (`fg all-checks`) gave one wrong fingerprint for the
same large world (1,024 by 512 cells, 8 species, 4.2 million numbers; 500 steps of
spreading; expected `ce30539dd3caa0a9`):

| When | Where in the checks | What was wrong | The machine then |
|---|---|---|---|
| 02:35, run `r` | device 1, kernel `spread_planes`, check 6 | the tenth of ten runs on the processor's graphics part gave `ab7408ff63ead62`; the other nine were right | not recorded |
| 09:0x, run `r3` | device 0, kernel `spread_planes`, check 5 | the **processor's** run on six threads gave `f2e7dd8d385ae74a`; the card's run beside it was right | at 100%: another session's job of four workers, and the lead's own programs |

Between them run `r2` (05:03 to 06:15, nothing else on the machine) passed every line.
The processor's run of that world was right in the five other places of run `r3` where
the same check computes it, and in every earlier run of the checks.

What is known of the cause:

- The run that failed at 09:0x is the engine's spreading (`engine/src/run.rs`). The
  engine forbids unchecked memory (`#![forbid(unsafe_code)]`). Each thread owns its band
  of rows; the rows at a band's edge are copied under a lock before a barrier and read
  after it. The lead read the barrier and the copies and found no order of events that
  gives two results.
- Every transfer between the card and the processor's memory in `gpu/src/cl.rs` waits
  until it is done.
- Windows' log holds no hardware error event for the last seven days. A machine without
  error-correcting memory does not log a changed bit, so this rules nothing out.
- Both faults are in the largest world the checks use, and device 1 computes in the
  machine's own memory.
- Added 5 Dec, 11:00, before any run: the machine holds two memory modules of 16 GB of
  different makes (`CT16G4SFRA32A.C8FF` and `SHL8C2666V-16GB`), both run at 3,200. The
  second one's part name reads as a module rated 2,666. If that is its rating, it is run
  above it, which is a known cause of rare wrong bits; the lead has not confirmed the
  rating from the maker's sheet. No crash of Windows or of a program of ours is logged in
  seven days; the machine has been up since 21 Nov.
- After run `r3` the failed line was rerun by itself (10:34, nothing else of ours
  running): all six lines pass, in 15 seconds.

So the code gives no way to two answers that the lead can find, and the likeliest cause
is the machine (memory or processor) under load. **That is an inference, not shown.**
This experiment is to show it or to bound it.

## The question

**How often does this machine give a wrong result for the same computation; and does it
need the graphics card's library at work in the process to do so?**

## What is run

One job at a time, `fg.exe` of pen-a2 (the build of run `r3`), no new code:

| Part | Command, repeated | What one repeat computes | Length |
|---|---|---|---|
| A | `fg cpu-check` | the large world on the processor at 1, 3, 6 and 12 threads (the card program's own processor code), each against the expected fingerprint; no card context is made | 60 minutes |
| B | `fg check --device 0 --kernel planes` | the large world once by the engine on six threads and eleven times on the GTX 1650 | 60 minutes |

For each repeat: the time, the number of other heavy processes, and every line that is
not `PASS`.

Read: the runs of the large world in each part, the wrong ones, on which threads count
or device.

## What each outcome would mean

- **A wrong result in part A.** The machine computes wrongly with no card at work: memory
  or processor. Told to the owner at once (a memory test needs a restart, which is his).
  Until it is settled every world run that a decision rests on is run twice and the two
  end files compared.
- **Part A clean, a wrong result in part B.** The card, its library in the process, or
  the processor's graphics part: the processor's world runs stand; the card's rule (a
  result counts only if computed twice with one fingerprint) already covers it, and the
  processor's run inside a card check is repeated when it disagrees.
- **Both clean** (some hundreds of runs). The fault is rarer than about 1 in the number
  of runs, or needs this morning's load. Left open and said so; the safeguards below stay.

## What already guards the results

Stated so that nothing is claimed beyond it. Each world run records the five accounts of
law L5 at every record, and they must not change: a changed number in any amount of
matter or energy shows there. E030's two runs (100 minutes each, under the load of
09:0x) held one value of the accounts over 1,261 records each. A changed position,
direction or parentage would not show in the accounts; it would be one unit of some
2,300 behaving differently once, which is far inside the luck E031 measures. Each
experiment also repeats a stretch byte for byte (E030's check 3, E031's check 5).

## Predictions

The lead has no figure to carry: 2 wrong results in some 40 runs of the large world on
5 Dec, none in the days before. Predicted, with low confidence: part A shows at least one
wrong result in an hour if the machine is loaded as at 09:0x, and none if it is not. The
load at the time of each part is recorded so this can be read.

## Machine time

Two hours, one job at a time, behind E031's runs and the builders' compiles.

**Added 5 Dec 2026, 15:33, before part A is started.** Part A is started now although a builder's test runs may go on beside it for part of the hour (the machine stood at 18% load when it was started); the number of other programs of ours running is written at each repeat, as planned. Parts A and B still run one after the other.

## Result so far, 5 Dec 2026, 16:33: part A is clean; part B is not run yet

Part A ran from 15:33:27 to 16:33:33: **223 repeats of `fg cpu-check`, every one with
its six lines `PASS` and exit 0.** Each repeat computes the large world four times on
the processor (1, 3, 6 and 12 threads): **892 runs of the large world, none wrong**, and
446 runs of the two small checks, none wrong.

The load beside it: a builder's run of the engine's tests from 15:32, then the lead's
own run of them to 16:32 (each up to 12 threads at times); the count of other programs
of ours at each repeat was 4 to 8 (6 at 174 repeats). The processor's load in percent
was read once, at the start (18%), and not after; it was not the full load of 09:0x.

By the list above this is so far "part A clean": no wrong result with no card at work
in 892 runs. The prediction (none unless loaded as at 09:0x) is neither met nor failed
by it, since that load was not there. Part B follows when the card is free.

## Result, 5 Dec 2026, 19:33: part B gave one wrong result, from the GTX 1650's run

Part B ran from 18:32:56 to 19:33:07: 217 repeats of `fg check --device 0 --kernel
planes`. **216 repeats passed every line. Repeat 127, at 19:06:11, failed check 5:**

    check 5 FAIL processor six threads ce30539dd3caa0a9 fingerprint 13f2fb6d3d772019

By the code of that check (`gpu/src/main.rs`, read for this): the first figure is the
processor's run and the second the card's. So the processor's run was right and **the
GTX 1650's run of the large world was wrong.** The ten card runs of check 6 in the same
process, moments later, were right, and so were the repeats before and after.

Counted: each repeat computes the large world once on the processor and eleven times on
the card. 217 processor runs, none wrong; 2,387 card runs, 1 wrong.

The load beside it: the lead's run of the engine's tests to 18:52, then a builder's
compiles and tests; the count of other programs of ours was 4 to 10 (8 at the failing
repeat and for minutes either side). A query of Windows' log for hardware, display
driver and memory events of the two hours returned no event.

### All of 5 Dec together

| When | The wrong run | In a process with the card's library | Runs of that kind since counted |
|---|---|---|---|
| 02:35 | the processor's graphics part (device 1) | yes | not counted |
| 09:0x | the processor, six threads | yes | 1 wrong; then 217 right (part B) |
| part A | the processor, 1 to 12 threads | **no** | 892, none wrong |
| 19:06 | the GTX 1650 (device 0) | yes | 2,387, 1 wrong |

By the list written beforehand this is "part A clean, a wrong result in part B": the
card, its library in the process, or the processor's graphics part. What the three wrong
results have in common is the largest world the checks use and a process in which the
graphics library is loaded; they come from three different places of computation, so
no one of the three devices is the cause by itself. That leaves the library in the
process or the machine's memory, and **this experiment does not separate them**: part A
had no library loaded and also less load.

The prediction (part A wrong if loaded as at 09:0x, clean if not) is not tested: the
load of 09:0x was never there.

What stands, as written before the runs: the processor's world runs (`fe`, which loads
no graphics library) stand, with their checks of the accounts and their byte-for-byte
repeats. A card result counts only if computed twice with one fingerprint, as before;
one wrong run in about 2,400 says that rule is needed and is enough for checks, and
that a long world run on the card will need its fingerprints compared along the way.
A memory test of the machine needs a restart, which is the owner's.
