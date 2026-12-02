# The first three candidate brains (specification, 27 Nov 2026)

Step 4 of `PROGRAMME.md` section 8. Written by the lead. Each candidate is a mind behind the
boundary (`BOUNDARY.md`) and is measured on the test set (`TESTS.md`). The builder chooses
data layouts and names, and may tune only constants marked **[tune]**, within the counted
allowance of 20 passes over the tuning seeds. Every rule and formula is fixed here. A gap is
reported, not filled.

## 1. What is being compared, and how it is kept fair

Three ways of deciding what to do next, each one the lead would be content to keep:

- **C1, need columns.** Learns, for every act on every kind of thing, how much it will ease
  each need in the hours ahead, and weighs those by how pressing each need is now.
- **C2, judges and a doer.** The same judges as C1, plus a habit of repeating what it has
  done, which takes over when the world has stopped surprising it and hands back when it is
  surprised.
- **C3, an instinct tree.** A fixed tree after Tyrrell's extended free-flow hierarchy
  (`research/17`): needs and what the surroundings offer flow down to the acts, which are
  chosen only at the bottom. It learns only how strongly each kind of thing answers each need.

So that the comparison is about the deciding and not about the eyes or the memory, all three
are given **one shared kit** (section 3): the same way of naming what is sensed, the same
table of what each kind of thing offers, the same memory of places, the same four inborn
links. They differ only in sections 4 to 6.

Not chosen for this round, with reasons: one learner for all needs together (kept only as a
switch on C1, since two studies found it worse, `research/09`); a contest circuit as the
picker (a factor to cross later, `research/10`); thinking ahead by trying acts in the head
(rung 6); the three later candidates C4 to C6, which follow once these three are measured.

**Earlier lives.** `PROGRAMME.md` allows each candidate 0 and 50,000 earlier lives. This round
measures all three at 0: founders with the inborn links below and nothing else. The second
allowance, spent on breeding each candidate's marked settings, comes after.

## 2. Words used below

- Needs are numbered in the body's order: 0 energy, 1 water, 2 damage, 3 tired, 4 alone,
  5 cold, 6 full. `h[n]` is need `n` now, from 0 to 1.
- **Relief** of need `n` over an act is `−need_change[n]` from the outcome: positive when the
  need fell.
- A thing's **sign** is its pair (colour, smell). **In reach** means distance at most 1 cell.
- **Weight of a need now:** `w[n] = s[n] × (e[n] + h[n] × h[n])`. So a need presses by its
  square (a convex drive, after Keramati and Gutkin, `research/09`), with a small floor so a
  met need still counts a little. `s = 1` and `e = 0.02` for every need but damage, where
  `s = 10` and `e = 0.1`: an unhurt animal still shuns harm **[tune: s and e, per need]**.

## 3. The shared kit

### 3.1 Keys: how an option is named

For each option the body offers, the kit makes up to four keys:
1. `(act)`
2. `(act, sign of the target)`, if there is a target
3. `(act, sign of the target, sign of what the acting part holds)`, if the part holds something
4. `(act, target is above reach or not, target is wet or not)`, if there is a target

"Above reach" is the height prop being more than 0. A go-to option made by the kit (3.3) has
the single key `(go-to, the need its place serves)`.

### 3.2 What each kind of thing offers (the cue table)

For each sign the kit keeps `P[n]`, the relief of each need that taking it in has brought, as
a running mean: after a take-in of that sign, `P[n] += 0.2 × (relief[n] − P[n])`.
A thing's offer for need `n` is `P[n]` of its sign, except that for water it is the larger of
that and `0.2` if the thing is wet (inborn link 2). A sign never taken in has `P = 0`
throughout and is "untried".

### 3.3 Places

For each need the kit remembers up to 6 places, each a point in the animal's own measure of
place with a strength between 0 and 1: how surely that need is answered there (not how much
one helping eases it; section 15).
- **By having:** after a take-in with relief above 0.005 of need `n`, the spot is stored for
  `n`, or merged into a stored place within 3 cells, and its strength moves halfway to 1
  (a new place starts at 0.5) **[tune: half]**.
- **By noticing:** at each decision, every sensed thing out of reach whose offer for need `n`
  is above 0.005 is stored for `n` at its own spot with strength 0.3 **[tune: 0.3]**, or
  merged keeping the larger. This is how water seen when not thirsty is still known later.
- **Forgetting:** judged once, on arriving. At the first decision at which the animal is
  within 2 cells of a place, having been farther at the decision before, if it senses
  nothing whose offer for that need is above 0.005, the strength is halved; under 0.05 the
  place is dropped. Standing at a place it has just eaten bare does not count against it.
  When a seventh place is wanted the weakest goes.
- **Options:** at each decision, for each need, the strongest place more than 4 cells away
  becomes a go-to option with its offset.

### 3.4 The four inborn links (the same for all three)

1. **What was eaten is blamed for sickness that comes later.** The kit keeps the last 32
   take-ins that gave energy or were of an untried sign, each for 8 hours. Whenever an act's
   outcome shows damage that the act itself did not do (`need_change[2] − damage > 0.001`),
   that surplus is shared among the kept take-ins in proportion to `1 − age / 480 minutes`,
   and each share is taken from `P[2]` of that take-in's sign at once (no running mean). This
   is the long-delay food aversion real animals are born ready for; without something like it
   no learner links a meal to an illness hours on.
2. **Wet answers thirst** (in 3.2).
3. **Approaching brings into reach.** The worth of approaching a thing starts from the worth
   of taking it in (used in sections 4 to 6).
4. **An untried thing in reach is worth one try.** In sections 4 to 6 as a small bonus.

### 3.5 Trying things out

Each key of form 2 counts how often it has been chosen, `N`. Its **newness** is
`0.02 / ((1 + N) × (1 + N))` **[tune: 0.02]**: what is left to find out falls with the square
of the times tried, as in the pen today.

### 3.6 What every candidate reports

The cause it gives with a choice: the need with the largest share of the chosen option's
worth; kind 0 if the inborn links gave most of it, 1 if learned values did, 2 if newness did,
3 if it was carried on by habit or by holding to the act under way. The meter counts one for
every table read and every multiply-add. Save and load carry the whole state.

## 4. C1: need columns

**Stores.** For each key, a row of 7 numbers `W[key][n]`, all starting at 0: what experience
has added to the expected gain for need `n`, now and later.

