# Research: what others did, what it changes, and draft goals (27 Nov 2026)

The lead's reading of eight research reports. The reports themselves are in `docs/research/`:

- `00-first-sweep-notes.md`: lead's notes on four quick sweeps (weak: mostly search summaries).
- `01-prior-art-internals.md`: how earlier creature brains, chemistry and genes were built.
- `02-animal-abilities-and-minimal-models.md`: what real animals can do, and the cheapest
  mechanism proposed for each ability.
- `03-whole-animal-architectures.md`: making a whole animal mind from one scheme.
- `04-world-body-scale-goals.md`: body energy, the world, speed, and how success is measured.

**How far to trust it.** Files 01 to 04 mark every claim as read at a source, seen only in a
search summary, or recalled. Much of 02 rests on paper summaries, not full texts. Several key
works could not be opened (the 1993 thesis that compared ways of choosing an act; the standard
textbook on animal cognition; the books by the author of *Creatures*). The lead rechecked the
body-energy arithmetic in 04 by hand; it holds. Nothing here is a measurement of our own.

## 1. The findings that matter most

1. **The path we planned has been walked.** *Creatures* (1996) had a brain of regions, drives
   as body chemistry, and instincts as genes: nine bytes each (a situation, an act, good or bad,
   how strongly), written into the same links that learning uses. Animals bred without instincts
   could not manage basic things. Its author's verdict: they "could learn but could not think".
2. **Our week of faults is their history.** The third game's brain learned only "this act on
   this thing changed this need", with no surrounding conditions: exactly our table mind's
   fault. In the second game too much reward signal made learning random after about an hour and
   the animals forgot how to eat. A rule that overwrote a link instead of adding to it gave poor
   memory. Fans repaired these for years.
3. **There is a head-to-head test of ways to choose an act** (Tyrrell 1993): a simulated small
   animal with 15 problems and 35 acts. The winner let every need and every sight feed graded
   urges down to the acts, with one contest at the end, weighed how near and how sure a thing
   was, and preferred finishing acts over searching ones. It needed 264 hand-set weights. A
   rival with a tenth of the design did about as well after thousands of tuning runs.
4. **Hand-built minds drown in tuning.** Every scheme in file 03 did. Each cure for dithering
   brought new parameters and new failures (freezing before a predator, getting lost, fatal
   greed). Two mechanisms could only be told apart with about 6,000 runs.
5. **What the working schemes share:** reward is the change in a body need; learning sits
   inside the choosing, not beside it; one contest between graded urges; persistence from the
   contest itself (the winner holds a little past the point a rival overtakes it); a few slow
   body-wide signals retune the same brain; inborn structure with learned content.
6. **One teaching signal for the whole animal drowns rare needs.** A small learner per need did
   better (Humphrys). Real emotional systems are also described as each having its own learning.
7. **Small brains do more than I said.** Insects keep a running direction and distance home,
   time intervals to half a minute, learn "same or different" and "above or below", and one wasp
   knows faces. Fish hold back from a blocked direct path and infer rank by watching fights.
   These are not about brain size; each has its own small mechanism, a few numbers or cells.
8. **Tools and planning are rare.** Tool making: birds and mammals only, mostly an inborn
   routine polished by trial and error. Planning for a later need: a few birds and great apes.
   Preparing for winter is an inborn response to shortening days.
9. **A cheap picture of the world exists.** A learned table of "what tends to follow what"
   gives detours and instant re-valuing when needs change, without step-by-step planning. Real
   rats' paths matched it better than they matched full planning. It adapts slowly when the
   order of events changes.
10. **Genes should hold structure and settings, not single links**, and every gene value must
    be legal. One system let genes set how fast each pathway learns, so selection itself chose
    what is instinct and what is learned. Known traps: mutations in vital genes made immortal
    animals and free energy until those genes were locked; mutated brains stopped animals
    breeding together; an inborn habit hid decaying goal genes from selection until the
    population died (animals liked the sight of predators for a million steps).
11. **Evolution did not design a mind for anyone.** Brain complexity stopped rising at "good
    enough"; breeding for complexity gave animals that spin. The author of *Creatures* now
    designs brains by hand. Worlds stall because the space of possibilities is small and fixed,
    nothing that evolves creates a new challenge, and there are no refuges.
12. **Success without a single task is measured three ways together:** system measures against
    a neutral run (so lasting by luck is not counted); hidden behaviour tests taken from animal
    studies (12 kinds: detours, hidden objects, waiting, simple number and so on); and several
    real-world patterns at once, with the misses reported.
