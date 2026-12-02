# The problem, whole (27 Nov 2026)

**Overtaken, 30 Nov 2026.** The road in section 10 is overtaken (the rest stands as the statement of the problem) by `RESEARCH-PLAN.md`, which Om adopted
on 30 Nov 2026 and which is now the one plan. Kept as the record of what was meant then.

Written by the lead at Om's request: recall everything he has asked for, the milestones and our
discussions, and combine them into one problem; read it back; then research against it. Sources:
`STORY.md` (his words), `HANDOVER.md`, `WANTS.md`, `KERNEL.md`, the ten milestones (Work OS note
"The road"), the decisions in the Work OS State, and the conversation of 26 and 27 Nov.

## 1. The goal in one paragraph

Build a world, watched from above and touched with brushes, made only of ingredients and laws,
in which living things with real bodies and real minds keep developing with no script: they find
uses for their own bodies, learn, copy each other, make things, settle, and in some worlds
become something like a civilisation, differently each time. The game notices what is new and
writes it down by itself. The result should surprise the two people who built it. It must stay
interesting to watch while it is being built. Later it should also be sound enough to serve as a
place where different ways of learning can be tried on its inhabitants, run for years, and saved.

## 2. What Om has asked for, in order of weight

1. **Surprise is the product.** "A simulation which reaps results and situations that you and me
   can't think of."
2. **Discoveries record themselves.** The game notices and names what is new.
3. **It evolves by itself.** New traits and new things come up unasked and are labelled after.
4. **Inhabitants that are not NPCs.** "Some algorithm that brings up innovation in how we model
   our characters, and their thinking and how they interact their own bodies."
5. **The long arc:** creatures become a civilisation (hunt, camp, towns, inventions), unscripted.
   "I don't want to dictate the future. I just want to make the ingredients."
6. **Seeded, not evolved from nothing**, with evolution continuing.
7. **Interesting to watch**, with good art, zoom from the whole world to the ground, brushes.
8. **Dense, well-understood first building blocks** before a long timeline; stages with bars.
9. **A world whose basic conditions can be changed** to ask "what if".
10. **One converged design**, not one logic at a time.

Added on 26 and 27 Nov:

11. **The organism must be real**: a body of organs and a nervous system, an animal brain in the
    image of real brains, built as one substance with parts as regions, not ten rule sets.
12. **Instincts are data, never rules**: hand-fed and held constant now, bred later.
13. **Genes and heredity settled before breeding.**
14. **Goals must cover every side of an animal's life**, looking ahead to what else belongs.
15. **People later must not mean a rebuild.** What drives a life changes with the era: first
    staying alive, warm and breeding; later other problems. Tools are for the later inhabitants;
    ordinary animals use them only in simple ways.
16. **A test bench for learning methods** once the world is sound: run for years, save the
    inhabitants.
17. **Cheap enough for very many agents.** A network is acceptable only if it is cheap.
18. **Do the research; do not settle for one idea from the lead's own head.**

## 3. The laws (what may never be done)

From `DESIGN.md`, `KERNEL.md` and the "not wanted" list:

- Quantities, not types. Rules read properties, never names. Names are put on afterwards.
- Nothing happens because a rule says "now this happens". No list of named actions, jobs,
  species, ages or technologies. No ladder every world climbs.
- Every trait has a cost. A limit comes from a cost that grows, never from a cap.
- A creature does not know its own body's uses at birth; it finds out by trying.
- What is learned dies with the knower unless shown to another. Thinking is paid for in food.
- Mistakes are possible and cost. Creatures do not all do the same thing.
- Every event can answer "why". No strangeness from dice alone.
- No world that settles for good, and none that only collapses.
- People are not the goal; thinkers may never arrive or may be something else.
- The player is not needed; the world runs and is interesting untouched.
- No live AI model drives any character.
- Depth that cannot be seen and recorded does not count.
- Repeatable: the same world code and inputs give the same world.

## 4. The inhabitant

