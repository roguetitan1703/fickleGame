# 02. What real animals can do, grade by grade, and the cheapest mechanism proposed for each ability

Research date: 27 Nov 2026. Web only. Findings, not recommendations.

## How to read the marks

- `[read: URL]` means I opened that page and it says the claim.
- `[read: EPMC <doi>]` means I read the paper's abstract (not the full text) through the Europe PMC search service, at
  `https://www.ebi.ac.uk/europepmc/webservices/rest/search?query=DOI:"<doi>"&resultType=core&format=json`. Some
  records were found by a title search; the DOI names the record I read. Most claims marked this way rest on an
  abstract only.
- `[memory]` means I believe it but did not open a page that says it in this session. Treat these as leads to check.

What I could not open: Shettleworth's *Cognition, Evolution, and Behavior* (a book, not online); full texts on
Nature, Springer, Annual Reviews and most PubMed Central pages (login or bot checks); the Pravosudov and Roth review
of food hoarding; Burmeister's 2022 review of amphibian cognition (only a search summary); Perdeck's 1958 starling
paper and its 2020 and 2024 reappraisals (only a search summary); Garcia and Koelling 1966 (only a search summary
and Wikipedia). The grade summaries below therefore lean on primary abstracts plus a few reviews, not on the
standard textbook.

---

## Part 1. A ladder of abilities in real animals

### 1.0 The Animal-AI testbed's task list (a ready-made checklist)