13. **Speed comes from four things:** look up neighbours by place; lay data out by kind;
    work only when something changed; update brain and body chemistry less often than the world.
    Worlds whose agents each run a neural network sit at hundreds to a few thousand agents.

## 2. Our pen against real figures (a 6 kg mammal)

| | Real (from file 04) | Our pen |
|---|---|---|
| A day at rest | about 1,120 kJ | about 850 kJ |
| A usual day | about 2,860 kJ (2.5 to 3 times rest) | 2,200 to 2,700 kJ |
| Walking 1 km | 36 to 46 kJ | about 1,700 kJ above rest |
| Walking speed | about 50 m a minute | 1 m a minute |
| Cold starts to cost | below about 7 degrees (as low as -40 with a winter coat) | below 18 degrees |
| Cost of cold | about 36 kJ a day per degree | about 500 kJ a day in winter, roughly three times too much |
| Fat needed for a 15-day winter at full spend | about 43,000 kJ, 1.3 kg, a fifth of body weight | store cannot exceed 24,000; they reach 7,700 |
| Ways to cut the winter bill | huddling 6 to 53%; torpor down to 5 to 35% of rest; thicker coat | cover and company only |
| Food a day | about 310 g dry plant matter | intake about equals spending in summer |

Reading: our daily totals are realistic, so the creatures are not too hungry by nature. Three
things are wrong. **The store is too small** for any winter. **Cold bites too early and too
hard**, with no coat. **Nothing makes them fatten**: real animals eat far beyond need in autumn
on an inborn cue. Walking looks forty times too dear per metre, but that is the slow step, not
the cost: per minute it is three times resting, as in a real animal (see decision 3 below).

Also from file 04: a predator and its prey die out together in a well-mixed, rich world;
refuges, patchiness and uneven spread are what keep both alive. That bears on build B.

## 3. What this changes in the brain proposal (`BRAIN.md`)

**Kept, now with support:** graded urges to one contest; reward as the change in a body need;
inborn links as data in the same links learning uses; senses as amounts in a sparse layer; a
few slow body signals; brain updated less often than the world.

**Changed:**
1. **One teaching signal per need, not one for the animal.** Act strengths are learned per
   need and combined by the drives of the moment.
2. **Nearness and sureness weigh every urge**; finishing acts are preferred to searching ones.
3. **Persistence comes from the contest holding its winner**, not from an added bonus.
4. **Guard against reward flooding**: the signal is the surprise, bounded; links add, not
   overwrite.
5. **How fast each pathway learns is a gene**, so selection can make a pathway instinct or
   learned. Genes hold structure and settings. Vital genes can be locked. Brain genes must not
   break breeding.
6. **A few tiny fixed organs of the brain, as insects have**, beside the general learner: a
   home direction and distance (two numbers); a timer per remembered place (when food returns);
   a short list of recent new foods, where only tastes are blamed for sickness hours later; one
   rank number that rises on winning and falls on losing. Each is data and a few steps.
7. **The later "picture of the world" is named**: a learned table of what follows what, first
   over places. It replaces my vague "links to the next cells".
8. **I withdraw "fish or lizard grade".** The first brain should be judged against the insect
   and fish columns of the ability table in file 02, which are richer than I assumed.

**Still open and risky:** how competing urges are ranked is stated as not understood even for
real brains; no single brain substance has been shown keeping an animal alive with many needs;
the band layout is hand-chosen.

## 4. Draft goals, three levels (for Om to settle)

### Level 1: what the whole project is for

A world sound enough to be a place where minds can be tried.

- **Lasts.** Animals and their food persist for simulated years across many separate worlds,
  with no hand-holding.
- **Rings true.** It is checked against several real patterns at once (daily energy, fat and
  winter, daily rhythm, eaters to plants), and the misses are reported.
- **Is a fair test bench.** Same code and seed give the same world; worlds and animals save and
  reload; the mind sits behind one boundary so different minds run in the same world.
- **Keeps producing new things, honestly measured.** Stated as "still rising up to year N",
  against a neutral run. Not promised as endless: nobody has achieved that.

### Level 2: what the animal is for

An animal that stays alive by itself and is believable, judged three ways:

- **The must-haves of choosing** (from file 03): acts on its most pressing need without
  walking into harm; finishes what it starts without dithering; takes a chance on the way;
  can be interrupted by danger but not by noise; weighs near and sure against far and unsure;
  no need, however rare, is drowned; prepares before a need is urgent; its state can be read
  from how it behaves.