One loop, the same for a beetle and a builder, differing only in amounts (`WANTS.md` part 4,
`KERNEL.md` section 3, and the direction of 26 and 27 Nov):

- A **body** grown from an inherited recipe that can lengthen, copy and lose parts; parts made
  of tissues; senses and movers are parts; everything it can do is worked out from the parts.
- **Needs** read off the body, each a distance from where the body is comfortable; an open list
  that includes company, standing, care, wanting to know and wanting one's acts to work.
- **Sensing** as amounts, never names. **A few primitive acts**, any part on any thing.
- **A brain** of one substance with regions: inborn links (instincts as data), learning from
  the change in its needs, a contest between urges, slow body signals that retune it.
- **A picture of what follows what**, run forward before acting by bigger brains.
- **Watching others** counts as weaker experience. **Others are remembered as individuals.**
- **Signals** are free numbers whose meaning is learned.
- **Things join into things**; made things have properties worked out from their parts.
- **Every act leaves a mark** on the world that lasts.
- **Heredity** acts on the recipe, the comfort levels, the inborn links, the learning rates,
  and how much is spent on brain at all.

## 5. The world

- Real units and balanced books for water, heat and nutrients; generated land; weather; seasons;
  about 190 settings of causes (this exists in `core/`).
- Materials as rows of numbers with reactions; later, materials and reactions that arise from
  what is combined; later still, a chemistry that differs per world (parked until one works).
- Plants by the same rules as animals in the end; rich flora and fauna; new kinds, "like how
  whales became".
- Rich enough to pose problems: a creature only finds uses for its body if the world gives it
  problems.
- Two scales that are not yet joined: the pen (metres, minutes) and the map (4 km cells, days).

## 6. The observer

- A recorder that finds what is new and names it in terms a person cares about. Today's finds
  about 527 things a world and reads as alarms.
- A diary that becomes a history the game writes about itself.
- A screen worth watching: follow one animal, a family line, a place; see why it did something.
- Open: what the player is (watcher, hand, or something the inhabitants hold beliefs about).

## 7. Constraints

- A PC; a phone gets a smaller world. Core has no dependencies. Whole-number or carefully
  repeatable arithmetic; seeded draws only.
- Speed measured today: 50 animals, one pen day in about half a second.
- The lead thinks, designs, draws and judges; workers build and run; expectations before runs.
- Usage matters: short sessions, small trials, look at one animal before running a hundred.
- **Something new in front of Om often.** He has said twice that it is becoming boring.

## 8. What exists

- The world engine and the web page with pixel art at six zooms (main, published).
- Scaffold animals in the big world (twenty fixed numbers, named actions; not the goal).
- The recorder and lab (finds alarms, not events).
- The pen (`pen/`, branch `pen-a2`): 96 m square, 12 founders with a seven-part body, ten acts,
  seven needs, a table mind that learns and copies, seasons, shelter, ten food sources, a
  replay. Milestone 1 passed. In milestone 2 nearly all die in the first winter.
- Design notes: `KERNEL.md` and its spec, `BRAIN.md` (proposal), `RESEARCH.md` and five reports.

## 9. What has failed, and why

- **The dish (24 and 25 Nov):** six builds in two days, none passed. Everything was built at
  once so faults hid each other; life was evolved from nothing though seeding was agreed; a
  per-world chemistry sat under everything; no day's budget was worked by hand; rounds were big
  and read from summaries; the proofs about minds waited behind ecology; nothing reached the
  screen.
- **The pen's table mind (26 and 27 Nov):** five passes of hand corrections on one winter. It
  senses in classes, matches exactly, learns one average with no surrounding conditions, blames
  whatever act was under way. *Creatures* had the same fault in 1998.
- **The lead's own recent misses:** proposed ten brain parts with ten rule sets, then one memory
  that was only the memory part and too slow; reported walking as forty times too dear when only
  the speed was slow; spent two days in design talk with nothing new to watch.

## 10. The road, and where we are

