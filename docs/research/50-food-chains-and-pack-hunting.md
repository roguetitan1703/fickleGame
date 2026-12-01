# Food chains, fleeing, pack hunting and kill-stealing: real animals and simulations

Question: how do predation, fleeing, pack hunting, scavenging and kill-stealing arise in real animals (how much
is inborn, how much learned, what in the body and senses makes them possible), and in which simulations did a
food chain or these behaviours arise without being scripted, with what ingredients, and where did it fail?

This note records findings only. It makes no recommendation and no design.

Marks: [read: URL] = I opened the page or file and it says this. For journal papers I often opened only the
abstract (through the Europe PMC search service); those say "abstract" so you know how far I went.
[snippet: URL] = seen only in a search-engine summary, which may be wrong or garbled. [memory] = recalled, not
checked this session. Numbers are quoted from the source named.

What the project already holds, not repeated here: note 01 section 3 to 6 (Bibites, Polyworld, EcoSim and Geb
internals, including the Bibites developer's statement that predation had not emerged), note 06 question 2
(reading others' behaviour, dominance, coalitions), note 02 section 1.7 (social life, spotted hyenas solving puzzle
boxes, play). Where I touch Polyworld I use the paper itself for the predation passages, which note 01 did not
cover.

Could not open or not read in full: Leyhausen's own papers (nothing found online that I could open); Stander 1992,
Packer and Ruttan 1988, Scheel and Packer 1991, Holekamp et al. 1997, Creel and Creel 1995, Bednarz 1988 and the
2013 Auk re-examination (abstracts or search summaries only); Muro et al. 2011 (the PMC page was blocked by a
browser check; I have a search summary and the follow-up paper by Escobedo et al.); Cliff and Miller 1996 part II
and "Tracking the Red Queen" (only part I, a 1994 review, opened); Nolfi and Floreano 1998 and Ward, Gobet and
Kendall 2001 (the hosting servers refused; search summaries only); Reynolds 1994 "game of tag" (blocked); Laundre
et al. 2010 and Peterson et al. 2014 (summaries only); Huffaker 1958 (summaries only); the Bibites developer
statements (the fandom wiki and itch.io are unopened, only a search summary of one itch.io post); EcoSim and Geb
were not reopened (note 01 holds them). A Cooper and Blumstein book chapter was downloaded but not read.

---

## Part A. Real animals

### A1. Predatory sequences: inborn pattern, refined by practice

- **Cats.** The sequence is usually written as orient, stalk, chase or rush, grab, kill bite. Leyhausen is the
  classic source for it; I could not open him [memory]. What I could check is the learning side. Caro's 1980 study
  of domestic cats (Behavioral and Neural Biology 29:29-51) is summarised in a St Andrews thesis as: the mother's
  presence while kittens meet prey, and experience with prey as an adult, both raised adult predatory competence,
  while object play showed no effect on predatory behaviour [snippet: https://pubmed.ncbi.nlm.nih.gov/7387584/
  and a St Andrews thesis record found by the same search]. A companion paper reports that mother cats' predation
  declines as their kittens' predation rises, and that kittens hunt more when the mother is present [snippet:
  https://scilit.com/publications/6f26770ba56ab48c236718873c21d0b7]. Object play starts at about 6-8 weeks and
  peaks near 18 weeks, and includes stalking, pouncing and biting [snippet: Merck Veterinary Manual page found by
  search; a veterinary reference, not a primary study]. The hypothalamic "quiet biting attack" circuit that makes
  the kill bite a built-in pattern is something I recall from the 1960s-70s cat literature [memory, not checked].
- **Cheetah.** Caro's field work, as relayed by a magazine article: cubs follow the mother from about two to four
  months and often spoil hunts by playing; she later brings live prey back for them to stalk, chase and finish;
  ages given for this vary by source (about six to eight months), and cubs leave at about 14-18 months
  [snippet: https://www.nwf.org/Magazines/National-Wildlife/2003/Educating-Cheetah; popular source, ages
  approximate].
- **Meerkats.** Wild helpers give pups live prey and change how they do it as the pups' begging calls change with
  age, which speeds the pups' learning; the authors say this needs no complex cognition [read: abstract,
  https://doi.org/10.1126/science.1128727]. Caro and Hauser's 1992 review defines teaching so that "opportunity
  teaching" (offspring given chances to practise) counts, and says sensitivity to the pupil and attribution of
  mental states are not required [read: abstract, https://doi.org/10.1086/417553].
- **Spotted hyenas.** In one 7-year Masai Mara study about a third of hunts ended in a capture; social rank did not
  affect success but hunting group size and hunter age did, and young hyenas hunted poorly [snippet:
  https://bvbvf1.bib-bvb.de/vufind/PrimoRecord/cdi_proquest_miscellaneous_16542909, a library record of Holekamp,
  Smale, Berg and Cooper]. One search summary added that adult competence came only at 5-6 years; a second search
  could not confirm that figure, so I treat it as unconfirmed. Skull size keeps growing until about 26 months and
  shape until about 35 months, so young hyenas also lack the jaw [snippet: Holekamp-lab dissertation records
  returned by search].
- **Chimpanzees (a slow case).** Taï males begin hunting colobus at about age 10 and need about 20 years before
  they perform the more demanding hunting roles reliably [read: abstract, https://doi.org/10.1007/s12110-002-1013-6].
- **Body numbers for what a chase demands.** Five wild cheetahs fitted with GPS and inertial collars: 367 hunting
  runs, top speed 25.9 m/s, but most hunts used only moderate speeds, and some of the highest accelerations,
  decelerations and body-mass-specific power measured for a land mammal [read: abstract,
  https://doi.org/10.1038/nature12295]. In lion-zebra and cheetah-impala pairs in Botswana, predators had 20% higher
  muscle-fibre power, 37% more acceleration and 72% more deceleration capacity than their prey, although cheetahs
  and impala were more athletic than lions and zebra; the authors' hunt simulations say hunts at lower speed let
  prey use their full manoeuvring and favour survival, and the predator must be more athletic than its prey to keep
  a viable success rate [read: abstract, https://doi.org/10.1038/nature25479].

What this does not show: none of these papers separates "the sequence is wired" from "the sequence matures". Caro's
result is about competence at catching, not about whether the orienting and biting patterns exist without
experience.

### A2. Fleeing: what sets flight distance, and what is inborn

- **Economic escape theory.** Ydenberg and Dill (1986): the prey flees at the distance where the cost of not
  fleeing (expected fitness loss, rising as the predator gets closer) equals the cost of fleeing (lost foraging or
  other opportunity, falling as the predator gets closer). The model is graphical and gives no formula [read:
  https://sites.lifesci.ucla.edu/eeb-blumstein/wp-content/uploads/sites/104/2017/08/CooperBlumstein_2014_BehavEcol.pdf,
  which restates it; and a Blumstein 2016 summary seen in a search]. Cooper and Blumstein (2014) add that flight
  distance also rises with the distance at which the animal first noticed the predator, which the original model
  could not explain; they propose that watching a predator has its own cost (the "flush early and avoid the rush"
  idea) [read: same PDF].
- **What moves flight distance (meta-analysis).** Predator traits tied to greater risk (speed, size, directness of
  approach), greater distance from refuge, and prior experience with predators all raised flight initiation
  distance; armour and camouflage lowered it; fish tolerated closer approach in larger schools but other groups
  fled earlier in larger groups [read: abstract, https://doi.org/10.1098/rspb.2005.3251].
- **Inborn alarm to looming.** Mice respond to an expanding dark disc on a screen either by escaping within a
  second or by freezing, and the probability depends strongly on the stimulus parameters; the authors call it an
  innate defensive behaviour and point to candidate retinal circuits [read: abstract,
  https://doi.org/10.1016/j.cub.2013.08.015]. Predator odours: avoidance is seen in rats, mice, voles, deer,
  rabbits, sheep and others, with inhibition of activity, suppression of feeding and grooming, and shifts to safer
  places; repeated failures to get repellent effects are put down to mismatch between odour and prey species and to
  individual differences [read: abstract, https://doi.org/10.1016/j.neubiorev.2005.05.005].
- **Learned recognition.** Social learning about predators is documented in fish, birds, eutherian mammals and
  marsupials, and may be faster in species where alarm behaviour reliably signals real danger [read: abstract,
  https://doi.org/10.3758/bf03196014]. Berger, Swenson and Persson: moose that had been without wolves or bears for
  as few as 50 to 130 years were highly vulnerable at first encounter, yet moose mothers that lost calves to
  recolonising wolves in Yellowstone became hypersensitive to wolf howls, and behaviour adjusted within one
  generation [read: abstract, https://doi.org/10.1126/science.1056466]. Carthey and Banks frame the failure of naive
  prey in three levels: not recognising the predator, responding wrongly, responding ineffectively [read: abstract,
  https://doi.org/10.1111/brv.12087].
- **How long inborn defences last without predators.** Blumstein's review says some antipredator behaviour persists
  for many thousands of years after isolation while very costly traits can go quickly; his "multipredator"
  hypothesis says defence against a lost predator can persist because the animal still faces other predators and
  the same behaviour genes do several jobs [read: https://blumsteinlab.eeb.ucla.edu/wp-content/uploads/sites/104/2017/05/Blumstein2006-Ethol.pdf,
  abstract and introduction]. A search summary of related work: after about 130 years of isolation behaviour was
  lost rapidly; tammar wallabies isolated about 9,500 years kept visual recognition of predators but olfactory and
  acoustic recognition may have to be learned [snippet: search over Blumstein-lab papers, e.g. Blumstein, Daniel and
  Springett 2004]. Island birds flock less (46 species pairs, 22 islands: smaller mean and maximum flock sizes where
  predation is relaxed) but most kept the tendency to flock [read: abstract, https://doi.org/10.1098/rspb.2004.2703].

What this does not show: the abstracts say nothing about how many neurons or what circuitry carries "looming" or
"odour of predator" into an action, beyond the retinal candidates for looming in mice.

### A3. Vigilance, group size and the landscape of fear

- **Group size and vigilance** is well known as "many eyes" and "dilution" [memory]; the only numbers I opened are
  the flight-distance meta-analysis above (fish tolerated closer approach in larger schools, other taxa fled
  earlier in larger groups) and the island-flocking study. I did not open a vigilance meta-analysis.
- **Landscape of fear.** Laundre and colleagues' 2010 paper (Open Ecology Journal 3:1-7) and the 2001 elk-bison
  vigilance work that coined the term are only seen in summaries [snippet:
  https://e360.yale.edu/features/the-fear-factor-how-the-peril-of-predators-can-transform-a-landscape and a 2019
  Trends in Ecology and Evolution review by Gaynor et al.]. The review says the term spread quickly and now has
  inconsistent definitions.
- **Yellowstone, the evidence.** Over 10 winters wolf kill sites were shaped strongly by landscape features that
  affect detection and capture, creating hunting grounds and prey refuges, while the effect of where wolves lived
  faded over the study [read: abstract, https://doi.org/10.1111/j.1461-0248.2007.01059.x]. A later test found that
  aspen stands failed to regenerate at different times (last recruitment year 1892 to 1956), which fits a slow rise
  in elk numbers better than a sudden change in elk behaviour after wolves left, and that young aspen are not
  recovering even where predation risk is high [read: abstract, https://doi.org/10.1890/09-1949.1]. A 2022 review of
  275 papers on the "ecology of fear" in ungulates says knowledge from these systems is highly contested, 29% of
  studies are on elk, and trait-mediated cascades are poorly replicated and confounded by prey density [read:
  abstract, https://doi.org/10.1002/ece3.8657]. Peterson et al. 2014 argue that whether a "trophic cascade" occurred
  at Yellowstone or Isle Royale has no simple answer because it depends on how the term is defined [snippet:
  https://digitalcommons.mtu.edu/michigantech-p/12621].

What this does not show: that fear of predators moves plants at scale. The disputed part is the second link of the
chain (prey behaviour change then plant change), not that predators shape where prey go.

---

## Part B. Group hunting, kill-stealing and scavenging

### B1. Wolves: two rules, and why success stops rising

- **Muro, Escobedo, Spector and Coppinger 2011** (Behavioural Processes 88:192-197): agents obey two rules, (1) move
  toward the prey until a minimum safe distance, (2) when near enough, move away from other wolves close to that
  safe distance. This reproduces tracking, pursuit and encircling; the authors say no communication and no
  hierarchy is needed [snippet: search summary of the abstract, https://phys.org/news/2011-10-wolf-strategy-simple.html].
  A press quote says the model moved the pack and did not model prey behaviour [snippet: same search].
- **Follow-up.** In the particle model, wolves ring the prey at a "safe distance" that shrinks as prey tire and
  jumps when prey counterattack; when it falls under a threshold the ring becomes unstable and wolves spread over two
  or more orbits, which the authors argue creates good and bad positions and disrupts the hunt; the threshold is
  higher for larger packs, so the model gives an optimal pack size [read: https://arxiv.org/pdf/1508.00684,
  Escobedo et al.]. They quote MacNulty et al.'s Yellowstone observation that for bison, three times harder to kill
  than elk, success levelled off at 11 wolves [read: same]; this is relayed from MacNulty, not read from him.
- **Observation.** MacNulty et al. (2012): individually known wolves hunting elk in Yellowstone. Success levelled
  off beyond about 4 wolves (best models put the threshold at 4 wolves for attacking and killing, 3 for selecting;
  overall kill chance peaked at 4), and individual effort fell, faster for wolves with a reason to hold back
  (nonbreeders without pups, wolves doing the dangerous grab-and-hold task, groups of proficient hunters), which the
  authors read as free riding; they found no sign it was interference from inept hunters [read:
  https://www.wolf.org/wp-content/uploads/2013/08/326nonlineareffectsgroupsize.pdf]. They add that hunting success
  peaks at 2-5 hunters in many large social carnivores and conclude that hunting success per se is unlikely to
  explain large groups [read: same].

What this does not show: that wolves share an inborn "surround" program. Two rules reproduce the look of it; the
2011 model has no prey that dodges, and I could not read its parameters.

### B2. Lions

- **Roles.** Stander 1992 (Behavioral Ecology and Sociobiology 29:445-454), 486 coordinated group hunts of
  individually identified lions in Etosha: individual behaviour was flexible and varied with group composition and
  with what others did; later papers describe some lions flanking the herd and others catching what flees the
  flankers; a citing source gives success of cooperative hunts as 27% versus 14% for others, and 68% of kills from
  cooperative hunts [snippet: search summary, secondary citation, unverified].
- **Cooperation is weak and uneven.** Scheel and Packer 1991: 64 communal hunts of four prey species; lions held back
  more on easy prey (warthog) than on zebra or buffalo, which the authors read as cheating, and males refrained more
  and pursued less than females [snippet: https://scilit.com/publications/642d916a27874cd58e147072c636f6d4 and a
  library record]. Packer and Ruttan 1988: a game model built on 28 studies of group hunting; cooperation is less
  likely the more each added hunter fails to recover its costs; it says cooperation does not pay when only one prey
  item is taken [snippet: https://www.journals.uchicago.edu/doi/10.1086/284844]. Heinsohn and Packer 1995 (playback
  experiments on territorial defence, not hunting): some females consistently led, others lagged; leaders knew who
  lagged but did not punish them, so reciprocity does not hold cooperation together [read: abstract,
  https://doi.org/10.1126/science.7652573].
- **Recent, abstract read.** Fryxell, Packer and colleagues (2025): lion prides in the Serengeti typically fragment
  into small hunting groups with an exponential size distribution; there is little evidence of cooperation in
  hunting except for Cape buffalo; fission-fusion groups, not cooperation, are the main stabiliser of the
  population [read: abstract, https://doi.org/10.1111/ele.70211].

What this does not show: that lions in groups out-eat lions alone. Packer's group is on record (via the Minnesota
Lion Center page seen only in a search summary) that lions do not always feed better in bigger groups [snippet].

### B3. Spotted hyenas: clans, mobbing, taking kills

- **Hunting.** Group size and age matter, rank does not (A1 above).
- **Kill-stealing in both directions (opened in full).** Lehmann et al. 2017 (Current Zoology 63:313-322): 7 clans in
  Masai Mara and Amboseli, 1988-2014; a 27-year dataset; 935 sessions in which a known number of lions and hyenas
  were within 200 m of each other. Lions and hyenas met mostly at fresh kills, more often as prey size and the number
  of hyenas rose. Holding the food at the start of an encounter raised the chance of keeping it. Male lions raised the
  chance of an encounter but lowered the chance hyenas got or kept the food. Hyenas mob lions by approaching as a
  tight group while whooping, and mobbing was predicted by hyena number; whether mobbing won food was predicted by
  how many mobs formed, which the authors read as cooperation among hyenas raising fitness [read:
  https://europepmc.org/article/PMC/PMC5804176, abstract and methods]. Quoted from earlier work in that paper:
  hyenas can finish smaller kills in a few minutes, leaving little for lions to steal (Kruuk 1972) [read: same,
  second-hand].
- **Hyena versus cheetah and wild dog:** I opened nothing with numbers on kills lost to hyenas by cheetahs; see B4 for
  wild dogs.

What this does not show: the share of hyena kills taken by lions, or the reverse. I did not find a number I could
open.

### B4. African wild dogs

- **Carbone et al. 2005** (Journal of Zoology 266:153-161): over 700 kills recorded 1964-87, while dog numbers fell
  and hyena numbers about doubled. Time at the kill fell as more hyenas arrived and rose with bigger dog hunting
  groups and heavier carcasses; groups of 2 to 6 dogs did best when hyenas attended, because better defence
  outweighed the cost of sharing; in the 1980s dogs fed longer and ate more of the poor parts, read as more energy
  stress [snippet: https://digitalcommons.usu.edu/wild_facpub/2039 and a related search summary]. The 1997 precursor
  is a model saying hunting groups of 1-2 dogs cannot fill up before hyenas take over [snippet: same search].
- **Creel and Creel 1995** (Animal Behaviour), Selous, 905 hunts and 404 kills: hunting success, prey mass and the
  chance of multiple kills all rose with the number of adult dogs; chases got shorter; per-head food intake was
  U-shaped across pack sizes, lowest near the typical pack size [snippet: data.zhenzhi.com record and a search
  summary].

What this does not show: that dogs hunt together because it pays per head. The Creel result as summarised has the
typical pack at the low point of per-head intake; the authors' reading was an energetic gain per kilometre chased.

### B5. Chimpanzees and colobus: the dispute

- Boesch: Taï chimpanzees show the highest level of cooperation among known populations; hunting roles need
  anticipation of prey movement; shares of meat go to those who perform the roles leading to a capture [read:
  abstract, https://doi.org/10.1007/s12110-002-1013-6].
- Gilby et al. 2015: 70 years of data from three communities; in two (Kasekela, Kanyawara) five males ("impact
  hunters") hunted more readily than others and their presence at an encounter raised the chance of a group hunt;
  they hunted first more often than chance; the authors argue that hunting first dilutes prey defences and creates
  chances for reluctant males, a by-product mutualism; hunting rates fell when an impact hunter died or stopped
  hunting; the third, smaller community had none [read: abstract, https://doi.org/10.1098/rstb.2015.0005].
- What the two sources together leave open: whether the roles are planned or are one animal's chase creating
  openings for others. I did not read the full texts.

### B6. Harris's hawks

- Bednarz 1988 (Science 239:1525): in New Mexico, parties of 2-6 in the non-breeding season; hunting success rose
  with party size; parties of 5-6 met per-head daily energy needs and parties of 2-4 did not; larger parties could
  take prey bigger than a hawk [snippet: search summaries of the Science paper and a later review]. A 2013 Auk paper
  re-examines this and offers a "challenging habitats" account of group living [snippet: https://bioone.org/journals/the-auk/volume-130/issue-3/auk.2013.120063/Reexamining-Cooperative-Hunting-in-Harriss-Hawk-iParabuteo-unicinctus-i/10.1525/auk.2013.120063.full,
  title only].

### B7. Group-size numbers, side by side

| Species and prey | What rises, what stops | Mark |
|---|---|---|
| Wolf on elk | success levels off at about 4 | read |
| Wolf on bison | levels off at about 11 | read, second-hand |
| Lion, many prey | little cooperation except buffalo | read (abstract) |
| Wild dog, hyenas present | 2-6 dogs best | snippet |
| Wild dog, Selous | success up with adults; per-head intake U-shaped | snippet |
| Harris's hawk | 5-6 meet per-head energy; 2-4 do not | snippet |
| Carnivores in general | success peaks at 2-5 hunters | read, MacNulty's review line |

---

## Part C. What keeps a food chain going

- **Huffaker's mites.** Six-spotted mites (prey) and a predatory mite on oranges set out as model "universes" with
  rubber balls; without escape routes one cycle of boom and crash occurred; when prey could disperse on silk threads
  from toothpicks, the system went through three cycles [snippet: Wikipedia and Macmillan textbook figure page found
  by search; Hilgardia 27, 1958].
- **Lotka-Volterra and the standard fixes**: the two-species equations oscillate without damping or stabilising
  features; refuges, dispersal between patches, prey switching, and predators limited by handling time are the usual
  stabilisers [memory, not checked this session].
- **Spatial stability in a model.** A meta-food-web model found that dispersal and trophic interaction act through a
  "rescue effect" (recolonising after local crashes) and a "drainage effect" (preventing overshoot on rich patches)
  and gave higher biodiversity in heterogeneous than in uniform landscapes [read: abstract,
  https://doi.org/10.1038/s41467-021-24877-0].
- **Body-size ratios.** Carnivore diets shift from small prey (under half the predator's mass) to large prey (near
  predator mass) at predator masses of 21.5-25 kg; a simple energy model predicts a maximum sustainable mass of
  21.5 kg for an invertebrate diet [read: abstract, https://doi.org/10.1038/46266]. In a global database, carnivore
  predator-prey body-size ratios differ across habitats and predator types, higher in freshwater than marine or
  land, and higher for vertebrate than invertebrate predators [read: abstract, https://doi.org/10.1890/0012-9658(2006)87[2411:cbrinf]2.0.co;2].
  In a bioenergetic food-web model, raising predator-prey mass ratios raised persistence until a plateau reached at
  about 10 times (invertebrate predators) and 100 times (ectotherm vertebrate predators), values matching the
  database [read: abstract, https://doi.org/10.1111/j.1461-0248.2006.00978.x].
- **How many levels.** Pauly and Christensen 1995 re-estimated mean transfer efficiency between trophic levels at
  about 10%; the summaries I saw disagree on the headline figure for fishery use of primary production (8.0% in the
  abstract with bycatch, 6.2% for catch alone in another summary) and on the share for different systems [snippet:
  https://fishbase.se/Ecopath/PPRnatur.htm and https://www.doi.org/10.1038/374255A0]. The common "10% rule" is that
  mean; I did not open a source giving the real range across ecosystems [memory: it is wide].
- **Top predators matter.** Loss of large consumers produces cascading effects in marine, terrestrial and freshwater
  systems [read: abstract, https://doi.org/10.1126/science.1205106]. The Yellowstone material in A3 shows how
  disputed particular cascades are.
- **Group living and a predator's own population.** In the 2025 Serengeti model, splitting into small subgroups, or
  cooperating in the hunt, are each enough to sustain large prides; the observed fission-fusion pattern predicts the
  population's stability [read: abstract, https://doi.org/10.1111/ele.70211].

What this does not show: no source I opened gives the number of species or body-size classes in a minimal
three-level world that persists.

---

## Part D. Simulations

### D1. Polyworld (Yaeger 1994)

- Predation was designed in: genes (strength, size) and a "fight" neuron set the damage one organism does to another;
  a dead organism's body becomes food, so organisms can restore energy by killing and eating each other. "Predation
  is thus modeled quite naturally." The paper contrasts this with Holland's ECHO, which has explicit offence and
  defence genes [read: https://shinyverse.org/larryy/Yaeger.ALife3.pdf].
- Recurring species: "indolent cannibals" that mate, fight, kill and eat each other in a clump; the main benefit
  turned out to be nearby mates, not food (the authors removed the food left by death and the species still
  appeared). "Edge runners" ran around the world's edge to find the dead and mates. "Dervishes" in a world with a drop at
  the edge: waves of high and low fighting spread across populations, "suggestive of a Tit-For-Tat strategy" [read:
  same].
- Behaviours reported in worlds with several species: speeding up in response to vision, speeding up when attacked,
  fighting back when attacked, grazing, circling food, and following others; small swarms and a few chasing pairs
  were "suggestive of simple flocking". The author says grazing, orbiting food and following appeared only in the
  most recent run [read: same].
- Not shown in this paper: a specialised predator species preying on a specialised prey species.

### D2. The Bibites, EcoSim, Geb

- Bibites: per note 01, the developer said he long wanted predation to emerge and had not seen it. A search summary of
  an itch.io post, apparently by the developer, says some bibites evolved to "herd" a single prey and chase it to eat
  the meat after it dies; I could not open the post, so I cannot say when or how it arose [snippet:
  https://itch.io/post/6149004].
- EcoSim: per note 01, the fuzzy-map brain has designer-fixed sensing and action concepts including predator and prey
  distance, fear and hunting [read per note 01]. The 2009 paper is titled as a predator-prey system; I did not reopen
  it.
- Geb: nothing about predation was found in note 01.

### D3. The 2025 large-ecology paper (arXiv 2510.18221)

- Built: a multi-agent simulator, populations over 60,000, each agent with its own evolved neural network, no
  explicit reward, selection by reproduction and death. Agents carry energy and water; they have health points and may
  attack others, lowering their health; on death, what they carry returns to the cell, so killing then eating is "a
  basic form of predation". Sensors: internal state, same-cell resources, a compass, and a 7 by 7 top-down colour patch
  with an elevation channel [read: https://arxiv.org/pdf/2510.18221, paper text as extracted by me].
- What was seen: with the vision sensor, agents spent less time moving and more eating, populations were larger and
  steadier. Attacks were rare (about 1 to 1.6% of steps in the seeds I could read) but about 73-79% of attack actions
  killed, versus blind agents whose attack and kill rates were unstable in large worlds and sometimes high; the
  authors call it "emergence of specialized predation behaviors", and state that there are confounding factors that
  make the cause hard to determine, and that high kill rates in blind runs came with crowding in clusters
  that vision runs almost never formed [read: same].
- Limits stated: four seeds per condition in the figure caption; the effect is more pronounced in larger worlds; one
  blind 128 by 128 seed went extinct before 2 million steps.
- Does not show: a hunting sequence (stalk, chase), prey that flee, or two kinds of animal in a chain. The attack
  action and the damage rule were given.

### D4. Evolved swarming under predation (Olson et al.)

- 2013: a predator (one) and 50 prey of one genome, each driven by a Markov network of 180-degree limited retina; 2,000
  steps per trial; 1,200 generations; 180 replicates; the predator population was seeded with a pre-evolved network
  that already tracked prey; the predator attacks automatically when a prey is within a set distance and then waits 10
  steps; "predator confusion" was coded as a reduction in capture chance when other prey are visible near the
  target. Result: prey evolved swarming; the authors also report a feedback to the predator's visual field and a
  change in the functional response curve [read: https://arxiv.org/pdf/1209.3330].
- 2015 follow-up: 40,000 generations, 100 replicates; how the predator picks its target decides what evolves.
  Random-location attacks needed about 5,000 generations to evolve cohesive swarming against under 1,000 for the
  other three attack modes; with no attacks prey were fully dispersive; attacks on the nearest prey from outside the
  group made prey cohere quickly (a selfish herd), while density-dependent predation was enough to evolve it [read:
  https://arxiv.org/pdf/1310.6012].
- 2016: a cycle between prey swarming and the predator's eyes: the predator's visual system drives it; a hybrid of a
  narrow high-acuity zone for tracking plus a wide coarse zone for finding prey might close the cycle [read:
  https://arxiv.org/pdf/1602.08802, abstract].
- Does not show: fleeing from distance, hunting in packs, any chain beyond one predator and one prey type. The predator's
  tracking was pre-installed and confusion was hand-coded.

### D5. Ward, Gobet and Kendall 2001; Reynolds; Cliff and Miller; Nolfi and Floreano

- Ward et al.: creatures with small neural-net brains in a world with food and hazards; prey and predators coevolved;
  schooling-like behaviour appeared with no fitness term for schooling; two predator behaviours appeared, surrounding
  the food source or attacking prey directly [snippet: search summary and a later study that describes it].
- Reynolds 1987 boids: flocking from three hand-written steering rules per bird [memory]; this is a rule set, not
  evolution. His coevolved game of tag paper could not be opened.
- Cliff and Miller: part I (1994) is a review arguing pursuit and evasion contests are among the commonest arms races
  in nature and deserve evolutionary simulation, and that evasion often evolves unpredictable zig-zagging (protean)
  behaviour [read: https://www.sussex.ac.uk/informatics/cogslib/reports/csrp/csrp311.pdf]. The simulation results
  paper was not opened; the 1995 "Red Queen" paper is described as two populations, one selected to pursue and one
  to evade, using noisy continuous-time recurrent networks, with measurement of progress from genetic and behavioural
  data [snippet].
- Nolfi and Floreano 1998: a vision-equipped predator robot against a prey robot twice as fast; the question is
  whether arms races arise; a review summarises it as one side's improvement lowering the other's fitness, often
  alternating in cycles [snippet: search summary of an EPFL record and a landmark-papers review]. I did not open the
  paper, so I cannot give its numbers.

### D6. Multi-agent learning with predators and prey

- **Leibo et al. 2017 "Wolfpack"** (arXiv 1702.03037): two learning wolves (DQN) chase one prey on a 2D grid with a
  window 15 squares ahead and 10 to each side. When either wolf touches the prey, all wolves inside the capture
  radius are rewarded, with reward growing with the number of wolves in the radius (team reward higher than lone
  reward); the story told is that a lone wolf risks losing the carcass to scavengers. They varied the capture
  radius and the team bonus. Finding: learning a lone-wolf policy is easier than learning pack hunting, because it
  needs no conditioning on a partner; a bigger network gave less lone-wolf behaviour in Wolfpack (the opposite of
  their other game); the authors say the model addresses only cooperation "by habit" [read:
  https://arxiv.org/pdf/1702.03037, extracted text].
- **Lowe et al. 2017** (MADDPG, arXiv 1706.02275): N slower cooperating predators chase a faster prey among L
  obstacles; predators are rewarded on each collision and the prey punished; MADDPG predators gained 16.1 collisions
  per episode against DDPG prey, versus 10.3 for DDPG predators against MADDPG prey; tested with prey 30% and 100%
  faster [read: https://arxiv.org/pdf/1706.02275, extracted text]. The cooperating agents share a team outcome, and the
  critic sees all agents during training.
- **Yamada et al. 2020** (arXiv 2002.03267): large-scale grid world, hundreds of predator and prey agents trained with
  reinforcement learning, with a mating rule and evolution of speed, attack and resilience. Rewards were hand-set
  (for example prey get a reward for reproducing); one new agent of each kind was added per step in one environment
  to keep numbers from reaching zero; peaks in the trained runs were about 1,200 predators and 800 prey, with stable
  cycles like Lotka-Volterra, but with a different set of trained weights the population settled into a steady
  coexistence with no cycles after about 10,000 steps; the authors say RL cannot find a global optimum, so they cannot
  say which trained weights are better [read: https://arxiv.org/pdf/2002.03267, extracted text].
- **Ritz et al. 2021 ALIFE** (reinforcement learning, circle-world with wrap-around borders): one to three learning
  predators; each catch pays 10, split among predators in the shared catch zone; no other reward shaping; predators
  also starve. Up to three predators learned to herd, leaving prey to breed; group hunting appeared as predators were
  made slower and prey given more escape freedom; the share of cooperative catches rose with fewer prey, slower
  predators and a larger catch zone; PPO, 7,000 episodes of 3,000 steps [read: https://opus4.kobv.de/opus4-haw/files/1297/isal_a_00399.pdf,
  extracted text].
- **Tsutsui et al. 2024 eLife** (collaborative hunting, DQN): predator and prey as disks in a square (-1 to 1), disks
  0.1 wide, 0.1 s steps, 30 s limit, no obstacles, each agent learns on its own. One to three predators; predators
  faster than, equal to, or slower than the prey; reward either to the capturing predator only ("individual") or
  shared. When predators were as fast or faster, they caught prey almost always (0.99) even alone. When slower, success
  rose strongly with more predators and beat the prediction from the single-hunter rate (Packer and Ruttan's
  independence assumption), and role division appeared mostly when reward was shared; with three predators, shared and
  individual reward gave similar results, which the authors put down to the small arena and predators using walls and
  each other to block escape. Robustness was checked against prey steered by human players [read:
  https://europepmc.org/article/PMC/PMC11076040, full text through Europe PMC; abstract also at
  https://doi.org/10.7554/elife.85694]. The review round noted missing partial observability and shared value
  functions [read: same].
- **Baker et al. 2019 hide and seek** (arXiv 1909.07528): hiders and seekers (1-3 each) with movable boxes and ramps;
  rewards are fully set (hiders +1 if all hidden, seekers the opposite); six emergent phases, each forcing the other
  side to adapt; about 25 million episodes before box-and-wall forts, a further 75 million before seekers used
  ramps, 380 million before box surfing and the final lock-all-boxes reply [read: https://arxiv.org/pdf/1909.07528,
  extracted text]. This is a pursuit and hiding arms race made of tool use, with no food, energy or death.
- **Neural MMO** (arXiv 1903.00784): reward is staying alive; agents forage for food and water and fight with three
  attack types; larger populations raised skill, and agents with unshared weights spread into different niches to
  avoid competition [read: https://arxiv.org/pdf/1903.00784, extracted text]. No predator-prey chain; fighting is
  between equals.
- **Other arXiv results seen as abstracts.** "On the evolutionary emergence of predation" (arXiv 2212.00899): a model
  where predation ability is a separate evolving trait, so predation occurs only if that trait evolves high enough
  even when body traits would allow it, and which reproduces multilevel food webs where top predators need not be the
  largest [read: abstract through the arXiv API; abstract-level model, no bodies]. A Flow-Lenia line reports
  multi-species runs and possible feeding-like interactions but I found no predation results [snippet:
  https://arxiv.org/abs/2506.08569v1 and https://arxiv.org/html/2505.15998v3].

---

## Endings

### (a) What in body, senses and world makes each behaviour pay (findings)

- **Hunting a single prey.** A predator needs a power margin over the prey: 20% more muscle power, 37% more
  acceleration and 72% more deceleration in the lion-zebra and cheetah-impala pairs, with hunts at lower speeds
  favouring prey (Wilson 2018). Top speed is rarely used; hunts are mostly moderate speed (Wilson 2013). Size sets what
  is worth the chase: small prey below about half the predator's mass under about 21.5-25 kg of predator, near-own-mass
  prey above that (Carbone 1999). Experience and body growth matter (hyena skull until 26-35 months; Caro's cats and
  cheetahs).
- **Fleeing.** Pays at the distance where being caught costs more than leaving costs (Ydenberg and Dill); distance
  grows with predator speed, size, directness of approach, prey distance from refuge and experience of predators, and
  shrinks with armour and camouflage (Stankowich and Blumstein). Looming and predator scent trigger it without
  experience in several mammals (Yilmaz and Meister; Apfelbach).
- **Group hunting.** Pays when a lone hunter seldom succeeds: slower predators in Tsutsui and Ritz; dangerous or large
  prey (wolves on bison at about 11 against about 4 on elk; lions on buffalo); prey bigger than a hawk (Harris's
  hawks). It stops paying per head beyond a few hunters because effort is withheld where it is dangerous or
  unneeded (MacNulty; Scheel and Packer). One animal hunting first can lower the prey's defence for the others
  (Gilby). Defending the kill from larger thieves is a second payment (wild dogs 2-6, Carbone).
- **Kill-stealing and scavenging.** Pays through numbers (hyena mobbing rises with hyena number and with
  mobs formed), possession (holding food at the start of an encounter raises keeping it), and the presence or absence
  of big males among the thieves (male lions reduce hyena gains) (Lehmann). A kill is also lost if eaten fast: hyenas
  can finish small kills in minutes [read: same, second-hand]. Wild dogs fed for shorter times as hyenas
  gathered (Carbone, snippet).

### (b) Inborn versus learned, per behaviour (what the sources support)

| Behaviour | Inborn part | Learned part | Strength of evidence |
|---|---|---|---|
| Orient-stalk-pounce-kill bite in cats | the pattern, the kill bite [memory] | competence: mother's presence, practice with live prey; object play had no effect in Caro 1980 | thin (thesis summary) |
| Cheetah and meerkat hunting | prey-chasing drive | mother brings live prey, adjusts to pup age | popular source for cheetah; abstract for meerkat |
| Hyena hunting | none read | years of practice, group size, age; jaw growth | snippet |
| Flight from a looming shape, from a predator scent | present in mice and other mammals | habituation; odour-specific learning | abstracts |
| Telling which animal is dangerous | visual cues kept for thousands of years of isolation (wallaby, snippet) | scent and sound cues may need learning; moose relearned wolves within a generation | abstracts plus snippets |
| Flight distance | a sensitivity to predator speed and approach | experience with predators raised it | meta-analysis abstract |
| Pack surround | no source shows an inborn program; two spacing rules reproduce it | not tested in the wolf model | snippet for Muro 2011 |
| Lion flanking roles | unknown | flexible with group composition (Stander, snippet) | snippet |
| Chimpanzee roles | unknown | 20 years of practice | abstract |
| Mobbing of lions by hyenas | unknown | unknown | observational only |

### (c) Ingredients present where a food chain or cooperation arose in simulations

- **Predation as a mechanism with a cost:** Polyworld's fight neuron, damage scale and food from corpses; the 2025
  ecology's attack and damage and "carry resources, return them on death"; Yamada's attack parameter. Each gave a way
  to turn another animal into energy. None let it arise as a new organ.
- **Death returns energy, and numbers are propped:** Yamada added agents each step to avoid zero; Polyworld ran a
  steady-state minimum population in early phases (note 01).
- **Space and size of world:** the 2025 paper says some behaviours appear only in larger worlds and populations;
  Huffaker's mites and the meta-food-web model both need room and dispersal to avoid one-cycle crashes.
- **A sensor that sees the other animal:** Polyworld speeds up on seeing, and the 2025 vision sensor changed kill rate
  and population; Olson's predator needed pre-installed prey tracking; Tsutsui and Leibo give both sides full
  location signals.
- **For cooperation specifically:** (1) prey that one hunter cannot catch (slower predators in Tsutsui and Ritz;
  Leibo's lone-wolf reward lower than the pack reward; Lowe's faster prey); (2) a reward given for presence near the
  kill, not only for the killing blow (Leibo capture radius; Ritz catch zone; Tsutsui shared reward); (3) a small
  arena where predators can use walls and each other (Tsutsui, the three-predator case; Ritz); (4) in Olson's swarming,
  a hand-coded perceptual limit on the predator (confusion) or a target-choice rule (attack mode).
- **Selection pressure on the pair together:** Olson's coevolved populations; Polyworld's sub-species; Neural MMO's
  populations with unshared weights spreading into niches.

### (d) Recurring failures

1. **Predation appears as fighting between equals, not as a specialised predator.** Polyworld (cannibals, edge
   runners, dervishes), Neural MMO, and the 2025 ecology all have agents of the same kind attacking each other; the
   Bibites developer said predation had not emerged (note 01).
2. **Lone action is easier to learn than joint action.** Leibo: lone-wolf beat pack hunting until team reward and
   capture radius were tuned. Tsutsui: individual reward gave worse hunts than shared reward at two predators; fast
   predators did not need one another.
3. **Scripted incentives carry the result.** Rewards for being near a kill (Leibo, Ritz, Tsutsui), pre-installed
   tracking and hand-coded confusion (Olson), team-wide rewards and a joint critic (Lowe, Baker).
4. **Cycling and stasis.** Nolfi and Floreano and Cliff and Miller are summarised as cyclic alternation rather than
   steady escalation [snippet]. Yamada's two weight sets gave cycles in one and flat coexistence in the other.
   Polyworld's complexity stalled early (note 01).
5. **Extinction without propping.** Yamada needed added agents; the 2025 paper had a blind seed go extinct; Polyworld
   needed a minimum population at first.
6. **Behavioural interpretation outruns the measurement.** The 2025 authors say they could not pin down why blind
   agents sometimes kill at high rates; Polyworld's tit-for-tat is the author's impression from colouring.
7. **Real-world cooperation also looks weaker the closer it is examined:** wolves' success levels off at about 4
   (free riding), Serengeti lions cooperate mostly on buffalo, wild-dog per-head intake is U-shaped, Harris's hawk
   group living has a rival explanation. Simulations that find cooperation pay per head are compared with real cases
   where it only pays under conditions (big prey, thieves).

### (e) What nobody has shown, in what I found

- A simulation in which a predator species with its own body and senses, a prey species with its own, and a scavenger
  all arose from a single start without a fight or attack action written in, and a three-level energy chain persisted.
  Every case I opened had the attack, damage or capture rule given.
- Cooperative hunting arising from individual reward alone with a lone-hunter payoff that is still fair. Tsutsui's
  individual condition gave worse coordination than the shared one; Leibo's lone policy was easier.
- Kleptoparasitism arising on its own. Leibo's setup mentions scavengers only as a story behind the reward numbers;
  I found no simulation in which a second species or a second pack took kills and its pressure changed hunting group
  size, as Carbone's wild dog data suggest happens in life.
- Fear of places (a landscape of fear) arising from learning or evolution in a simulation; I did not find one, and
  the field data are disputed.
- Hunting skill that needs years of practice or being given live prey by a parent in a simulation; no source I opened
  models the mother-brings-live-prey step.
- A prey species whose escape distance is set by cost, not scripted, together with a predator whose approach
  responds; economic escape theory has field support but I found no evolved or learned reproduction of it.
- A real animal's neural circuit from "sees looming shape" to "flees", or "sees prey" to "stalks", at the level of
  cells and weights; the abstracts give retinal candidates only.
- Whether wolf-pack hunting needs planning: two rules reproduce the look of it, but nothing I opened tests wolves
  against it with prey that dodges.
