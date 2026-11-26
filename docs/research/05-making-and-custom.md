# 05: Making things, and custom that survives (27 Nov 2026)

Research for hard parts D and E in `PROBLEM.md` section 11, and Om's first two open questions in
section 12 (how a rare invention survives imperfect copying; whether inventions converge). Web
only. Findings, not proposals.

**Marks.** [read: URL] means I opened a page or file that says it. [snippet: URL] means I saw it
only in a search summary. [memory] means recalled, not checked this session. Where a PDF would not
render I downloaded it and extracted the text; those count as [read].

**Could not open:** the GDC talks themselves (BotW 2017, Noita 2019, TotK 2024; only press write-ups);
Vaesen et al. 2016 (403); the full texts of Derex et al. 2013, Tennie, Call and Tomasello 2009,
Muthukrishna et al. 2013, Kline and Boyd 2010 and Powell et al. 2009 (bot checks or empty pages);
the Dwarf Fortress wiki (rate-limited); Fontana and Buss's original papers; Hutton's papers.

---

## Half 1: making things

### 1.1 Games where things behave from properties, not recipes

**Breath of the Wild (2017).** The team described two engines side by side: a physics engine that
works out movement and a "chemistry engine" that works out state [snippet:
https://www.thumbsticks.com/gdc-17-breath-of-the-wild-science-lies]. Things are split into
*elements* that have no fixed state (fire, water, ice, wind, electricity) and *materials* that do
(trees, rocks, the player) [snippet: same; snippet: https://www.cheatcc.com/?p=211379]. Three rules:
elements change materials' states; elements change each other's states; materials do not change
each other's states [read: https://gamesbeat.com/the-legend-of-zelda-breath-of-the-wild-makes-chemistry-just-as-important-as-physics/].
Unlisted uses reported: fanning a sail with a giant leaf to move a raft; throwing a metal sword at
enemies in a storm to draw lightning (same). *Representation:* each object carries a small set of
tags and quantities (burns or not, conducts or not, floats or not, weight) [memory]. *Limit:* the
reach is only as wide as the handful of elements; materials never react with materials, so no new
material can come out of combining two. It is a fixed table of a few interactions applied
everywhere, which is what makes it "multiplicative" and also what bounds it.

**Tears of the Kingdom (2023): Ultrahand and Fuse.** Every object's mass and movement are worked
out automatically from its material and shape, with volume taken from the shape; some computed
weights were too heavy, so artists made boards and slabs thicker by hand [read:
https://www.gamedeveloper.com/programming/how-nintendo-did-the-impossible-with-tears-of-the-kingdom-s-physics-system].
Animated objects with "infinite mass" kept breaking under the physics, so the team made nearly
everything a physics object (same). A wheel is three rigid bodies (wheel, motor, shaft); torque
goes through the shaft and ground friction gives forward motion (same). *Unlisted use:* a cooking
pot was given a joint at its base so it would sit on uneven ground; players used it as a
ball-and-socket for suspensions, robot arms and swivelling laser mounts (same). Fused objects got a
rule-based naming system that also generates their icons (same). *How a joined thing's properties
are computed:* rigid bodies held by joints, each with its own mass, and the physics engine resolves
the whole; there is no "assembly property" beyond what the physics gives. For Fuse on weapons, the
attached item adds its own listed effect (fire, ice, bomb) to the weapon [memory]. *Limit:* only
physical properties emerge from assembly; anything chemical is still the small BotW table.

**Noita (2019).** Every pixel follows simple rules; liquids try down then sideways and swap by
density; fire spreads to flammable neighbours; fire meeting water makes steam; gases follow the
liquid rules upside down [read: https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/].
Material reactions are written as pairs in a data file (two inputs, outputs, a chance) [memory].
*Limits read:* the world is split into 64 by 64 chunks updated in a four-pass checkerboard because
locks were too slow; still materials such as stone get no falling rule; slow effects (moss,
freezing, decay) were dropped because players "rarely notice them" (same). The surprises come from
many simple local rules meeting, not from new materials appearing: every product is in the table.

**The Powder Toy and falling-sand games.** Same scheme: each element is a row of numbers (density,
heat conductivity, melting point) plus code for its special reactions, and pairs of elements
react as written [memory]. Rich behaviour, closed list.

**Dwarf Fortress.** Materials carry many real-world numbers. Blunt damage scales with impact
yield, impact fracture and weapon mass; edged weapons use shear yield and shear fracture; armour
stops a projectile only if its shear values meet or exceed the projectile's [snippet:
https://dwarffortresswiki.org/Material_science]. The wiki itself says the damage calculation is
"not fully understood" (same). A real case of property rules giving an unwanted result: obsidian
swords were always blunt because obsidian used the default stone values for cutting, so teeth and
wood could cut but volcanic glass could not; fixed in 0.40.05 [snippet:
https://www.bay12games.com/dwarves/mantisbt/view.php?id=5346]. *Contrast:* making things in Dwarf
Fortress is still by named reactions listed in data files with reagents and products [memory]. So
combat is property-driven while manufacture is a recipe list.

**Minecraft (the contrast).** Crafting is a lookup: a fixed grid pattern of item identities gives
a fixed product [memory]. Agents that "discover" things there walk a tree someone wrote. Voyager,
a language-model agent, reported 3.1 to 3.3 times more unique items and tech-tree milestones up to
15.3 times faster than earlier agents [snippet: https://arxiv.org/abs/2305.16291], but the tree,
the item names and the recipes are given; the novelty is in the order of visiting, not in what
can exist.

**Spore (2008).** Body parts carry listed ability levels (bite, charge, sing, from 1 to 5), and a
creature's abilities come from the parts it carries; some levels are reached only by combining
parts [snippet: https://spore.fandom.com/wiki/Creature_Stage; snippet:
https://spore.fandom.com/wiki/Sing]. Movement was retargeted at run time to any body the player
built, using the number and length of legs and symmetry [snippet:
https://spectrum.ieee.org/engineering-spore; snippet:
https://chrishecker.com/Real-time_Motion_Retargeting_to_Highly_Varied_User-Created_Morphologies].
So appearance and gait came from the assembly, while abilities came from a per-part table.

**Kerbal Space Program, Besiege, Scrap Mechanic.** Parts with mass, drag, thrust and joint
strength in a tree; the craft's centre of mass, thrust and stresses are worked out by the physics
each step; joints flex and break [memory]. The known limits are joint wobble and runaway physics
errors ("the Kraken" in KSP), and part counts limited by speed [memory]. Players invent uses
(walkers, catapults, aircraft from rocket parts) because the physics does not know what a part is
"for" [memory].

**What these share.** In every case, unlisted *uses* appear when the effect of an act is computed
from physical quantities (mass, shape, joint, density, temperature) rather than looked up by the
thing's identity. Unlisted *materials* never appear: every game with a "chemistry" has a closed
list of substances and a hand-written table of what turns into what.

### 1.2 Research: agents that use, combine and make tools

**Hide-and-seek (OpenAI, Baker et al. 2019).** Two teams, boxes, ramps, a plain reward for being
seen or not. Six phases appeared in turn: running and chasing, fort building, ramp use, ramp
defence, box surfing, surf defence [snippet: https://arxiv.org/pdf/1909.07528; read:
https://arxiv.org/abs/1909.07528]. Each phase was a pressure for the other team. Batches of 8,000
and 16,000 episodes never reached phase 4 in the allotted time [read:
https://openai.com/index/emergent-tool-use]. Agents "exploit the environment you build or the
physics engine in an unintended way" (same). Transfer to other tasks was weak: the skill of moving
objects to build shelter could not be reused elsewhere from few samples, which the authors put down
to tangled skill representations (same). Training ran to hundreds of millions of episodes [memory].
*Representation:* objects are physics bodies; nothing is joined or made.

**Virtual Tools and "Sample, Simulate, Update" (Allen, Smith, Tenenbaum 2020).** A 2D physics
puzzle; place one of three objects to get a ball into a goal. The model proposes placements near
movable objects (an object-based prior), runs a noisy physics simulation four times per idea, acts
if good enough, and updates where it proposes [read: https://pmc.ncbi.nlm.nih.gov/articles/PMC7703630].
People solved 81% of levels in about 4.5 tries; the model took 4.24 tries against people's 4.48,
correlating r = 0.86 on accuracy, and 0.95 on 10 untuned new levels (same). A deep reinforcement
learner trained on 4,500 random levels was barely above chance (same). Removing the prior, the
simulation or the update each hurt (same). *Limits stated:* the prior is too simple (people tip a
container from above, not below); it plans only forward and fails at subgoals (8% on one level);
it does not revise its physics when surprised (same). The point for this project: the flexibility
came from running a picture of the world forward, plus a prior that says "act near things that
move", not from a list of tool uses.

**Construction with glue (Hamrick et al. 2018; Bapst et al. 2019).** Blocks are nodes in a graph,
glue between two blocks is an edge [snippet: https://arxiv.org/pdf/1806.01203]. Agents with
object-and-relation representations and object-centred actions beat less structured ones and
generalised better; planning by tree search beat model-free agents on the hardest builds [snippet:
https://proceedings.mlr.press/v97/bapst19a.html]. Joined things are just bodies with fixed links;
the physics gives the result.

**Evolved bodies (Sims 1994).** Evolved block creatures competed to gain control of a cube [memory].
They learned to reach, cover or push it; no making.

**Affordance learning in robots.** Şahin and colleagues define an affordance as a learned
(effect, (entity, behaviour)) relation: doing this to that gives this [read:
https://iis.uibk.ac.at/public/papers/Jamone-2018-TCDS.pdf]. The Jamone et al. survey lists the
limits of early work: affordances were learned per *specific object*, so the robot had to recognise
the object first and could not generalise to unseen ones; many studies learned only one affordance
(liftable, traversable) (same). Tool learning as tool-and-action pairs generalised only to bigger
or smaller versions of known tools (same). The step forward was a model over the *visual features
of both the tool and the target*, the action, and the effect, which could predict effects of tools
never seen (Gonçalves et al.) (same). The survey reports a view from infant studies that tool use
is not a leap but grows from perception and action: infants explore two-object affordances from
12 months and three-object ones by 18 months (same).

**A real physical rule for a made thing: the flake.** Controlled experiments with machines and
moulded glass cores found that two quantities, exterior platform angle and platform depth, dominate
flake size and shape (the "EPA-PD" model); core surface and force add complexity [snippet:
https://link.springer.com/article/10.1007/s10816-022-09586-2]. Edge length per unit mass of a flake
depends mainly on the same two [snippet: https://ro.uow.edu.au/smhpapers/4068]. That is, the most
important early made thing has a known, compact rule from properties to result.

### 1.3 Artificial chemistries and the adjacent possible

**AlChemy (Fontana and Buss, early 1990s).** Molecules are functions written in lambda calculus;
a collision applies one to the other and simplifies the result [snippet:
https://arxiv.org/pdf/2408.12137]. A hierarchy of self-maintaining sets appeared: self-copying
expressions, small cycles, and richer "organisations" (same). A 2024 replication found complex
organisations arise more often than first thought and resist collapse, but "cannot be easily
combined into higher order entities", show "a surprising mix of dynamical robustness and fragility",
and depend on how the random starting expressions are generated [read:
https://arxiv.org/abs/2408.12137]. *Known failure:* without care, the soup fills with things that
copy themselves or copy anything, and the variety collapses [memory].

**Hutton's chemistry (2002).** Atoms of a few types with changeable states on a grid, joined by
bonds; reactions are rules on (type, state) pairs; self-copying chains formed and could carry
variation [memory]. Rules were hand-written, and open-ended growth in complexity did not follow
[memory].

**Dittrich, Ziegler, Banzhaf review (2001).** Defines an artificial chemistry as a set of possible
molecules, a set of reaction rules and an algorithm for meetings [snippet:
https://en.wikipedia.org/wiki/Artificial_chemistry]. I could not read its open-problems section.

**The urn with triggering (Tria, Loreto, Servedio, Strogatz 2014).** Draw from an urn; put the drawn
item back with ρ extra copies (reuse); if it was new, add ν+1 brand-new items (the newly possible)
[read: https://ar5iv.arxiv.org/html/1310.1953]. When ν < ρ, distinct items grow as t to the power
ν/ρ (sublinear, Heaps' law); when ν > ρ, they grow linearly (same). It matched the rate of new words
in books, new songs listened to, new Wikipedia pages and new tags (same). A version with
"semantic" groups makes novelties cluster: one new thing opens a neighbourhood that is then explored
(same). *Limits stated:* recombination and tinkering are a black box; results hold only for long
runs; the model does not test that ideas "too far ahead" fail (same).

**Combinations matter more than inventions.** In Lewis and Laland's model of trait pools (below),
combination of existing traits had the largest creative effect and fresh invention the least
[read: https://lalandlab.wp.st-andrews.ac.uk/files/2015/08/Publication183.pdf]. Kolodny, Creanza
and Feldman found that if large leaps are rare but related tools and combinations are common, each
leap is followed by a burst; if leaps are common, growth is smooth; bursts need no outside trigger
when some inventions depend on others [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4679034].

### 1.4 The real sequence, and what each step needed

(File 02 already covers animal tools; not repeated.)

- **Pounding before flaking.** Lomekwi 3 (about 3.3 million years) has large, rough cores and flakes,
  made mainly with two hands against an anvil, read as a stage between pounding and true knapping;
  the maker is unknown [snippet: https://theconversation.com/our-stone-tool-discovery-pushes-back-the-archaeological-record-by-700-000-years-42103;
  snippet: https://www.scientificamerican.com/blog/observations/archaeologists-take-wrong-turn-find-world-s-oldest-stone-tools-update/].
  Oldowan tools follow from about 2.6 million years [snippet: same].
- **Is flaking within an ape's reach unaided?** Untrained captive orangutans struck stones and used
  sharp stones to cut, but did not make their own cutting flakes, even after human demonstration
  [snippet: https://phys.org/news/2022-02-orangutans-instinctively-sharp-stones.html]. Eleven
  task-naive chimpanzees from two populations, motivated to open a box, never made or used flakes
  [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC7612464]. So striking and using are within
  reach; producing a sharp edge on purpose was not, in these tests.
- **Skill takes long; copying alone barely carries it.** In 184 people learning Oldowan knapping
  along chains, learning by looking at the products, or by watching, gave no gain over chance
  discovery; teaching, and most of all speech, did; without teaching, performance fell to the floor
  at once along the chain; with it, it declined gradually [read:
  https://research-repository.st-andrews.ac.uk/bitstream/handle/10023/6970/morgan_et_al_accepted_version.pdf].
  The learning period was 5 minutes; the authors note precise control takes years to decades
  (same). They link low-fidelity copying to the roughly 700,000-year sameness of the Oldowan (same).
- **Hafting (joining a stone to a handle).** Earliest hafted points: Kathu Pan 1 [snippet:
  https://sahris.org.za/node/37838], dated about 500,000 years [memory]. Compound glues at Sibudu
  about 70,000 years: acacia gum with ochre and sometimes beeswax; the author argues that making
  them needs switching attention between fire, measuring and assembly [snippet:
  https://www.journals.uchicago.edu/doi/10.1086/649836; snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2700998]. A critique calls the step from that to
  abstract reasoning a weak bridging argument (same search). The joined tool has properties neither
  part has (reach plus edge plus force), and the glue is itself a made material.
- **Fire.** Burnt material at Wonderwerk Cave argued to be human fire use at least 900,000 years
  ago, first dated near a million and disputed [snippet: https://the-past.com/?p=13787]. Habitual
  fire use is widely put after about 400,000 years [memory].
- **Containers.** Engraved ostrich-eggshell water containers at Diepkloof about 60,000 years;
  pottery about 20,000 years in East Asia [memory; I could not verify these].

---

## Half 2: custom that survives

### 2.1 Population size: Henrich's model and its critics

**The model (Henrich 2004).** Each person has a skill level for one craft. Learners pick the most
skilled person to copy. Copying is lossy: the learner's skill is drawn from a skewed (Gumbel)
spread whose peak sits a fixed amount α below the model's skill, with spread β, so most copies are
worse but a few, by luck or error, are better; there is never an exact copy [read:
https://www2.psych.ubc.ca/~henrich/Website/Papers/HenrichTasmania.pdf]. The average skill rises
only if the pool of learners N exceeds a threshold set by the ratio α/β: roughly N* = exp(α/β − 0.577)
(the constant is Euler's) [read: same, the equation partly garbled in extraction; exact form
memory]. Harder crafts (bigger α/β) need bigger pools; a drop in N hits the hardest crafts first
and may only slow the easy ones (same). His illustration: a fall from 4,000 to 1,000 learners turns
slow gain into loss for a "complex skill" and only slows gain for a "simple skill" (same). His
estimate for Tasmania: about 4,000 people at contact, so about 1,000 learners per craft after the
division of labour and leaving out children, or about 800 leaving out the old (same).

**The Tasmanian evidence (as Henrich gives it).** Arrival about 34,000 years ago; cut off as an
island of 67,800 km² by rising seas; over about 8,000 years lost or never had bone tools, cold-weather
clothing, fishhooks, hafted tools, barbed and fishing spears, fish traps and more [read: same]. At
Rocky Cape the stone-to-bone tool ratio was 3 to 1 at 7,000 years, 15 to 1 at 4,000, and bone tools
vanish at about 3,500; fish bones vanish by 3,800 (same). Whether Tasmanians ever fished is disputed,
which he acknowledges (same).

**Critiques.** Vaesen and colleagues (2016): the model links population to *skill*, not to the
*number or complexity* of tools; bridging the two needs extra assumptions (that complexity means
copying accuracy, and that a shrinking group cannot compensate); and most tests of the population
hypothesis did not support it [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4920298].
Henrich and colleagues replied that the relevant number is the *effective, interconnected*
population, not the census, and pointed to later theory and lab work [snippet:
https://maximederex.github.io/assets/pdf/henrich2016.pdf]. Shennan noted that the continental
studies cited against it used highly interconnected populations without measuring connection
[snippet: https://discovery-pp.ucl.ac.uk/1522548/1/Shennan_Understanding%20cumulative%20cultural%20evolution_final_revised_RPS.pdf].
Others argued Tasmanian kit suited its environment and risks [memory].

**Field tests.** Kline and Boyd (2010), 10 Oceanic island societies: larger populations had more
marine foraging tools and more complex ones; the extra effect of contact on small populations was
only marginal (p about 0.05 to 0.075, one-tailed); environmental controls were small [snippet:
https://hraf.yale.edu/hypotheses/3008; read: https://hraf.yale.edu/ehc/documents/1011]. Earlier
continental tests found no link but lacked contact data [snippet: same].

**Density and migration (Powell, Shennan, Thomas 2009).** Henrich's model run on linked
subpopulations: migration between groups acts like a larger population; the timing of "modern"
behaviour in Africa, the Near East and Europe matched when each reached similar estimated density,
and its temporary loss in Africa matched a likely fall in density [snippet:
https://discovery-pp.ucl.ac.uk/168654/1/Thomas_Powell2009_RPS%20%28002%29.pdf; snippet:
https://phys.org/news/2009-06-high-population-density-triggers-cultural.pdf].

**Combined with fidelity (Andersson and Törnberg 2016).** Putting a population-size model and a
copying-fidelity model together: group size matters for small groups but not for larger ones
[read: https://www.cambridge.org/core/journals/american-antiquity/article/abs/fidelity-and-the-speed-of-the-treadmill-the-combined-impact-of-population-size-transmission-fidelity-and-selection-on-the-accumulation-of-cultural-complexity/264335BD74BA98BBFB89508119599777].

### 2.2 Copying fidelity, the ratchet, and what must be copied

**Fidelity sets a threshold (Lewis and Laland 2012).** A population-level model: up to 10 seed traits
that can be invented; existing traits can be combined, modified, or lost; 5,000 events per run;
loss rate tried from 0.2 to 0.7 as a stand-in for copying fidelity [read:
https://lalandlab.wp.st-andrews.ac.uk/files/2015/08/Publication183.pdf]. Cumulative culture
appeared only when the loss rate was 0.5 or less (as a share of all events); there was a large jump
at 0.4; below that it became "seemingly impossible" for culture not to accumulate if combination or
modification was possible (same). Loss rate alone explained 75% of the variance in the measure of
accumulation, combination 30%, invention least (same). Earlier work had shown trait lifetime rises
exponentially with fidelity (same, citing Enquist et al. 2010).

**One teacher makes no culture (Enquist, Strimling, Eriksson, Laland, Sjöstrand 2010).** If each
learner copies one randomly chosen individual and each attempt succeeds with chance p, the share
holding a trait shrinks each generation by p, so any p < 1 leads to loss: x(t) = x(0)·p^t; repeated
attempts on the same model only slow the fall, x(t) = x(0)·(1 − (1 − p)^n)^t [read:
https://lalandlab.wp.st-andrews.ac.uk/files/2015/08/Enquistetal2010.pdf]. With several cultural
parents the chance of learning can exceed the chance that any one of them has it, and culture can
persist; choosy selection of a single parent can also help [snippet:
https://www.bohrium.com/paper-details/one-cultural-parent-makes-no-culture/811794912025509888-5075].
Many reported animal cases are infants learning from mothers (33 of 46 adult-to-young cases in one
review) [read: same PDF].

**The ratchet and the zone of latent solutions (Tomasello; Tennie, Call, Tomasello 2009).**
Inventiveness is fairly common in primates; what humans add is faithful transmission, which holds
each gain until the next one [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2865079]. Ape
"traditions" are argued to be mostly within a zone of latent solutions: behaviours each individual
can reach alone, with social influence shifting only how often they appear [snippet: same;
snippet: https://link.springer.com/article/10.1007/s13752-020-00351-w]. Under this view, a find that
lies outside what one animal can reach in its life survives only with copying of the method.

**But method copying is not always needed.** Caldwell and Millen (2009), 700 people in 70
micro-societies building paper planes: imitation, emulation (seeing only results) and teaching
*each alone* was enough for planes to improve over generations [snippet:
https://www.psychologicalscience.org/journals/psychological-science/j.1467-9280.2009.02469.x/].
Derex, Bonnefon, Boyd and Mesoudi (2019): a wheel tuned by chains of people got faster over
generations while understanding stayed poor; passing on written theories did not speed it, because
people's theories were one-dimensional [snippet: https://www.cnrs.fr/en/it-not-necessary-understand-technology-order-improve-it;
snippet: https://www.nature.com/articles/s41562-019-0567-9]. Here the artefact carried the
improvement, not the minds. Contrast Morgan et al. (1.4): for knapping, a skill whose product does
not reveal the motion, looking at products did not carry it.

**In an animal-like simulation (van der Post, Franz, Laland 2017).** Group foragers with stochastic
births and deaths, variable groups and evolved learning settings, learning what to eat and skills
to process it [read: https://lalandlab.wp.st-andrews.ac.uk/files/2015/08/van-der-post_franz_laland_2017.pdf].
Simple social influence (going where others were) produced group traditions. Cumulative change in
skill arose *only* with observational learning of the skill, and only at the hardest task setting;
the simple mechanisms were not even viable there (same). Learning had to be drawn out: when tasks
were easy, every forager learned everything alone and no traditions formed (same). The cumulative
gain levelled off once a group had explored a new environment (same). The authors' reading: animal
traditions can be common while cumulative change is rare (same).

### 2.3 Lab tests of group size and connection

- **Derex, Beugin, Godelle, Raymond (2013).** Groups of 2, 4, 8 and 16 in a computer game with a
  simple artefact (arrowhead) and a hard one (fishing net); larger groups kept more complex and more
  varied artefacts and lost fewer [snippet: https://ideas.repec.org/a/nat/nature/v503y2013i7476d10.1038_nature12774.html].
  **Andersson and Read (2014)** reanalysed: taking the per-person chance of ending with only the
  simple artefact as 0.73 (from pairs), larger groups should have had the complex one more often by
  sampling alone; observed only-simple groups were 5 of 12 (size 4), 2 of 12 (8), 1 of 12 (16), which
  they read as larger groups doing *worse* than expected (p ≈ 0.0045) [read:
  https://escholarship.org/content/qt55b8w391/qt55b8w391.pdf]. The original authors replied
  [snippet: https://www.nature.com/articles/nature13411].
- **Muthukrishna, Shulman, Vasilescu, Henrich (2013).** Over 10 lab generations, learners with five
  models improved at an image-editing task and those with one did not; in knot-tying from experts,
  one-model learners lost skill faster [snippet: https://sciencedaily.com/releases/2013/11/131113105701.htm].
- **Fay, De Kleine, Walker, Caldwell (2019).** 543 people, paper planes, all models' planes visible:
  planes improved with one model and did *not* improve with two or four; the authors say other
  factors (such as knowing who is best) may be needed for size to help [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC6452720].
- **Caldwell and Millen (2010):** no advantage for larger cohorts [snippet:
  https://researchportal.port.ac.uk/en/publications/human-cumulative-culture-in-the-laboratory-effects-of-micro-popul/].
- **Derex and Boyd (2016).** Same-size groups, fully versus partly connected: no fully connected group
  found the most complex solutions; 58% of partly connected groups did; partial isolation kept more
  varied paths alive [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC4801235].

### 2.4 When does copying help at all

**Rogers' paradox (1988).** In his model, copiers spread until they no longer raise the population's
average fitness, because they free-ride on individual learners whose information goes stale [snippet:
https://acerbialberto.com/IBM-cultevo/rogers-paradox-a-solution.html]. **Enquist, Eriksson,
Ghirlanda (2007):** a "critical social learner" who copies first and learns alone only if the copied
behaviour fails beats both pure strategies, and is stable unless copying is very unfaithful, the
environment very changeable, or copying much dearer than learning alone [snippet: same]. Spatial
structure can bring back a version of the paradox [snippet:
https://research-portal.st-andrews.ac.uk/en/publications/rogers-paradox-recast-and-resolved-population-structure-and-the-e/].

**Social learning tournament (Rendell et al. 2010).** 104 entered strategies; the winners relied
almost entirely on copying, even when changes were fast; the winner weighted information by how
recent it was [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC2989663]. Heyes warns this was
over-read as "copying is nearly always better" [snippet:
https://users.ox.ac.uk/~ascch/Celia's%20pdfs/4%20Heyes%202016%20Blackboxing.pdf].

**Rising cost of learning sets a ceiling (Mesoudi 2011).** If acquiring what the last generation
knew costs more as it grows, accumulated complexity hits an upper limit; inventions that cut
learning cost raise it [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC3068160].

**Selective copying.** Learners biased to copy the successful or prestigious, or the majority, are
standard in these models; Henrich's gain comes entirely from choosing the best model [read: Henrich
2004 above; memory for prestige and conformity theory, Henrich and Gil-White 2001, Boyd and
Richerson 1985].

### 2.5 Do inventions converge?

- **Simultaneous invention.** Ogburn and Thomas (1922) listed 148 inventions or discoveries made
  independently at about the same time, and argued inventions become near-inevitable once their
  preconditions exist [snippet: https://acawiki.org/Are_Inventions_Inevitable%3F_A_Note_on_Social_Evolution;
  snippet: https://www.law.stanford.edu/sites/default/files/publication/260130/doc/slspublic/SSRN-id1856610.pdf].
  This is a list, not a test against cases that did not converge.
- **Farming** began independently in at least 11 regions [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4035915]. Animal domestication in the early Holocene was
  limited to the Near East, and the same plant was rarely domesticated separately in two regions
  [snippet: same search]. So the *kind* of invention converged; the *particular* species mostly did not.
- **Levallois flaking** at Nor Geghi, Armenia, about 325,000 years, beside hand-axes, read as local
  invention from a shared older tradition, not spread from Africa; others were cautious [snippet:
  https://www.sciencedaily.com/releases/2014/09/140925141224.htm; snippet:
  https://csmonitor.com/Science/2014/0926/Precision-toolmaking-arrived-independently-in-Eurasia-and-Africa-say-scientists].
- **Mechanisms proposed.** "Cultural attraction": forms are rebuilt at each transmission and drift
  toward stable attractors, so similar forms recur without faithful copying [snippet:
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4461798]. Models show stability can come from such
  "convergent transformation" alone, without copying or selection [snippet: same search, Acerbi et
  al.]. A shared physics also funnels: the EPA-PD flake rule (1.2) means anyone striking stone meets
  the same two variables.
- **Against convergence.** Derex and Boyd's partly connected groups reached different solutions; the
  Kolodny model makes history depend on rare leaps (above). I found no model that measures
  convergence between whole simulated histories.

### 2.6 Simulations where culture did or did not accumulate

| Study | Accumulated? | What it needed or lacked |
|---|---|---|
| Lewis and Laland 2012 (trait pool) | yes, above a threshold | loss ≤ 0.5 of events; combination of traits |
| Enquist et al. 2010 (analytic) | no with one random model | several models per learner, or choosy copying |
| Henrich 2004; Powell et al. 2009 | yes above N* | many learners copying the best; contact counts as size |
| van der Post et al. 2017 (foragers) | traditions yes; cumulative skill only narrowly | observational learning of the method; hard, slow-to-learn tasks; levels off |
| Mesoudi 2011 | stops at a ceiling | learning cost rising with what is known |
| Kolodny et al. 2015 | yes, often in bursts | inventions that depend on others; effective population |
| Hide-and-seek 2019 | six phases, then stop | an opponent; huge batches; strategies not reusable |
| Ndousse et al. 2021 (RL) | plain RL agents mostly ignored experts | an added loss for predicting what comes next, and constraints on the environment, made them learn from experts and keep skills alone [snippet: https://proceedings.mlr.press/v139/ndousse21a.html] |
| Bhoopchand et al. 2023 (RL) | recalled a shown route after the expert left | memory, expert presence in training, and an attention signal, all together; any one removed broke it [snippet: https://pmc.ncbi.nlm.nih.gov/articles/PMC10684502] |

---

## Summary

### (a) What a maker needs beyond a reward-learning animal, per the sources

1. **Acting on one thing with another and judging the effect from properties**, not identity: tool
   affordances generalise only when learned over features of both tool and target [Jamone survey];
   new uses appear in games only where effects are computed from quantities.
2. **A forward picture of what an act will do**, tried in the head before in the world (Virtual
   Tools: prior plus simulation plus update; tree search wins in construction).
3. **A prior that focuses trials** on things that can move or change (Virtual Tools).
4. **Holding a sequence and a sub-goal** (Virtual Tools fails at subgoals; glue-making is argued to
   need switching between steps).
5. **Learning from watching the method**, not just where others are (van der Post; Morgan: products
   and watching alone did not carry knapping; teaching did).
6. **Some form of teaching or attention-directing** for skills whose product hides the motion
   (Morgan). For skills whose product shows the design, copying the product suffices (Caldwell and
   Millen; Derex 2019).
7. **Copying from several individuals, choosing the better ones**, and testing copied habits against
   one's own experience (Enquist 2010; Henrich 2004; critical social learner).
8. **Things that last in the world** and carry design between generations (Derex 2019 wheel).

### (b) When a rare find survives (numbers where given)

- **Enough learners copying the best**: N above exp(α/β − 0.577) for that craft; a fall of 4,000 to
  1,000 can flip a hard craft from gain to loss while an easy one keeps gaining (Henrich).
- **More than one model per learner**; with one random model any imperfect copy leads to loss at
  rate p per generation (Enquist). Five models beat one in the lab (Muthukrishna), but one beat two
  or four when nobody could tell who was best (Fay).
- **Loss per transmission low enough**: accumulation only when losses are at most half of all
  events, with a jump near 0.4 (Lewis and Laland).
- **Contact between groups** counts like extra population (Powell et al.; Kline and Boyd, marginal),
  but **partial**, not full, connection keeps rarer paths alive (Derex and Boyd: 0% vs 58%). Size
  matters in small groups, not large ones (Andersson and Törnberg).
- **The find must lie beyond what one animal reaches alone, and learning must be slow**, else it
  is simply reinvented and nothing accumulates (van der Post; zone of latent solutions).
- **Learning cost must not outgrow a lifetime** (Mesoudi).
- **Durable artefacts** can carry design when minds do not understand it (Derex 2019).

### (c) Recurring failures in simulations that tried

1. **Closed lists**: every game "chemistry" has a hand-made table of products; recipe trees
   (Minecraft) give order, not novelty.
2. **Physics exploits and instability**: agents use engine bugs (hide-and-seek); joined bodies wobble
   or break (KSP); computed masses wrong until hand-fixed (TotK); property rules giving absurd results
   (obsidian blunt in Dwarf Fortress).
3. **Self-copiers take over or organisations won't combine** in artificial chemistries (AlChemy
   replication).
4. **Stopping after a few steps**: hide-and-seek ended at phase six; van der Post's cumulative gain
   levelled off; Mesoudi's ceiling.
5. **Learned skills that do not transfer** to new uses (hide-and-seek; deep RL near chance on new
   tool puzzles).
6. **Agents that ignore others** unless given an extra predictive signal (Ndousse) or memory and
   attention together (Bhoopchand).
7. **Group-size effects that vanish or reverse** in tests (Andersson and Read; Fay; Caldwell and
   Millen 2010), and models that link size to skill but not to the number of tools (Vaesen).
8. **Simple copying (going where others are) yields traditions but not accumulation** (van der Post).