1. The pen on screen. **Done.**
2. A whole life: cold and shelter, a hunter, breeding with young, seasons, speed. **Here.**
3. Making things: join, shape, stack, fill; fire, drying, cooking as rows in a table.
4. Bodies that drift apart over hundreds of generations; plants by the same rules.
5. Into the big world: the pen's creatures replace the old animals.
6. Each other, deeper: signals that get meaning from use, bonds, kin, teaching.
7. Staying put: stores, built shelters, tended plants and animals.
8. Knowledge that outlives its finder; the game writes its own history.
9. The game around it: what the player does, screen, saves.
10. The parked wonders (magic, mystery, thinking plants), then release.

## 11. The hard parts, one by one

| # | Hard part | What we now know | What we do not |
|---|---|---|---|
| A | A cheap brain that keeps an animal alive with many needs | The shape that works elsewhere; our faults are known faults | How competing urges are ranked; nobody has shown one substance doing it |
| B | A body and world that pose honest problems | Real energy, cold and fat figures; refuges keep hunter and prey alive | How rich is rich enough; plants as living things |
| C | Heredity that yields new kinds, not drift | Genes as structure and settings; known traps | Whether enough generations fit in the time a person will wait |
| D | From learning animal to maker of things | Tool making is rare and mostly inborn in real animals | What lets made things arise unlisted; how properties of joined things are worked out so new uses appear |
| E | Custom: a find that survives imperfect copying | Copying where others feed is cheap and common | Om's open question: how a rare invention survives; what group size and teaching it needs |
| F | Signals that get meaning from use; knowing what another wants | Unsolved at low cost by anyone we found | Nearly everything |
| G | A recorder that names what is new in terms a person cares about | Today's reads as alarms | How others sift stories from simulations |
| H | Thousands of years, watchable | Decide on change; coarse far from the camera | How minute-detail pens and a coarse map give the same history; what to show |
| I | It keeps producing new things | Why worlds stall | What has been done that did not stall, beyond one system |
| J | Staying interesting to Om while it is built | He has said what bores him | What to put on screen at each step |

Research so far covered A and parts of B, C and I. **D, E, F, G, H and J have had none.**

## 12. Om's questions that nothing yet answers

- How does a rare invention survive imperfect copying?
- Do civilisations or inventions converge, and how would we check?
- What is the player: observer, hand, or something creatures hold beliefs about?
- How can new traits and new things come up by themselves and be labelled?

## 13. Reading it back: tensions the lead sees

1. **"One converged design" against "prove it in pieces".** The dish took the first to mean one
   program at once and failed. The answer held since: one design, proved in pieces that share
   its rules. The brain proposal must be checked against hard parts D to F now, on paper, so
   that it is not a design for animals only.
2. **Instincts fed by hand against "does not know its own body at birth".** Both are Om's. The
   line between them: an instinct may say "sweet smell: approach, take in", but never "this limb
   is for digging". Inborn links attach senses to the primitive acts, not parts to purposes.
3. **Inner senses (home direction, timers) against "nothing is declared".** They are allowed as
   senses, but each should in the end be an organ with a cost, in the body's recipe.
4. **My stage 3 said tools and saving for later are "not promised"; milestones 3, 7 and 8 need
   exactly those.** The stages were written for animals. The makers of milestone 3 onward need
   the picture of what follows what, relations between two things, and copying of a way of
   doing, and those must be designed in, not left as "later regions".
5. **A cheap brain for very many agents against a rich mind per inhabitant.** `WANTS.md` already
   says thousands of learners are feasible and hundreds of thousands are not. Most small
   creatures must run mostly on inborn links. The design needs brain size as a dial from the
   start.
6. **The miniature pen against the 4 km map.** Not designed. Hard part H.
7. **Two days of design and research against "show me something new".** The first builds after
   this must each end on screen.
8. **The test-bench wish against "no live AI characters".** They do not conflict if the bench is
   a separate use of the same world behind the mind's boundary, but the boundary must be built
   for it.
