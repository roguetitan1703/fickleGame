# 1. Purpose and bets

Written by the lead (the AI session that directs the work for the owner), 30 Nov 2026.

Questions answered here:

- What will the finished simulation let you find out that you can't find out now?
- What is the smallest thing you'd accept as a "human" in it?
- What result would make you stop?

Terms used: **the owner** is the person whose project this is. **The lead** is the AI session
that plans, judges and writes the record. **The pen** is the small test world (cells of about a
metre, steps of a minute) in which single animals with a body and a brain live; it replaced an
earlier, coarser world map. **A brain** is the code that picks an animal's next act from what
its body senses.

## The record

### What the owner has said the thing is for

All quotes are the owner's, from `docs/STORY.md` and `docs/HANDOVER.md`.

- "I want to build a simulation which reaps results and situations that you and me can't think
  of, and would be surprised." (STORY 12)
- "New discoveries can self-record. That is my main goal here." (STORY 12)
- "How can new traits come up by themselves, new things come up by themselves, and we label
  them? I want to make a game that is made such a way that it can self-evolve, and I think this
  is the true novelty now." (STORY 12)
- "I don't want to build NPCs which follow something. I want to build some algorithm that
  brings up innovation in how we model our characters, and their thinking, and how they
  interact their own bodies." (STORY 12)
- "I don't want to dictate the future. I just want to make the ingredients and things so that
  right things would get discovered, but it would still be different for people. And things
  would get discovered at different times." (STORY 4)
- "I eventually want to place animals and creatures on it and watch them become a civilization.
  Watch them hunt, camp, sleep, form towns, cities, make inventions." (STORY 11)
- "What if I want to see how civilization would become if the sun was radioactive, or if we
  had nitrogen and no oxygen?" (STORY 9)
- It is "personal, for fun, not commercial" and "I want a game which I can see." (STORY 1, 2)

### Questions the owner asked that the finished thing is meant to answer

From STORY 9 and 14, each marked there as "still unanswered by anything built":

1. "If everything gets copied imperfectly, then how will a civilization keep a rare invention
   where it was 0% chance of surviving, teaching and replication?"
2. "Will we create checks to see if civilizations even converge, or if people are even able to
   make inventions, do the inventions converge?"
3. What the player is: an observer, a hand, or something creatures hold beliefs about.

### What the record says a "human" is

Nothing. No document defines the smallest thing that would count as a human or a people.

What exists nearby:

- `docs/STORY.md` 5: the first timeline is cut short on purpose: "Till villages and farming is
  okay. Even before it. Let's get the basics dense and right."
- STORY 6: "they should be able to rise up and at least reach farming. And hunting."
- STORY 7: "Consciousness should have levels." Mind is meant as a quantity present in degrees,
  not a kind of creature.
- STORY 8: "We label them as war, peace, kingdom, tribe, village, family, but it's our name."
  By the project's own law (rules read properties, never names) there is no creature type
  called human in the code and none is planned.
- `docs/PROBLEM.md` item 15: "People later must not mean a rebuild."
- `docs/WANTS.md`: 130 wanted behaviours, 30 unwanted, twelve tests. HANDOVER section 1: "The
  owner has not yet marked it up." Whether that is still so on 30 Nov: not checked for this
  document.

### What the record says would stop the work

There is no stop line for the project as a whole. None was ever written.

What exists:

- Stop lines for single experiments. `docs/PROGRAMME.md`: "A question, a prediction and a stop
  line are written before a run." `docs/LOG.md` holds about thirty; several were reached and
  acted on (a claim withdrawn, a kind of brain not bred, a design dropped).
- One stop line for a brain design: Builder B's second design is dropped if its selected list
  keeps fewer than 10 of 48 animals alive at day 40 on held-back worlds (`LOG.md`, 30 Nov). On
  the owner's word of the same day this became advice to that builder, not a rule.
- The exam's own failure condition (`docs/ML-TASK.md` 1): a brain that "has to be built or
  tuned again for a new food or season ... has failed".
- The owner's standing complaint, which has acted as a stop twice: "I'm feeling it to become
  boring, slowly" (24 Nov), and the instruction of 25 Nov to "tear apart the approach and see
  the problems and fix them instead of working under the same bad assumptions". Each ended a
  line of work (the plant-only world; the "dish", a separate program meant to prove the whole
  design at once, which failed six builds in two days).

### Where the work actually stands against the purpose

- The world map engine and a published page exist (HANDOVER 3). Its first creatures are fixed
  numbers and named actions; HANDOVER calls them "scaffolding, not the goal".