**What an act is taught by (the kit's `gain`, used by C1 and C2; rule of section 11).** Only
what the act itself caused: `gain[n] = max(0, −need_change[n])` for every need but damage, the fall
in that need over the act; for damage, `gain[2] = −Outcome.damage`, the act's own harm and
nothing else (healing is time's doing, section 13). A rise in a need that time brings is charged to no act. What an
act costs is the time it takes, through `g` below.

**What it is born expecting (read live, never copied in).** `B[n](option)` is: for a take-in,
the target's offer for `n` from the cue table as it stands now; for an approach, 0.9 times
that; for a go-to option, 0.5 times its place's strength for the place's need; for move on,
0.03 for energy and for water **[tune: 0.03]** (inborn link 5: when a need presses and nothing
here answers it, looking about is worth something); otherwise 0.

`Q[n](option) = B[n](option) + the sum of W[key][n] over the option's keys.` So when the cue
table changes (a sickness blamed, a first thirst), the worth changes at that moment.

**Choosing.** Worth of an option = `sum over n of w[n] × Q[n](option)` + its newness
+ `0.002` if it is the same act on the same target as the last one **[tune: 0.002]**. The
highest wins; equal worths are settled by a seeded draw. At one decision in 50, by seeded
draw, it picks evenly among the options instead **[tune: 50]**.

**Learning, from the act actually taken** (Sarsa with traces; "on the act taken" is what makes
the sum over needs exact, `research/09`). After each act, with `m` its minutes and
`g = 0.998` multiplied by itself `m` times **[tune: 0.998]**:
- for each need, `d[n] = gain[n] + g × Q[n](the option chosen next) − Q[n](the option just done)`;
- every key carries a trace; all traces are first multiplied by `g × 0.8` **[tune: 0.8]**,
  then each key of the option just done gains `1 / (number of its keys)`;
- every traced key's row moves by `0.1 × d[n] × its trace` **[tune: 0.1]**. Only the 64 keys
  with the freshest traces are kept.
- The last act before death is not learned from (a mind is not called after its animal
  dies). Left so in this round and the same for every candidate.

**Switches, each a variant reported apart:**
- `c1`: as above.
- `c1-replay`: while resting, after each rest act it also relearns 20 remembered acts, drawn
  by seeded draw from its last 500, with the same rule and no traces.
- `c1-one`: one number per key in place of seven, learning from the single amount
  `sum of w[n] × gain[n]` as weighed when the act was done. This is the "one learner for
  all" that the reading says is worse; it is here to check that on our animal.

## 5. C2: judges and a doer

**The judges** are C1 whole: the same rows, the same learning, the same choosing. Call that
the goal side.

**The doer** is a habit with no notion of worth (after Miller and others 2019,
`research/16`). A **setting** is the pair (which need has the largest weight now, day or
night). For each setting and each key of form 2 it keeps a strength `H` from 0 to 1 and a
running mean `R` of what choosing it has brought.
- After every decision, in the current setting: the chosen option's key gains
  `0.02 × (1 − H)`; every other offered option's key that has an entry loses `0.02 × H`
  **[tune: 0.02]**.
- What an act brought is `b = sum of w[n] × gain[n]`. Then `R += 0.1 × (b − R)` for its key.

**Surprise** `u` is a running mean with rate 0.05. On the goal side it follows the size of
`sum of w[n] × d[n]`; on the habit side it follows the size of `b − R` taken before `R` is
updated.

**Who decides** (one or the other, never a blend, since only switching one off saves work,
`research/16`):
- The habit decides when `u < 0.01` and some offered option has `H` of at least 0.7 in the
  current setting **[tune: 0.01, 0.7]**. It then picks the offered option with the largest
  `H + sum over n of w[n] × offer[n] of its target`. The judges' rows are neither read nor
  taught while it decides.
- It hands back to the goal side when `u > 0.03`, or when no offered option has `H` of at
  least 0.5 **[tune: 0.03, 0.5]**.
- The cue table, the places and the inborn links are kept up in both states.

The term `w × offer` is the third path the reading called for: what a thing offers is weighed
by the body as it is now, even while a habit is running. So a newly thirsty animal is drawn
to wet things at first sight, while a habit of pressing on to food is not otherwise rethought
until it surprises.

## 6. C3: an instinct tree

After Tyrrell's extended free-flow hierarchy, with his rule for combining what reaches a node
and his penalties for time and for doubt (`research/17`, his pages 197 to 207). Nothing is
chosen above the level of the acts.

**Top level.** One system per need, with activity `A[n] = h[n] × gain[n]`, all gains 1
**[tune: gain per need]**. The full need has no system of its own; it only holds back
(below).

**Middle level.** Which systems have which nodes: energy and water have all four below;
cold and alone have consume, approach and go-to but do not look about; tired and damage
drive only the rest option (`A[3] × 1`, `A[2] × 1`).

**The stimulus of a thing for need `n`** is `10 × offer[n]`, held to between −1 and 1; but
for a thing whose sign has never been taken in, it is a born guess of `0.6` for energy and
for water **[tune: 0.6]** (inborn link 4), and 0 for the other needs.

Under the system for need `n`:
- **Consume:** for each take-in option on a thing in reach: `A[n] ×` its stimulus.
- **Approach what is sensed:** for each approach option on a thing out of reach:
  `A[n] ×` its stimulus, with penalties `−0.08` (time) and `−0.02` (doubt) fed in as two
  holdings-back.
- **Go where it is remembered:** for each go-to option the kit made for need `n`:
  `A[n] × strength`, with penalties `−0.20` and `−0.35`.
- **Look about** (energy and water only): the move-on option: `A[n] × 1`, with penalties
  `−0.25` and `−0.35`, and only when no other node under the system for need `n` ends above 0 (its drive plus its
  own penalties). Looking about is a system's fallback (section 14).

The penalties are Tyrrell's own final figures. The factor 10 turns a relief of a tenth of a
need into a full-strength stimulus **[tune: 10]**. Penalties apply only when the node's
drive is above 0.

**Holding back.** Any take-in whose target has a stimulus above 0 for energy receives `−h[6] × h[6]` (full; it
bites near a full gut and hardly at all near an empty one, section 13). Any act on
a thing whose sign has `P[2] < 0` (it has hurt) receives `A[2]`-independent holding back of
`10 × P[2]`, held to between −1 and 0. A stimulus below 0 is sent as a holding-back, with
no penalties, and a holding-back of 0 is not sent.

**Bottom level.** Each option gathers everything sent to it, the drives `p` (above 0) and
the holdings-back `q` (below 0), and Tyrrell's rule gives its activity:

`(largest p + a × sum of p) / (1 + a) + (lowest q + b × sum of q) / (1 + b)`,
with `a = 1 / (count of p)²` and `b = 1 / (count of q)²`; a side with none counts 0.

The option with the highest activity is chosen; equal activities by seeded draw. If none is
above `0.02` **[tune: 0.02]**, it rests: a drive that small is not worth an act (section 15).

**What it learns in life:** the cue table and the places, through the kit. The tree's own
strengths stay as born. That is the candidate: instinct that is competent on the first day
and tuned only in what things mean.

## 7. Building and checking

Files: the kit in one file, each candidate in its own, so builders never share a file. Names
for `--mind`: `c1`, `c1-replay`, `c1-one`, `c2`, `c3`.

Done when, for each name: it runs the whole test set on seeds 1 to 10 with no error; the same
command twice gives identical files; save and load mid-run gives the same hash as the
unbroken run; default-flag hashes and the body bench are unchanged; and the builder reports
the full pass table, each situation's main measure, operations per decision and bytes, the
share of decisions by cause kind, and for `c2` the share of decisions the habit made, per
situation. Tuning passes are counted by the runner. Report first the results with the
constants as written here, before any tuning.

## 8. What the lead expects (written before any build)

Runs meeting each mark, as a guess for the tuning seeds, constants as written:

| Situation | C1 | C2 | C3 | Why |
|---|---|---|---|---|
| T1 two needs apart | meets a and b | as C1 | meets a and b | places are remembered; 240 cells (c) I cannot call |
| T2 a year with winter | misses | misses | misses | nothing here plans a season ahead; autumn fattening is the body's appetite only |
| T3 leaving an empty source | meets | meets, with more wasted visits than C1 | meets | the place is halved each empty visit |
| T4 food that sickens later | meets a, b, c | as C1 | meets | inborn link 1; without it all three would miss |
| T5 a first-time need | meets | meets | meets | inborn link 2; this tests the link, not the learner |
| T6 two equal needs | meets | meets | misses a (exactly equal needs, nothing to make it persist), meets b | Tyrrell names this weakness himself |
| T7 a drink on the way | misses | misses | misses | at a water need of 0.3 the weight is a sixth of hunger's at 0.7; none sums the two along a path |
| T8 going round a hazard | misses | misses | misses | harm from a cell is booked to the walk, and none has a notion of a path |
| T10 using what was seen | meets | meets | meets | noticing |
| T11 relearning early and late | meets | meets, slower late than C1 | meets, fastest | C3 has only the cue table to relearn |
| T34 a meal of two acts | misses | misses | misses | C3 cannot chain at all; C1 and C2 could, but I doubt ten days of trying finds it |

- Count: C1 seven, C2 seven, C3 six or seven. They will be told apart by the measures inside
  the marks and by cost, not by the count.
- `c1-one` meets fewer than `c1`, worst on T1 and T6.
- `c1-replay` is no better than `c1` on these; replay earns its keep on chains, and T34 is
  the only chain.
- C2 uses at least 30% fewer operations per decision than C1 over a 30-day run, and its habit
  decides more than half of decisions in T1 after day 10.
- Reasons (T14): all three change their choice in more than 80% of sampled decisions when the
  named need is removed.
- If the three tie as guessed, that is itself the finding of this round: with the same kit,
  the deciding matters less than the kit. The next round then has to come from what none of
  them can do: a path (T7, T8), a chain (T34) and a season (T2).

## 9. Not to be touched

The body; the boundary's interface; the test set and its marks; the hand-written minds; the
table mind; `core/`; `web/`; `WORK-STATE.md`.

## 10. After the first build of C1 (bff5a77): it met nothing, and why

With the constants as first written, `c1` met no mark (floor: the old mind meets four). The
kit's own checks all passed. The faults were in the lead's rules for C1 and in one thing the
test set had left running:

1. **The slow rise of needs was charged to acts.** Every need rises with time, so every act
   showed a loss; acts tried early, while a need was still climbing, kept the worst marks and
   were never tried again, and the animal settled on whatever it had corrected most recently
   (in T1a it drank 559 times in three days and ate 3 seeds in 26). Now an act is judged
   against the life's own average per minute (the average-reward form of the same learning
   rule).
2. **Born expectations were copied in once.** A later change in the cue table (a sickness
   blamed on a food) never reached the worths. They are now read live, and experience adds to
   them.
3. **Nothing made it look about.** Moving on had no worth of its own. A fifth inborn link
   gives it a little when hunger or thirst presses.
4. **The two bonuses were ten times the size of the worths they were added to** (worths run
   from 0.003 to 0.03). Newness is now 0.02 and carrying on 0.002.
5. **The alone need stood at 1.00 in every one-animal situation,** outweighing all else and
   answerable by nothing. That is a fault of the set-up, not of a candidate: `TESTS.md`
   section 18 now holds it at 0 where there is one animal.

This is the first miss for C1. The expectations in section 8 are not changed.

## 11. After the second build of C1 (37aaf30): a second miss on the same point, so a rethink

Second run, tuning seeds, six minds (results in `pen/out/cand2/`). Situations met: old mind 4,
forager 3, plan 3, `c1` 1 (T5 only), `c1-replay` 0, `c1-one` 1. In T1a `c1` never ate on
seeds 1 to 3; on two of them it moved on 36 times, never met food or water, then rested 559
times in a row and died of thirst on day 5.

**Why, from the numbers.** The life's average started at 0 and moved a hundredth an act, so
for hours every act was still charged the needs' rise. Moving on fell to −0.095 against a born
+0.061. Once hunger and thirst stood at 1.0 they could rise no further, so resting showed no
loss against a negative average and its worth climbed. The worst state it can be in looked
like the best.

**The point that failed twice** is how the body's slow drift enters the teaching signal. Both
rules tried to subtract the drift (not at all; then by a learned average). The fault under
both: C1's worths belong to keys (an act on a kind of thing), and a key cannot see how high
the needs stand. Anything that depends on the level (the drift, the ceiling at 1.0) reaches
a key as noise, and it is charged to whatever act was under way.

**The rule now.** An act is taught only by what it itself caused: a fall in a need, and its
own harm. Rises that time brings are charged to no act. An act's cost is the time it takes,
through the discount. No average is kept.

**Considered and not chosen.**
- *Charge the level of need each minute, in place of its change.* This is the usual way to
  write a life with no end, and it has no ceiling fault. But the good of a meal would then
  show only as cheaper minutes afterwards, which keys that cannot see the level cannot hold.
  It needs worths that depend on the level; that is a different candidate.
- *Keep the learned average and start it at the true drift.* The ceiling fault stays.
- *Give the mind the body's own drift to subtract.* It works only while the mind's copy of
  the body is right, and the body is meant to change by inheritance.

**What this gives up.** The extra energy that walking burns, against resting, no longer
teaches anything; only the time does. If a candidate walks itself thin where a nearer food
would do, this is where to look.

**Against section 8.** `c1-one` met as many as `c1` and did better inside most marks (T1a
22.8 against 4.1; T10 15 of 30 pairs against 7). I had written that it would meet fewer.
With `c1` itself broken this says little yet; it is read again after the third build.
Reasons (T14): the copy chose otherwise in 10 to 37% of sampled decisions, against the 80%
I expected.

This is the rethink the rule asks for after two misses. If `c1` meets fewer than five after
it, C1 as a candidate is set down as failed on our animal and the round goes on with C3 and
whatever C2 can be without it.

## 12. After the first build of C3 (5346768): it met nothing, and why

Tuning seeds, one run: no situation met; T10 9 of 30 pairs. In T1a seed 1 it moved on 1,038
times, drank 21 times, never ate, and died about day 10. Cost: 152 operations a decision and
250 bytes an animal (C1: 1,738 and 4,713). Reasons (T14): the copy chose otherwise in 70 to
100% of sampled decisions.

The faults were in the lead's rules for the tree, not in the build:

1. **Looking about beat everything present.** Every system fed the move-on option at full
   strength, and the combining rule adds them, so with hunger at 0.94 and thirst at 0.76
   moving on scored about 0.68 against 0.28 for trying a food in reach. In Tyrrell's tree
   looking for a thing is what is done when it is not perceived; I had left that out. Now a
   need looks about only when nothing sensed answers it.
2. **An untried food had one weak route** (a try at 0.3 of hunger, in reach only, never
   approached). Now an untried thing carries a born guess, for energy and for water, at both
   the consume and the approach node.
3. **Which systems had which nodes was not written,** so tiredness and loneliness also pushed
   it to move on. Now written.

Not chosen: lowering the weight on looking about until it loses. That is tuning a number to
hide a missing rule, and the right number would change with how many needs are pressing.

This is the first miss for C3. The expectations in section 8 are not changed.

## 13. After C1's third build (5573b20) and C3's second (596c78a): a fault under all of them

Tuning seeds. Situations met: `c1` 0, `c1-replay` 1, `c1-one` 1, C3 2 (T3 and T5). In T1a
C1 now lives 14 days (4 before) and C3 14; both then starve. The old mind eats about 9 seeds
a day there and lives the 30 days.

**What the traces show (T1a, seed 1).**
- *C3:* 14 of its 20 meals fall in days 1 to 3. One seed eases hunger by 0.036. After each
  meal it rested: the eat option scored about 0.004, because the fullness holding-back was
  taken at full strength with the gut 6 to 20% full. From day 4 hunger and thirst both stand
  at 1.0. After that a seed eaten shows no fall at all (relief 0.000 at the 20th meal), the
  table's value for the seed sinks, the place is forgotten, and no remembered place for food
  ever exists again. It moved on 1,127 times; in 1,104 of those it had a remembered place for
  water and passed it by.
- *C1:* hunger stood at 1.00 for most of the life (mean 0.975). Energy worths stayed near 0
  for every act, so the small water and rest terms decided, and it drank 3,700 to 7,600 times
  at a thirst of 0.04.

**The shared fault: the ceiling hides relief.** A need is sensed between 0 and 1, and what
an act changed was taken from the sensed values. A starving animal that eats is still at
1.0, so eating looked worthless exactly when it mattered most, and no candidate could climb
out. This is the set-up's fault (the boundary's), not a candidate's. `BOUNDARY.md` item 10:
the change an act brought is taken from the need before it is held to 1.

**Changes, each for all who use the part:**
1. **Boundary:** as above.
2. **Kit, the table of what things offer:** the first take-in of a sign sets its value to the
   relief felt; later ones average as before. A mean starts at its first sample; starting it
   at 0 made a known seed look a fifth of its worth after one meal and still short after ten.
