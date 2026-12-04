# E026. The three too-easy ways of living

**Written 5 Dec 2026, before anything is built or run, and before E025's run has ended.
Step 1. Plan check 8, decision 5. Build plan B020 (a command that changes the levels of
some living units in a saved world).**

## The question

Law L9's page found three ways of living that came out easier than they should, each for
one unit alone in open water at the first trial constants: a unit that holds twice the
water grew faster at no cost; a unit with its surface shut to the least grew faster than
an open one; a unit made mostly of C kept a full store, was not digested and sank slowly.
Check 4 and check 5 carried them as things to settle before step 2, because a genome will
be given the levels that reach them. If one of them wins everywhere and without end, every
lineage goes there at once and the world has given a gift that reality charges for.

They have never been measured in a living world, or at the constants the worlds now run
with.

**In a settled population of the hand-made unit, does a unit with each of these three
changes take over from the unchanged unit, and where?**

It serves the law of heredity (which levels a genome is given, and from where each
starts). It mends nothing: what is found goes to plan check 9.

## What is built

By build plan B020, in the engine: `fe change`, which gives chosen levels to one living
unit in every K of a saved world and touches nothing else, and more columns in `fe units`
so that the two kinds can be told apart in every save. No law changes.

## The world and the runs

The settled world that E025 leaves: the trial rate 2304 with four rolls, its save at step
168,000 (if E025 does not confirm that world, plan check 8's decision 4 is taken again
and this experiment waits for it). Each run goes on from that save for 42,000 steps, about
three mean lives, with a record every 100 steps and a save every 7,000, on the corrected
engine with build B020.

In each run one living unit in eight is changed (`--every 8`), in two runs that take
different units (`--phase 0` and `--phase 4`). A unit's daughters carry its levels (law
L10; B020's test 4 confirms it).

| Runs | The changed eighth |
|---|---|
| M0, M1 | **Marked only:** nothing is changed. The listed units and their descendants are followed through the record of who came from whom. They show how far a share moves by chance |
| W0, W1 | **Twice the water:** `sw` 2,048 against 1,024 |
| P0, P1 | **The surface shut to the least:** the permeability of both halves 64 against 1,024 |
| C0, C1 | **Building mostly C:** the levels of building A, B and C set to 64, 64 and 256 against 128 each (the same total). The unit's matter is not changed; its make-up moves as it builds |

A change of `sw` doubles a unit's volume between one step and the next, in a packed
layer. Law L2 parts overlapping pieces over the following steps. The number of moves cut
short in the first 1,000 steps is reported, so that this start can be judged.

## What is read

At each of the seven saves, for the changed kind (told by its levels; in M0 and M1 by
descent) and for the rest:

- the number living and their built matter, and so the changed kind's **share of the
  living** and **share of the living matter**;
- the same shares in rows 0 to 15 and in rows 16 to 47;
- for C0 and C1, the make-up of the middle living unit of the changed kind.

And over the run: the accounts; the living matter of the whole world at each save
(whether the world stays level); moves cut short.

## The checks, each with its pass line

| # | Check | Pass |
|---|---|---|
| 1 | The accounts, in every run | The three accounts of law L5 never change; no amount is negative |
| 2 | The change did only what was asked | At step 0 of each run the changed units are an eighth of the living (within one unit) and hold the given levels; M0's start save equals E025's end save byte for byte |
| 3 | Descent and levels agree | In W0 at the last save, the units that hold `sw` 2,048 are exactly the living descendants of the listed units |
| 4 | The world stays the world | In M0 and M1 the living matter of the whole world at the seven saves stays within 1.10 |

**The verdict, fixed now.** Let `d` be the greatest change, up or down, of the marked
kind's share of the living matter between the first and the last save in M0 and M1.

- A way is **a gain** if the changed kind's share of the living matter rises by more than
  `d` in both of its runs, **a loss** if it falls by more than `d` in both, and **not
  told apart from chance** otherwise.