The Animal-AI testbed paper groups 900 test set-ups (300 tasks, 3 variants each) into 12 kinds: introductory, Y-maze,
detour (including the transparent-cylinder task), radial maze, spatial elimination, delayed gratification, support and
gravity, object permanence, numerosity, tool use, weak generalisation (colours changed), and internal models (the
"lights" go off, so the agent must keep a picture of the scene) [read:
https://riunet.upv.es/bitstream/10251/176140/1/CrosbyBeyretShanahan%20-%20The%20Animal-AI%20Testbed%20and%20Competition.pdf].
A hand-coded agent that just steers toward food colours and away from bad colours scored zero on detours; the best
deep-learning entries scored close to zero on tool use, and no entry solved the harder tasks robustly (same source).
The project website lists finer test types, among them Thorndike escape boxes, T-mazes, ramp use, box pushing, "hot
zones" and moving food [read: https://sites.google.com/csah.cam.ac.uk/animalai/animal-ai-olympics].

### 1.1 Associative learning, one-trial aversion, generalisation and discrimination

All grades learn by association; the differences are in speed, what can be linked to what, and how abstract the rule
is.

- **Insects.** Honeybees learn odour-sugar links in proboscis-extension conditioning; spaced trials give much better
  long-term memory than massed trials, and the gain needs protein synthesis [read: EPMC 10.1101/lm.40001]. Fruit-fly
  odour-avoidance memory after extended training has two parts, one that fades within 4 days and a protein-synthesis
  dependent part that shows no decay over 7 days [read: EPMC 10.1016/0092-8674(94)90398-0]. Bees learn food aversions
  both to bad taste and to the after-effects of eating a toxin, through two separate signalling pathways [read: EPMC
  10.1016/j.cub.2010.11.040]. Beyond simple links, bees learn "same" and "different" rules and transfer them to new
  stimuli and even to another sense [read: EPMC 10.1038/35073582], and can hold a spatial relation (above/below)
  and a difference rule at once [read: EPMC 10.1073/pnas.1202576109].
- **Vertebrates.** Rats learn a taste aversion in one trial even when illness comes hours later (section 2.2).
  Bobwhite quail also learn in one trial, but unlike rats they link illness to a water colour as well as a taste,
  showing that which cues can be blamed differs by species [read: EPMC 10.1126/science.171.3973.826]. The bias in
  rats is Garcia and Koelling's cue-to-consequence result: tastes get linked to sickness, lights and sounds to shock
  [read: https://en.wikipedia.org/wiki/Conditioned_taste_aversion] (paper itself not opened). Common vampire bats,
  which eat only blood, do not form taste aversions (same Wikipedia page).
- **Not found.** I found no grade that lacks basic conditioning. The limit is in what is "prepared" to be linked.

### 1.2 Space: path integration, landmarks, detours, shortcuts, maps

- **Insects.** Desert ants keep a running home vector; they measure distance by stepping, so ants on stilts
  overshoot and ants on stumps undershoot [read: EPMC 10.1126/science.1126912]. Fruit flies learn visual places, using
  the ellipsoid body rather than the mushroom bodies [read: EPMC 10.1038/nature10131]. Whether insects have a
  cognitive map is disputed. Displaced bees tracked by radar set off home from arbitrary points and choose between
  two goals, which Menzel and colleagues call map-like [read: EPMC 10.1073/pnas.0408550102]; a 2014 study argued a
  clock-shift test ruled out the snapshot-plus-vector alternative [read: EPMC 10.1073/pnas.1408039111]; a group of
  navigation researchers replied that there was still no convincing evidence (letter title read; abstract empty)
  [read: EPMC 10.1073/pnas.1413581111]. Australian desert ants follow separate one-way routes out and back and behave
  as lost when put on their own outbound route, so their landmark memories are tied to the context they were learned
  in rather than knitted into a map [read: EPMC 10.1016/j.cub.2005.11.035]. A 2019 review concludes that a small "base
  model" (path integration, stored vectors to several places in one coordinate frame, and remembered views) explains
  most insect data without any knowledge of how places connect, though some results remain unexplained [read: EPMC
  10.1242/jeb.188094].
- **Fish.** Guppies learn a route to food just by shoaling with trained fish, and the route survives in a population
  after all trained founders are removed [read: EPMC 10.1006/anbe.1996.0318]. Goldfish allocentric (map-like) memory
  depends on a lateral pallium region, though methods are disputed [read: EPMC 10.1159/bbe/abqag007].
- **Amphibians and reptiles.** Green-and-black poison frogs trained in a water maze searched where the platform would
  be after landmarks were rotated 180 degrees; an older study had found no amphibian or lizard capable of complex
  spatial memory [read: https://phys.org/news/2019-06-poison-dart-frog-brains-mental.html]. A search summary of
  Burmeister's 2022 review says amphibians lean on response-based routes more than map-like links (not opened). A
  single red-footed tortoise learned an eight-arm radial maze, avoiding visited arms, without smell cues or
  stereotyped patterns [read: EPMC 10.1037/0735-7036.121.4.412].
- **Small mammals.** Rats picked the shortest new detour at once when a transparent barrier blocked a familiar path
  [read: EPMC 10.1111/j.1460-9568.2011.07653.x]. Rats and humans in a maze with changing obstacles moved most like
  agents using a successor representation (section 2.1), humans also somewhat like tree-search planners [read: EPMC
  10.1016/j.cub.2022.06.090]. Before moving to a known goal, rat hippocampus plays fast sequences of the path ahead,
  even for new start-goal pairs [read: EPMC 10.1038/nature12112]; rats pausing and looking back and forth at choice
  points ("vicarious trial and error") show place cells sweeping down each option in turn [read: EPMC
  10.1038/nrn.2015.30]. Fox squirrels organise caches by nut species when food comes from one spot [read: EPMC
  10.1098/rsos.170958].
- **Not found / disputed.** Bennett (1996) argued that no animal had conclusively shown a Tolman-style map, because
  every novel-shortcut result had a simpler explanation [read: EPMC 10.1242/jeb.199.1.219]. That view predates the
  rat sequence and SR work above but the core dispute (what counts as a novel shortcut) is unresolved [memory].

### 1.3 Timing

- **Daily rhythms** are near-universal [memory]; even jellyfish without a brain have a sleep-like nightly state
  (section 1.9).
- **Interval timing.** Bumblebees learn to time 6, 12 and 36 second intervals and can time two at once; the authors
  conclude there is no vertebrate/invertebrate divide here [read: EPMC 10.1016/j.cub.2006.06.064]. Siamese fighting
  fish show the standard fixed-interval pattern from 30 to 240 seconds [read: EPMC 10.1016/j.beproc.2004.08.007].
  Timing error grows in proportion to the interval (the scalar property) across species [read:
  https://en.wikipedia.org/wiki/Scalar_timing].
- **"When will food return."** Wild rufous hummingbirds with eight artificial flowers, four refilled 10 minutes and
  four 20 minutes after being emptied, returned sooner to the 10-minute flowers and matched the schedules, tracking
  eight places and times through the day [read: EPMC 10.1016/j.cub.2006.01.054]. Their median return times were 12 to
  14 minutes for the 10-minute flowers and no bird's median was shorter than the refill time, although single
  returns sometimes were: on average they erred late, not early [read:
  https://www.staff.ncl.ac.uk/melissa.bateson/Henderson_etal_2006.pdf].

### 1.4 Food storing, episodic-like memory, planning for a future need

- **Birds.** Scrub jays cached perishable wax worms and durable peanuts and, at recovery, searched for worms only
  after short delays, which shows memory of what, where and when [read: EPMC 10.1038/26216]. Follow-up work showed they
  update memory after emptying a cache, remember other birds' caches, and track relative time since caching [read:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC1088530]. Jays cached food where they had learned they would be hungry next
  morning and stored a food where it would be missing, independent of current hunger; the paper notes that rats and
  pigeons had shown future-directed behaviour only over very short times [read: EPMC 10.1038/nature05575]. Ravens
  chose and kept tools or tokens for use up to 17 hours later [read: EPMC 10.1126/science.aam8138]. Clark's nutcrackers
  cache many thousands of seeds and recover them months later [memory].
- **Small mammals.** Rats meet behavioural criteria for episodic-like memory: they track which locations replenish a
  distinctive flavour after a long delay and stop revisiting one after that flavour is devalued [read: EPMC
  10.1016/j.cub.2006.05.025].
- **Primates.** Bonobos and orangutans selected and kept a tool for use 1 hour, and in one experiment 14 hours, later
  [read: EPMC 10.1126/science.1125456].
- **Not found.** I found no claim of episodic-like memory or planning for a future need in insects, fish, amphibians
  or reptiles [memory: absence of evidence; mostly untested].

### 1.5 Tool use and tool making

The honest picture is that tool use is rare, mostly narrow, and in most species either inborn or a fixed routine
refined by trial and error. Tool making is reported only in mammals and birds [read:
https://en.wikipedia.org/wiki/Tool_use_by_non-humans].

- **Insects.** Ants drop stones into rival nests or carry liquid in leaves and mud; wasps tamp burrows with pebbles;
  bumblebees learned to roll a ball to a goal in the lab (same Wikipedia page). Bees that watched a demonstrator moved
  the nearest ball rather than copying the long move they saw [read: EPMC 10.1126/science.aag2360]. In string-pulling,
  2 of 25 untrained bees solved it alone, stepwise training took around 309 minutes per bee, and observers learned
  where to go (local enhancement) but not the pulling movement itself, which they found by trial and error [read:
  https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.1002564].
- **Fish.** Several wrasses smash shellfish on rock anvils; whether archerfish spitting counts as tool use is unclear
  [read: https://en.wikipedia.org/wiki/Tool_use_by_non-humans].
- **Reptiles.** A claimed stick-baiting by crocodiles was not supported by a 2019 study (same page).
- **Birds.** Egyptian vulture stone-throwing appears largely inborn; woodpecker finches have an inborn tendency refined
  by trial and error (same page). Hand-raised New Caledonian crows made and used tools with no adult or human
  demonstration [read: EPMC 10.1038/433121a]; regional tool shapes may also be passed on socially (same abstract).
  Rooks, which use no tools in the wild, bent wire hooks and used tools in sequence in captivity [read: EPMC
  10.1073/pnas.0901008106]. New Caledonian crows solve the easier "Aesop's fable" water-displacement tasks but fail
  harder ones [read: EPMC 10.1371/journal.pone.0092895].
- **Mammals.** Sea otters' stone tools are passed mainly from mothers; Shark Bay dolphin sponging runs down one
  matriline; captive Asian elephants modify branches; chimpanzee termite fishing is individually learned in captivity
  even though species-typical [read: https://en.wikipedia.org/wiki/Tool_use_by_non-humans].
- **Not found.** No tool making in insects, fish, amphibians or reptiles (same page). Rats and mice are not known to
  use tools in the wild [memory].

### 1.6 Object permanence, number, causal reasoning, inhibitory control

- **Object permanence.** Few-days-old chicks search for a hidden imprinting object (cited in the Animal-AI paper)
  [read: riunet PDF above]. Wild magpies progress through occlusion, visible displacement and A-not-B tasks [read: EPMC
  10.21203/rs.3.rs-11080063/v1 (a 2026 preprint)]. Carrion crows master visible displacements but make A-not-B errors
  and fail complex invisible displacements; cats understand less than dogs [read:
  https://en.wikipedia.org/wiki/Object_permanence]. Dogs pass invisible displacement only when the moving container
  ends next to the target box, which points to a simple associative rule rather than tracking the object's path;
  18-24 month children show no such dependence [read: EPMC 10.1037/0735-7036.118.4.421]. Great apes pass full
  invisible-displacement tasks [memory].
- **Number.** Honeybees learn "less than" over 1 to 6 items and extend it to an empty set [read: EPMC
  10.1126/science.aar4975]. Guppies, like students, are equally accurate for 1 to 4 items regardless of ratio and
  ratio-limited above that, suggesting two systems [read: EPMC 10.1371/journal.pone.0031923]. Red-backed salamanders
  spontaneously choose the larger quantity [read: EPMC 10.1007/s10071-003-0167-x]. Pigeons learn abstract numerical
  rules as well as monkeys [read: EPMC 10.1126/science.1213357].
- **Causal reasoning.** Partial in corvids (Aesop tasks above); chimpanzees copy irrelevant actions when they cannot see
  the mechanism but skip them when the box is clear, while children copy regardless [read: EPMC
  10.1007/s10071-004-0239-6]. I found no convincing causal reasoning in insects, fish, amphibians or reptiles
  [memory].
- **Inhibitory control.** Across 36 bird and mammal species tested on the cylinder and A-not-B tasks, absolute brain
  volume predicted success better than brain size relative to body; among primates diet breadth predicted it and group
  size did not [read: EPMC 10.1073/pnas.1323533111]. Guppies scored 58% correct on the cylinder task, comparable to most
  birds and mammals [read: EPMC 10.1038/s41598-017-13447-4]. The detour paradigm is an old general tool for this [read:
  EPMC 10.1007/s10071-017-1152-0].

### 1.7 Social life: recognising individuals, dominance, kin, social learning, teaching

- **Individual recognition.** Paper wasps (*Polistes fuscatus*) recognise nestmates by variable face markings:
  repainted wasps draw more aggression, which fades as the new marks become familiar [read: EPMC
  10.1098/rspb.2002.2031]; a close relative without such recognition lacks specialised face learning [read: EPMC
  10.1126/science.1211334]. Sheep remember 50 sheep faces for over 2 years [read: EPMC 10.1038/35102669]. In mice, the
  hippocampal CA2 region is needed to remember a conspecific but not for spatial memory [read: EPMC 10.1038/nature13028].
  Distinctive identity signals are expected to evolve where recognition pays [read: EPMC 10.1016/j.tree.2007.09.001].
- **Dominance and third parties.** Cichlid fish infer a rank order by watching fights among others (transitive
  inference) [read: EPMC 10.1038/nature05511]; pinyon jays infer their own rank against strangers they watched [read:
  EPMC 10.1038/nature02723]. But linear hierarchies can also emerge from a winner-loser effect alone in an agent model
  with identical agents (section 2.5).
- **Kin recognition.** Toad tadpoles prefer kin by chemical cues, consistent with phenotype matching [read: EPMC
  10.1007/s12038-009-0050-2]. Ground squirrels discriminate kin partly by being reared together [memory].
- **Social learning.** Fish (guppy routes above; archerfish learn to hit fast-moving targets by watching a group mate
  [read: EPMC 10.1016/j.cub.2005.12.037]); bearded dragons copy which side of a trap door a demonstrator opened, beyond
  local enhancement [read: EPMC 10.1007/s10071-014-0803-7]; wild great tits keep a seeded foraging technique for two
  generations by conformity [read: EPMC 10.1038/nature13998]; chimpanzees adopt their group's seeded technique and
  conform [read: EPMC 10.1038/nature04047]. Heyes argued that labels such as "imitation" and "local enhancement" are
  defined by ill-specified mechanisms and should be sorted by the kind of experience involved [read: EPMC
  10.1111/j.1469-185x.1994.tb01506.x].
- **Teaching.** Tandem-running ants: the leader slows to the follower's pace, the follower taps to continue [read:
  https://bristol.ac.uk/news/2006/879.html]. Meerkat helpers change how they provide live prey to pups as the pups'
  begging calls change with age, which speeds pups' learning without needing complex cognition [read: EPMC 10.1126/science.1128727]. Teaching is reported in bees, ants,
  babblers, meerkats and other carnivores but not chimpanzees [read: EPMC 10.1016/j.tree.2008.05.008].

### 1.8 Play, exploration, neophobia, innovation

- Bumblebees roll balls with no food reward; it meets five play criteria, young bees roll more, and bees prefer the
  colour of the room where they rolled [read:
  https://chittkalab.sbcs.qmul.ac.uk/2022/Galpayage%20Dona%20H.S.%20Do%20Bumblebees%20Play.pdf]. Play has been
  reviewed in fishes, frogs and reptiles (title read, no abstract) [read: EPMC 10.1016/j.cub.2014.10.027].
- Anolis lizards solved a new motor task several ways and reversed learned choices [read: EPMC 10.1098/rsbl.2011.0480].
- Wild spotted hyenas that tried more kinds of exploratory actions solved a puzzle box more often; neophobia blocked
  success; juveniles explored more and were less neophobic [read: EPMC 10.1098/rspb.2012.1450]. Across 39 carnivore
  species, larger relative brain size predicted puzzle-box success [read: EPMC 10.1073/pnas.1505913113]. In primates,
  reported innovation, social learning and tool use rise with "executive" brain volume [read: EPMC
  10.1073/pnas.062041299].

### 1.9 Sleep

Sleep-like states are found in a brainless jellyfish, with homeostatic rebound after deprivation [read: EPMC
10.1016/j.cub.2017.08.014]. Lizards show slow-wave and REM-like states [read: EPMC 10.1126/science.aaf3621], and
zebrafish show two sleep signatures resembling them [read: EPMC 10.1038/s41586-019-1336-7]. On memory: inducing sleep
for 4 hours after weak training gave flies a long-term memory they would not otherwise form [read: EPMC
10.1126/science.1202249]; replaying a learning-context odour in deep sleep improved honeybee memory next day [read: EPMC
10.1016/j.cub.2015.09.069]; rat place cells that fired together by day fire together in later sleep [read: EPMC
10.1126/science.8036517]; zebra finch song neurons replay song patterns in sleep [read: EPMC 10.1126/science.290.5492.812].
Counter-evidence: some animals show no behavioural sleep, some suspend it for weeks without debt, and convincing REM
evidence in reptiles, fish and insects was lacking as of 2008 [read: EPMC 10.1016/j.tins.2008.02.001]; Siegel argues
sleep is mainly adaptive inactivity timed to ecology [read: EPMC 10.1038/nrn2697].

### 1.10 Seasons: fattening, hoarding, migration, torpor

Mostly inborn responses to day length, tuned by experience.

- Insect diapause runs on a light/temperature input, a circadian-based clock, a counter of inductive days, and a
  hormonal switch [read: EPMC 10.3389/fphys.2022.867621].
- Many birds' reproduction, moult and migration follow an inner yearly rhythm that persists under constant conditions
  and is synchronised by day length; in young songbirds this programme also changes migratory direction [read: EPMC
  10.1016/j.conb.2003.10.010]. Blackcap populations differ in migratory restlessness and hybrids are intermediate,
  showing a genetic basis [read: EPMC 10.1126/science.212.4490.77]. Displaced juvenile starlings kept their inherited
  heading while adults corrected (Perdeck 1958; a 2020 reappraisal disputes the "innate" reading, a 2024 reanalysis
  supports it) [memory, from search summary only].
- Djungarian hamsters anticipate winter from shortening days: lose mass, grow fur, then use daily torpor, with large
  individual differences and some never using torpor [read: EPMC 10.3389/fphys.2021.626779].
- Caching movements in squirrels are inborn and refined by experience [memory]; red squirrels develop individually
  different nut-opening techniques [read: https://www.Gwern.net/doc/psychology/animal/1958-eibleibesfeldt.pdf].

### 1.11 Grade summary

| Grade | Well established | Tested and not found / disputed |
|---|---|---|
| Insects | one-trial and spaced learning, toxin aversion, path integration, view-based routes, place learning, same/different and above/below rules, zero, interval timing, face recognition (one wasp), teaching (ants), local-enhancement social learning, object play | cognitive map (disputed), imitation of movements (bees failed), tool making, episodic-like memory, planning |
| Fish | social route learning, route traditions that outlast their founders, observational skill learning, transitive inference, cylinder task, small-number system, interval timing, sleep states | tool making (anvil use only), planning |
| Amphibians, reptiles | radial maze (one tortoise), landmark map (one frog species), imitation (bearded dragon), problem solving and reversal (anole), "go for more", REM-like sleep (lizard), kin by smell (tadpoles) | few tests; tool use (crocodile claim unsupported) |
| Small mammals | detours, replayed future paths, episodic-like memory, chunked caches, social memory, seasonal torpor | novel shortcuts (disputed), long-range planning, tool use |
| Birds | episodic-like and future planning (jays, ravens), timing of 8 refill schedules (hummingbird), inborn and social tool making (NC crows), abstract number (pigeons), transitive inference (jays), conformity (tits), song replay | full causal understanding (crows fail harder Aesop tasks), A-not-B errors (crows) |
| Carnivores, ungulates | teaching (meerkats), innovation tied to exploration (hyenas), 50 faces for 2 years (sheep), invisible displacement by associative rule (dogs) | true tracking of invisible paths (dogs, cats) |
| Primates | conformity, emulation vs imitation switching, saving tools 14 h ahead, innovation and brain size | teaching (chimpanzees) |

---

## Part 2. The simplest mechanisms proposed for abilities beyond reward learning

Costs are per decision unless stated, for S states, A actions, d features, N stored memories. Cost figures are my
reading of each algorithm's structure [memory] unless marked.

### 2.1 "What happens next"

**Transition table plus look-ahead.** Store counts of (state, action, next state); at decision time, roll forward.
Cost per decision grows as A to the power of the depth; memory S x A x (successors) [memory]. Cannot generalise to
unseen states; deep search is too expensive.

**Dyna.** Learn a model of the world and interleave real steps with k imagined backups drawn from the model, all
feeding the same value table (Sutton 1990, ICML) [read: https://www.cs.utexas.edu/~shivaram/readings/b2hd-Sutton1990.html
for the citation; description memory]. Cost: k extra one-step updates per real step, nothing extra at decision time.
Limits: tabular in its basic form; replans only where imagined samples land; a wrong model teaches wrong values.

**Prioritised sweeping.** Like Dyna but backs up first the states whose predecessors' values would change most, using a
priority queue (Moore and Atkeson 1993, *Machine Learning* 13) [read:
https://cs.utexas.edu/~shivaram/readings/b2hd-MooreAtkeson1993.html for the citation; mechanism memory]. Cost: k
backups plus queue operations (log of queue size) per step; needs predecessor lists. Same limits as Dyna, faster
spread of news.

**Prioritised replay as planning.** Mattar and Daw propose that hippocampal replay picks memories by gain (how much a
backup improves choices) times need (how soon that state will be visited), which explains forward and backward replay
and unifies planning, learning and consolidation [read: EPMC 10.1038/s41593-018-0232-z]. Cost: scoring candidate
backups each replay step; the "need" term uses a successor representation [memory].

**Successor representation (SR).** Store for each state the expected discounted future occupancy of every other state,
learned by temporal-difference updates; value is that row dotted with a reward vector (Dayan 1993 [memory]). It lets
values change instantly when rewards change, without simulation [read: EPMC 10.1371/journal.pcbi.1005768]. Stachenfeld
and colleagues propose place cells encode it and grid cells a low-dimensional basis of it [read:
https://www.biorxiv.org/content/10.1101/097170v2.full.pdf]. Cost: memory S x S (tabular), update O(S) per step, value
O(S) per state [memory]. Limits: it is tied to the policy that produced it, so humans and SR agents adapt fast to new
rewards but are slow when the sequence of events changes [read: EPMC 10.1038/s41562-017-0180-8]; it cannot handle a new
wall without relearning, though Russek and colleagues add replay to mitigate this [read: EPMC
10.1371/journal.pcbi.1005768]. Rats' detour and shortcut paths matched SR agents best [read: EPMC
10.1016/j.cub.2022.06.090].

**Successor features.** The same idea over d features instead of S states, separating dynamics from rewards and
transferring across tasks with changed rewards [read: https://arxiv.org/abs/1606.05312]. Cost O(d squared) memory
[memory]. Assumes reward is (close to) linear in the features [memory].

**Model-free episodic control.** Keep, per action, a table from (compressed) state to the best return ever seen after
it; act by nearest-neighbour lookup. It learns much faster than deep RL early on [read:
https://arxiv.org/abs/1606.04460]. Lengyel and Dayan argued such episodic control helps most early in learning, before
habits form [read: https://papers.nips.cc/paper/2007/hash/1f4477bad7af3616c1f933a02bfabe4e-Abstract.html]. Cost: k
nearest neighbours over N stored items (O(N d) brute force) per action [memory]. Limits: memory grows; best-ever
returns are over-optimistic in chancy worlds; no generalisation beyond neighbours [memory].

**Vector navigation (cheapest "map").** Path integration is an accumulator of direction and distance; a model of the
bee central complex builds it from identified compass and speed neurons and also steers by comparing current and
desired heading [read: EPMC 10.1016/j.cub.2017.08.052]. Cruse and Wehner's network of path integration plus a bank of
independent landmark memories with a motivation network reproduces "map-like" insect behaviour with no map [read: EPMC
10.1371/journal.pcbi.1002009]. Cost: two numbers per stored vector, O(1) per step. Limits: drift accumulates; a vector
says nothing about obstacles, so detours need views or trial and error. Grid-cell vector navigation gives true novel
shortcuts [read: EPMC 10.1016/j.neuron.2015.07.006], and a deep agent with emergent grid-like units took shortcuts
[read: EPMC 10.1038/s41586-018-0102-6], but that agent is far from cheap.

**Cheap place cells.** Place fields can form in one trial by behavioural-timescale plasticity that potentiates inputs
seconds before and after a burst, storing whole sequences and making place cells predictive [read: EPMC
10.1126/science.aan3846]. Radial-basis place cells feeding a TD critic was an early navigation model [memory: Foster,
Morris and Dayan 2000].

### 2.2 Consequences that arrive later

**Eligibility traces.** Each recently active link carries a decaying tag; when the error signal arrives it updates
tagged links in proportion to the tag. In TD(lambda) the trace-decay parameter sets how far credit reaches [read:
https://en.wikipedia.org/wiki/Temporal_difference_learning]. Neurally, a synaptic flag plus a third factor (reward,
surprise, novelty) is supported on timescales of seconds [read: EPMC 10.3389/fncir.2018.00053]; Izhikevich showed
slow synaptic kinetics let dopamine arriving seconds later pick the right synapses despite ongoing activity [read: EPMC
10.1093/cercor/bhl152]. Cost: one decay and one update per active link per step. Limits: seconds, not hours; every
intervening event also gets tagged.

**Long-delay taste aversion.** Rodents link a novel taste to nausea with gaps of several hours, weakening as the gap
grows [read: EPMC 10.1016/s0166-4328(01)00302-3]. Proposed ingredients: (1) a lasting taste memory, with a strong
trace of about 3 hours and a weak one up to 8 hours in rat insular cortex [read: EPMC 10.7554/eLife.07582]; (2)
selectivity, only tastes being eligible for illness [read: Wikipedia CTA page above]; (3) few competitors, Revusky's
concurrent interference idea that other tastes during the gap compete [memory], and indeed a cue placed in the gap can
overshadow the aversion [read: EPMC 10.1037/xan0000088]; (4) novelty, familiar tastes being much less associable
[memory]. Cost: a short list of recent novel foods per animal, each with a decaying strength. Limit: works only for a
pre-chosen pair of cue class and consequence. A broader review says CTAs also form when the food clearly did not cause
the illness [read: EPMC 10.3758/s13423-016-1092-8].

**Temporal maps.** Balsam and Gallistel argue that learning encodes the intervals between events, even from one
experience, and that speed of learning tracks how informative a cue is about the interval [read: EPMC
10.1016/j.tins.2008.10.004]. This scales to any delay but needs stored intervals.

### 2.3 Timing

**Scalar expectancy theory (pacemaker-accumulator).** Pulses accumulate while a switch is closed; the count at reward
goes to reference memory; the animal responds when current count and a sampled memory are close in ratio (Gibbon
1977) [read: https://en.wikipedia.org/wiki/Scalar_timing]. Cost: one counter per timed interval and a few stored
samples. Limits: the scalar property may not hold at all durations; Staddon argued against pacemakers; alternatives
include Killeen's behavioural theory and Machado's learning-to-time model (same page). Tracking many intervals at once
(eight flowers) needs one timer per item [memory].

**Behavioural theory of timing.** Pulses drive the animal through a chain of behavioural states, which then cue
responding [read: EPMC 10.1901/jeab.1993.59-411]. Cheap, but ties timing to overt behaviour.

**Rate estimation theory.** Animals estimate rates of reward during a cue and in the background and respond when the
cue reliably raises the rate; extinction stops when enough omissions accumulate [read:
https://homes.cs.washington.edu/~sham/papers/neuro/kd_psychrev.pdf]. Gallistel and Gibbon stress timescale invariance
and decision rules adapted to noise [read: EPMC 10.1037/0033-295x.107.2.289]. Cost: counts and elapsed time per cue.
Limit: says little about action choice or chains of actions [memory].

**Microstimuli in TD.** Each stimulus spawns a set of fading, spreading internal signals that the TD learner uses as
features; this gives temporal generalisation and fits dopamine data for omitted or early rewards [read: EPMC
10.1162/neco.2008.11-07-654]. Cost: m extra features per stimulus. Fits directly into an existing value learner.

**Striatal beat frequency.** Many oscillators and a coincidence detector; the number of oscillators needed grows with
the timed interval and frequency range [read: EPMC 10.1163/22134468-bja10056]. Costlier than a counter. Hippocampal
"time cells" fire at successive moments of an experience [read: EPMC 10.1038/nrn3827].

### 2.4 Relations between objects, and affordances

Gibson defined affordances as what the environment offers an animal, relative to that animal's body and abilities
[read: https://en.wikipedia.org/wiki/Affordance]. In RL, Khetarpal and colleagues treat affordances as the subset of
actions feasible in a state, which shrinks planning and makes transition models simpler and more general [read:
https://arxiv.org/abs/2006.15085]. Robotics formalises an affordance as an (effect, (entity, behaviour)) relation
learned from interaction [memory: Sahin et al. 2007]. For relations between two objects, relation networks add a
module that reasons over entities and their relations [read: https://arxiv.org/abs/1706.01427]; its form applies one
small function to every pair of objects, so cost is O(n squared) in the number of objects [memory]. Animal evidence that
small brains handle some relations: bees with above/below and same/different [read: EPMC 10.1073/pnas.1202576109].
Caution: transitive choices in pigeons have associative explanations and fail under probabilistic training for some
individuals [read: EPMC 10.3389/fpsyg.2022.1033583].

### 2.5 Recognising individuals and social memory

**Winner-loser effect.** Each agent carries one dominance value, raised by winning and lowered by losing; in the
DomWorld model, identical agents develop linear hierarchies like hens', and removing the winner-loser effect or space
makes the match worse [read: EPMC 10.1371/journal.pone.0243877]. Cost O(1) per encounter, no memory of others. Limit:
no knowledge of who is who.

**Per-individual records.** The next step is a table keyed by a distinctive cue (face, smell, voice) holding a few
values (familiarity, outcome of past fights, kinship). Paper wasp evidence fits a habituating familiarity per marking
pattern [read: EPMC 10.1098/rspb.2002.2031]. Cost: O(N) memory for N acquaintances, a lookup per encounter. Limits:
needs stable, distinctive cues, which may be why identity signals evolve [read: EPMC 10.1016/j.tree.2007.09.001];
sheep hold about 50 for years [read: EPMC 10.1038/35102669]. Third-party relations (A beats B seen from outside) need
more [read: EPMC 10.1038/nature05511]. Kin by phenotype matching compares a stranger's cue to a template of self or
nestmates [read: EPMC 10.1007/s12038-009-0050-2].

### 2.6 Curiosity and exploration

Exploration can be driven by mechanisms from simple novelty and surprise biases to searches for learning progress and
information gain [read: EPMC 10.1016/j.tics.2013.09.001].

- **Novelty bonus.** Kakade and Dayan read dopamine responses to novel stimuli as exploration bonuses multiplexed with
  reward error [read: EPMC 10.1016/s0893-6080(02)00048-5]. Cost: a visit count per state. Limit: novelty is not
  usefulness; huge spaces need density estimates.
- **Prediction-error curiosity.** Reward the error in predicting the result of one's own action, measured in features
  learned to predict one's own action, so things the agent cannot affect give no reward [read:
  https://arxiv.org/abs/1705.05363]. Random network distillation uses the error in predicting a fixed random network's
  output; cheap to add [read: https://arxiv.org/abs/1810.12894]. Limit: pure prediction error is drawn to unlearnable
  noise [memory].
- **Learning progress.** Reward the recent drop in error per activity, which avoids both mastered and unlearnable
  activities (Oudeyer and Kaplan) [memory]; human free-choice exploration is best fit by models with a learning-progress
  term [read: EPMC 10.1038/s41467-021-26196-w]. Cost: a short error history per activity.
- **Animal evidence.** Monkeys pay for advance information and dopamine neurons signal it [read: EPMC
  10.1016/j.neuron.2009.06.009]; hyena exploration diversity predicts success while neophobia blocks it [read: EPMC
  10.1098/rspb.2012.1450]; bee ball play is intrinsically rewarding [read: Dona PDF above].

### 2.7 Sleep and consolidation

- **Complementary learning systems.** A fast store (hippocampus) learns new items at once; the slow store (neocortex)
  learns by interleaved reinstatement so new items do not wreck old structure [read: EPMC 10.1037/0033-295x.102.3.419].
  Cost: offline replay steps, nothing at decision time.
- **Synaptic homeostasis.** Waking learning strengthens links; sleep renormalises total strength, improving signal to
  noise [read: EPMC 10.1016/j.neuron.2013.12.025]. Cost: one global down-scaling pass. Limit: on its own it does not pick
  what to keep [memory].
- **Active consolidation by replay.** Slow oscillations, spindles and ripples coordinate reactivation and transfer in
  slow-wave sleep [read: EPMC 10.1038/nrn2762]. In artificial networks, an offline phase of noisy input with local
  Hebbian rules recovered tasks that sequential training had erased [read: EPMC 10.1038/s41467-022-34938-7].
- **Off-line comparison.** Zebra finch data suggest motor-sensory pairs stored while singing are compared off-line to
  shape later song [read: EPMC 10.1126/science.290.5492.812].

---

## Summary table

"Lowest grade" is the lowest grade in this survey with a solid positive report I could read. Costs are rough
[memory].

| Ability | Lowest grade reliably showing it | Simplest proposed mechanism | Rough cost |
|---|---|---|---|
| Associative learning, aversion | insects | reward-error update of links | O(active links) |
| One-trial toxin aversion over hours | rats, quail (bees: post-ingestive aversion) | persistent taste trace, cue class gating, few competitors | short list of recent novel foods |
| Path integration | insects | two-number accumulator | O(1) |
| Landmark/view routes | insects | stored views per route plus familiarity | O(views) per step |
| Detour around new barrier | rats (fish, birds, mammals on cylinder task) | SR or short look-ahead on a learned model | O(S) or A^depth |
| Map-like novel shortcut | disputed in insects; rats debated | stored vectors in one frame, vector subtraction; grid-cell decoding | O(1) to heavy |
| Interval timing, scalar error | bumblebees, fish | pacemaker-accumulator or microstimuli features | one counter per interval |
| When food returns at many places | hummingbirds | one timer per site (episodic-like where-when) | O(sites) |
| What-where-when memory | scrub jays, rats | per-event record of item, place, time | O(events) memory |
| Planning for future need | scrub jays, ravens, great apes | not settled; model-based look-ahead or SR with future-state value | unknown |
| Tool making | NC crows (inborn plus social), great apes | inborn routine refined by trial and error | narrow |
| Object permanence | chicks, magpies; dogs by associative rule | keep a last-seen location slot | O(objects) |
| Small-number discrimination | bees, fish, salamanders | object-tracking for 1-4, ratio system beyond | small |
| Inhibitory control (cylinder) | fish | learned suppression of direct approach | small |
| Relations between two objects | bees (above/below, same/different) | pairwise function over objects | O(objects squared) |
| Individual recognition | paper wasps, sheep | table keyed by distinctive cue | O(acquaintances) |
| Dominance hierarchy | fish (TI); any group via winner-loser | one dominance value per agent | O(1) |
| Social learning | insects (local enhancement), fish | attraction to where others feed | O(1) |
| Imitation of a movement | bearded dragons, birds, primates | copy demonstrated action choice | small |
| Teaching | ants, meerkats | teacher adjusts to pupil's signal | small |
| Play, curiosity | bumblebees | novelty or learning-progress bonus | count or error history |
| Sleep-aided memory | flies, bees | offline replay plus global down-scaling | offline only |
| Seasonal preparation | insects, birds, hamsters | inborn day-length clock with counter and switch | O(1) |

## Reference list (abstracts read through Europe PMC unless a URL is given above)

10.1101/lm.40001 · 10.1016/0092-8674(94)90398-0 · 10.1016/j.cub.2010.11.040 · 10.1038/35073582 ·
10.1073/pnas.1202576109 · 10.1126/science.171.3973.826 · 10.1126/science.1126912 · 10.1038/nature10131 ·
10.1073/pnas.0408550102 · 10.1073/pnas.1408039111 · 10.1073/pnas.1413581111 · 10.1016/j.cub.2005.11.035 ·
10.1242/jeb.188094 · 10.1006/anbe.1996.0318 · 10.1159/bbe/abqag007 · 10.1037/0735-7036.121.4.412 ·
10.1111/j.1460-9568.2011.07653.x · 10.1016/j.cub.2022.06.090 · 10.1038/nature12112 · 10.1038/nrn.2015.30 ·
10.1098/rsos.170958 · 10.1242/jeb.199.1.219 · 10.1016/j.cub.2006.06.064 · 10.1016/j.beproc.2004.08.007 ·
10.1016/j.cub.2006.01.054 · 10.1038/26216 · 10.1038/nature05575 · 10.1126/science.aam8138 · 10.1016/j.cub.2006.05.025 ·
10.1126/science.1125456 · 10.1126/science.aag2360 · 10.1038/433121a · 10.1073/pnas.0901008106 ·
10.1371/journal.pone.0092895 · 10.21203/rs.3.rs-11080063/v1 · 10.1037/0735-7036.118.4.421 · 10.1126/science.aar4975 ·
10.1371/journal.pone.0031923 · 10.1007/s10071-003-0167-x · 10.1126/science.1213357 · 10.1007/s10071-004-0239-6 ·
10.1073/pnas.1323533111 · 10.1038/s41598-017-13447-4 · 10.1007/s10071-017-1152-0 · 10.1098/rspb.2002.2031 ·
10.1126/science.1211334 · 10.1038/35102669 · 10.1038/nature13028 · 10.1016/j.tree.2007.09.001 · 10.1038/nature05511 ·
10.1038/nature02723 · 10.1007/s12038-009-0050-2 · 10.1016/j.cub.2005.12.037 · 10.1007/s10071-014-0803-7 ·
10.1038/nature13998 · 10.1038/nature04047 · 10.1111/j.1469-185x.1994.tb01506.x · 10.1126/science.1128727 ·
10.1016/j.tree.2008.05.008 · 10.1016/j.cub.2014.10.027 · 10.1098/rsbl.2011.0480 · 10.1098/rspb.2012.1450 ·
10.1073/pnas.1505913113 · 10.1073/pnas.062041299 · 10.1016/j.cub.2017.08.014 · 10.1126/science.aaf3621 ·
10.1038/s41586-019-1336-7 · 10.1126/science.1202249 · 10.1016/j.cub.2015.09.069 · 10.1126/science.8036517 ·
10.1126/science.290.5492.812 · 10.1016/j.tins.2008.02.001 · 10.1038/nrn2697 · 10.3389/fphys.2022.867621 ·
10.1016/j.conb.2003.10.010 · 10.1126/science.212.4490.77 · 10.3389/fphys.2021.626779 · 10.1038/s41593-018-0232-z ·
10.1371/journal.pcbi.1005768 · 10.1038/s41562-017-0180-8 · 10.1016/j.cub.2017.08.052 · 10.1371/journal.pcbi.1002009 ·
10.1016/j.neuron.2015.07.006 · 10.1038/s41586-018-0102-6 · 10.1126/science.aan3846 · 10.3389/fncir.2018.00053 ·
10.1093/cercor/bhl152 · 10.1016/s0166-4328(01)00302-3 · 10.7554/eLife.07582 · 10.1037/xan0000088 ·
10.3758/s13423-016-1092-8 · 10.1016/j.tins.2008.10.004 · 10.1901/jeab.1993.59-411 · 10.1037/0033-295x.107.2.289 ·
10.1162/neco.2008.11-07-654 · 10.1163/22134468-bja10056 · 10.1038/nrn3827 · 10.3389/fpsyg.2022.1033583 ·
10.1371/journal.pone.0243877 · 10.1016/j.tics.2013.09.001 · 10.1016/s0893-6080(02)00048-5 ·
10.1038/s41467-021-26196-w · 10.1016/j.neuron.2009.06.009 · 10.1037/0033-295x.102.3.419 · 10.1016/j.neuron.2013.12.025 ·
10.1038/nrn2762 · 10.1038/s41467-022-34938-7