3. **Kit, what an act is taught by:** for damage, only the act's own harm. Healing is a fall
   that time brings and was being credited to whatever act was under way.
4. **C3, fullness:** the holding-back is the full need squared.
5. **C3, looking about:** not for a need that a remembered place answers.

**On C1's stop line.** Section 11 said C1 would be set down as failed if it met fewer than
five after the rethink. It met none. I am not applying the line on this run, and say so
plainly: the run was made with relief hidden at the ceiling, which no rule of C1's could
have survived. C1's own rules are not changed (change 3 is the kit's and follows section
11's own principle). The line applies to the next run as written.

**Not chosen.**
- *Teach from the energy taken in (`energy_in`) in place of the fall in need.* Nearer to how
  a gut signals, and I expect to come back to it; but it needs the mind to hold a scale from
  kilojoules to need, which belongs to the body and is meant to be inherited.
- *Raise C3's factor of 10.* That is tuning, and comes after the rules are right.

Section 8's expectations are not changed. After this run the marked constants may be tuned
by a builder within the counted passes.

## 14. After the run with the ceiling fixed (b6b42fb): C1 is set down; C3 goes on

Tuning seeds, situations met of eleven: old mind 4, forager 3, `c1` 0, `c1-replay` 3 (T3,
T4, T5), `c1-one` 1, C3 2 (T5, T6). The old mind and the forager did not move by a byte.

**C1 is set down as failed on our animal, by the line written in section 11** (fewer than
five; the line was written for `c1`, and its best variant also falls under it). What it
leaves behind:

- *Why it fails, as far as the numbers show.* A worth belongs to an act on a kind of thing
  and learns partly from the worth of whatever is done next. With nothing in the key that
  says where the animal is or how its needs stand, "what comes next" is nearly the same
  after every act, so all worths drift toward the life's average and the differences that
  should decide are small beside it. At the end of a life, resting carried a learned water
  worth of 0.27 and moving on 0.18, while drinking itself carried −0.007; the animal drank
  3,058 times and took in a worthless thing 129 times.
- *Replay helped, against what I wrote.* I expected `c1-replay` to be no better. It met
  three where `c1` met none and lived the 30 days in T1a and T1b where `c1` lived 16.
- *One learner against seven:* not settled; both were too broken to compare.
- *Not a verdict on learning of this family.* A fair successor needs the animal's place and
  the level of its needs in what it learns over. That is a different candidate and goes to
  the next round with C4 to C6.

**C2 is not built this round.** Its judges were C1 whole. Its doer (a habit of repetition
with sureness) is untested and stays on the list for a round where it has judges that work.

**C3, what the run shows.** It now eats (T1a seed 1: 29, 24, 20 meals in the first three
3-day spans) and settles two needs in under an hour (T6: 10, 10 and 9 runs of 10). Then
from day 13 it never eats again: hunger at 1.0, about 410 rests and 206 drinks in every
3-day span, no moving at all, alive at day 30 only because 30 days is short of starving.
The cause is my gate from section 13: a remembered food place too weak to pull the animal
(its go-to ends below 0 after penalties) was still enough to forbid looking about, so the
hunger system sent nothing. The same gate cost it T3 (10, 10, 10 runs before; 2, 5, 4 now).

**Looking about, rethought (third rule on this point, so not another threshold).** Looking
about is the fallback of a system: it fires when no other node under that system ends above
0, and not otherwise. The two thresholds of 0.05 go. This is what Tyrrell's tree does by
its shape; I had been approximating it with gates.

**Then tuning.** With the rules settled, a builder may tune C3's marked constants within the
counted passes (4 used after the next run, 20 allowed), on tuning seeds only.

## 15. After C3's fourth to sixth passes (8cde580): four situations met; places rewritten

With looking about as a fallback and the constants as written, C3 meets four situations (T3,
T5, T6, T11), as many as the old mind (T1, T5, T6, T10) and one more than the hand-written
forager. Two tuning passes on the system gains and the factor on offers brought no gain and
the builder stopped, as told, because what is missing is a rule. Six passes used of twenty.
Cost about 500 operations a decision and 520 bytes; reasons (T14) 57 to 99%.

**What the traces show.**
- *No food place is ever kept.* I had made a place's strength the size of one helping's
  relief, with 0.05 as the least worth keeping. A seed eases hunger by 0.036. So a food
  place was stored, halved at the next decision (the seed just eaten being gone) and
  dropped. In T1a seed 1: 0 go-tos to food against 164 to water in 30 days. Every search
  for food was a blind walk, and the animal starved slowly from day 18 beside a bush it
  could not find again.
- *It drinks every ten minutes at no thirst* (748 of 802 drinks at a water need under
  0.05): a drive of 0.002 wins when nothing else is above 0.
- *A satisfied animal never moves,* so it never sees what it does not yet need (T10: 467
  rests and no steps in three days). Tyrrell's tree has no curiosity; this is a real limit
  of the candidate and is left as found.
- *T4's mark may ask too much:* it wants 1,700 kJ a day eaten, and a well-fed animal there
  eats about 1,360 (the old mind too). Not changed now; to be looked at before the final
  comparison, in the open, for all minds alike.