- A way that is a gain is run once more, one step further along the same level (`sw`
  4,096; building 32, 32 and 320; there is no step beyond a shut surface). It is **too
  easy** if the further step gains against the first step when the two are started
  together at an eighth each. That says more is better without end, which is the mark of
  a missing cost. A gain that stops is a way of living, not a gift.

## Predictions, written before the build

Every figure is carried from the lead's program for **one unit that does not divide, in a
closed world of 24 by 24 cells**, at this world's constants (scale 3, the rate 2304,
temperature changing no rate, no scattered light, no flow, not moving): its built matter
after 2,000 steps over its 300 thousand million at the start. A closed world is not open
water and one unit is not a population, so each prediction below is a direction with a
wide range, and the lead's confidence is low.

| Light, as a share of the surface's | Dissolved matter, as a share of the start | Unchanged | Twice the water | Surface shut | Building mostly C |
|---|---|---|---|---|---|
| all | all | 2.32 | 2.76 | 1.80 | 1.94 |
| all | 0.3 | 2.34 | 2.76 | 1.22 | 1.94 |
| a half | all | 0.67 | 0.66 | **1.54** | 1.02 |
| a half | 0.3 | 0.67 | 0.66 | 1.22 | 1.02 |
| a quarter | all | 0.38 | 0.40 | 0.38 | 0.48 |
| a quarter | 0.3 | 0.38 | 0.40 | **1.20** | 0.48 |

Two things in the table are not what law L9's page showed at the first constants. In full
light a shut surface and building mostly C now grow slower than the unchanged unit, not
faster. And in half light the shut unit grows where the unchanged unit wastes: an open
surface lets out the reduced matter a unit has paid energy to make, and in shade that
payment is what it cannot afford. The last line (a shut unit wasting in full water at a
quarter light and growing in thin water) the lead has not explained; his guess is that
the unit's fixed level of reduction spends its store on whatever the pool takes in.

- **Checks 1 to 4 pass.**
- **Marked:** the share of the living matter ends between 0.08 and 0.17 (from 0.125).
- **Twice the water: a gain.** Its share of the living matter ends between 0.20 and 0.60,
  most of it in rows 0 to 15. Rests on 2.76 against 2.32 in full light, a fifth faster in
  rate, and no difference in shade. The further step is expected to gain again: **too
  easy**, as law L9's page says, until the law of change of volume charges for it.
- **Surface shut:** its share **of the living** rises (to between 0.20 and 0.70) and its
  share in rows 0 to 15 falls below 0.125: it lives on in the layer below, where the
  unchanged units starve. Whether its share of the living matter rises the lead does not
  predict. If it is a gain it cannot be too easy by the rule above, since there is no
  further step.
- **Building mostly C:** the same direction as the shut surface and weaker: its share of
  the living between 0.13 and 0.40, its share in rows 0 to 15 below 0.125. The middle
  changed unit's make-up moves toward a sixth, a sixth and two thirds within a mean life.
- **Cost, as a lower bound:** 20 minutes a run on 4 threads; eight runs, two at a time,
  an hour and a half.

## What each outcome would mean

- **Twice the water is too easy.** As expected. The level of water is not given to the
  genome until the law of change of volume is written and worked; this run gives that law
  the size of the gift it has to charge.
- **A shut surface or building mostly C gains in the shade and loses in the light.** Not
  a gift: a second way of living that the laws carry, under the units that hold the
  light. The genome's levels for them can start anywhere, and the lead says so to Om,
  because it would be the first place in this world where two kinds could live together.
- **A shut surface or building mostly C takes the whole population.** Then the unchanged
  unit is not the natural starting unit of step 2, and which unit is placed at the start
  is decided again in plan check 9 with these figures.
- **Nothing is told apart from chance.** Three mean lives or an eighth is too little; the
  runs are run on before anything is concluded.

## What this does not answer

