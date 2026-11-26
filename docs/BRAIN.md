# Brain: a proposal (27 Nov 2026, not yet accepted)

Status: the lead's proposal after Om's direction of 26 and 27 Nov. Nothing here is built. Where it
disagrees with KERNEL.md section 3 ("the picture"), this note is the newer thinking and KERNEL.md
is changed only once Om accepts it.

## The problem

- The pen's mind is one lookup table. It senses in classes (5 sizes, 3 hardnesses), matches
  exactly, stores one average per act, and blames whatever act was under way. Five passes of hand
  corrections in one week were all this one fault.
- Ten brain parts each with its own rules would never be finished.
- One memory searched by likeness is only the memory part of a brain, and its cost grows with
  what the animal has learned.

## What is asked for

1. Made in the image of a real animal brain, part by part.
2. One substance, so parts are regions of it and more can be added later.
3. A small, fixed cost per animal per minute, whatever it has learned. Thousands of animals.
4. Genes lay it out; breeding mixes it; a brain can be saved to a file.
5. Repeatable: whole numbers, seeded draws, no sin or exp.
6. Not over-reaching. A good simple animal first. Chains such as "carry a stone to a nut" later.

## What real animal brains do (from fish to mammal, the shared plan)

These are the findings the design copies. They are from the lead's knowledge, not fresh reading;
each is to be checked when its part is written in full.

1. **The body sets the drives.** The lowest part of the brain reads the body (energy, water,
   heat, damage) and sends a few slow signals over the whole brain. A salt-starved rat wants salt
   at once, with no new learning: what a thing gives is learned once, how much it is wanted is
   set by the body at that moment.
2. **Movements are ready-made.** Walking, biting, swallowing are finished programmes low in the
   brain. The rest of the brain only picks one and aims it.
3. **A newborn already responds.** Simple detectors (small and moving, looming, sweet, bitter,
   pain) are wired straight to approach, flee, take in, spit out. This is inherited.
4. **Situations are held as a sparse pattern.** In the insect learning centre, in the cerebellum
   and elsewhere, a few inputs are spread over very many cells, each watching a small mix of
   inputs, and only a few per cent fire at once. Like situations share cells, unlike ones do not.
   That is how one bad meal generalises to similar food without spoiling everything else.
5. **Learning sits in one layer of links, changed by one signal.** The links from those cells
   onward change only when a body-wide signal says "better than expected" or "worse than
   expected". Harm teaches in one go, even hours later (taste aversion); mild good teaches slowly.
6. **Choosing is a contest.** Every ready-made movement is held back all the time. The urges
   compete, one is let go, and it holds the floor for a while so the animal does not dither.
7. **Place has its own cells** of the same sparse kind, and sleep replays the day into them.
8. **A bigger brain is more of the same cells**, which buys finer distinctions and, with cells
   that fade slowly, holding a goal and looking a step ahead.

## The design

One substance: **cells and links**. Three kinds of thing are done with it, and no more.

### A. Fixed links (inherited, never change in life)

- From body readings to the **drive signals**: hunger, thirst, hurt, tired, alone, cold, full
  (as now), plus alarm and, later, season and mating.
- From simple sense detectors to act urges: the **inborn responses**. Sweet smell: approach and
  take in. Pain on contact: let go and withdraw. Something large moving fast toward me: retreat.
  Today's four "born knowing" entries become these.
- These come from the genes and are the animal on its first day.

### B. Banded cells (the sparse layer)

- Senses arrive as **amounts**, not classes: size against own trunk, hardness felt, height
  against own reach, distance, moving or still, and smell and colour as a few amounts each.
  Inner senses arrive the same way: each drive, gut fill, wet, light, holding or not.
- A **cell** watches two or three of these amounts and fires for one band of each. The cells are
  arranged in sets; in each set the bands are shifted a little, so every situation fires exactly
  one cell per set. Close situations share most of their cells; distant ones share none.
  (This is the cerebellum model of the 1970s, which became the standard cheap way to learn over
  amounts. It needs a handful of whole-number steps per set.)
- Which amounts each set watches, how wide its bands are, and how many sets there are, are in
  the genes. More sets is more nerve and costs food.

### C. Learned links, changed by one teaching signal

From the cells that fire, two bundles of links run on:

- **What it gives** (the fear-and-liking part): for the thing attended to, the expected change in
  each need from having it. Wanting is this times the drives of the moment, so a thing known to
  hold water is wanted the instant the animal is thirsty.
- **What to do** (the habit part): a strength for each act urge in this situation.

After each act the brain forms **one number: did discomfort change by more or less than this
situation led it to expect?** That number changes only the links of the cells that fired lately
(each keeps a mark that fades over a few acts, so the step before a reward gets some credit
too). Worse-than-expected from pain or sickness uses a high rate; better-than-expected a low one.

Because the signal is measured against what the situation alone predicted, an act is no longer
blamed for rain that would have fallen anyway.

### Choosing

1. Each thing in view gets a pull: inborn response plus what it is expected to give, times the
   drives. The strongest pull takes attention. Novelty adds to the pull when the drives are quiet.
