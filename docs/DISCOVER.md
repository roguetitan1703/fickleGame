# The discovery recorder

Built on branch `discover` (24 Nov 2026). The aim: a recorder that finds things in a world that
nobody listed in advance, says how rare each finding is across many worlds, and goes looking for
worlds unlike those already seen. It replaces the lab's hand-written list of "firsts".

## Where it lives

| Part | File | What it does |
|---|---|---|
| Detectors | `core/src/discover.rs` | Pure functions over numbers: series, fields, bags of vectors, events. No `World`, no names. |
| Recorder | `lab/src/record.rs` | Runs a world, gathers the generic inputs, runs the detectors, writes findings and sentences. |
| Archive | `lab/src/archive.rs` | Signatures, rarity, ranking, grouping of repeats, the JSON format. |
| Search | `lab/src/search.rs` | Random sampling and novelty search over settings and world codes; the long-run novelty rate. |
| Museum | `lab/src/museum.rs` | The static page and its JSON. |
| Synthetic tests | `lab/src/dtest.rs` | Planted patterns and null series for every detector. |

Commands (all `fickle-lab`, see `lab/src/main.rs`):

- `discover --world N --years Y [--w 96] [--set k=v ...] [--compare]`: one world's findings,
  strongest first. `--compare` also runs the world with no recorder and compares the fingerprint
  and the time.
- `search --worlds N --years Y [--random] [--name NAME]`: novelty search, or random sampling for
  comparison. Writes `OUT/discover/NAME.json` (default names `novelty` and `random`).
- `long --worlds 5 --years 1000`: default settings, five world codes; new kinds of finding per
  century. Writes `OUT/discover/long.json`.
- `compare A.json B.json`: distinct signatures and coverage of descriptor space.
- `museum [--museum DIR] [--from a.json,b.json] [--top 40]`: the page `DIR/index.html` and
  `DIR/museum.json`.
- `dtest [--trials 200]`: the synthetic table, also saved to `OUT/discover/dtest.md`.
  `cargo test -p fickle-lab` runs a 40-trial version with assertions.

## What the recorder sees

Everything is gathered generically; a new stock, flow or telemetry column is picked up with no
change here.

1. **Yearly series**, whole map and for each of the 40 areas (8 by 5):
   - every telemetry column (`telemetry::NAMES`): yearly mean of the four samples, fires summed;
   - every flow in the engine's books (`engine::FLOWS`): the year's total;
   - every stock the world holds (`engine::STOCKS` with role Store): held at the year's end. Pools
     are whole-map only. Boundaries and sinks are left out: their changes are their flows.
   - population summaries: number of plant kinds, effective number (1 / sum of squared mass
     shares), mass-weighted mean and spread of each of the kind's nine numbers.
   Series that never move are dropped. A series that sits at one exact value in at least 40% of
   years (most often zero: no fire here this year) is replaced by "how often it leaves that value":
   the share of the last 10 years in which it did.
2. **Fields**, once a year at mid-summer: standing water, temperature, soil wetness, soil
   nutrients, plant mass, water in the air, recent rain, groundwater, burnt ground, and for each of
   the nine numbers of a plant kind the value of whatever grows in each cell. The sea is masked;
   height is the field that "explains" edges.
3. **Populations**: plant kinds as vectors of nine numbers (eight genes and vigour) weighted by
   their total mass, every 5 years. Parent links exist in the world but the detectors do not use
   them yet.
