# Independent review of world A (stage A), 28 Nov 2026

Reviewer ran the committed program (HEAD 04d3349) on worlds 21..24 (outside the lead's 11..20, never 101..130).
Evidence files are in this folder: `j-*.txt` (judge outputs), `scratch-patch.diff` (my throw-away test animals and
modes, built in a scratch copy only, no repo file changed). All runs: `--world a --decay on --food rate --reach on`
unless stated; 4 worlds each.

## Verdict
The reported numbers are true. The reason they pass is not the one given. World A "passes its own test" only
because the knower was given an oracle (it knows where every other animal is and yields to the nearer one). Without
that rule twelve knowers die (0.5 of 12 alive). The world is also not stationary: twelve knowers decline over three
years. The contract is not frozen-ready and ML-TASK.md cannot yet separate a learner from a lookup.

## CRITICAL

**C1. The "knower lives" admission rests on an omniscient coordination rule, not on the world being liveable.**
- Evidence (4 worlds, 21..24, knower x12, alive at day 160): reach on + yield on 12.0 (`j-knower-12.txt`);
  reach on + yield OFF 0.5 (`j-knower-reachon-yieldoff.txt`: 9 of 12 dead by day 75, deaths from day 41, reserve at
  day 40 only 2,528 kJ); reach OFF + yield on 0.25 (`j-knower-reachoff-yieldon.txt`). Neither E13 correction alone
  works; E13 applied both in one step, so the confound was invisible. Six knowers without yield: 3.5 of 6 alive
  (`j-knower-6-yieldoff.txt`, one world 0 alive); four: 4 of 4; three: 3 of 3 (reserve at the body cap).
- `knower.rs:462-463,481` yield test: it reads the positions of all living animals anywhere in the pen
  (`others`), far beyond the 12-cell sense range. No brain given `boundary.rs` Senses can do this.
- E12's own stop-line said "books decide whether world cannot feed twelve or knower is weak". With yield off the
  books say the former for independent animals (carrying capacity of independent oracles is about 4 to 5 on this
  ground, not 12). E13 chose to correct the knower and then wrote "world A passes".
- Fixed when: the admission test is run with the knower's `yields` off at the animal count the brains will get, and
  either (a) that count is lowered until independent knowers live (3 to 4 here; grazers then still mostly die:
  thrifty 0/3, grazer 0.75/3, see H2), or (b) the world is changed (not the knower) so 12 independent knowers live
  and the four scripts still separate; or the yield rule is moved into the contract as a perceivable thing.

**C2. World A is not liveable beyond one year for twelve knowers.**
- 480-day run, knower x12, worlds 21..24 (`j-knower-480.txt`): 6 of 48 dead by energy (days 172, 306, 315, 476,
  480, 480); mean reserve at day 480 12,474 kJ vs 22,519 start (world 23: 4,565). Per world the hard-season trough
  falls year on year: world 23 23.8k -> 9.8k -> ~4.5k; world 21 16.6k -> 13.8k -> 20.2k with deaths; peaks fall
  (world 23: 58k, 37k).
- So E13's "12 of 12 alive, ending at 0.92 of start" is the first year of a decline, and it is 12 oracles.
  (Also: a 480-day run costs 530 s per world against about 55 s for 160; run time grows faster than the length.)
- Fixed when: twelve independent knowers keep alive and keep end-of-year reserve at or above start over 3 years in
  at least 10 worlds, or the animal count is set from that carrying capacity.

## HIGH

**H1. Laws 3 and 4 are not built, so the contract is not freezable; ML-TASK describes something the boundary does not give.**
- `mind.rs:964-969` gives the brain `energy_need().max(0).min(1)` etc. (clipped), `body.rs:253-269`. ML-TASK s2 says
  "plain amounts (reserve, water, damage...)"; boundary gives needs 0..1, not kJ.
- The fat target still climbs with day length (`body.rs:338-348`, F 0.11 -> 0.33 of full lean). By my arithmetic
  (target 0.19 x 204.7k = 39k at day 110; 67.5k at day 135; need saturates at 1 when fat < target - 3 x basal) the
  energy reading sits at its ceiling for every animal below ~64k reserve from about day 120 until about day 160, and
  from day ~95 for the poorer ones. That is the "hunger stuck at top for weeks" law 4 names. (From code; I did not
  log the reading.)
- Tiredness changes nothing in the body (`world.rs:2236-2238`, only read by `gaps`); loneliness likewise. Law 3 open.
- E10 to E13 never mention laws 3, 4 or 7; the stage-A "done when" lists laws 1 to 8. E13 says "world A passes its
  own test as written" while stage A's other laws are unbuilt and "Om has watched all four" is not claimed.
- Fixed when: `Senses.needs` carries unclipped amounts with no climbing target (or the reading is removed), tired
  and alone either cost the body or are gone, and ML-TASK s2 is rewritten to match boundary.rs field by field.

**H2. "The world asks for more than grazing" is true at 12 animals, and by arithmetic, but borderline at low density; and the grazers are not the clean test the lead says.**
- I wrote scratch animals (patch in this folder). "Resty" = thrifty grazer that rests all through the hard season
  (year day >= 110), eating only what is in reach: alive at day 160 of 12: 0 (12 animals), 0 (6), 1.5 of 3
  (`j-resty-*.txt`). Open-only knower (knows where every standing fruit is, takes only plain take-ins, yields, rests
  when nothing pays): 12 alive at day 110 but 0.25 at day 160, reserve 11k at day 110 (`j-knower-mode-open.txt`).
  So a script the lead did not write, still with no handling, dies at 12: the hard season (open food a fifth of
  growing-season supply, 50 days) needs a reserve that open food cannot bank. This part of the claim holds.
- By the books: open supply 13,100 kJ/day vs 12 x 1,232 resting = 14,784. Open-only cannot feed twelve even at 100%
  efficiency. It is crowding plus the hard season that kills grazers, not a script quirk. But at 3 animals the
  existing grazers live in 1 of 4 worlds, resty 2 of 4 (reserve 2 to 3k at the end): the test fails to separate at
  low density, so it must be used at the exam's real animal count only.
- Fixed when: the admission test records, for each script, the density at which it first lives (curve over 3, 4,
  6, 12 animals) and the exam's count is chosen from that curve with the knower's yield off.

**H3. The knower's margin is thin and has no slack; the combination of ways is needed, no single route lives.**
- Knower x12 with modes (scratch, yield on): all ways 12.0; no tools 7.5; no bare ways 5.25; plain takes only 0.25
  (`j-knower-mode-*.txt`). Each subset fails at day 160 with 1.4k to 4k reserve at the end.
- Six knowers hit the body's fat cap (163,775 kJ) by day 110: the world is either wasteful or empty depending on
  density, with a cliff between 4 and 6 independent animals. A learner will meet this cliff, not a gradient.

## MEDIUM

**M1. Is it still a hand-built puzzle with one answer? Largely yes.** What an animal must do: take every guarded
food (tree fruit by hindlimb strike 30% of intake, grubs by jaw strike or push 18%, kernels and tubers with a stone
or stick, hoppers/leaves/stand fruit plain), bank about 60k kJ by day 110, then sit through the hard season on
about 280 kJ/day of income (`books-s11.txt`: stand fruit and tubers only; kernels exhausted by day 120). The key per
food is still a hardness/height threshold in `materials.rs` (law 9 is later). Different "ways" are the same
strategy (collect all, rest) with different parts; the real choices are how much to bank and spatial partitioning.
Time is not scarce: knowers rest 1,295 to 1,334 min/day in growing seasons (moving 71 to 129, handling 36 to 67) and
1,400 to 1,419 in the hard season (`books-s11.txt`, E13 also). HAND-DAY's principle 0 ("time is what is scarce")
does not hold in the built world; the lead concedes the knower only. Open: whether a finder (not an oracle) spends
the day; unknown.

**M2. The knower is an unrealistic ceiling.** It walks over the whole `w.blocks` list (`knower.rs:470`) and knows
contents of every nut, tuft and hive. Its numbers say what an oracle can do, not what a learner should be expected
to approach; ML-TASK s5 "read against the knower" will mislead agents.

**M3. Single start.** Judge A runs one year from year day 0 (spring) only. The old judge had three starts. Start
in the hard season or autumn is untested.

**M4. No general matter/energy ledger check.** Law 1 "check stays" is a tuber check only (kit-check line about the
tuft pushed off its patch). `kit-check` has 49 pass lines and none that totals food spawned = eaten + decayed +
remaining. Decay books are counters, not asserted. The dead and eaten leave no matter (`world.rs:2280-2300`): no
carcass or leavings exist, so law 2's "leavings... the dead rot" is vacuous. Held things never decay
(`world.rs:1892`, only `Place::Ground` decays), a small loophole.

**M5. Predictions: E13 was partly retrodiction.** It was written after E12's books pointed at the cause, with the two
fixes already chosen; a 12/12 result against "9 or more" is a weak test. E10's stop line (grazer under 4) was
reached and the build continued ("food change stands"), stated openly but not honoured as written. The lead's model
of scripts was wrong in E10, E11, E12 (three of five predictions on the central object missed): honest reporting,
but the pattern is a signal that the design is being fitted until the check passes.

## LOW

**L1. Colour and smell are bare category ids with collisions** (`materials.rs`): colour 3 = wood, bark, nut case,
rotten pulp; smell 7 = bark, wood, tough stalk; smell 6 = rotten pulp (harm 0.0002) AND pale flesh (poison
0.015/g); colour 4 = kernel and grub; smell 1 = flesh = every other animal. Treated as amounts they mislead; treated
as one-hot they are labels, against "nothing carries a name or a kind". Same in every world seed, so a table keyed
on them passes any new seed.

**L2. Perception order leaks id.** `mind.rs:703-707`: things within reach are sorted by (distance, thing id); creation
order shows through equal distances. Caps 24+8+1 are still arbitrary (E13: 6.7% of decisions at limit).

**L3. state_hash ignores mind state, plant phases and hive/patch timers** (`world.rs:2323-2428`); repeatability
checks rely on things/creatures only (kit has saveload checks for minds; fine).

**L4. The tool's refusal of sealed worlds is a flag** (`judge.rs:129-146`, `--sealed`); any agent in the repo can pass it,
and the knower, `meet.rs` and the world code are readable.

## Q7. Is ML-TASK.md fit to hand to an agent now? No.
Missing: the frozen contract (H1); changed worlds and the sealed set (nothing in `judge.rs` runs a changed world or
a frozen-learning pair; measure 2, 3 grid, 4, 5 do not exist in code; the grid promised in WORLD-AND-MEASURES s5.3
"printed in this document" is not printed); the budget (s6 blank); a density fixed by C1; mention of the yield rule.
Ways to pass with no learning: (1) "inborn numbers" learned in the building worlds then frozen (s4.4) allows an
offline-fitted lookup keyed on colour and smell ids (L1) to live in every seed of the same world; (2) "clear the
grazer by a clear margin" is any animal that lives, since all grazers die; (3) the hand-written audit (item 5) is
the lead reading code, with no seeded perturbation to expose it; (4) without changed worlds, "never trained on a
world" cannot be checked; (5) an agent can copy the oracle's what-if logic from `knower.rs`/`meet.rs` (the code
rule forbids it, nothing enforces it); (6) at 12 animals, living depends on the oracle (C1), so a pure individual
cannot be asked to clear a bar its measuring tool needs a rule to clear.

## Checked and sound
- Fingerprints: `hash --days 5` = 7893a699eac57686 (matches LOG E7 and kit); `hash --world big --days 20 --seed 1`
  d39a6674758b4538 and `--minds net --days 5` d21914cf7fc02c27 are identical to a build of commit 9244ea6 (before E10)
  in scratch, as is big seed 2 with table; settings-off reproduces the old pen.
- `kit-check`: 49 pass, 0 fail.
- Judge A on 21..24: knower x12 12/12, reserve at 160 mean 20,710 (0.92 of start, min 0.74); random 0; idler 0;
  grazer 0; thrifty 0 (alive at 110: 4.25 / 4.5); six knowers (yield on) 6/6 at the fat cap, 120k at day 160.
  The lead's table holds on worlds not used.
- Calendar reads `settings.cal` everywhere I checked (`world.rs:725`, season, day length, temperature); decay,
  `lain` counter, wet-pulp rows, hang_max are consistent with the documents; settings off is bit-identical.
- Food by rate: stand cycle, 20 kJ each, 120 stands checked by kit; knower's what-if agrees with acts.
- The honest parts of the log: E9 and E11(b) predictions made and met, misses in E10 to E13 printed with figures.