2. For the attended thing, the act urges compete: inborn links plus habit strengths.
3. The winner is let go and keeps a bonus while it runs. Alarm sharpens the contest; calm
   loosens it, which is where trying new things comes from.

### Regions, and what is added later

| Region | Real counterpart | Made of | When |
|---|---|---|---|
| Drives and body signals | lowest brain, body chemistry | fixed links | first |
| Inborn responses | brainstem and midbrain detectors | fixed links | first |
| Sparse layer | insect learning centre, cerebellum, cortex | banded cells | first |
| What it gives | fear-and-liking centre | learned links | first |
| What to do, and the contest | selection centre | learned links | first |
| Teaching signal | the "better or worse than expected" signal | one number | first |
| Place cells | map centre | banded cells over position | second |
| Sleep | replay | decay and replay of marks | second |
| Holding a goal | slow-fading cells | banded cells that fade slowly | later |
| Looking a step ahead | prediction | links from cells to next cells | later |
| Others and signals | social parts | banded cells over individuals and calls | later |

Every later row is more cells and links of the same kind. Nothing is rebuilt to add one.

### Genes

- Body growth numbers (as LIFE.md).
- The fixed links: drive comfort levels and inborn responses.
- For the sparse layer: number of sets, what each watches, band widths.
- Rates: teaching rate for good and for harm, how fast marks fade, how strong the winner's bonus.
- Not inherited: every learned link. It dies with the animal and passes only by watching.

### What each of this week's faults becomes

| Fault found by tracing | Why it cannot arise in this form |
|---|---|
| "Eating fills me", learned full, expected when empty | gut fill is an input; full and empty fire different cells |
| Rest blamed for rain | credit is the difference from what the situation predicted |
| A drink untaught by drinking when sated | thirst is an input; sated drinking teaches only the sated cells |
| A new colour is a wholly new thing | nearby bands share cells |
| Either tried or not: 0 or 1 | strengths move by degrees, shared across like things |

## Instincts: fed now, bred later (Om, 27 Nov)

Starting from nothing and letting instincts evolve is not possible yet: it needs very many
generations of very many animals, and a generation here is still a year or more. So:

1. **Now:** the lead writes the inborn links by hand (a short list, below) and they are held
   constant. Only the learned links change, within one life.
2. **Later, when breeding is sound:** the same inborn links are numbers in the genes. Copying
   errors nudge them, so instincts drift and are selected like a leg is.
3. **Later still:** an animal whose inborn links happen to lean toward what its parents had to
   learn does better, so what is learned every generation slowly becomes inborn. Nobody codes
   this; it follows from 2.

The rule that makes this work: **an instinct is data, never code.** It is a link from a named
sense to a named urge, with a strength. A hand-fed one and an evolved one are the same thing.

First hand-fed list (each is one link or a few):
sweet smell: approach, take in. Bitter taste: spit out. Pain on contact: let go, withdraw.
Large thing closing fast: retreat. No footing in water: paddle, head for the nearest footing.
No air: struggle upward above all else. Cold: seek cover, seek others. Dark and tired: lie down.
Full gut: stop taking in. Another of my kind: approach. Something new and nothing pressing:
approach slowly, touch before taking in.

## Seeing a brain

A brain here is a web, and can be drawn as one (see `brain-sketch.svg`): senses on one side,
cells in the middle, what a thing gives and the urges on the other side. Inborn links grey,
learned links coloured, thicker when stronger. Cells light up as the animal lives. The replay
page gets this view for any animal picked, and a saved animal is this web in a file.

## The range of what an animal does

Not a build list. It is the look ahead: everything the brain must have a socket for, so that
adding it later means a new sense, a new drive or a new ready-made movement, and no change to
the brain itself. Each item needs three things: the **world** must make it matter, the **body**
must allow it, and the **brain** must have the inborn link or be able to learn it.

| Side of life | What animals do | In the pen now |
|---|---|---|
| Keeping the body going | eat, drink, breathe, keep warm, keep cool, rest and sleep, void, heal, groom | eat, drink, warmth, rest, heal |
| Getting food | find, tell good from bad, taste new food warily, open (crack, dig, peel, shake down), catch, scavenge, eat ahead of winter, store, remember where and when | find, tell, open, catch hoppers; places |
| Moving | walk, run, climb, swim, wade, dig, jump, squeeze through; learn its own body; routes; a home range; travel with the seasons | walk only |
| Danger | notice, freeze, flee, hide, fight back, warn others, shun the place it happened, fear of height, deep water, fire | harm from things only |
| Shelter | find, choose, return to, improve (nest, burrow, heap) | find cover |
| Others | know individuals and kin, keep together, rank, share and steal, play, groom, call, mark, copy | company, copying |
| Breeding | find and choose a mate, court, compete, carry young, give birth, feed, guard, teach; the young follow, beg, play, grow | none |
| Time | day and night, seasons, weather coming, growing up, growing old | day, season, rain |
| Things | carry, use as a tool, join, build | carry, tool |
| Its own mind | curiosity, wariness, habit, attention, giving up, boredom | curiosity |