- Since 25 Nov all effort has gone into one animal's body and brain in the pen.
- `docs/research/28`, "What nobody has shown": "An animal not told the world's rules alive at
  day 160." That line is not quite right: document 7 found one such animal in Builder B's own
  output (one of 96, on a world used for building, alive on the last day of a 160-day run with
  13,712 kJ of fat and losing about 1,930 kJ a day). No untold animal has been run past day
  160, and none has been alive at day 160 on a held-back world.
- Nothing of custom, copying, signals, tools made and kept, or two animals sensing each other
  has been built in the pen (Work OS State, Later: "creatures do not sense or act on each
  other yet").
- The recorder (the part that is to notice and write down what is new) finds about 527 things
  per world on the old map; 8 of the top 25 are statistical artefacts (HANDOVER 3). It has not
  been worked on since.

## Reading

Everything below is the lead's own view, written for this document. None of it has been put to
the owner.

### What it would let us find out

Stated as questions with an answer that could come out either way:

1. **Does an invention that needs several steps, found once by one animal, last?** With
   imperfect copying and death, either it is lost within a few lives or it is held by a group.
   The finished simulation would give the number of generations it lasts as a function of group
   size, how it is copied, and how much it pays. This is the owner's first open question, and
   it is a real one in the study of culture: nobody can run it on animals.
2. **Do separate worlds find the same things in the same order?** Run fifty worlds from one
   set of laws and compare what was found and when. This is the owner's second question.
3. **What changes when a basic condition changes?** A colder world, a longer hard season,
   scarcer water: which of the things found depend on it.
4. **What do animals do that nobody listed?** The owner's first aim. It cannot be stated as a
   test beforehand, only checked afterwards against the list of what was written into the code.

What we can find out now is none of these. Today the pen can answer: how long a given brain
keeps one animal alive in a given world, and why it died.

A caution the reader should hold us to: questions 1 to 3 are only worth asking if the animals'
behaviour is not written by us. Every piece of structure a brain's author puts in (for example
"value a walk together with the eating it allows", `research/28` item 7) is behaviour we wrote.
The more of it there is, the less a later "discovery" means.

### The smallest "human" I would accept

Not defined by the owner, so this is a proposal. An animal counts when all four of these have
been measured in animals that were told nothing about the world:

1. It gets food that needs two or more acts in order (lift a stone, strike, eat), learned in
   its own life or from another animal. Not yet shown by any brain (`research/28`).
2. A second animal that watched it gets there in measurably fewer tries than one that did not.
   Nothing built.
3. The habit is still present in the group after everyone who first had it is dead. Nothing
   built; breeding and young do not exist in the pen.
4. It keeps something for later: carries a tool to where it will be needed, or stores food for
   the hard season. Nothing built. (The body lays up fat; that is not this.)

Speech, fire, farming and villages are deliberately not on the list. If these four hold, the
owner's question about a rare invention surviving can be asked. If they do not, it cannot.

### What would make me stop, or advise the owner to

Again a proposal; the owner has set none.

1. **The world, not the brain, is at fault.** If an animal that is told everything cannot live
   through the year, no brain will. Document 3 holds what is measured on this.
2. **Survival only ever comes from what we wrote in.** If, after both builders' budgets are
   spent, the only untold animals that pass day 160 are ones whose inborn list works as well
   with learning switched off from birth, then selection has packed a habit and there is no
   learner. The check exists (the "frozen from birth" run) and has been run for one brain only.
3. **Each new ability needs new hand-written structure.** If the second ability (food behind
   one act) and the third (food behind two) each need the author to add a part made for it,
   the approach does not scale to things nobody listed, which is the purpose.
4. **The arithmetic of time does not fit.** If one learned thing needs more lives than a
   person will wait for, on a PC, the owner cannot watch it. HANDOVER 5 item 9 says this sum
   was never done for the dish. It has not been done for the pen either.
5. **The owner is bored.** It is a personal project. Six days have now gone into survival
   figures with nothing new on screen (HANDOVER 5 item 11 named this as a fault on 25 Nov; it
   is still so).

## Not known

- The owner's own answer to "what is the smallest thing you would accept as a human". Never
  asked in the record. Ask the owner.
- The owner's own answer to "what result would make you stop". Never asked. Ask the owner.
- Whether the owner has marked up `docs/WANTS.md`. Not checked.
- Whether any question in "What it would let us find out" is one the owner would rank first.
  The ranking in HANDOVER 1 is of aims (surprise, self-recording, self-evolving), not of
  questions.
- How many lives one learned thing costs, and how many lives a PC can run in an evening. Never
  worked out for the pen.
