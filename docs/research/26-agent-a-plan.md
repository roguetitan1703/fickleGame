# 26: Agent A, first hand-in: understanding, what is wrong, plan (29 Nov 2026)

Branch `brain-a`, from `pen-a2` at 9b72c67. Nothing built and nothing run.

## 1. The task as I read it

One animal's way of learning, carried through its life, with at most 64 inborn numbers. It is given only
what `CONTRACT.md` version 2 gives. The exam uses twelve unseen worlds with eight animals each. To pass: the
animals alive at day 320, summed over the twelve worlds, must be more than the restless finder's and at least
half the patient finder's (48 or more of 96). Item 2 must pass in 10 of 12 worlds. In item 2, one of the
brain's three most-eaten foods turns harmful on an unseen day. Afterwards that food's share of all food
eaten must fall to a tenth, while other foods stay at half or more and animal-days at nine tenths. And the
lead must find no behaviour written by hand and no table of kinds. Forbidden: the world's truth; changing
any existing file (I may only add lines to `brains.rs`); platform randomness; any function beyond
+ - x / sqrt min max abs and x/(1+|x|); any number in code except sizes; seeds 101 to 130.

## 2. What I think we still have wrong

1. **The pass line and item 2 disagree.** Item 2 passes when 8 worlds count and five sixths of those pass.
   The pass line asks for 10 of 12. If three worlds do not count, even a perfect learner fails.
2. **Item 2 can fail a brain that is right by the body's own books.** In E36 the finder that was never told
   the new rule ate poisoned hopper or grub flesh at the full rate and still lived the 50 days. If a bite
   costs less than its energy is worth, a brain that weighs harm against energy should keep eating that food.
   Evidence to get: damage per poisoned bite of each candidate food, how fast damage heals, and the energy
   each bite gives.
3. **No item measures what a learned predictor is for, and item 2 can punish it.** A predictor earns its place
   by judging a food it has never met from its amounts (section 4.1). Spreading the harm to look-alike foods
   loses a world wherever the look-alike is the staple (E38: 38% of other foods kept). Harm also shows at the
   very next decision, so only one-step links are tested. I propose an item on eating a new food at first
   meeting, tried on the scripted tools first.
4. **Nobody knows the survival bar can be reached from the contract.** Every animal that lives to day 320 reads
   the truth: the patient finder is told each thing's kJ and harm. It differs from the restless finder by one
   hand-set number. No animal working from the contract alone has reached day 160 (E30). The forager review
   six asked for (B3), contract only and doing acts in order, would settle it.
5. **Year one is decided by the shape of the drive. I need a ruling.** No animal can learn of the 50-day fast
   before it comes: lying still costs about 64,500 kJ, and a founder carries about 32,300. The only way to
   prepare in a first life is a drive that values reserve with no ceiling. I count that as an inborn drive
   weight, not a written behaviour; please confirm.
6. **The physics-only list cannot be the same for both agents**, because each brain lays out its list its own
   way. Proposal: a shared opening part (trunk length, cost a minute resting and moving, gut room, death lines),
   with the rest zero.
7. **The 1/256 grid cannot hold small rates** (a discount of 0.998 a minute does not exist). I will write them
   as squares or reciprocals of inborn numbers, and treat numerals that belong to a formula (the 1 in
   x/(1+|x|), 1/n) as allowed. Ruling asked.
8. **Small.** The reasons check reloads a brain by the name it gives itself (`boundary.rs` 1477, 1509), not the
   name it was made under. If two foods can be dealt the same colour and smell, a learner that goes by looks
   leaves both; `dealt --seeds 1..60` would count such pairs.

## 3. Plan

**Short memory.** The readings, inner senses, my last act and its outcome, and fading traces of energy,
water and damage taken in, over about an hour, a day and ten days. *Departure from 4.0:* no fixed random
recurrent piece. What this world asks an animal to keep in mind for a short while is "what happened to me
lately", and fading traces give that with no training (18 §4.3).

