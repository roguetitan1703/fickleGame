# First sweep: lead's notes from the four Sonnet reports (27 Nov 2026)

Kept short. Most of this rests on search summaries, not opened pages; treat as leads to check,
not as findings. The four Opus files (01 to 04) go deeper.

## Artificial-life simulations

- **Creatures (1996).** Brain of lobes (grids of neurons) with one-way links; about 950 neurons,
  5,000 links, nine lobes; wiring kept sparse because full wiring was about a million links.
  Sight is 26 object categories, not pixels. Attention and decision are winner-takes-all.
  Hunger, pain, fear are chemical levels with half-lives; drives hurt when raised and reward when
  lowered. Nineteen inborn instincts are stored as genes and train the brain during sleep.
  Genome is one copy with crossover and mutation. Verdict by its own author: norns "could learn
  but could not think"; critics: "habit machines". Mutations made loops (walking into walls from
  accidental pleasure chemistry).
- **Polyworld (1994).** A net of about 200 neurons built from genes (cluster counts, densities),
  Hebbian change in life, input a strip of pixels, seven outputs. About 300 animals a run.
  Behaviours seen: "frenetic joggers", "indolent cannibals" (needed a rule change), edge runners.
  Reviewer: brains hard to analyse, conclusions hard to draw.
- **The Bibites.** Evolved net starting empty; no learning in a life found; developer calls the
  brain view "very confusing and complex".
- **Tierra, Avida.** Evolution without brains; novelty stops; no complexity growth measured.
- Recurring: brains hard to read; cost forces small sparse brains; mutation finds exploits;
  evolution stalls; lifetime learning is the weak spot everywhere.

## Games

- Authored methods: state machines, behaviour trees, scored needs (utility), goal planners.
  Nothing is learned.
- **The Sims.** Needs bucketed by urgency; only the top bucket's needs are considered; objects
  are scored against them; pick by weighted chance or it looks robotic. Autonomy was reportedly
  made worse on purpose so play stays fun (unconfirmed).
- **Black & White.** Belief-desire-intention; desires as small perceptrons, "opinions" as
  decision trees, taught by slap and stroke. Players reported the blame problem: feeding a
  hungry creature taught it to eat when tired.
- **Rain World.** Creatures have survival needs, dens, relationships; live off-screen; the
  author admits self-caring creatures can be unfair to the player.
- **Cheap at scale.** Decide only when the action queue is empty or an action fails (Project
  Highrise, 1,000 characters at 60 frames a second); spend detail where it is noticed; cache.
- **WorldBox.** No brain view confirmed. The brain graph Om remembers is more likely The Bibites
  or a similar evolving-creature game (unconfirmed).

## Cheap brain models

- **Shared vertebrate plan (Grillner, read).** The selection centre is the same from lamprey to
  primate over about 560 million years: every motor programme is held back all the time and one
  is released; a "go" path, a "no-go" path and a fast "stop" path; background dopamine sets how
  ready the whole thing is. New behaviours by adding modules. How competing programmes are
  ranked is stated as not understood.
- **Bennett's five steps:** steering (worms), reinforcing (first vertebrates), simulating (first
  mammals: imagining), mentalizing (primates), speaking (humans). Popular summary only.
- **Ant route memory (Ardin 2016, read).** 360 inputs spread onto 20,000 cells, each sampling 10
  inputs, about 1% active, one output; one-shot learning by weakening tagged links on reward.
  Holds about 375 views. It only knows "familiar", no shortcuts.
- **Insect homing (Stone 2017, read).** About 16 to 18 cells a layer keep heading and a home
  vector; a robot returned within 16 cm after 6 to 12 m.
- **Fly smell coding (Dasgupta 2017, summary).** 50 inputs to 2,000 cells, top 5% kept.
- **Cerebellum to tile coding (summary).** Overlapping tilings, one weight a tile; cheap; needs
  tuning; memory blows up with many inputs at once.
- **Dopamine as "better or worse than expected"** (Schultz, Dayan, Montague 1997).
- **Drive reduction as reward** (Keramati and Gutkin 2014): reward is movement toward the
  body's set points.
- **Wanting = learned value times present body state** (Zhang 2009; salt appetite).
- **Three controllers** (Daw, Niv, Dayan 2005): inborn responses, habit, goal-directed; the more
  certain one wins. Inborn responses can act against the animal's interest.
- **Cheap pictures of the world:** successor representation (place cells as a predictive map;
  relearn only the reward part when needs change); replay of remembered steps as planning;
  episodic control (remember the best outcome seen from a situation), strongest early in learning.
- **Prepared learning** (Garcia): taste goes with sickness over hours; light and noise do not.
- **Tyrrell 1993:** compared action-selection schemes in a simulated animal world with 15
  sub-problems. Results not obtained in this sweep.

## Evolution with learning, testbeds, goals

- **Hinton and Nowlan 1987:** learning in a life lets evolution find what it could not alone.
- **Ackley and Littman 1991:** evolved networks that generate their own reward signal
  (unconfirmed detail: an inherited "what feels good" net and a learned "what to do" net).
- **Singh, Lewis, Barto 2009:** the best inborn reward is not the same as fitness.
- **Gupta 2021:** richer environments breed bodies that learn faster; things learned late by
  ancestors appear earlier in descendants.
- **Open-endedness (Taylor 2015):** variation, selection and inheritance are not enough;
  "remains an elusive goal". Requirements include a medium allowing unlimited kinds of
  individuals and interactions.
- **Testbeds score by achievement lists**, not reward (Crafter: share of lives in which each
  achievement was unlocked, combined so hard ones count more). Animal-AI uses held-out tasks
  from animal studies.
- **Speed is the enabler:** Craftax runs a billion steps in under an hour on one graphics card;
  Neural MMO about 3,000 agent steps a second per processor core. Simple survival learners are
  given a million to a billion steps.
- **Richness and numbers matter:** some behaviours appear only in large enough worlds and
  populations (Bejjani 2025, 60,000 agents; JaxLife); competition between agents drives skill
  better than curiosity alone (hide-and-seek).