- **An ability ladder taken from real animals** (file 02), in stages:
  - *Stage 1, insect and fish grade:* inborn competence; one-meeting poison learning, hours
    late; likeness; wanting set by the body; finding home; holding back from a blocked path;
    daily rhythm; inborn seasonal fattening; rank from winning and losing; copying where
    others feed.
  - *Stage 2, small-mammal grade:* detours and short cuts; knowing when food returns at several
    places; remembering what was where and when; knowing individuals; care of young.
  - *Stage 3, later and not promised:* saving for a later need; simple tools; teaching.
- **Hidden tests.** Small set-ups the animal was never tuned on, modelled on the 12 kinds used
  for real animals.

### Level 3: the first part

1. **Body and world set against real figures** (section 2): a store big enough, a coat, cold
   that starts where it should, an inborn autumn appetite, and the scale of a step settled.
   Expectation written first: with these alone, most animals pass the first winter.
2. **The first brain beside the table mind in the small pen**, changed as in section 3, judged
   on stage 1 of the ladder and on the must-haves, over enough animals to tell (hundreds, not
   tens).
3. Only then breeding, and with it a hunter in a world that has refuges.

## 5. Decisions by the lead (27 Nov, after Om said these were the lead's to decide)

**1. Stage 1 first.** Real brains were built in this order (steering, then learning from
reward, then imagining, then modelling others, then speech), and each step kept the ones
before. Stage 1 is therefore the layer every later animal, people included, still runs on.
- If we aimed higher first: planning with nothing underneath to say what is worth planning
  for. That is the trap *Creatures* fell into from the other side.
- Cost of this choice: for a long while the animals will look simple.

**2. The small fixed mechanisms are allowed, but only as inner senses, never as deciders.**
Home direction and distance, time since a place was emptied, "I ate something new some hours
ago", and own standing are each an amount fed into the one learner and the one contest, like
hunger is. They add no choosing rules.
- If refused: the learner cannot find home or time anything, and I would patch that with rules.
- If allowed as deciders: ten parts with ten sets of flaws, which Om ruled out.
- Test for adding one: a small-brained real animal has a dedicated circuit for it, and the
  general learner demonstrably cannot do it.

**3. The step stays a metre a minute, and section 2's walking line is corrected.** Per minute
our walking costs three times resting, and a real animal walking costs about three to four
times resting. So the power is right; only the speed is slow. The pen is a miniature in which
a metre stands for about fifty.
- If walking were made cheaper per metre: animals would walk at a third of resting cost,
  roam all day and strip the pen.
- If speed were made real: the pen is crossed in two minutes, so place, search and memory of
  where things are stop mattering, and the world would have to be about fifty times wider,
  with the cost that brings.
- Consequence to remember: distances and sight ranges in the pen are not comparable with real
  figures; times and energies per day are.

## 6. So that people can come later (Om, 27 Nov)

Om's point: early people were driven by staying alive, warm and breeding; as life got safer the
goals changed, and there are still problems. The research agrees, and says how:

- **No new basic drives appeared.** The same few inborn drives got attached, by learning, to new
  things. Something that reliably comes before relief becomes wanted for itself (a token, a
  tool, a place, approval). The proposed brain already learns this way.
- **When the body's needs are quiet, the other drives are what is left.** The lists in the
  research (file 03) include, beside the bodily ones: company, care of young, standing among
  others, play, wanting to know what will happen, wanting one's acts to work.
- **The problems change because the animals change the world.** A store, a shelter, a tool, a
  habit copied by others: each removes an old problem and makes new ones. The research on why
  worlds stall says the same from the other side: they stall when nothing that arises creates a
  new challenge.

What this asks of the base, now, so that nothing is rebuilt later:

1. **Needs are an open list held as data**, not seven fixed slots. The non-bodily ones (standing,
   care, certainty, mastery) have places from the start, even at zero strength.
2. **Learned stand-ins**: anything can come to be wanted in itself. Already in the design; it
   must not be limited to food and water.
3. **What animals make and leave stays in the world** and matters to others: stores, shelters,
   worn paths, altered things.
4. **Copying between animals** is kept and widened, because custom is how a solved problem is
   passed on without genes.
5. **Later brain regions are added, not swapped in**: the picture of what follows what, then a
   model of what another animal wants, then signals with meaning. The last two are unsolved at
   low cost by anyone we found.