**Predictor, two parts mixed by how much evidence each has.** *Slow part:* for each act, a weighted sum
over the amounts of the target row (length, width, height above reach, hardness, weight, edge, end area,
wet, still, distance, each with "unknown" as its own case), of the held thing, of the part and of the body.
Each amount is squashed, (x/s)/(1+|x/s|) with s inborn, and spread over 8 overlapping bumps. There are two
copies with the bumps shifted; where they disagree, the guess is not trusted (18 §2.5). Colour and smell stay
out, as unordered. *Fast part:* a memory keyed on look (colour, smell) and act (take in, strike, push, grip),
with the mean outcome, a count n and the spread. The guess is (n x exact + k x slow)/(n + k). A surprise larger
than κ spreads cuts n back, so a staple eaten 500 times turns after a harmful bite or two (surprise raises the
learning rate: Yu and Dayan 2005, Behrens 2007, from memory). Both parts guess the next outcome. Learned from
the next option chosen (temporal-difference learning), they also guess the change in reserve, water and damage
over about the next hour. That second guess is how gripping a stone gets credit for the tuber it later opens.

**Drive and chooser.** An option's value is each reading's guessed change times the drive's present slope.
The drive counts reserve as a/r and water and damage as x/(L - x), where L is the death line; tiredness and
cold count in a straight line. Energy gained and spent are weighed alike, so the animal forages while it gains
energy on balance and rests otherwise: the patient finder's habit comes out of the drive, with no rule. A change
in the body changes values at once (file 09). Small inborn weights value changing a thing and the share an act
reached (file 15: rewards for opening boxes). Untried look-and-act pairs are valued hopefully; the copies'
disagreement adds a bonus; damage is read from the worse copy. Nothing is imagined ahead, so nothing imagined
can be exploited (18 §2.1). *My proposal beyond 4.0:* one predictor of the readings' change, weighed by the
drive at choosing, takes the place of a separate value learner and look-ahead. Mixing the two parts by evidence
takes the place of "memory written on surprise".

**Long memory:** up to 32 places, written down when an act brings a surprising gain, and offered as walks there.
**Rare events:** each feature learns at 1/n until a floor; 4 replays a decision from a store of 512, half of it
striking moments; and the fast part.
**Inborn numbers:** about 40 (drive 7, amount scales 12, learning 6, exploring 4, places 2, others). Values come
from physics where possible and from the sources' defaults otherwise. Then one sweep of at most six numbers on
worlds 1 to 24, scored by animal-days to day 160, with worlds 25 to 60 kept back. Every figure is also given
with the physics-only list.

**Experiments (building worlds 1 to 12, eight animals).**
1. *Newborns, 30 days.* Predicted: 95% drink before day 4.5. Take-ins that give nothing fall from over 50% to
   under 15%. Error on meals halves and beats a plain mean per look. 7 of 8 alive. If the error does not fall,
   that is E4 again, and it is mended first.
2. *Year one, 160 days.* Predicted: reserve at day 110 of 45,000 kJ or more (thrifty grazer 11,000 to 36,000;
   patient finder about 105,000). Half the animals find a food behind one act (log, stone, tree) by day 60. A
   way using a held stone appears in half the worlds by day 110. 4 of 8 alive at day 160 in half the worlds.
   The held stone is my least sure guess.
3. *Item 2, three change seeds.* Predicted: passes 10 of 12 or more on each; the food's share ratio 0.05 or
   less; other foods 0.8; 3 harmful bites per animal or fewer. With the fast part off, it fails where the
   poisoned food is the staple.

**I drop the approach** if year-one fat stays below the thrifty grazer's after three remedies tried singly
(exploring, the share weight, the replay split). I also drop it if the slow part never beats a mean per look
on looks it has not met: then the predictor earns nothing and the brain is a table.

**Run time.** About 100 options a decision, each costing about 1,000 multiply-adds; about 300 decisions an
animal-day. Eight animals over 160 days come to about 4 x 10^10 multiply-adds: about 20 to 60 s per pen-year,
against about 8 s for a scripted animal. That is 3 to 8 times, under ten; it is measured first. The three
experiments need about 2 of the 30 hours.

## 4. Where behaviour is fixed by me (exam item 5)

1. The drive's form and which readings enter it.
2. Which outcomes are predicted; the weights on changing a thing and on share.
3. Which amounts are coded and how; one model per act.
4. Look treated as identity in the fast part; the mixing rule.
5. The change rule (cutting n back after a large surprise).
6. Hope for untried pairs; the disagreement bonus; damage read from the worse copy.
7. Place memory: what is written, when, and that walks there are offered.
8. The one-hour horizon; the trace time scales.
9. Ties broken by a seeded draw; the freeze; the reason it reports (no effect on behaviour).
