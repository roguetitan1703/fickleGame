# Choice 5. The genome, and the network in each unit

**Status: part of the one proposal (draft 2, 2 Dec 2026).**

## What it decides

**The genome is an ordered list of genes, and the network is the regulation of those genes by one
another**: a gene regulatory network, the same in every unit of an organism, in which each gene
finds what regulates it by affinity and not by position in the list.

## The alternatives

| | What it is | Bias, where known |
|---|---|---|
| **A. A table of numbers** | A fixed number of values, one per trait or connection | Evolution can only tune. Nothing can be added (48) |
| **B. A neural network of fixed shape** | Fixed inputs, layers and outputs; the genome is the weights | Capacity fixed by us; a duplicated part cannot arise |
| **C. A program** | Instructions executed in order | Gave parasites and no bodies in the systems read (48, 66) |
| **D. A gene regulatory network of variable length** | Each gene is expressed according to the products of other genes and the unit's state, and makes a product that regulates in turn | The form of real development (55). Used, in a kindred form, in two simulations of cells that grew bodies (54) |

## The choice: D

**A gene has two parts.**

- **A regulatory region:** a short list of sites. Each site has a pattern and a weight, positive
  (activating) or negative (repressing). A site responds to every gene product, and to every
  reading of the unit's state, whose pattern is close to its own; the closer, the more strongly.
- **A product:** with its own pattern, a rate at which it is made when the gene is expressed, and
  a rate of decay.

**The network** is all the genes of every genome a unit holds, regulating one another through
their products.

- Each reading of the unit's state (choice 4) has a fixed pattern, as if it were a product.
- Each thing the unit can change (choice 4) has a fixed pattern. A product whose pattern is close
  to it drives that change.
- **A product is held as a concentration.** A unit with two genomes makes product from both, so a
  gene present in both is expressed at twice the dose. That is the gene dosage of real diploid
  cells, with the same consequences.
- **Expression costs usable energy**, in proportion to the product made.

**Why affinity and not position.** If a gene named others by their place in the list, inserting or
deleting one gene would rewire the rest. With affinity, a duplicated gene is at first an exact
spare, and small changes to its patterns give it new regulators and new targets. That is how new
parts arise from old in real genomes (K13).

**What can change at mutation.** A weight, a pattern or a rate; a site gained or lost; a gene
duplicated or deleted; a stretch of genes moved.

**Length is not fixed and not free.** A genome is matter (choice 4). A longer one costs more
element C to carry and to copy.

**Fast and slow.** A product that decays quickly follows the present; one that decays slowly holds
the past; two genes that activate each other hold a state until something resets it. So a unit can
differ from its neighbour in how fast it changes, in whether it keeps information, or in not
changing at all. That is the difference between units that Om described on 2 Dec, and it is
state, not a different network (K23).

**Nothing more is built for plasticity.** Whether learning arises from this is an observation of
chapter 10, not something we provide (Q14).

**No transcendental functions.** A gene's response to its regulators is piecewise linear and exact
in integer arithmetic (choice 9).

## What this biases

- **The patterns of the unit's readings and of the things it can change are placed by us.** Which
  are close together makes some connections a small mutation away and others far. They are placed
  at random from each world's seed, differently in each world, and the starting genome is written
  in terms of readings and actions and translated into each world's patterns. So no connection is
  made easier in every world.
- **One network both builds the body and runs it.** In the one study that compared ways of driving
  movement after growth, continuous control by the network was harder for evolution to find than
  oscillators set once at the end of growth (54). Both used a single network, so this does not
  show that separating the two is easier.
- **A gene network computes slowly changing quantities well.** Whether it can evolve fast, precise
  control of movement is not known.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| Real development is controlled by genes regulating one another; small recurring circuits give delay, pulse, memory and oscillation | Established | A reader (55), mainly from primary sources |
| New parts arise by duplication and change of existing genes | Established, mostly from secondary sources | Readers (51, 55) |
| Bodies of up to 12 cells arose in one run of a simulation whose cells were regulated by an evolved recurrent neural network with listed parts | Reported once | A reader (54) |
| A gene network of the kind proposed, with products matched by pattern, has been evolved to grow bodies of cells for survival | Reported in one three-dimensional cell model; what arose was not read in detail | A reader (54) |
| Continuous control by the network was harder to search than oscillators set once | Demonstrated in one study | A reader (54) |
| A pattern-matched gene network evolves usefully under duplication and deletion | Argued. No measurement found | |

Draft 1 graded two of these too strongly. It said bodies arose "under" a gene regulatory network,
when that system used a neural network; and it said building and running with one network was
shown harder than separating them, which the study did not test (review 74, finding 12).

## How we would learn it was wrong

- **Step 2:** most single mutations to the starting genome either do nothing or kill. Then the
  format gives selection nothing to work with.
- **Step 4:** the share of mutations that leave a developing body able to live is too small for
  bodies to change (Q5). This is the first real evidence on the format and it comes late. If it
  fails, steps 2 to 4 are rerun under a revised format.
- **Step 6:** nothing that depends on timing or memory arises, though the positive control shows
  it would pay.

## What it leaves open

- How many sites a gene may have; the size of the starting genome (choice 8).
- The measure of closeness between two patterns.

## Change log

- 2 Dec 2026: written.
- 2 Dec 2026, draft 2: the field's terms used throughout; products held as concentrations, with
  gene dosage; expression costs energy; patterns placed differently in each world; two claims of
  evidence corrected (review 74, findings 11, 12, 13).
- 5 Dec 2026 (law L12's draft, by the lead): **a gene gains a third part, a basal level**: its
  expression when nothing matches its sites, and below zero a threshold. Choice 4's list of what
  a unit reads is closed and holds nothing that is always present, so without it a gene with no
  regulator could not be expressed; a real promoter has a strength of its own. The two things
  this choice left open are settled in law L12's draft: at most 4 sites on a gene, and the
  closeness of two patterns of 16 bits is 1,024 shifted down two places for each bit in which
  they differ. The cost of expression is set there from Stoebel, Dean and Dykhuizen 2008 (read
  by the lead): 2 units of usable energy for a unit of product made.
- 5 Dec 2026, later (law L12, version 2, by the lead): **a product is held as a share of
  the unit's machinery** (its built B), which is this choice's "concentration" given a
  body: the products are matter in the accounts, and a drive is the share of the
  machinery that matches an act. **The cost of expression is first the share a product
  takes** from the genes that work, and usable energy only for what is taken apart and
  made again (2 a unit). The rate at which a product is made became a strength of
  making: a gene's part of what the unit builds or remakes in a tick is its expression
  times that strength, over the sum for all its genes.