What a genome would do with the levels. A unit that changes its levels with where it is
(the lead's guess above is that the fixed level of reduction is what wastes a unit in
shade; a network could lower it). The other levels (adhesion, sealing, breaking down,
oxidising). The rate 4608 or a population limited by an element.

## Machine time

In the predictions.

## Added 5 Dec 2026, after the first four runs (M0, W0, P0, C0) were read and before the other four ended

Nothing above is reworded. The first marked run showed something the design did not
allow for, so readings are added and the further step is run in a sturdier way.

**What M0 showed.** Nothing was changed in it, and the marked eighth's share of the living
matter fell from 0.122 to 0.030. Traced by descent: every one of the 1,378 units living
at step 210,000 comes from 81 of the 1,361 living at step 168,000. All 81 were in the top
16 rows, 58 of them in columns 210 to 293, where the surface water of the two middle
rolls parts, and half the living come from 5 of them. The 3,459 divisions of the run are
spread over the whole occupied width (266 to 532 for each 42 columns, fewest in the
middle) and all are in the top 16 rows. So units divide everywhere in the top layer, but
the lines that last start where the surface water parts and are carried outward from
there. E025's own last 42,000 steps give the same (79 founders).

**What follows for this experiment.** An eighth of the living holds about ten of the
units whose lines last, so which units are taken moves a share a long way and `d` will be
large. The verdict rule stands as written. Beside it:

1. **Each changed run is read beside the marked run of the same phase**, which lists the
   same units in the same places: the number of the listed units' living descendants and
   their built matter at each save, in three places (the top 16 rows of columns 210 to
   293; the top 16 rows elsewhere; below row 16). The difference between the two runs is
   then the change and not the place.
2. **The further step of a gain is run twice with the two eighths exchanged** (phase 0 at
   the first step and phase 4 at the further step, then the other way round). The further
   step gains if its share of the two kinds' living matter at the end is over a half in
   both runs.
3. The founders of the living at the end, by where they were at the start, are reported
   for M1 as for M0.

**Predictions for the other four runs, written before they are read** (from the first
four: at step 210,000 the listed units have 69 living descendants in M0, 448 in W0, 13 in
P0 and 236 in C0, of which in the top 16 rows 8, 87, 2 and 9).

- M1: its marked share of the living matter also moves by more than 0.03, in either
  direction; 60 to 110 founders, over half of them in columns 210 to 293.
- W1 has more living descendants of the listed units than M1 at every save from 182,000,
  and at the end 2 to 10 times as many.
- P1 has fewer than M1 at every save from 182,000.
- C1 has more than M1 below row 16 at the end, and not more than twice M1's in the top 16
  rows.

## Added 5 Dec 2026, after M1 and W1 were read and before P1, C1 and the further step ended

M1 is the same run as M0 (nothing is changed in either, so the worlds are equal byte for
byte); only the listed eighth differs. Its marked share of the living matter fell from
0.130 to 0.034, M0's from 0.122 to 0.030. So **`d` is 0.096.** Both eighths fell: half
the living at the end come from 5 founders, and an eighth chosen without regard to place
holds none of those 5 about half the time.

By the rule as written, twice the water is **not told apart from chance**: its share of
the living matter rose by 0.164 in W0 and by 0.025 in W1, and the rule asks for more than
`d` in both. Beside the marked run of the same units it is ahead in both: 448 living
descendants against 69, and 145 against 40.

The rule calls for the further step only after a gain. **The further step of twice the
water is run all the same** (runs WF0 and WF1: four times the water against twice, the
two eighths exchanged), as an added run and labelled so, because the question it answers
(whether more water is better without end) is the one the law of heredity needs, and the
paired reading shows the first step ahead in both phases. Its reading was fixed above:
the further step gains if its share of the two kinds' living matter at the end is over a
half in both runs. Predicted: it is over a half in both (law L9's page: more water grows
faster at no cost), between 0.55 and 0.85.