Swimming, as the worked example: the world must have water deep enough to drown in; the body
floats or sinks and paddles well or badly by its parts, so not every body can swim; the brain has
an inborn "no footing: paddle" link and gets better with practice, or learns to keep out. None
of that is a swimming rule.

What this list asks of the design, which it already allows: senses, drives and ready-made
movements are open lists. The first build must not fix their number anywhere.

## Limits of this brain as planned (first regions only)

Roughly the learner of a fish or a lizard, not of a rat or a crow.

**Expected to be seen:**
- competent on day one from inborn links;
- learns what things give; shuns a poison after one meeting; treats like things alike;
- wants by its body's state (thirsty: water; full: nothing);
- learns which act works on which sort of thing, and chains of two or three acts;
- settles into habits; two animals with different pasts behave differently;
- false beliefs from coincidence, as real animals have;
- with place cells: returns to good spots, shuns bad ones.

**Out of reach, and why:**
1. **No picture of what will happen.** It knows "this is good" and "do this here", not "if I do
   this, that follows". So no planning, no detour, no solving a new problem at first sight.
2. **Short reach in time.** Credit fades over a few acts. Storing food, fattening for winter,
   building, travelling for a later need cannot be learned in a life; they must be inborn.
3. **One thing at a time.** It attends to one thing. "This stone on that nut", "the one behind",
   "nearer than" are not held. Tools work only as a chain of habits, and weakly.
4. **No events and no clock.** Not "there was fruit there this morning" or "it will be back in
   two hours". Place cells give "good place", not facts.
5. **It can only tell apart what its cells split.** Two things that differ in a mix no cell
   watches are one thing to it. The hand-chosen layout is the weakest point of the design.
6. **Slow except for harm.** Rare things (a food met once a year) get too few tries.
7. **No individuals.** Another animal is "a thing like that": no mother, friend, rival or rank.
8. **No meaning in signals, no teaching.** Calls can only be inborn.
9. **No new movements.** It picks among ready-made acts and gets surer, nothing more.
10. **Breeding can tune strengths, not invent a new kind of sense or cell**, unless the layout
    itself is put in the genes.

Limits 1 to 4 are one missing region: links from cells to the cells that come next, which is a
learned picture of the world. It is the large later step and is untried. Limit 7 is a region of
cells over individuals. Limit 5 is eased by more cells and by breeding the layout.

## Cost, by hand (estimate, to be measured)

- Now: 0.48 s per pen day for 50 animals, which is about 7 millionths of a second per animal
  per minute for everything.
- Proposed, per decision: up to 9 things in view, 16 sets each, a few steps per set: about 500
  steps to find the firing cells; 16 links times 7 needs for each thing: about 1,000; 16 links
  times about 25 act urges for the attended thing: 400; the update afterwards about 500.
  Under 3,000 simple steps, a few millionths of a second.
- So a brain costs about as much as the present table mind, and stays the same after years of
  learning. A thousand animals for a 60-day year: roughly ten minutes. Unmeasured.
- Memory: 1,024 cells times (7 needs + 25 urges) small numbers is about 64 KB an animal;
  10,000 animals about 640 MB. Storing only cells ever fired would cut this several times.

## Expectations to write before any build (the jobs, as behaviour to see)

In the small pen, the new brain beside the old table mind, same seeds:

1. Day one: a newborn approaches and eats sweet-smelling food with no learning.
2. Poison: after one pale cap, at most one more in 30 days (the table mind took six or seven).
3. Likeness: a fruit of a shifted colour is eaten on first meeting; a cap of a shifted colour
   is still avoided.
4. Body sets wanting: an animal made thirsty walks to water it found while not thirsty.
5. No dithering: fewer than a set number of changes of mind per hour beside food.
6. Fullness: no drinking or eating when full, without the hand-made refusal rule.
7. Speed: at most the present cost per animal, and no slower on day 60 than on day 1.
8. All the small pen's present checks still pass.

## Risks

- This kind of learner needs many tries. Strong inborn responses and the high rate for harm are
  the real brain's answer; whether they are enough here is the first thing to measure.
- Chains of several acts come only through the fading marks until "looking a step ahead" is
  added. Cracking a nut with a stone may be lost for a while. Accepted for now.
- Harder to read than a table. Every cell is tied to named amounts, and a trace must print, for
  a thing, what the brain expects it to give and its three strongest urges.
- The band layout has to be chosen well. It is in the genes so it can be tuned by breeding
  later, but the first layout is the lead's to work out by hand.

## Order of work

1. Om accepts or changes this note.
2. Lead writes the exact rules for the "first" rows (inputs, band layout, rates, the contest)
   and the fixed boundary: senses in, act out, change in needs back.
3. A builder puts the boundary in and the new brain behind it; the table mind stays as it is.
4. Small pen, both brains, the eight expectations above.
5. Only then the bigger pen, the winter sums with body organs, and breeding.
