# The lead's notes at hand-over, 4 Dec 2026

Written because the session ran out of room. This holds what was only in the lead's head: the
thinking not yet in a law, the working habits, and what Om has agreed. Facts recorded elsewhere
(laws, experiments, checks) are pointed to, not repeated.

## Where things stand (pointers)

- Laws: `docs/spec/laws.md`, L1 to L10. L1 to L6 final for one machine. L7 written, in build.
  L8, L9, L10 written and worked by hand today; tests E015, E016, E017; build plans B012, B013.
- Plan check 4: `docs/plan/checks/C004-after-ten-laws.md`. Read it first.
- Engine build queue: B010 (L7, running, branch `engine-1b-digest`), then B012 (heat), B013
  (make-up with division), B014 (recorder and viewer).
- Card: E014 stage A done and merged. Stage B part 1 (law L5 on the card, and timing the parts
  of exchange) was ordered from the same builder; branch `gpu-whole-step-b` when it reports.
- Everything is pushed to `pen-a2`. `main` is behind; only Om pushes it.

## Running when the session ended

Two builders, both Sonnet, each in its own worktree. Their reports come to the session that
started them, so a new session will not receive them: look at the branches instead.

- `origin/engine-1b-digest`: build B010. To accept: run the engine's tests; compare
  `fe case NAME --steps N` with `python docs/spec/worked/L7.py dump NAME N` for the 9 cases at
  1, 30 and 700 steps; run `fg all-checks` from `gpu/`; record the result in E013; merge.
  Note: `L5.py` gained a hook (`warm_cell`) after the builder branched. It changes no figure.
- `origin/gpu-whole-step-b`: accept by `fg all-checks` (it will include `chem-check`); record
  in E014.