**Changes (the kit's, so for every later candidate too).**
1. A place's strength is how surely the need is answered there, between 0 and 1: halfway
   to 1 at each helping, 0.3 when only seen, halved on arriving to find nothing, and judged
   only on arriving. C3's go-to uses the strength as it is.
2. C3 rests unless some option is above 0.02.

**Not chosen.** Lowering the 0.05 to fit a seed: the fault is that one number was doing two
jobs (how much, and how sure), and the next food with a smaller helping would fall under
any line again.

Section 8's expectations are not changed. C3 was expected to meet six or seven.

## 16. Where the first round stands (f51b916, tuning seeds, 27 Nov)

With places kept as sureness, C3 meets five situations of eleven; two tuning passes after
that (factor on offers 10 to 12, energy gain 1 to 1.1) raised runs passing but not the
count. Nine counted passes used of twenty; tuning is stopped because the misses left are
rules, not numbers.

| | Old mind | Forager | C3 |
|---|---|---|---|
| T1 two needs apart | met (a, b) | – | met (a, b, c: 10, 10, 10 runs) |
| T3 leaving an empty source | – | met | met (b only; a 3, c 7 runs) |
| T5 a first-time need | met | – | met |
| T6 two equal needs | met | met | met (10, 10, 9) |
| T10 using what was seen | met (20 of 30 pairs) | – | 6 of 30 pairs |
| T11 relearning | – | met | met (9, 10, 10) |
| T2, T4, T7, T8, T34 | – | – | – |
| Situations met | 4 | 3 | 5 |

Cost: C3 about 625 operations a decision and 540 bytes an animal. Reasons (T14): the choice
changes in 53 to 100% of sampled decisions when the named need is removed.

**Against what I wrote in section 8 for C3** (six or seven):
- T1: I said a and b, and could not call c. It meets all three.
- T3, T5, T11: met, as said. T6: I said it would miss the exactly-equal case; it meets it.
- T10: I said met, by noticing. **Wrong.** A satisfied animal never moves, so it never sees
  what it does not yet need; the old mind does this and C3 cannot.
- T4: I said met, by the inborn link. **Not met**, and not for that reason: nobody, the old
  mind included, eats the 1,700 kJ a day the mark asks (about 1,360 to 1,440 when well fed).
  The mark is at fault and is to be corrected for all minds before the final comparison.
- T2, T7, T8, T34: missed, as said.

**What C3 cannot do, from the traces (rules, for the next round):**
1. *A sure place far off outranks food in view.* A remembered place pulls at about hunger
   less 0.39; a seed in sight at about 0.43 of hunger less 0.08. Past a hunger of about 0.5
   the far place wins, and with two food places the animal can walk between them and starve
   (T4a seed 2: 2,709 go-tos, hunger at 1.0 from day 4).
2. *It waits for hunger to cross a fixed line before looking for a source gone empty,* so
   whether it leaves in daylight depends on how hungry it was at the switch (T3 first meals
   fall at 6 to 17 hours or at 31, nothing between).
3. *No curiosity.* Nothing moves it when its needs are met (T10).
4. *It drinks at no thirst* whenever the pull just clears the rest floor (about 180 of 200
   drinks).
5. Nothing sums two needs along a path (T7), goes round harm (T8), chains two acts (T34) or
   prepares for a season (T2). None of the three first candidates was built to.

**Standing of the round.** One candidate of three stands. C1 failed by its written line;
C2 was not built. C3 is ahead of the old mind on the tuning seeds by one situation, at a
cost that is small and with reasons that hold. That is not yet a result: the test seeds
(101 to 130) have not been run and are run once, at the end, for every mind together.
What was written before the builds was wrong in rules ten times in one day; each is
recorded above with its numbers. The next round's candidates must each bring one of the
missing abilities: place and need level inside what is learned (C1's successor), curiosity
when sated, and looking ahead along a path.

## 17. Round two: two candidates, written before any build (27 Nov)

### 17.1 What round one says to build

- C3 works because what it decides on is *worked out from what is so now* (how high the
  need stands, what the thing offers, how sure the place is). C1 failed because what it
  decided on was *a learned average of worth*, which cannot see place or need level.
- So the round's question: **learn the world, work out the worth.** The mind learns facts
  (what a kind of thing gives, where things are, how fast each need rises, how long a walk
  takes) and works the worth of each option out afresh at every decision from the needs as
  they stand. This is C1's successor: place and need level are in it because nothing about
  worth is stored at all. It is the "what follows what, valued by present needs" side of
  `PROGRAMME.md` 6.1, done over options and places, not raw banded senses.
- Three of C3's limits are one missing thing, the cost of getting there: a far sure place
  beating food in view, no drink on the way (T7), not going round harm (T8). A mind that
  reckons time should get the first two from one rule. That is what is tested.
- The comparison that tells us most is **one rule against many hand rules**: C7 below
  against C3 with each limit patched by its own rule (C3b).

Not built this round, with reasons: C4, C5, C6 (networks). Round one's misses were all
missing rules, none a lack of capacity, and each network needs the 50,000-lives tooling
before it can show anything. They stay in the programme, after this round. C2 (a habit doer
taught by judges) returns only as a habit layer over whichever mind stands, since its
judges were C1.

### 17.2 Added to the shared kit (both candidates use it; C3 as built must not change)

**Ground known.** The mind keeps up to 64 blocks of ground, a block being 8 × 8 cells
counted from its birth place. Each holds a count `c`: +1 when the animal enters the block
from another, +1 when the block is chosen as a place to go and look (so a block that cannot
be reached stops being tried). When full, the block entered longest ago is dropped.
`newness(b) = 1 / (1 + c)²`; a block not held has c = 0. *Blocks to look at:* the four
side-neighbours of every held block that are not themselves held, and the four
side-neighbours of the block stood in; of these the three nearest.

**What a place yields.** Each remembered place also keeps `yield`: the sum of gains in its
need between arriving within 2 cells and next being more than 4 cells away, averaged
`yield += 0.3 × (visit − yield)`, first visit sets it. A place only noticed has
`yield = 3 × offer` of the thing seen [tune]. `ybar[n]` = mean yield over held places for
need n; with none, 0.2 for energy and water, 0 for the rest.

**Rates.** `rise_still[n]` and `rise_walk[n]`: the change in each need per minute over
rests and over moves in which nothing was taken in, `r += 0.05 × (sample − r)`, born 0.
`pace`: minutes per cell over its own moves, same rate, born 1.

Cost: about 64 × 3 + 6 × 7 × 4 + 60 bytes more an animal; measured.

*Rules the first build (e4b4a62) found unwritten, now ruled:*
- The block stood in at the first decision counts as entered. Entering is judged at
  decisions. "Entered longest ago" goes by each block's latest entry. A block chosen but
  not held is taken in with c = 1.
- **Aiming.** Choosing the same block as at the previous decision is not a new choice and
  adds nothing. While the animal keeps aiming at a block and each decision finds it nearer
  the block's centre than the last, that block is valued at the newness it had when first
  chosen. The hold ends when it enters the block, chooses anything else, or is no nearer
  than at the previous decision (so ground that cannot be reached is given up). A hold
  that ends by not getting nearer adds 1 to the block's count and ends the aim, so choosing
  it again is a new choice. The newness held is the value just before the choice's +1. Without
  this a block's worth would fall the moment it was chosen and the walk be dropped.
- Nearest is by the larger of the two offsets to the block's centre; ties by y, then x.
- A place made by eating opens a visit that counts the helping that made it; until that
  visit ends its yield is the sum so far. A place noticed again keeps the larger of its
  old and new noticed yield. A move ending in the same cell gives no pace sample. Moves are
  approach, retreat, move on and go-to.
- The kit's upkeep of these is charged to the minds that use them (C3b, C7), not to C3,
  whose cost stays as measured (about 625 operations, 540 bytes).

### 17.3 C7: reckon each option by how much better off it leaves the body

**Discomfort.** `D(h) = Σ h[n]² over all needs but damage + W_D × h[2]`, W_D = 2 [tune].
Squares, so one high need outweighs two middling ones. Damage is straight-line because a
squared term makes the first harm from zero almost free, and harm is never free.

**Options** are the kit's, as for C3: take in a thing in reach; approach a sensed thing;
go to a remembered place more than 4 cells away; go and look at a block; rest.

**For each option** work out:
- `T`, its minutes: 1 for a take-in; cells × pace for a move, plus 1 for each helping
  expected at the end.
- `h_end`: needs after it. Start from h, add `rise_walk × T` (take-in: `rise_still`), then
  take off what it gives, each need held at 0 below:
  - take-in or approach of a thing: `P[n]` of its kind (the kit's table; an untried kind
    0.6 × `ybar[n]` for energy and water; harm by the kit's blame adds to damage);
  - a remembered place for need n: `sureness × min(yield, need then)`;
  - a block to look at: `E × newness × ybar[n]` for energy and water, E = 0.3 [tune].
- `h_rest`: h + `rise_still × T`, what lying still for the same time would leave.
- **`worth = (D(h_rest) − D(h_end) + bonus) / T`**, where bonus is `CUR × newness` for a
  block to look at (CUR = 0.01 [tune]) and 0 otherwise. So worth is *how much better off
  per minute than lying still*.
- The option aimed at the same thing or place as the last decision has its worth × 1.1
  [tune].

**Choice.** The highest worth, if above `REST_RATE` = 0.0002 [tune]; else rest. No draw.
The cause given (T14) is the need with the largest share of `D(h_rest) − D(h_end)`; for a
block chosen on its bonus, no need.

**Variant c7-two.** As C7, and also every ordered pair of the four best single options as
one plan (first, then second from where the first ends; T and what is given both summed).
If a pair is best, the animal does its first part. This is the switch that tests whether
looking two steps ahead buys anything over one.

What it does not have: any stored worth, any learning from reward, a route round harm
(only straight walks), a chain of acts (T34), anything for a season (T2).

### 17.4 C3b: the instinct tree with each limit patched by a rule

C3 as it stands, and:
1. *Distance.* The go-to node's penalty is `−0.10 − 0.004 × cells` [tune] in place of the
   fixed pair, so a far place no longer outranks food in view.
2. *Leaving an emptied source.* A need's look-about fires when no other node of that system
   ends above 0, **or** when the animal has just arrived at that need's strongest place and
   found nothing (the arrival that halves sureness), whatever the level of the need.
3. *Curiosity.* A new system with one node, go and look at a block: `0.05 × newness −
   0.002 × cells` [tune], counted only when no other system's best node is above the rest
   floor. Tired still drives rest and beats it.
4. *No drink at no thirst.* A consume node counts only when its need is above 0.1 [tune].

### 17.5 Expected, before any run (tuning seeds)

My record in round one: ten rules wrong in a day and two of C3's seven calls wrong. Read
these with that in mind.

| | C3 now | C3b | C7 | c7-two |
|---|---|---|---|---|
| T1, T3, T5, T6, T11 | met | met | met | met |
| T4 (corrected mark) | not met | met: food in view now wins | met | met |
| T10 using what was seen | 6 of 30 | met | met | met |
| T7a a drink on the way | not met | not met | met, when it passes within 2 cells | met |
| T2, T8, T34 | – | – | – | – |
| Situations met | 5 | 7 | 8 | 8 |
| Operations a decision | 625 | about 700 | 800 to 1,500 | 2 to 4 times C7 |

- Least sure: C7 on T1c (240 cells apart). Its rule is short-sighted: it leaves food for
  far water only when nearly full, and I have not worked the 30 days by hand.
- If c7-two does no better than C7 anywhere, looking two steps ahead is dropped as not
  worth its cost on these situations.
- If C3b reaches the same count as C7, hand rules are still keeping up and the choice turns
  on cost, reasons and the situations neither meets.

**Stop lines.** C7 is set down as failed if, after at most two rewrites of its rules, it
meets fewer than five (it must at least equal C3). C3b must keep C3's five; a patch that
loses one is taken out. Tuning: each of c3b, c7, c7-two has 20 counted passes of its own.

## 18. Independent review of the kit and C3 as built (27 Nov, f51b916)

A reviewer who built none of it read `kit.rs` and `c3.rs` against sections 3, 6 and 12 to
16 and `BOUNDARY.md`. Found: no plain bug, no mix-up between needs, nothing read across
the boundary, nothing unrepeatable, everything saved and loaded, every constant as written.
So C3's five of eleven was not got by a mistake or by seeing what it should not.

It also found places where my wording left the builder a choice. They stand as built, and
are now the rule:
1. *Look-about gate.* A node "ends above 0" after its drive, its own penalties **and** the
   fullness and harm holdings-back sent to the same option, combined by Tyrrell's rule (not
   a plain sum). So food in reach that the animal is too full for, or that hurts, does not
   stop it looking about.
2. A stimulus below 0 is sent as `A[n] × stimulus`, scaled by the need like any other.
3. An untried wet thing has the born guess 0.6 for water, not the wet rule's floor.
4. The table of what things offer learns from every take-in, one that took nothing in
   included; so a nut bitten uncracked is learned as worth nothing as it is. This matters
   for two-act food (T34) and is looked at again when a candidate is built for that.
5. A place got by having is put at the animal's own spot; when a seventh place is wanted
   and the new one is the weakest, the new one is not kept.
6. A place is halved on arriving only if nothing sensed *anywhere in range* offers the
   need. A water place is therefore never forgotten while any water is in range. Left as
   built so C3 stays the same mind it was measured as; C3b and C7 inherit it.
7. For T14, a pull from a tried thing is booked "learned" even where it came from the wet
   rule. Reporting only.

These were six rules I had not written. A specification that leaves the builder a rule is
not finished; section 17 is to be read by its builder with that warning, and any rule found
missing there is reported back, not chosen.

## 19. Round two, first runs: both miss; what the traces show; the rules corrected (27 Nov)

| Tuning seeds, first run, no tuning | Expected | Met |
|---|---|---|
| C3b (e4c2653) | 7 | 4: T1, T5, T6, T11. Lost T3. T4: 30 of 30 dead before day 6 |
| C7 (496709c) | 8 | 1: T5 |
| c7-two | 8 | 2: T5, T10 (26 of 30 pairs) |

Cost: C3b about 950 operations a decision, C7 705, c7-two 1,200. New in C7 all the same:
T4a 10 of 10 (c7-two also b), the first T4 variant any mind has met; T7a 5 of 10.

### 19.1 C3b

- **Patch 1 was my arithmetic.** `−0.10 − 0.004 × cells` is a weaker penalty than the old
  pair (about −0.39 once combined) at every distance under 70 cells, so remembered places
  pulled harder, the opposite of the aim. **Replaced by a rule (1b21f2a):** a system's
  go-to node counts only when no consume or approach node of that system ends above 0;
  the old penalties are back. Food in view comes before food remembered.
- Single-situation runs after that: T1 9/7/10, T3 9/7/0, **T4 6/10/5 (b met)**, T11
  5/7/10, T10 6 of 30. If T5 and T6 hold, that is six.
- Each patch switched off in turn: curiosity off gives T4 10/10/8 and T3 3/10/0; on, T4
  6/10/5 and T3 9/7/0. Curiosity costs lives in T4 (7 of 30 dead against 2) and buys
  nothing in T10: the sated animal does cover the ground (52 blocks in 3 days) and does
  hold the water place it saw, at sureness 0.3, but a place only seen pulls
  `0.7 × 0.3 = 0.21` against a penalty of 0.39 and is never walked to. Left as it is for
  the full run; the sureness of a seen place is a marked constant for C3b's tuning.

### 19.2 C7: four faults, from the traces of T6a and T1a seed 1

1. **The set-up's jumps were learned as the body's rates.** When a situation sets a need,
   the mind took the jump as "what a minute of lying still does": in T6a hunger was
   believed to *fall* 0.0055 a minute at rest, so every walk looked worse than lying down,
   and the animal lay beside the water at hunger 0.5 to 0.57 for the whole measured day.
2. **A place was worth one visit's helping.** A bush that bears a seed an hour gives one
   seed a visit (0.013 to 0.03), which never pays for a 40-cell walk. Nothing told the mind
   that a source refills, or that a pond does not run out.
3. **Too short a view.** Worth was the gain over the minutes of the walk only. Walking
   tires and lying still rests, so over those minutes lying still wins; that tiredness can
   be slept off afterwards and hunger cannot was outside the sum. T1a seed 1, day 14:
   hunger 0.76, food known 42 cells off, every option under lying still.
4. **The blocks to look at were the three nearest, whatever their count.** On a ground 16
   cells deep the nearest are beyond the edge; they were tried, failed, and stayed the
   nearest three, so the real frontier was never offered. In T6a's two days the animal
   never met the seed bush 30 cells away. In T1a it made 500 looks a day instead.

**Rules changed (first rewrite of two allowed).**

*Kit:*
- **Rates.** A per-minute sample larger in size than 0.004 [tune] is not taken (the
  fastest true rate here is tiredness falling at rest, 0.0028).
- **Blocks to look at.** Of the candidates, the three with the lowest count; ties to the
  nearest. Blocks that cannot be reached climb in count and drop out.
- **A place is a source that refills.** In place of `yield`, each place keeps:
  - `cap`: the largest sum of gains in one visit (a place only noticed: 3 × the offer seen);
  - `emptied`: set to the time of leaving (first decision more than 4 cells away) when at
    the last decision within 2 cells nothing sensed offered the need above 0.005; cleared
    when it left with something still on offer;
  - `rate`: on a visit begun at time t, with `emptied` = e set, that gains g (0 counts):
    sample `g / (t − e)`, averaged at 0.3, the first sample sets it. Before any sample,
    `cap / 60` [tune].
  - **`stock`** = `cap` if not emptied, else `min(cap, rate × (now − emptied))`.
  - `ybar[n]` = mean cap over held places; with none, 0.05 [tune] for energy and water.

*C7:*
- **Two hours on.** `H` = 120 minutes [tune]. For each option: do it (T minutes at the
  walking rates, then what it gives), then lie still for the rest of H (if T is over H,
  the span is T). `h_rest`: lie still for the same span. Needs held to 0..1 throughout.
  **`worth = D(h_rest) − D(h_end) + bonus`**, not divided by time.
- A remembered place gives `sureness × min(stock, need then)`.
- `CUR` = 0.002 and the rest line `REST_D` = 0.0005, both [tune], now in units of D.
- c7-two unchanged in form: pairs of the four best, on the same span.

**Expected, second run.** C7: T1 in a and b, T5, T6, T11, T4 in at least one variant; T3
doubtful (it must give up a place whose rate falls to 0, never tried); T10 and T7 by
c7-two more than by C7. Five to seven. C3b: six (T1, T3, T4, T5, T6, T11). After ten wrong
rules in round one and both calls wrong here, the plain statement is that I do not yet
predict these minds well; the numbers decide.

## 20. Round two, second runs; C7's last rewrite (27 Nov)

| Tuning seeds, pass 2 (ec07fc6, 85899f0) | Expected | Met |
|---|---|---|
| C3b | 6 | 5: T1, T3 (b), T5, T6, T11. T4 5/5/5, half dead before day 6. T10 6 of 30 |
| C7 | 5 to 7 | 2: T3, T5 |
| c7-two | 5 to 7 | 1: T3 |

Cost: C3b 930 operations a decision, C7 1,074, c7-two 1,726; about 1,470 bytes each.

**C3b stands level with C3** (five each) at half again the cost. Its patches moved runs
about but bought no situation: T4 is refused perfectly and still starved beside in half the
runs, and what was seen while sated is still not used.

**C7, from the trace of T1a seed 1** (dead of thirst in 1.5 days; 416 looks, 154 go-tos,
6 take-ins, **0 rests**):
1. *It never lay down, so it never learned that lying down rests.* The rate of tiredness
   at rest is born 0 and is only learned by resting; resting is only chosen when it looks
   worth it. Tiredness stood at 1.0 from the first day.
2. *The ground's edge ate the search.* On a strip 16 cells deep every known block has
   neighbours beyond the edge. Each must be tried and fail before it drops out, there are
   more of them than the 64 blocks the mind can hold, and the oldest are forgotten and
   tried again. In 1.5 days it never reached water 30 cells along the strip.
3. *Walking past water while sated wiped it out.* A place only seen had its worth replaced
   by its first visit's gain, which is 0 when nothing is drunk. T10 fell from 18 and 26
   pairs of 30 to 0.

**Rules changed (second and last rewrite):**
- **Inborn: lying still rests.** `rise_still` for tiredness is born −0.002 [tune], not 0.
  It is the same inborn knowledge C3 has in "tired drives rest".
- **The known edge.** When an aim ends by getting no nearer, the mind keeps the limit it
  met in that direction: the animal's own place at that decision bounds the ground on the
  side the block lay (one bound each for left, right, up, down). Blocks wholly beyond a
  bound are never listed again. Four numbers, saved. This assumes ground with straight
  edges, which every pen here has; it is to be looked at again on open land.
- **A visit teaches only what was tested.** A visit changes `cap` only if something was
  taken in there for that need; `cap` then becomes the larger of the old and the visit's
  sum (a place only noticed: the visit's sum replaces the noticed guess at its first
  take-in). A visit with no take-in gives a rate sample (of 0) only when nothing was on
  offer; passing a source without using it teaches nothing.

**Expected:** C7 three to six. Its line stands: fewer than five and it is set down as
failed, the count and what it did first (T4a, T7a, T10 by c7-two) recorded.

## 21. Round two, third runs: C7 set down; C3b at six (27 Nov, 1a29f25)

| Tuning seeds, pass 3 | Expected | Met |
|---|---|---|
| C3b | (six, from section 19) | **6: T1 (10/10/10), T3 (9/9/9), T4 (10/10/10), T5, T6 (10/10/10), T11 (9/6/2)** |
| C7 | three to six | 2: T5, T10 (23 of 30 pairs) |
| c7-two | | 1: T5 |

Cost: C3b 915 operations a decision and about 1,200 bytes; C7 881; c7-two 1,448. Reasons
(T14): C3b 0.97, C7 0.80.

**C7 is set down as failed** by the line written before its first run: under five after
two rewrites (1, 2, 2). In T1a it still dies of thirst within two to five days, having
walked the whole strip and never drunk. I do not chase the cause; the line is there to stop
a fourth patch. What is kept from it:
- *Its first results:* T4a at first run, T7a in 5 of 10 (the only mind to drink on the
  way), T10 at 23 and 26 pairs of 30 (the only new mind to use what it saw while sated).
  Each came and went between rewrites, so none is a result; they say the abilities are
  within reach of reckoning by time, not that C7 has them.
- *Why it failed, as far as the traces go:* every quantity it reckons with has to be
  learned first (rates, paces, what places hold), and a wrong early value steers it away
  from the experience that would correct it: it never rested so never learned rest; it
  never drank so never learned water. C3 does not have this weakness because its links
  are born. **A reckoning mind needs born values good enough to live on from the first
  hour**, which is the instinct tree's content. The next attempt at looking ahead is
  therefore a layer on the tree's born links, not a mind beside it.
- *Two kit rules made for it are what lifted C3b:* the known edge, and "a visit teaches
  only what was tested".

**C3b at six** is one more than C3 and the first mind to meet T4, in all three delays with
no animal dead. Between pass 2 (five; T4 5/5/5 with half dead) and pass 3 no rule of C3b
changed; only the kit under its curiosity did (the known edge). So the earlier deaths in T4
were curiosity walking it at the edge of the ground, not the bad-food rule.
Still not met by C3b: T10 (6 of 30: it sees the water and never goes, a seen place being
trusted at 0.3), T7, T8, T34, T2. Seventeen tuning passes are left to it.

**Against what I wrote:** C3b six expected in section 19, six got, a pass late. C7: wrong
three times.

**Standing on the tuning seeds:** old mind 4, forager 3, C3 5, **C3b 6**. C1 and C7 failed;
C2 not built. Not yet a result: C3b and the round-two kit have not been independently
reviewed, and the test seeds are not run.

## 22. Independent review of C3b and the round-two kit (27 Nov, 1a29f25)

A reviewer who built none of it found: no plain bug, no mix-up between needs, nothing read
across the boundary, nothing unrepeatable, all new state saved and loaded, every constant
as written, and C3b's tree the same as C3's apart from the four patches. The known edge is
learned only from the animal's own place after its own failed walk; it does not read the
ground's size. C3 cannot be touched by the kit changes (it never looks at blocks).

**One risk in how it was run, being closed.** C3b carried three temporary switches read
from the environment, used for the runs of section 19.1. A switch left set in a shell
would have turned a patch off in a later run without trace. They are being removed and T1,
T3, T4 and T10 run again to be compared line for line with pass 3; the count of six is
confirmed only if they are the same.

**Readings the builder had to take, now the rule as built:**
1. Curiosity counts when no option's *finished* activity (after penalties) is above the
   rest floor, so a pull that its own penalties cancel does not hold curiosity back.
2. Under patch 4 a consume node at a need of 0.1 or less is left out altogether, its vote
   in the look-about and go-to gates included.
3. The go-to gate (food in view before food remembered) applies to every system with
   nodes, alone and cold as well.
4. The known edge is set by any walk that ends no nearer, whatever stopped it; a new bound
   on a side replaces the old; bounds are never cleared. On ground with things in the way
   this will shut off land that can be reached another way. It is right for the pens of
   this rung and is written down as a limit to lift before open land.

**Closed (20c0bd6).** No switch was set in the shell; with the switches and every read of
the environment removed, T1, T3, T4 and T10 on seeds 1 to 10 are the same as pass 3 in
every line and column. **C3b's six of eleven on the tuning seeds stands as measured.**

## 23. The network candidate and the earlier-lives tooling (27 Nov; Om asked for it now)

I had put the networks after round two. Om asked where they went. They start now, beside
the work on C3b, not after it.

**What round two changes about the network.** C7 failed because everything it used had to
be learned in life before it could live. A network learning from nothing in one life has
the same weakness, worse. So the first network is the kind the reading supports best
(`PROGRAMME.md` 6.1): **weights fixed in life and bred across earlier lives; what is
learned in life is the kit's facts** (what things give, where they are, the ground known).
It is C5's shape at C4's size. A network that also changes its weights in life (C6) is a
later switch on the same mind.

### 23.1 N1: a small network that scores options

Kit and options exactly as C3b (take in, approach, go to a place, go and look at a block,
rest; `mark_look` when a block is chosen). For each option a row of 23 numbers:
- 1 to 7: the needs as sensed.
- 8 to 14: what the option is believed to give each need: a thing, `12 × P[n]` held to
  −1..1 (an untried thing 0.6 for energy and water); a place for need n, its sureness at n
  and 0 elsewhere; a block or rest, all 0.
- 15: cells away ÷ 32, held to 1. 16: newness for a block, else 0.
- 17 to 21: which kind of option it is (one of five set to 1).
- 22: 1 if it aims where the last decision aimed. 23: always 1.

Twelve hidden units: `z = W1 · row`, `a = z / (1 + |z|)`, `score = w2 · a + b`. The
highest score is done; equal scores go to the first listed. No draw. 289 weights
(23 × 12 + 12 + 1), the same for every option, held by the animal as its inheritance, saved
and loaded. Cause for T14: the need with the largest `h[n] × |given[n]|` for the chosen
option, or none. Operations counted on the meter.

An unbred animal has all weights 0, scores every option the same and does the first
listed. **N1 cannot start with no earlier lives; that is recorded as a finding**, as
`PROGRAMME.md` 6.3 says.

### 23.2 The earlier-lives tooling (`evolve`), usable by any mind with settings to breed

- A mind offers its settings as a flat list of numbers that can be read and set.
- A population of 24. Generation 1: every number drawn evenly from −0.5 to 0.5.
- Each generation every animal lives the **training lives**: T1a, T3a, T4b, T6a, T7a, T10a
  (the experienced animal), on 2 seeds each, the 12 lives the same for all 24. Seeds are
  drawn afresh each generation from 11 to 60, so nothing can be learned by heart. Seeds 1
  to 10 (tuning) and 101 to 130 (test) are never used.
- **A life's score** is `1 −` the mean, over every minute of the situation's span, of the
  largest of the energy, water and damage needs; a dead minute counts 1. It is how well the
  body was kept, not any situation's pass mark, so the marks are not what is bred for.
- The 6 with the best mean score are kept and scored again next generation with the rest.
  The other 18 are children: each takes one kept parent in turn and adds to every number
  `σ × (u1 + u2 + u3 + u4) / 2`, each u drawn evenly from −1 to 1. σ starts at 0.3 and is
  multiplied by 0.98 each generation, not below 0.03.
- All draws from one seeded generator; the same seed gives the same history.
- 288 lives a generation; **170 generations, 48,960 lives**, inside the 50,000 allowance.
  Every generation the best settings and the population's best and mean score are written
  out, and a run can be taken up again from the last generation written.
- The bench takes `--mind n1 --genome FILE`.

The same tooling will breed C3b's own constants (its 50,000 lives), so the comparison at
the allowance is fair to both.

### 23.3 Expected, before any run

- N1 unbred: 0 of 11. N1 after 170 generations: **2 to 4 of 11** on the tuning seeds
  (T1, T6, perhaps T3 or T5), below C3b's 6. Chief doubt: 289 numbers bred on 49,000
  lives with a score that only says how the whole life went.
- The population's mean score should rise within the first 20 generations; if the best
  score has not passed the score of an animal that only rests by generation 30, the row of
  23 numbers is not telling the network enough and is what gets looked at.
- If N1 reaches C3b's count, the tree's hand-set links are not needed and the network is
  the brain to carry forward. I do not expect that.

## 24. C3c: taking what lies on the way (27 Nov, written before any build)

The first piece of looking ahead laid on the tree, as section 21 concluded: reckoning by
distance with born values, not learned ones. It aims at T7 only.

**Why the tree walks past the water (T7a, hunger 0.7, thirst 0.3).** The food's pull is
about 0.38 and the water's about 0.22, so food wins every decision, and nothing in the
tree knows that the water costs four cells of detour.

**The rule.** C3b decides as now and picks a winner. If the winner is a move toward a
target (approach or go-to), then for every other approach or go-to option X whose need is
above 0.1:
- `detour` = cells from the animal to X, plus cells from X to the winner's target, less
  cells from the animal to the winner's target (never below 0);
- X is **on the way** if `detour × 0.02 [tune] < X's drive before its penalties`
  (need × gain × stimulus, or need × gain × sureness for a place) and X's harm
  holding-back is 0.
If any option is on the way, the one with the smallest detour is done in place of the
winner (ties to the first listed). The cause given is X's need. Nothing else changes;
with no option on the way C3c is C3b to the letter.

Not chosen: adding the two pulls together when they point the same way (Tyrrell's rule
already forbids summing across systems, for good reason: two weak pulls must not beat one
strong need); lowering the water's penalties (a number that would have to change with
every distance).

**Expected:** T7a met (detour about 4 cells: 0.08 against a drive of 0.3); in b and c the
animal still drinks (0.16 and 0.28 against 0.3; c is marginal). The six C3b meets are
kept; T4 is the one at risk, since the bad bush lies near the path to the good one, which
is why a thing that hurts is never "on the way". T6 (equal needs 30 cells apart either
way) must not change: the detour there is 60 cells.

**Left without a candidate still:** going round harm (T8) needs remembered places of harm
and a way round as a remembered waypoint; the two-act meal (T34) needs "this act on this
thing makes that thing"; winter (T2) needs the big pen. Each gets its own section when its
turn comes.

## 25. C3b uses what it saw: seven of eleven (27 Nov, tuning passes 4 and 5)

The sureness C3b gives a place it has only seen was a marked constant at 0.3. Tried at 0.7
and 0.9, one full run each (passes 4 and 5 of 20):

| | 0.3 (pass 3) | 0.7 | 0.9 |
|---|---|---|---|
| T10 pairs of 30 (mark 20) | 6 | 19 | **20, met** |
| T10 minutes to first drink, experienced against twin (a / b / c) | | 9.5 v 49; 15 v 114; 10.5 v 43 | 8 v 49; 15 v 114; 9 v 43 |
| T3 | 9/9/9 | 9/9/9 | 9/10/6 |
| T1, T4, T6 | all 10 | all 10 | all 10 |
| T11 | 9/6/2 | 9/6/2 | 9/6/2 |
| Situations met | 6 | 6 | **7: T1, T3, T4, T5, T6, T10, T11** |

**0.9 is kept** (`NOTICE_S_C3B`). The builder had put 0.3 back, having read T11 as lost;
T11 is met in variant a at 9 of 10 in all three runs, as the result files say. I set the
value myself and the next build confirms T10 against the 0.9 run.

The animal that explored while sated now reaches water in 8 to 15 minutes where its twin
takes 43 to 114. T10 is met on the mark exactly (20 of 30), so it is the weakest of the
seven and the one most likely to fall on the test seeds. A cost shows in T3c (9 to 6): a
bush seen and trusted at 0.9 holds the animal longer at a source that has gone empty.

**Standing on the tuning seeds:** old mind 4, forager 3, C3 5, **C3b 7**. Five of twenty
passes used.

## 26. C3c first run: a miss; the rule corrected (27 Nov)

First run (not committed): T7a 0 of 10; T4 5/5/5 with half dead; T3 5/10/0; T11 4/8/10.
Six met (T1, T3, T5, T6, T10, T11) against C3b's seven. Expected: T7 gained, six kept.

**From the traces (T7a and T4a, seed 1):**
1. *It went to the water and did not drink.* At the first decision the remembered water
   (21 cells, detour 0) was taken as on the way, as meant. One cell from the water, the
   drink in reach (0.30) lost to the food's pull (0.38) as it always had, and the animal
   walked on. My rule covered walking to a thing and not using it on arrival.
2. *It stood still for days.* In T4a from the second day the animal chose "go to the
   remembered water, 6 cells, on the way to food" 2,230 times, every four minutes, without
   moving, and starved. The tree itself never uses a remembered place while the same need
   has something in sight (section 19.1's gate); my rule went round that gate, and nothing
   noticed that the walk was getting nowhere.

**Rule as corrected (first rewrite):**
- Candidates are: a take-in of a thing in reach (detour 0); an approach; a go-to that
  passes the tree's own gate (no consume or approach node of its system ends above 0).
- An option done as on the way at the previous decision is not a candidate now if the
  animal is no nearer to it than it was then.
- All else as section 24.

**Expected:** T7a met; T4 back to 10/10/10; seven of C3b's kept, eight in all.

**C3c second run (corrected rule, pass 2, `pen/out/r2g/`).**

| | C3b (0.9) | C3c |
|---|---|---|
| T7a a drink on the way | 0 | **10 of 10** (b and c also 10; the meal 1 minute later than the twin's) |
| T10 pairs of 30 (mark 20) | 20 | 18, **lost** |
| T4 | 10/10/10 | 10/10/5 (5 dead before day 6 in c) |
| T3 | 9/10/6 | 6/10/5 |
| T11 | 9/6/2 | 8/9/7 |
| T1, T6 | all 10 | all 10 |
| Situations met | 7 | 7: T1, T3, T4, T5, T6, T7, T11 |
| Operations a decision | about 915 | 821 |

Against what I wrote (eight): T7 gained as said, in all three distances and at almost no
delay; T4 back in a and b but not c; T10 lost by two pairs, which I did not foresee. Seven
each, by different sevens; between them eight of the eleven are met by some tree. T10 sat
on its mark in C3b and sits two under in C3c: it is a coin's edge in both and the test
seeds will say more than another pass here. The deaths in T4c are a real cost of the rule
and are traced before anything else is changed.

## 27. N1 bred: two of eleven; the tree gets the same allowance next (27 Nov)

Tool and mind built and checked (5932375). 170 generations, 48,960 lives, took about three
minutes, not the hours I had assumed.

| Breeding score (how well the body was kept; same kind of lives) | |
|---|---|
| An animal that only rests; N1 unbred | 0.22 |
| N1 best, generation 1 / 19 / 29 / 99 / 170 | 0.31 / 0.53 / 0.59 / 0.60 / 0.60 |
| C3 / C3b (never bred) | 0.78 / 0.76 |

**On the eleven situations (tuning seeds, which breeding never saw): N1 meets 2, T4
(b: 10 of 10; a and c 5) and T5.** Nothing else: T1, T3, T6, T7, T10, T11 all 0. About
1,350 to 1,700 operations a decision and 2,600 bytes, against the tree's 820 to 915.

Against what I wrote (2 to 4; T1, T6, perhaps T3 or T5): the count is right, the
situations mostly wrong. It rose fast, as I said it must by generation 20, and then
**stopped at 0.60 from about generation 30**; 140 more generations added 0.02. So it is
not short of lives. It found one way of living that keeps the body two thirds as well as
the tree does and could not leave it by small changes. Two more breedings from other
starting draws are running to see whether 0.60 is the method's ceiling or one run's luck.

**The tree's turn at the same allowance.** `PROGRAMME.md` 6.3 gives every candidate
50,000 earlier lives. The tree's marked constants are its settings.
- `evolve --from-default`: animal 1 of generation 1 has the hand-set values; the others
  have each value v changed by `σ × |v| × (u1 + u2 + u3 + u4) / 2` (σ and its schedule as
  before), so each number moves in proportion to its own size and keeps its sign. Later
  generations the same.
- Bred: C3c, every constant marked tune in its file and the sureness of a seen place.
- **Expected:** the score rises from about 0.76 to 0.80 or a little over; on the tuning
  seeds the bred tree keeps seven and may reach eight (T10 back). If breeding lowers the
  count while raising the score, the score is rewarding something the situations do not,
  and that is the finding.

## 28. Three breedings of N1; N2 starts from the tree (27 Nov)

| N1, 170 generations | Score at generation 30 / 100 / 170 | Situations met (tuning seeds) |
|---|---|---|
| Starting draw 1 | 0.59 / 0.60 / 0.60 | 2: T4 (b), T5 |
| Starting draw 2 | 0.44 / 0.44 / 0.44 | 1: T4 (a, b, c all 10 of 10) |
| Starting draw 3 | 0.56 / 0.63 / 0.63 | 1: T4 (a, b, c all 10 of 10) |

So 0.6 is the method's ceiling here, not one run's luck, and where a breeding ends depends
on where it began (0.44 to 0.63). Every breeding learned to refuse the bad seed; none
learned to keep two needs met. Breeding 289 numbers from nothing on a whole-life score does
not reach the tree (0.76 to 0.78, 7 situations).

**Two things N1 could not do by its make, whatever its weights:**
- It scores each option alone. The tree's strongest rules are about options *together*:
  food in view before food remembered; look about only when nothing else answers the need.
  N1's row tells it nothing of the other options.
- It starts knowing nothing, where the tree starts with a working life.

### 28.1 N2: a wider row, and a start copied from the tree

- **Row of 37.** N1's 23, and: for each of the seven needs, the largest "given" among the
  take-in and approach options now on offer (7 numbers), and the largest sureness among
  the remembered places on offer for that need (7 numbers). These 14 are the same for
  every option at a decision. Sixteen hidden units; 609 weights. All else as N1.
- **Copying (`imitate`).** The teacher, C3c, lives the six training situations and T5 and
  T11a on seeds 11 to 50; every decision is kept as the rows of all options and which was
  done (at most 300,000 decisions, taken evenly). N2's weights start as small seeded draws
  (−0.1 to 0.1) and are fitted so that the teacher's choice outscores every other option
  by a margin of 1: for each decision and each other option, when
  `score(other) + 1 > score(chosen)` the weights step down that difference's slope, step
  0.01, 20 times through the decisions in seeded order. No exp or log is needed. This is
  training outside the life, which the programme allows; the mind in the life is still
  + − × ÷.
- **Agreement** is measured on seeds 51 to 60, which the fitting never saw: the share of
  decisions at which N2's highest score is the option the teacher did.
- **Then bred** from the copied weights (`evolve --from-genome`, each weight moved in
  proportion to its size as for the tree), 170 generations.

### 28.2 Expected, before any run

- Agreement 85 to 95%. Rests are most decisions and easy; the rare decisions (leaving,
  looking about) are where it will differ, and those decide lives.
- N2 copied, not bred: 3 to 5 of 11, below its teacher's 7, because a few wrong choices in
  a hundred compound over a life.
- N2 copied then bred: at least what the copy meets; it reaches the teacher's count only
  if breeding can mend the copy's errors. I doubt it passes the tree.
- If agreement is under 80%, the row still lacks something the tree uses, and which
  decisions it gets wrong is the finding.

## 29. The tree bred over the same allowance (27 Nov, 11cc7f6)

C3c's 16 marked constants, bred from the hand-set values over 170 generations (48,960
lives, seeds 11 to 60). Body-keeping score: **0.75 by hand, 0.95 bred** (generation 1 best
0.81; 10: 0.90; 20: 0.92; 50 on: 0.95).

| Tuning seeds (never seen in breeding) | C3c by hand | C3c bred |
|---|---|---|
| T1 | 10/10/10 | 10/10/10 |
| T3 | 6/10/5 | **10/10/10** |
| T4 | 10/10/5 (5 dead) | **10/10/9** (1 dead) |
| T6 | 10/10/10 | 10/10/10 |
| T7a | 10 | 10 |
| T11 | 8/9/7 | **10/9/9** |
| T5 group b | 9 of 10 | 8 of 10 |
| T10 pairs of 30 | 18 | **11** |
| Situations met | 7 | 7 (same seven), but nearly every variant now at 9 or 10 |

**What breeding changed:** the pulls of hunger and thirst up eight- and elevenfold (1.1 to
8.9, 1.0 to 11.3) and the factor on what things offer from 12 to 67, which is to say my
hand-set penalties were several times too heavy against the pulls; a need now acts from
almost nothing (the line of 0.1 down to 0.005); loneliness, damage and fullness pulls cut
to a fifth to a third. And curiosity cut (0.05 to 0.019, its cost per cell up fourfold)
with the trust in a place only seen cut from 0.9 to 0.25.

**Against what I wrote:** score to "0.80 or a little over": it went to 0.95, far past.
"Keeps seven, may reach eight with T10 back": seven kept, T10 went the other way. And the
case I named: the score rose while a situation fell, so the score does not pay for what
T10 tests. Looking about while sated costs energy now and pays only on a later day in a
different need; a mean over a 4-day life with water set scarce once hardly sees it.

**One run to split the two causes (expected written first).** The bred values with the
three curiosity numbers put back by hand (curiosity 0.05, its cost per cell 0.002, a seen
place trusted at 0.9). Expected: T10 met again (20 or more of 30) and the other seven kept,
eight in all. If T10 stays low, the bred pulls themselves have crowded curiosity out
(sated is rarer when a need acts from 0.005) and the fix is in the rule, not the numbers.

**Measured (`pen/out/r2k/`; settings kept in `pen/genomes/c3c-bred-curious.txt`).** The bred
values with the three curiosity numbers put back by hand:

| | Bred | Bred, curiosity put back |
|---|---|---|
| T10 pairs of 30 (mark 20) | 11 | **24, met** (9 / 10 / 5) |
| T1, T3, T6 | all 10 | all 10 |
| T4 | 10/10/9 | 10/10/6 |
| T7a | 10 | 10 |
| T11 | 10/9/9 | 9/9/9 |
| T5 group b | 8 of 10 | 8 of 10 |
| **Situations met** | 7 | **8: T1, T3, T4, T5, T6, T7, T10, T11** |

As expected this time: T10 back, the seven kept, **eight of eleven**. So breeding had not
crowded curiosity out; it had only priced it down, because the score does not pay for it.
Curiosity's cost shows again where it always has, T4 at the longest delay (9 to 6).

**Standing on the tuning seeds:** old mind 4, forager 3, C3 5, C3b 7, C3c by hand 7,
**C3c bred with curiosity kept 8**; N1 bred 1 to 2. Not met by anything: T2 (winter), T8
(going round harm), T34 (the two-act meal).

To do, so the eight is not a patch by hand: put what T10 tests into the breeding score
(a life in which what was seen while sated is needed later), and breed again with nothing
put back.

## 30. N2: copied from the tree, then bred (27 Nov, 4eaa454)

**The copy.** 857,682 of the teacher's decisions recorded on seeds 11 to 50 (90% of them
rests); fitted on 300,000. On seeds 51 to 60 N2 chooses as the tree did in **93.3%** of
decisions: rest 99.2%, look 89%, approach 79%, go-to 72%, **take-in 24%**. It copied when
to lie still and not when to eat.

| Tuning seeds | N2 copied | N2 copied then bred (170 generations) | C3c bred, curiosity kept |
|---|---|---|---|
| Body-keeping score | 0.51 | **0.91** (0.66 at generation 10, 0.80 at 30, 0.90 at 100) | 0.95 |
| T1 | 0/0/0 | 10/9/7 | 10/10/10 |
| T3 | 5/0/0 | 9/0/0 | 10/10/10 |
| T4 | 10/10/10 | 10/10/5 | 10/10/6 |
| T5 | – | group b 3 of 3 | 8 of 10 |
| T6 | 0/0/0 | 10/5/5 | 10/10/10 |
| T7a | 5 | 5 | 10 |
| T10 pairs of 30 | 0 | 9 | 24 |
| T11 | 0/5/0 | 2/0/5 | 9/9/9 |
| **Situations met** | 1 | **5: T1, T3, T4, T5, T6** | 8 |
| Operations a decision | 3,000 to 7,800 | 3,600 to 8,500 | about 820 |

**Against what I wrote:** agreement 85 to 95%: 93%. Copy alone 3 to 5: one; I underrated
how much a life turns on the rare decisions, and eating was the one it copied worst.
Bred at least the copy: five. Doubt it passes the tree: it does not.

**What this says.** A network started from nothing stops at 0.6 and one or two situations
(section 28). The same kind of network started from the tree's behaviour and bred reaches
0.91 and five. So the weights were never the trouble; the start was. A network can hold
most of what the tree does and breeding can mend a poor copy, but as it stands it costs
four to ten times the tree, gives reasons less surely, and is behind it on every
situation but T4.

Faults in how the copy was made, to mend before N2 is judged again: the copying animal's
own memory trusted seen places at 0.3 while its teacher's used 0.9, so some rows did not
match what the teacher saw; and every decision counted the same in fitting, so the nine
rests in ten drowned the meals.

## 31. A breeding score that pays for what was seen (27 Nov, written before the run)

The eight of section 29 has three numbers set back by hand. To get there with nothing put
back, the score must pay for what curiosity buys.

**Added training life, "after the change":** T10a's experienced animal again, scored only
over the 120 minutes after the water need is set: `1 −` the mean of the largest of the
energy, water and damage needs over those minutes. An animal that knows where water is
ends its thirst in 10 minutes; one that does not carries it for an hour or two. Two seeds
a generation, as the others. This is training set **v2**: the six lives of 23.2 and this
one, 14 lives an animal, 336 a generation, **145 generations (48,720 lives)**. Set v1
stays available so earlier breedings can be repeated.

Not chosen: making thirst kill faster in that life (a body rule changed to get a result);
breeding on the T10 pass mark itself (the marks are not bred for).

**Run:** C3c from its hand-set values on v2, nothing put back.
**Expected:** curiosity and the trust in a seen place stay near their hand values or rise
(curiosity above 0.03, trust above 0.5); T10 met; eight of eleven, the same eight; score on
the six old lives 0.93 or more. If T10 is still lost, two hours in fourteen lives is too
small a share and the weight is what gets looked at.

## 32. The same brains in the real pen for a year: the score flatters them (27 Nov)

Om asked whether the results are skewed by what is tested. Ten of the eleven situations
are one animal alone in a small ground made for one ability; I wrote both them and the
tree's rules. So the leaders were run through T2 as it is, the big pen, 12 animals, a year
(`pen/out/year/`, tuning seeds, three start days a / b / c):

| | Alive of 12 at winter's end, mean (least to most) | Small situations met |
|---|---|---|
| Old mind | **8.0 (3-12) / 4.2 (1-7) / 10.3 (8-12)** | 4 |
| C3c, hand numbers | 0.1 / 0.0 / 0.1 | 7 |
| C3c bred, curiosity kept | **0.0 / 0.0 / 0.0** | 8 |

Seed 1, start a: the bred tree's twelve were all dead **by day 4, of damage**. The
hand-numbered tree's died of thirst (5, days 3 to 16) and hunger (7, by day 43).

**The brain that passes eight small situations cannot live a week in the pen; the one that
passes four keeps most of its animals to spring.** The count of small situations met is
therefore not a measure of a brain for this world, and nothing above this section should
be read as "the tree is the better brain". What it measures is narrower: abilities shown
one at a time, alone, where nothing hurts but one food.

Why, as far as is known before tracing: the small grounds hold no other animals and
nothing harmful to walk into or handle, so neither my rules nor the breeding ever met what
kills in the pen; breeding cut the pull of damage to a fifth because in its lives damage
hardly mattered. The traces come first, then rules.

Also found: the T2 measure "fat on winter's first day" is filled with the autumn's-end
value in `situations.rs`; the two are one number until that is mended.

**What changes in the method:**
- Every brain is reported with two numbers from now on: small situations met, and animals
  alive of 12 at winter's end in the pen.
- Breeding lives must include the pen itself, not only the small grounds.
- The final comparison on the test seeds is not run until a candidate at least matches the
  old mind in the pen.

## 33. Breeding set v2: eight small situations with nothing put back (27 Nov, fbc2b2f)

C3c bred from its hand values on set v2 (145 generations, 48,720 lives); settings in
`pen/genomes/c3c-bred-v2.txt`. Score 0.80 to 0.95 (old lives 0.96, the new life 0.94).

On the tuning seeds: T1 10/10/10, T3 10/10/10, **T4 10/10/10 with none dead**, T5 8 of 10,
T6 10/10/10, T7a 10, **T10 27 of 30**, T11 10/8/8. **Eight met, no number set by hand.**
As expected: curiosity kept (0.05 to 0.030, its cost per cell cut to a third) and a seen
place trusted fully (0.9 to 1.06).

**Read with section 32:** this is the best the small situations have seen and it says
nothing yet about the pen, where the earlier bred tree lost all twelve by day 4. Breeding
again cut the pull of damage to a fifth (1.0 to 0.22). It is run in the pen next, with the
trace of the pen deaths, before anything else is built on it.

## 34. What killed the trees in the pen, and C3d (27 Nov; trace of seed 1, start a)

**Bred tree: poisoned itself in four days, knowingly.** All the damage (14.5 over 290
events) was its own eating of one thing, the bitter berry, 0.05 a bite. After its first
bite every animal's table said the berry hurts (−0.0499) and the brake was on at −0.5 at
every one of the next 278 bites. It ate them anyway: 290 of its 426 meals. The brake is a
fixed size (ten times the harm, held at 1); breeding raised the pull of hunger ninefold;
nothing raised the brake with it, because the brake's factor was not among the numbers
bred and the small grounds have no food that hurts at once. A pull of about 5 against a
brake of 0.5.

**Hand-numbered tree: walked instead of eating.** Of 17,886 decisions in six days, 9,630
were walks to remembered places; 1,047 were bites of fruit; 2,198 were attempts to *eat
another animal*, which gives nothing. Meals fell from 6 a day to under 2 while the old
mind eats 20. Four of the five that died of thirst held a water place they were sure of
(0.90 to 0.97), 24 to 70 cells off, and spent their last 200 decisions walking elsewhere.
A place only seen is trusted at 0.9, the value I tuned on T10; with twelve animals eating
the same fruit, most places seen are empty by the time they are reached.

**Old mind, same pen:** 20 meals a day, hunger steady at 0.25, all twelve alive; it takes
damage too (comb walls, striking, berries: 8.8 in six days among twelve) and lives.

Each fault is a rule that was right on a ground with one animal and nothing harmful. They
could not have been found there.

### 34.1 C3d, and breeding with the pen in it (written before the run)

- **C3d** is C3c with one rule changed: the brake on a thing that hurts is
  `HARM_K × its believed harm`, with **no ceiling**, and `HARM_K` (10 by hand) is one of
  the bred numbers, seventeen in all. So the brake is in the same coin as the pulls and
  breeding can set one against the other.
- **Breeding set v3** = v2 and one life in the pen itself: the big pen as T2 start a sets
  it up, all twelve animals with the same settings, 20 days, scored as the mean over the
  twelve of the usual body-keeping score. It counts as 12 lives: 26 lives an animal, 624 a
  generation, **80 generations (49,920 lives)**.
- No other rule is changed by hand. Whether an untried thing is worth a bite, how far a
  seen place is trusted and how much a walk costs are already bred numbers; the pen life
  is what now prices them.

**Expected:** in the pen the berry deaths stop; all or nearly all twelve alive at day 20;
alive at winter's end above 0 and below the old mind's 8 (start a), say 2 to 6, because
nothing in the tree yet lays up fat or seeks cover. Small situations: seven or eight, T10
the one at risk since trust in seen places should fall.

**Measured (845b1d7; settings in `pen/genomes/c3d-bred-v3.txt`; 80 generations, 14 s each).**

| | Alive of 12 at winter's end, start a / b / c, mean (least to most) | Small situations met |
|---|---|---|
| Old mind | 8.0 (3-12) / 4.2 (1-7) / 10.3 (8-12) | 4 |
| C3c bred on v2 (no pen in breeding) | 0 / 0 / 0 | 8 |
| C3d, hand numbers | 0.1 / 0.0 / 0.1 | – |
| **C3d bred on v3 (pen in breeding)** | **2.6 (1-4) / 3.5 (1-6) / 3.9 (1-6)** | 7: T1, T3 (c), T4, T5, T6, T7, T11 |

As expected (2 to 6): the first tree with animals alive in spring, in every one of 30
runs, and still well under the old mind on two of three start days (level with it on b).
T10 fell to 14 of 30, as foreseen: with twelve animals a place only seen is worth less
(trust bred from 0.9 to 0.43, curiosity to a third). T3 weakened (0/2/8).

What breeding in the pen did to the numbers: hunger and thirst pulls back down near my
hand values (1.8 and 1.4, where the small grounds alone had driven them to 14 and 17);
the pull to company up four and a half times; an untried thing worth half as much a try.
So the small grounds alone had bred a glutton for a world with no cost to eating anything.

**Standing, two numbers each:** old mind 4 and 8.0 / 4.2 / 10.3; C3d bred 7 and 2.6 / 3.5 /
3.9. No candidate matches the old mind in the pen yet.

**Next, started:** the pen life in breeding is 20 summer days, so nothing in it prices
winter. Breed again with the pen life a whole year.

## 35. Stepping back: what the old mind is and does (27 Nov, at Om's call)

Om: too many rounds of passes and fixes; which root assumptions are wrong? Four, the
lead's own: the small situations were made the judge where the pen should be; behaviour
was written by hand where breeding in the pen should shape it; the old mind was treated as
a floor to beat and never studied; the form of the brain was taken for the main question
when the start and the shaping world mattered more. And the stop rule (two misses, then
rethink) was applied to candidates and never to the method.

**The old mind, read from `pen/src/mind.rs`.** It is a general learner, not a set of
instincts. For every act on every thing it keeps what the act did to each need, at five
grains at once (this exact look; this smell; this size and feel; any thing; the act
alone). It scores each option by how much discomfort it expects to remove, less the
effort, plus a small bonus for the little-tried, and does the best. It learns after each
act from what changed against resting, with one step of looking ahead, and from watching
others. Four inborn entries only (sweet smell feeds, water answers thirst, approaching
sweet smell pays, approaching flesh-smell eases loneliness). It can strike, push, grip,
release and retreat as well as eat, approach, walk and rest.

**A year in the pen, start a, seeds 1 and 2, side by side (days 1 to 6 unless said):**

| | Old mind | C3d bred with the pen |
|---|---|---|
| Share of time resting | 0.48 | 0.94 |
| Cells walked a day | 1,164 | 212 (40 by days 13-18) |
| Meals and kJ a day | 20; 2,519 | 5; 757 |
| Strikes, pushes, grips, releases in six days | 19,417 (8,000 broke or changed the thing) | 0 |
| Foods eaten over the year | fruit, leaf, hopper, tuber, nut kernel, berry, grub | fruit, leaf, berry, hopper |
| Dead of thirst before day 30 | 0 of 24 | 8 of 24 |
| Alive at day 60 | 5 and 7 | 3 and 1 |

The tree can do five things; the old mind does ten and feeds on what has to be dug,
cracked or broken open. Every candidate of mine left the handling acts out, because no
small situation but T34 needed them and none met T34. The old mind is also what C1 and C7
were reaching for (learned effects per need, worth worked out from present needs), already
working, because it learns over every act and every grain and tries things.

The old mind is not safe either: its hunger stands at 1.0 from day 25 and its fat falls
from 0.10 to 0.03; five to seven of twelve see day 60.

**C3d bred 80 more generations with the pen life a whole year (`pen/genomes/c3d-bred-year.txt`).**
The score did not rise (best 0.52 to 0.58 throughout). Alive of 12 at winter's end, median
over ten seeds: **3.5 / 4.0 / 2.0** (bred on 20 summer days: means 2.6 / 3.5 / 3.9; old
mind 8.0 / 4.2 / 10.3). Small situations: seven (T1, T3, T4, T5, T6, T7, T11); T10 6 of 30.
A year of winter in its breeding bought nothing: the tree's seventeen numbers are at their
ceiling, and what it lacks is not a number. That agrees with the study above: it has five
acts and cannot work for food.

## 36. The old mind bred in the pen (28 Nov 2026)

> **Withdrawn in part, 28 Nov (LOG E1, independent review C1 to C3).** The figures below are one
> training. Of five trainings of the same command, three give an animal that winters (11.5 to
> 11.9 of 12) and two give one that dies (0.2 to 4.3). The count "at winter's end" was taken at
> run day 45, 60 or 38 by start, so the three starts are not one test and the written mind's
> figures are flattered (3 to 6 are alive at day 60 where this section says 8 to 10). The file
> values of the bred settings are not all the values in effect (fullness onset is held to 0.95).
> "Most of the starving was numbers" is not shown.

Expectation written before the run: making the old mind's hand-set numbers heritable and breeding
them with a pen life in the score would show how much of its autumn starving is bad numbers. I
expected a modest gain.

What was done: 33 settings of `mind.rs` (need weights, discomfort shape, memory and learning
rates, the four inborn entries, curiosity, effort, search, watching, hope and ease) became a
genome. With no genome the mind is unchanged (hash `7893a699eac57686`). Bred with
`evolve --mind table --from-default --lives v3`, 60 generations, about 12 s each; score 0.796 to
0.912. Genome: `pen/genomes/table-bred-v3.txt`.

Animals alive of 12 at winter's end, starts a / b / c:

| Mind | Tuning seeds 1-10 | Fresh seeds 61-100 | Fresh seeds, worst single run |
|---|---|---|---|
| Old mind as written | 8.0 / 4.2 / 10.3 | 9.25 / 5.60 / 10.30 | 6 / 1 / 8 |
| Old mind bred | 11.7 / 11.6 / 11.4 | 11.68 / 11.82 / 11.45 | 10 / 10 / 9 |

On fresh seeds the written mind ended 25 of 40 start-b runs with six or fewer alive; the bred
mind ended none so. T2 is met in all three starts, the first mind of any kind to meet it. Small
situations met: 3 of 11 (T2, T6, T10), against 4 for the written mind.

Largest moves (bred / written): search 0.12, weight of company 0.13, weight of fullness 0.15,
fullness onset pushed to its upper bound, rate floor 0.31, effort 0.34, weight seen 0.36,
inborn drink 0.39. Reading, not yet checked against behaviour: the written mind stopped eating
when full and spent effort on company; the bred one eats past comfort and lays down fat.

The expectation was wrong in size: most of the starving was numbers. Seeds 101-130 remain unused.
What the two do all day (`life-report`, start b, seeds 1 and 2, per animal). My reading above was
wrong: the bred mind does not eat more, it spends less.

| Days | Rest share written / bred | Cells walked a day | Meals a day | Hunger (energy need) | Fat |
|---|---|---|---|---|---|
| 1-10 | 0.51 / 0.88 | 929 / 229 | 21.7 / 10.4 | 0.22 / 0.04 | 0.098 / 0.102 |
| 11-20 | 0.60 / 0.98 | 929 / 18 | 18.6 / 7.7 | 0.30 / 0.01 | 0.095 / 0.103 |
| 21-30 | 0.45 / 0.96 | 1618 / 60 | 21.8 / 8.4 | 0.60 / 0.04 | 0.082 / 0.103 |
| 31-40 | 0.38 / 0.84 | 2241 / 417 | 24.9 / 18.6 | 0.93 / 0.15 | 0.056 / 0.103 |
| 41-50 | 0.42 / 0.61 | 2093 / 1297 | 24.0 / 22.3 | 1.00 / 1.00 | 0.039 / 0.103 |
| 51-60 | 0.59 / 0.70 | 1356 / 863 | 8.0 / 6.7 | 1.00 / 0.95 | 0.027 / 0.077 |

The written mind walks itself thin: it eats twice the meals in summer and still loses fat from day
one, because walking and handling (300 strike, push, grip and release acts a day against 63) cost
more than they bring. The bred mind sits by sweet fruit, eats what it needs, keeps its fat, and
starts to range and handle only when the fruit goes (days 31 on). Deaths over the two seeds: 15
against none. Two things to hold against the bred mind: it is hungry at the limit from day 41 like
the other, and lives the winter on kept fat, not on food found; and in summer it lies still nine
minutes in ten, which keeps it alive but is little to watch.

## 37. The learning network (mind `net`), specification (28 Nov 2026)

Om asked for a network that learns in its own life. Design by the lead; the worker picks layouts
and the marked constants only.

**The one change.** The old mind keeps, in a table at five grains, what each act did to each need,
and chooses by the discomfort it expects. `net` is the old mind with that table of beliefs
replaced by a network. Everything else is the old mind's own code and its 33 inherited settings,
unchanged: the options offered (all the body's acts, strike, push, grip and release included),
the discomfort measure, the look-ahead, going to places, hope and ease, watching others. So a
difference between `table` and `net` in the pen is a difference between a table and a network, and
nothing else. (The small networks N1 and N2 choose among the kit's five options and cannot handle
food; that is noted against experiment E3.)

**What the network is asked.** For one option on offer: by how much will each of the seven needs
change if I do this? Input row: the seven needs; the nine inner senses; the act as one place in
ten; the part that does it (length, strength as a mover, lined or not, whether it holds anything
and the props of what it holds); the props of the target, with a flag for no target. Colour and
smell enter as numbers, scaled, as the old mind reads them. One hidden layer of 24 units with
a = z / (1 + |z|); seven outputs, linear. No sin or exp anywhere.

**Belief = inborn + learned.** The old mind's four inborn entries stay as they are and the
network's output is added to them. Output weights start at zero, so a newborn `net` believes
exactly what a newborn old mind believes. Hidden weights start from seeded draws, the same for
every animal of a run (marked constant: their scale).

**Learning in life.** After each act the body reports what the needs did. One step down the slope
of the squared error for the row of the act done (the chain rule by hand; the slope of a is
1 / (1 + |z|)^2). A store of the last 256 (row, result) pairs; at each decision 4 of them, picked
by the mind's seeded draws, are learned again (marked constants: 256 and 4). What is watched in
another animal is learned the same way with the step multiplied by the old mind's trust in
watching. Everywhere the old mind wrote to its table, `net` takes a learning step; everywhere it
read a belief, `net` asks the network.

**Trying things out.** The old mind's bonus for the little-tried needs a count per table entry.
`net` keeps, per act (ten numbers), a running mean of how wrong its last guesses were, and the
bonus is the old curiosity setting times that. An act it predicts well stops being interesting.

**Inherited.** The 33 settings, and three more: the learning step (born 0.05), the share of the
step given to repeated pairs (born 1.0), the scale of the error bonus (born 1.0). The weights
themselves are not inherited in this first form; that is the second form if the first lives.

**Saved and loaded** with the animal: weights, the store, the ten error means.