4. **Events**: (time, place, actor vector, target vector, context vector, action code, outcome
   numbers). Empty until animals exist. The context vector (the actor's needs and surroundings) is
   an addition to the brief, used by the habit detector.

The world is advanced in 90-day steps and read only through public fields, the books and
`telemetry::measure_area` (a read-only accessor added at the end of `core/src/telemetry.rs`: the
telemetry recorder's own measurement, without its event list, which cloned the world and named
every plant kind each summer and cost about a tenth of the run). The fingerprint of a world run with the recorder equals the fingerprint of
the same world run with plain `World::run` (checked with `discover --compare`).

## The detectors

Every detector returns hits with a year, a score (1.0 = just at its threshold), a direction, a
timescale, a size and the numbers that justify it. No detector judges the first `SETTLE` = 25
years. Every series detector floors its idea of noise at `RESOLUTION` = 5% of the series' own
spread after settling, so a perfectly smooth series cannot make a tiny bend infinitely surprising.
Thresholds are the `pub const`s in `core/src/discover.rs`.

| Detector | Method | Thresholds |
|---|---|---|
| Out of range | The value passes the all-time high (or low) since settling by `RANGE_K` standard deviations of that history. Needs 30 years of history. One hit per direction until the series comes back inside. | `RANGE_K` 2.5, `RANGE_HIST` 30 |
| Change of regime | At each year, one model over the 20 years before and after: a line plus a step plus a change of slope. z-scores of the step and the slope change, error bars widened for noise that follows itself (lag-1 correlation, the larger of the window's own and one taken from the whole series' year-to-year changes). A step must also fit at least twice as well as a smooth parabola. Spread: log ratio of the median absolute misfit after and before. | step z 5.5, trend z 5.5, spread z 5.0, parabola ratio 2.0 |
| New rhythm | 40-year windows; autocorrelation of the detrended window for lags 1-10; cycle strength = a peak minus the deepest trough before it (which must be below -0.25). Onset: rhythmic now (strength 1.0, peak 0.4) and holding in two thirds of the next 8 windows, while the fully earlier window was not and at most a fifth of earlier windows were. Period change: both periods hold on their own side, differ by 25% and 2 years, and are not multiples. | `RHYTHM_ON` 1.0, `RHYTHM_OFF` 0.75 |
| New link | Year-to-year changes of two series, each prewhitened (its own lag-1 echo taken out) and clipped at 4 robust deviations; 30-year windows every 3 years; best correlation over lags -5..5. A link starts when it reaches 0.7 and still holds half a window later at the same lag, while earlier windows at that lag were mostly (90%) below 0.5 and on average below 0.35. Reports which series moves first. Pairs: all whole-map series with each other, and the telemetry columns within each area. | `LINK_ON` 0.7, `LINK_OFF` 0.5 |
| Broken forecast | A predictor fitted on the last 50 years (constant, last three values, and the value one cycle ago if the past cycles), frozen, then judged on the next 8 years: mean squared error over the fit's error. The fit's error is floored by the frozen predictor's misses over all the history since settling (95th percentile, and a third of the second-largest miss), so a third fire in an area is not news. | ratio 6.0 |
| New kind | Leader clustering of the population (heaviest first, radius 0.12 as root-mean-square difference per number, each number scaled by its range in the first snapshot), clusters above 1% of mass. Clusters are followed through time by nearest centre. Hits: a cluster appearing 0.3 or more from every cluster ever seen; a split (a new cluster next to a continuing one, both alive and no closer two snapshots later; not a return of one that died out); a cluster that lived 30 years dying out with nothing near it for two snapshots; a cluster growing four-fold to 15% of the mass within 20 years. | `KIND_R` 0.12, `KIND_FAR` 0.3 |
| New extreme body | Any number of a member with at least 0.2% of the mass passing the highest or lowest value seen in this world by 10% of the range seen so far (a number that never varied is judged against a tenth of its size). | `EXTREME_MARGIN` 0.1 |
| New shape on the map | Six statistics per field per year: bands (log ratio of the two directional variograms at 3 cells), sharp edges (neighbour differences over 4 times the median where the height differs less than its median), patches of the top tenth of values per thousand cells, the share of those in patches of 4 cells or fewer, rings (holes in top-tenth patches), and a moving front (this year's change matched to last year's change moved 1-3 cells along a compass direction, beyond the match in place). Each statistic's yearly series goes through the out-of-range test; statistics stuck at one value are not judged. | as out of range |
| New kind of interaction | Actors and targets grouped by leader clustering. For each pair of groups and action, per 10-year window: mean effect on actor and target (outcome numbers 0 and 1). Each side is a gain or a loss at 3 standard errors, nothing within 1, otherwise not judged. A sign pattern never seen before in this world, or a known one three times stronger, holding for two windows. | 20 meetings, z 3 / 1 |
| New habit | Action and context (each context number cut at the first window's thirds), share of the window's events. Below 0.2% in every earlier window, then at least 1% (10 events) and still half that in the next window. | `HABIT_ON` 0.01 |

## Findings, archive and ranking

A finding stores the world code, every setting that differs from default, the year, the area or
place, detector and kind of change, score, the justifying numbers, the series excerpt (or the
field at half resolution that year and the year before) and a sentence written from a template.
`reopen` gives the command that reruns it.

Findings of the same detector and kind of change, in the same area and within 3 years, are merged:
the strongest stays and the others are listed in its sentence ("at the same time and place the
same kind of change showed in ..."). Scores are capped at 20.

Signature: (detector, kind of change, quantities without their area, whole map or an area,
direction, size small/large (score below or above 2), timescale -/short (<4 years)/medium (<10)
/long). Rarity = share of worlds in the archive with no finding of that signature. Ranking = rarity
times the best example's score (capped at 5); repeats of a signature are grouped under its best
example.

## Search

World descriptor: for each whole-map telemetry column, stock and population summary, its level
(mean of the last 10 years), trend (slope over the second half, per century, over the mean size)
and variability (spread of year-to-year changes over the mean size); the number and spread of plant
clusters at the end; the count of findings by detector.

Random sampling: a random world code; each setting of the table (all groups but "machine" and
"periods") changed with chance 5%, drawn uniformly over its range (log-uniformly when the range
spans 20 times or more). Novelty search: the first 8 worlds are the same draws as random sampling;
then, in batches of 4 (one per core), a parent is picked by a tournament of four on novelty (mean
distance to the 5 nearest neighbours, each descriptor number a robust z-score over the archive,
clamped to +-6), and mutated: a new world code half the time, each changed setting nudged by a tenth
of its range (half the time) or reset (a fifth), and each setting drawn afresh with chance 5%.

Coverage (for comparing searches): all worlds' descriptors pooled and turned into robust z-scores,
projected on the first three principal axes of the pooled set, each cut into 6 bins over the pooled
range; coverage is the number of occupied cells (of 216). Also reported: the mean distance from
each world to its nearest neighbour within its own set.

## What it cannot see, by construction

- Anything shorter than a year in a series (they are yearly), and anything between the four
  telemetry samples or between the yearly field snapshots (a fire that starts and ends between two
  samples shows only in the flows and the fire counters).
- Changes in the first 25 years, and changes of regime in the last 20 years, rhythms that start in
  the last ~30 years, links in the last ~45, forecasts in the last 8.
- Rhythms longer than 10 years or shorter than 2.
- Links with a lag over 5 years, links between areas (only whole map with whole map, and inside one
  area), and links between a flow in one area and anything else.
- Patterns that only show in combinations of fields (a field and another field together), and map
  shapes other than the six statistics.
- Clusters in the population by anything but the kinds' own numbers; who descends from whom
  (parent links are recorded in the world but unused); mass or cover per kind as a trait.
- Interactions and habits until something produces events.
- Absolute novelty: every detector compares a world with its own past. Something present from year
  0 to the end is never "new" inside that world; across worlds it can only show in the descriptor.

## Results as built (24 Nov 2026, map 96 by 60, 150 years unless stated)

Archives: `out/lab/discover/{random,novelty,long}.json`, `dtest.md`; museum in `out/museum/`.
The machine was shared with other sessions (load 30-48 on 4 cores) throughout, so wall-clock
times below are inflated; the recorder's cost is measured in thread CPU time.

**Synthetic tests**, 200 trials each (`fickle-lab dtest`): see `out/lab/discover/dtest.md`.
Below the 90% aim: regime step 88%, forecast after a step 75%, forecast on a cycle starting in
red noise 70%, link 84%. Every false-alarm rate is at most 3.5% (7/200, the cluster split).

**Same input, same findings**: two runs of one world give byte-identical findings; the 8 worlds
the two searches share gave the same counts in both. Fingerprint with the recorder equals
without it (worlds 21, 3, 9).

**Cost** (thread CPU, worlds 21 and 3): engine about 58-61 s; telemetry samples 0.08 s; the
yearly look at fields and plant kinds 1.8 s; detection 1.1-1.4 s; together about 5%. Comparing
whole-process CPU of a recorded and a plain run gives +13 to +18%, but that comparison moves
with the machine's load (the same plain world measured 54-63 s). Detection on a 1000-year world
took 570-930 s of wall clock under that load (the forecast looks back over all past years from
every year, which grows with the square of the length).

**Real worlds, random sampling** (99 worlds; 1 crashed, see below): findings per world median
527 (155-898). By detector, median (range): out of range 95 (22-212), change of regime 254
(71-495), new rhythm 4 (0-77), new link 28 (11-60), broken forecast 136 (12-208), new kind 1
(0-7), new extreme body 1 (0-10), new shape 5 (0-19), interactions and habits 0 (no events).

**Search against random**, 100 worlds each from the same 8 starting worlds: distinct
signatures 3527 against 3153 (1.12 times); occupied cells 49 against 25 of 216 (1.96 times);
mean nearest-neighbour distance 1.887 against 1.371 (1.38 times). Novelty worlds change a median
of 28 settings against 9 for random ones (mutations add settings).

Signatures are fine: 4450 over the 191 distinct worlds, 1912 of them in a single world, 115 in
half the worlds or more. The commonest (184 of 191 worlds) are a first fire in some area showing
as the hottest temperature, the heat held and the cooling of that area leaving their range.

**Novelty rate**, 5 worlds of 1000 years with default settings (codes 21, 3, 9, 14, 77), new
signatures per century pooled over the five: 519, 382, 230, 174, 198, 95, 100, 78, 64, 66.
Findings per century stay at 1350-2390 throughout.

## Known faults found by looking at the top 25

8 of the top 25 in the museum are faults of the detectors, not events in the world:

- Patch statistics on the plant-number fields (ranks 6, 7, 9): these fields take a handful of
  values (one per kind), so the "top tenth" cut can cross one kind's value and the count of
  patches jumps (0.13 to 0.56) while the map does not visibly change.
- Sharp edges on fields with many equal neighbours (ranks 10, 12, 17, 21): bare ground or a
  single kind makes the median neighbour difference zero, the threshold falls back to another
  rule and the share of edges jumps fourfold with little or no visible change.
- Spread of a plant number when the population is nearly one kind (rank 2): the spread was
  0.0006 and became 0.002, far beyond its own tiny past but nothing in absolute terms.

Also: when all plants die, the population's mean numbers are written as 0 (rank 5 reads "mean
preferred wetness fell to 0"): the event is real, the number is not. A record past a number
that never varied (life under water stuck at 0, then 0.036) gets an inflated score.

**Engine crash found by the search**: world 384733 with `burn_share_max=0.06293` panics in
`core/src/plants.rs:303`, which clamps between `burn_share_min` (0.15) and `burn_share_max`; the
settings table allows the maximum below the minimum.