If a branch is absent or stale, the builder did not finish: give the same order again (B010,
or the stage B order, which is in the transcript and summarised in E014's stage table).

**Later the same day:** `gpu-whole-step-b` reported (law L5 on the card equal to the engine,
11 of 11 on both devices; 56 steps a second) and was merged locally while the lead reran
`fg all-checks`; if `pen-a2` does not hold that merge, the check had not finished: merge and
check again. The exchange cost was found (10 of 14 ms is atomic adds into 16 separate arrays)
and the builder was ordered to lay the step's changes out by cell and then species; branch
`gpu-whole-step-b2` when it reports.

**Later still:** B010 (L7) is accepted and merged (E013 has the result). The same builder is
building B012 (heat) on `engine-1b-heat`; the card builder is on `gpu-whole-step-b2` (exchange
laid out by cell, skipping species that cannot move, warm-up before timing, figures at 8 and
16 species). 8 species run at about 104 steps a second on the card against 60 at 16 (E014).

**Later again:** B012 (heat) is accepted and merged; laws L1 to L8 are built and tested. The
engine builder is on B013 (`engine-1b-makeup`), without timings. The card builder is on
`gpu-whole-step-b3` (L7 on the card; a bench world with size and pieces set apart). Owed by
the lead: clean timings of `--digest` and `--heat` in the engine, taken when no builder is
benching. Speed finding of the day: the 100,000-piece bench held 25 times the pieces light can
feed; exchange costs about 0.06 ms per thousand pieces on the card (E014).

**State at the latest update (this paragraph replaces the "later" ones above where they differ):**
laws L1 to L9 are built and tested, final for one machine. L10 (division) is built; E017 is 13
of 14 and the failing clause ("no move was cut short") is for plan check 5 to settle: start the
daughters less overlapped, or accept a cut move. The recorder and first viewer are merged
(result at the end of B014). On the card: L1, L4, L5, L7, pieces still; full world with 4,000
pieces at 163 steps a second (E014). Running: card builder on `gpu-whole-step-c1` (heat and
direct light on the card); engine builder on `engine-1c-timing` (clean timings on the full-size
world, law by law). Accept each by the engine's tests and `fg all-checks`, record, merge.
Owed by the lead next: plan check 5; the law of circulation; the constants, including how short
a generation the laws allow (a doubling is about 3,100 steps with the trial constants, and that
is the largest lever on run time left). The lead has not yet looked at a picture from
`fe picture`. Om asked whether the session was still on Fable after its weekly limit showed
100%: the lead could not tell, and said design work done after that point should be re-read.

**Newest of all (read this one first; it replaces what is below where they differ):** check 5
is filed (`docs/plan/checks/C005-after-eleven-laws.md`): read it before anything else. Law L11
(the circulation) is written (`laws.md`, `worked/L11.py`, note 85 with the lead's reading):
a fixed flow given by one whole number at each cell corner, not the shifted rings these notes
said would be worked first. E018 (the right expectation for division's first moves) and E019
(the circulation) are written. Running: an engine builder on build plan B015 (branch
`engine-1d-circulation`): accept by the engine's tests, `fe case NAME --law 11` against
`L11.py dump` for the six cases at 1, 30 and 700 steps, three `fe alone` runs against
`L11.py alone`, and `fg all-checks`; record in E018 and E019; mark L10 and L11 final for one
machine if they pass. Card stage C (moving pieces) is merged; its result section in E014 and
stage D (make-up and division on the card, pass lines at the end of E014) are the card's next
work, then bonds, then the circulation. The lead's own next work: the constants, set once,
from runs of the lifeless world read through the recorder (list in C005), with a picture
looked at. Not yet thought through, for the constants: whether the flow should be faster for
large pieces only (it is held to 512 units a step by the smallest piece's limit); whether a
second, slow flow should reach the floor to bring up what sank; whether the flow should
change in time so that nothing is held for ever. Dates: this day's documents say 4 Dec; the
PC's clock said 3 Dec.

**Before that:** the card now runs L1, L4, L5, L6 direct, L7 and L8 with
pieces still, equal to the engine in 58 of 58 cases: 120 steps a second for the full world
with 4,000 pieces (E014 has every table, and the engine timed law by law on a quiet
machine). Running: card builder on `gpu-whole-step-c2` (moving pieces, the last stage; and a
search for buffers read before written, the candidate cause of the old AMD faults); engine
builder on `engine-1c-light-skip` (skip the dead scattered-light work, 12% of the engine's
step; and the recorder's cost). **The C: drive of this PC is full (203 MB free): anything
that writes large files must write to D:.** Two builders spoil each other's timings: only one
may time at once, and the lead's own checks spoil them too.

## Thinking not yet written anywhere

### The law of circulation (the next law; not started)

- Why it matters (check 4): the typical piece sinks one radius in about 4,100 steps
  (`w × M / (1024 × r)` = 25 to 32 units a step) while doubling takes about 3,100. Lit depth is
  about 280 cells of 1,000. So a lineage leaves the light in a few hundred doublings. Real cells
  sink thousands of body lengths in a doubling and are kept up by mixing. The circulation is what
  keeps life in the light and returns what sank.
- It also has to do what law L8 leaves out: carry heat (a column cooled from above overturns;
  our still column is warmest at the floor, which is backwards from a real lake).
- Read part B of note 84 first (lines 144 to 226). Its headline figures: turbulent mixing is
  10^2 to 10^5 times molecular; Langmuir cells have downward speeds of a few cm a second;
  the smallest eddies are 0.5 to 5 mm, so a cell sees smooth shear, not turbulence.
- Constraints the form must meet: whole numbers; exactly conserving for every dissolved
  species, for heat and for pieces; a function of the state at the start of the step; cheap on
  a card (it touches every cell and species); does not flow through pieces (choice 2).
- **Later the same day:** part B of note 84 is read and the lead's reading is added to it; it
  argues for form (a) below and says what is still open. Start from that reading.
- Forms I was weighing, none chosen: (a) a fixed pattern of slow overturning cells that carries
  water, heat and pieces round (a permutation of cells conserves exactly); (b) extra spreading
  in the vertical only, stronger near the surface, plus a random vertical walk for pieces;
  (c) overturning driven by the heat of law L8 (unstable when a block is colder than the one
  below). (c) is the most real and the most costly to get right. Start from what must be seen
  and work each by hand before choosing.
- The specification (choice 3) says no flow is made by organisms. Keep that.

### Things law L9 leaves open, to settle with the constants before step 2

- Swelling is free (the law of change of volume must charge it). A shut surface beats an open
  one. A unit that is mostly C has a full store, is never digested and sinks slowly. All three
  are in C004.
- The store is 4 times all built matter (law L5). I considered making it depend on C only
  ("C is stores") and did not, because L5 and L7 are worked on the present form.
- Capacity is a straight line in B. Evidence also shows a large fixed share of machinery that
  gives nothing (about 55% of a proteome). Not included.
- Crowding inside a tightly packed piece (rates fall when water is lost) would be a real source
  of curvature. Not included.
- A piece smaller than the least radius is drawn at the least radius.
- Light captured jumps as a radius passes a cell centre (law L6 covers whole cells). A unit
  can feel that as a step in income. Not a fault, but it will show in records.

### Things law L8 leaves open

- `ks`, `t0` and the size of a doubling are not set. In the test worlds the temperature settles
  where `(h >> 10) × ks` for a top block equals the light entering above it.
- One multiplier for all chemistry. No upper limit of temperature for living matter.
- In the engine the multiplier is worked for every cell in oxidation by itself; if that costs,
  work it once for a block.

### The card

- Exchange is 12.5 to 14.7 ms of a 17 ms step on the GTX 1650, against 4 ms for spreading. My
  guess, untested: the atomic adds into cells, or a pass over all cells to count places. Do not
  change the law to suit the card; restructure only if results stay identical.
- The prediction of 40 to 100 steps a second for the whole step will land in its lower half or
  below. Treat every cost prediction of mine as a lower bound: four have now been too hopeful.
- A card result counts only if computed twice with one fingerprint (two unexplained wrong
  results on the AMD part under load; cause unknown).

## How the work is done (habits that hold the quality)

- A law is written only after its research note is read in full by the lead, who adds "Added
  by the lead" to the note. Then a separate whole-number program in `docs/spec/worked/`, then the
  law in `laws.md` with every figure from that program, then the experiment file with pass lines
  and predictions, committed before any build.
- Each worked program imports the one before, unchanged, and asserts the accounts every step.
- Never reword an agreed test. A failed prediction is recorded, not explained away.
- A builder gets: every decision made, what it must not change, the exact run, and a report in
  numbers only. The lead reruns the checks after every merge.
- The lead's Python is slow: a 24 by 24 world runs about 1,000 steps in two minutes. Run long
  cases in the background and keep reports short.
- In this shell a heredoc that holds certain text fails to parse with "unexpected EOF"; write
  files with the Write tool.
- At most two heavy jobs on this PC. Push only to `pen-a2`. No co-author lines.

## What Om has agreed, in his words

- Night of 4 to 5 Dec: "the cash will come later, and I've already said this. And yeah, start
  with one self-reproducing unit. And I agree with generation length ... Make the changes and
  just inform me." So Q7 is closed (one self-reproducing unit), the cache is not asked about
  again, and the generation is 3 times the trial rates (a doubling of about 1,100 steps);
  E020 checks that scale. Do not put any of the three to him again.
- The same night: "You can push on main for the whole night." It ends when he is back.
- The same night: "why is C drive full? Empty some of it."

- 4 Dec: "Yes to both" (four laws before step 2, the other six during step 2's instrument
  checks; scattered light off by default).
- 3 Dec: the dead go back to what they are made of ("so there is no dead and no food").
- "Keep it running on my laptop" (this PC, the Victus; nothing on the other machine).
- He asked, did not order, why laws are not written in parallel. Answer given: research notes
  are ordered together; laws are written one at a time because each builds on the last.
- Decisions of mine he has not yet seen and can overrule: everything under "Decisions I made as
  lead" in C004 and in the three new laws' "Our hand" sections.

## Added 5 Dec 2026: the law of heredity, thinking not yet in a law

Written after plan check 10, with choices 5, 6 and 8, the lead's additions to notes 86, 87,
89 and 90, and laws L5, L9 and L10 read again. Leanings and their reasons, not decisions:
each becomes a decision only in the worked program and the law's page.

**How step 2's laws divide.** L12: the genome and its network (from genes to what a unit
does). L13: copying a genome at division, and mutation. L14: transport against a
difference (law L4 names it as not yet included; the plan lists transport at step 2). L15:
fusion and reductive division. The first experiment of step 2 needs L12 and L13 only.

**What the earlier laws already hold open for the network.** Law L5: for each element four
drives from 0 to 1,024 (reduce, oxidise, build, break down), taken as shares of one
capacity. Law L10: a drive to divide and a share. Law L9: five levels and the water, which
stay given at step 2 (plan check 10). So L12 adds no act; it says where the drives come
from. At step 2 the network reaches reduce, build and break down for each element, the
drive to divide and the share; oxidising is step 3.

**Leanings.**

1. **A pattern is 16 bits; the strength between two patterns is 1,024 shifted down 2 or 3
   places for each differing bit** (note 86, the lead's two additions). Which of 2 and 3
   is settled in the worked program by one figure stated first: the share of single-bit
   changes to the starting genome that change an output by less than a stated amount.
2. **A product is held as an amount, and a site answers to its concentration**, the amount
   over the unit's built matter. Growth then dilutes it with no constant of ours; a
   gene's own rate of decay makes a product fast; at division the amounts go with the
   matter by the share.
3. **A product is not matter** (choice 5: expression costs usable energy in proportion to
   the product made, and the energy becomes heat). The open point of note 86 stands: a
   charge in energy alone may make expression nearly free, where a real useless protein
   costs growth one to two times its share. The charge is a trial constant, and the
   law's test includes a gene that does nothing, expressed in full: its cost to growth is
   measured and set beside that figure.
4. **The drives stay shares of one capacity**, as law L5 has them. So what the products
   do is divide the machinery B among the acts, which is how real cells are described
   (the rate of growth follows the share of working machinery). Nothing in L5 changes.
5. **A gene's response is a ramp:** the sum over its sites of weight times the summed
   strength times level of everything that matches, held between 0 and 1,024.
6. **Readings are scaled to 0 to 1,024.** A pool as its concentration over built matter;
   usable energy as a share of the store's limit; the shares of A, B and C as law L9
   already has them; and size as a whole-number logarithm (the place of the top bit
   times 64, plus the next six bits), so that a gene can answer to a size at any scale.
   The last is our hand.
7. **The network is worked once in 32 steps**, every unit at the same steps, and the
   drives hold between. Expression changes over a cell cycle in real cells (note 86), a
   time between divisions here is about 1,500 steps, and it is the largest lever on cost.
8. **The genome is matter:** element C in proportion to its length, taken from the pool
   at copying. Where that C sits (inside built C, or apart from it), and what happens to
   a genome when a unit is digested below the least matter that can hold one, are for
   the worked program. A limit of genes in a genome is stated; a run stops if it is
   passed and nothing is dropped.
9. **For the engine and the card:** which product binds which site depends only on the
   genome, so the strengths are worked once when a genome is made and held once for all
   the units that carry it. A unit holds a number that names its genome.
10. **Each daughter gets its own fresh copy, with its own chance of error** (L13). The
    engine's "front daughter keeps the parent's number" is bookkeeping. With the upper
    daughter dividing again in 0.73 of cases and the lower in 0.27, a rule that changed
    only the back daughter's copy would put most changes where lines end. The reason to
    give both a copy is how real genomes are copied (each daughter holds one old strand
    and one new); the lead reads that at its source before L13 is final.
11. **The rate of mutation is set by the share of daughters left unharmed** (choice 6:
    between one in ten and one in three new units carry a change; Knibbe 2007: what
    evolution held was that share, at one over the offspring of the best).
12. **The first check of step 2:** with mutation off, the starting genome's unit must
    give world C the figures the hand-made unit gives (2,364 to 2,372 living, a mean
    life of about 15,700 steps, a median time between divisions of about 1,490).

**Open, and in this order.** E029 (the direction units point) and what plan check 11
makes of it. The starting genome written in readings and acts (choice 8), with each
version counted. The numbers of cost. L14, since "transport inward when the pool is low"
is in the starting unit's description and today's unit takes up by an open surface.

**On leaning 1, thought through the same night.** The figure named there will not tell 2
from 3. A gene whose product matches its act exactly loses three quarters of its drive at
one changed bit with a shift of 2 and seven eighths with 3: a large step either way, and
changes to weights and rates are the same under both. What differs is the ladder and the
reach. With 2 a connection exists out to five differing bits (strength 1 of 1,024) and
rises four times a bit, so a new connection can be found weak and improved in five steps;
two random patterns of 16 bits have some strength in 10.5% of pairs and a strength of 16
or more in 1.06%. With 3 nothing exists past three bits and each step is eight times;
1.06% of pairs have some strength and 0.2% have 16 or more. Both sit inside the measured 1
to 3 kT a mismatch, and at 16 bits both keep the whole background under one best site
for more sites than a genome of ours will have (1,844 and 9,954). Choice 5's own first
test of failure is a format in which most single changes do nothing or kill, which argues
for the longer ladder. So the lean is now **2**, as our hand, with these numbers given as
its reason. The worked program still reports the scan.

## Added 5 Dec 2026, morning: what the first worked program for law L12 settled, and how

`docs/spec/worked/L12.py` (pen-a2 2d4524b). A draft: the law's page is not written yet.
Each item is the lead's choice, to be stated on the law's page with its reason.

**Read first, in full, in the browser:** Stoebel, Dean and Dykhuizen 2008 (Genetics
178:1653; PMC2278061). A strain of E. coli that expresses the lactose operon in full with
no lactose present loses 10.28% a generation to the regulated strain on glucose, 9.69% on
succinate. The cost follows the amount made, gene by gene. Tagging the protein so that it
is broken down and its amino acids returned (38.9% less protein held) relieves none of
it; removing the ribosome-binding site (1.38% of the protein) relieves all of it. So the
cost is in the making, not in what is kept. The authors cite Dykhuizen 1978 for the cost
not being explained by energy alone (not read).

**Settled in the program, with the versions that failed.**

1. **Readings are choice 4's closed list and no more** (13 so far: the built matter of
   each element, the volume, the seven pools, the energy, the warmth). There is no
   reading that is always on. So **a gene gains a basal level** (its expression with no
   regulator; below zero, a threshold), which choice 5 did not have. A real promoter has
   a strength of its own.
2. **Amounts are read as logarithms** (64 to a doubling), pools as the logarithm of their
   ratio to the built matter. Our hand; it lets one gene answer at any scale.
3. **The cost of expression is law L5's cost of building, 2 units of usable energy for a
   unit of product made, none of it stored.** A product held at full scale by a unit
   that doubles then costs 2 T for 18 T of building, about a tenth: Stoebel's figure for
   one operon expressed in full, taking "full scale" to be the most one gene makes. The
   paper points to the machinery of making as what is tied up, not energy; choice 5 says
   energy. The lead kept energy for this version and names capacity as the alternative.
4. **Version 0a** (always-on genes with a fixed decay, energy at a quarter unit; division
   on from a drive of 512): expression cost 57% of the energy of building in a dim unit,
   and the unit divided at once. **Version 0b** (lasting products, genes switched by the
   energy reading; division from 64): 55%. **Version 0c** (self-regulating genes;
   division from 64): the upkeep cost fell to nothing in a unit that does not grow, but
   the division signal took all the dim unit had and it never divided.
5. **Version 1.** Each of the six working genes holds its own product at a level by
   negative self-regulation (a basal level and one site matching its own product with the
   full negative weight) and its product lasts, so it makes only what growth dilutes. The
   dividing gene's product is remade every tick, and **the drive to divide is on from 8
   of 1,024**. In law L10's growing case the unit by its genome divides at step 1,024 at
   313 (by hand: 1,052 at 315), holds 336 at step 2,000 (by hand 342), and spends on
   expression 14% of the energy of building.
6. **What single changes do to a self-regulating gene** (level, expression, drive; as
   written 128, 124, 128): a bit of the product 436, 428, 109; a bit of the site 436,
   428, 436; the site lost 1,038, 1,024, 1,024; the basal level by 16 changes the drive by
   1; making halved 121. A bit of the dividing gene's site: the unit never divides (16
   cases). A bit of its product: it divides 2% larger. So nothing in the working genes is
   killed by one change and nearly everything is changed by it; the sterile class is 16.
7. **A useless gene** in the same dim unit: always on with a lasting product, the unit
   gains 15 where it gained 36 and divides at step 1,792; held at full scale by a product
   remade every tick, the unit does not grow at all.

**Still open before the law's page.** Whether making is tied to time (as here) or to
growth; the lead leans to time, since a unit that does not grow must still be able to
change what it does. The capacity form of the cost. The hand-made unit uses three
quarters of its capacity (six drives of 128), so a first easy gain exists in raising
them: to be said in the experiment's predictions. The numbers of law L13 (the kinds of
change and their chances; the genome as element C).

## Added 5 Dec 2026, later in the morning: why version 1 of law L12 was left for version 2

Version 1 answered the two open points one way (the cost in usable energy; making tied to
time). Worked through, three things in it did not stand.

1. **A product was not matter.** It took energy to make and was held beside the unit's
   built matter, in no account. Every other thing a unit holds is in the accounts of
   matter, charge and energy. Law L9 already says what the machinery of a unit is: its
   built B, which gives its capacity (law L5).
2. **The drives were not bound to the capacity.** Law L5 treats the drives as shares of
   one capacity, and takes them as they come up to a sum of 1,024. In version 1 a change
   of one bit raised a working product from 128 to 436 and the loss of a site to 1,038:
   one gene could ask for the whole capacity and the next gene as well.
3. **Stoebel, Dean and Dykhuizen 2008 put the cost in the making**, that is in the use of
   the cell's machinery of making, and not in the energy of the product or in what the
   product does. Version 1 charged energy only.

**Version 2: a product is a share of the unit's machinery.** A unit holds, for each gene,
the part of its built B that is that gene's product. What the unit builds, and what is
taken apart, is divided among the genes by their expression. A drive is the share of the
machinery that matches the act. So:

- the products are matter and are in the accounts already; nothing new is conserved;
- the drives add up to the capacity by construction, which is law L5's own reading;
- a gene that drives nothing costs the others its share (a tenth gene at a strength of
  128 takes each working drive from 128 to 114, that is 11%, of the order of Stoebel's
  10%);
- making follows growth, and also time through a rate of decay of each product, which is
  paid in usable energy (law L5's cost of building, 2 a unit, for what is made again).
  A unit that does not grow can change what it does only as fast as it takes its
  machinery apart. That is the real constraint (a cell that does not grow makes new
  protein from the parts of old protein), and it answers the second open point: both.

**What version 2 does not carry, known.** Stoebel found that a protein tagged to be broken
down at once costs the same as one that lasts. Here a product taken apart every tick holds
a small share and costs little: the time of the machinery of making is not a quantity in
law L5, only its amount is. Stated as a limit on the law's page.

**The two numbers, chosen** (`L12.py scan`; the prints are in the lead's temp folder as
`l12-scan.txt` and `l12-scan2.txt`). The lines were written before the scans were read:
the unit by its genome ends law L10's dim case within 1% of the hand-made unit's 342; it
divides within 2% of 315 dim and bright; and of the decays that do both, the greatest, so
that a unit that does not grow can still change what it does within a life.

| Decay (of 1,024 a tick) | Dim: ends at | Upkeep, of the energy of building | Divides at (dim, bright) |
|---|---|---|---|
| 32, division on from 4 | 325 | 0.90 | 316, 315 |
| 8, on from 1 | 337 | 0.15 | 313, 311 |
| 4, on from 1 | 339 | 0.073 | 313, 306 |
| 2, on from 1 | 340 | 0.037 | 313, 304 |
| 1, on from 1 | 339 | 0.020 | 310, 302 |
| 8, on from 8, strong dividing gene | 338 | 0.17 | 318, 315 |
| **4, on from 8, strong dividing gene** | **340** | **0.10** | **318, 311** |

- **Decay 4.** 8 ends more than 1% short; 2 and 1 pass but are slower to change.
- **Division on from 8, not from 1.** A signal that follows the volume at once is made
  from what is free in a tick, so with a gene of ordinary strength it is small, and the
  first scan put the threshold at the smallest drive there is. Then the lead counted the
  leaks: over seeds 1 to 4,000 the six working products of the starting genome leak a
  drive of 1 into "divide" in 49 worlds (patterns 4 and 5 bits apart), and in those the
  unit placed would divide at every tick. So the threshold went back to 8 and the
  dividing gene got a strength of making of 16,384 (the range of that number is now 0 to
  65,535): a small expression then takes a share of what is free. The size at division
  also depends less on how fast the unit grows (318 and 311, against 313 and 306).
- **The signal costs as much as all the upkeep of the lasting products** in the dim case
  (0.10 against 0.073): the dim unit spends hundreds of steps just under its size with
  the signal half on. Known, and left: a steeper dividing gene would shorten it.

## Added 5 Dec 2026, 08:15: the two things law L13's draft leaves out, for plan check 12

**Buying a more exact copy (choice 6, part two, C).** Thought through, not decided.

- In law L12 every act is a share of the machinery, so "fidelity" would be a twelfth act
  whose drive halves the chance of an error for every so many parts of the machinery,
  down to 1 in 256 of the lowest fidelity (which is the span from *E. coli* without
  mismatch repair to the wild type, by Lee and others 2012).
- The trouble found: a share of the machinery costs nothing where light limits a unit
  (the worked dim case: a gene that drives nothing is free over 2,000 steps). So in dim
  water fidelity would be free, and note 68's failure (a free fidelity falls far below
  the useful rate of change) would be built in. Choice 6 says "bought with usable
  energy"; an energy price at the moment of division cannot be paid by a unit that
  spends its energy as it comes, so it would stop dim units dividing.
- A form that may stand: the price is paid in energy at division, and a unit that cannot
  pay copies at the fidelity it can pay for. A starving unit then copies less exactly,
  which real bacteria are said to do (not read). To be worked before it is a law.
- Until then every unit copies at one rate, which is choice 6's alternative A in effect.
  At that rate the breeding population (about 100 founders over 63,000 steps) makes some
  hundreds of changed daughters in a run, so nothing waits on this for the first runs.

**The genome as matter (choices 4 and 5).** Thought through, not decided.

- If a gene is so much built C, and built C is shared at division like everything else,
  the copy is already paid for by ordinary building, and a longer genome costs nothing
  unless that C does no other work.
- A price in energy for each gene copied has the same trouble as fidelity above.
- A form that may stand: the genome's C is built C that does not capture light (law L9's
  second waveband is taken by built C less the genome's part). One subtraction; a cost
  in proportion to length (some 2% to 5% of the C's capture at ten genes, by "copying
  the genome is under 2% of building a cell"). It touches the light law on the card.
- Until then a gene that is not expressed is free and only the limit of 64 genes bounds a
  genome; second copies and losses are equally likely, so length drifts. Every run reads
  the lengths.
