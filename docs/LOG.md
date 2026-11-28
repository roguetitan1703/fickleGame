# Experiment log

One entry per experiment, newest last. Rules in `PROGRAMME.md` section 0a.

## E1. Does the old mind's gain from pen training repeat? (28 Nov 2026)

**Question.** One training (starting draw 4301) lifted the old mind from 9.25 / 5.60 / 10.30 to
11.68 / 11.82 / 11.45 animals alive of 12 at winter's end on worlds 61 to 100. Is that the
method or one lucky run?

**Prediction, written before the runs.** Four more trainings (draws 4311 to 4314, 60 generations,
same command) each end above 10.5 alive on every start day on worlds 61 to 100. I expect all four
to find the same way of living (rest share above 0.8 in days 1 to 30).

**Stop line.** If two or more of the five trainings end below 9 on any start day, the claim "pen
training fixes the old mind" is withdrawn and the training, not the brain, is studied next.

**Result.** Not yet in.

## E2. Can the pen tell a brain from a trivial one? (28 Nov 2026)

**Question.** Where do the existing simple minds stand on worlds 61 to 100: `forager`, `plan`,
`c3d` as written and `c3d` bred (`pen/genomes/c3d-bred-v3.txt`)? And is a mind that only rests
and eats what is in reach enough to live the year? (That last one must be built; it is a floor,
not a candidate.)

**Prediction.** forager and plan under 3 alive on every start day; c3d as written under 1; c3d
bred 2 to 4, as on worlds 1 to 10. If the rest-and-eat floor keeps 9 or more alive, the pen as it
stands does not ask enough of a brain and the judge is mended first.

**Result.** Not yet in.

## E3. Small network trained in the pen, first fair trial (28 Nov 2026)

**Question.** Does the 289-weight network, bred from nothing with a pen life in its score, learn
to live? Started before this log existed, so its prediction is written at generation 34, with
its score then 0.26 and visible to me: that is a weakness of this entry.

**Prediction.** By generation 150 the best score passes 0.6 (the instinct tree's level).

**Stop line.** If the best score is under 0.45 at generation 150, one longer trial of 600
generations with a population of 48 is run; if that also ends under 0.6, the form is retired.

**Result.** Not yet in.

Note on E3, added the same day: N1 chooses among the kit's five options and cannot strike, push,
grip or release. Whatever E3 shows is about that small form, not about networks.

## E4. A network in place of the old mind's table (28 Nov 2026)

**Question.** If the old mind's table of beliefs is replaced by a network that learns in life
(`CANDIDATES.md` 37), with nothing else changed, does the animal live as well?

**Instrument.** Besides animals alive: the mean size of the error of the guess of each need's
change, per ten-day block, for `table` and `net` on the same worlds. This says whether the network
learns at all, apart from whether the animal lives.

**Prediction, before any run.** Unbred, on worlds 61 to 100, `net` ends within 2 animals of
`table` as written (9.25 / 5.60 / 10.30) on each start day. Its guessing error falls by half
between days 1 to 10 and days 21 to 30. I hold this loosely: a network may forget rare events
(a meal) under many common ones (a rest), and then it does worse.

**Stop line.** If unbred `net` keeps under 3 alive on every start day, no breeding is done; the
error record is read first to see whether it failed to learn or learned and chose badly.

**Then.** Five trainings of its 36 settings, as E1, and the comparison is spread against spread.

**Result.** Not yet in.
