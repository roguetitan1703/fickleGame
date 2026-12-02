# Choice 5. The genome, and the network in each unit

**Status: written 2 Dec 2026 as part of the whole; waits for Om.**

## What is asked of Om

To agree that **the genome is an ordered list of genes, and the network is what those genes do to
each other**: a gene regulatory network, the same in every unit of an organism, addressed by
matching and not by position.

## The alternatives

| | What it is | Bias, where known |
|---|---|---|
| **A. A table of numbers** | A fixed number of values, one per trait or per connection | Evolution can only tune. Nothing can be added (48) |
| **B. A neural network of fixed shape** | Fixed inputs, layers and outputs; the genome is the weights | Capacity fixed by us. A duplicated part cannot arise |
| **C. A program** | Instructions executed in order | Gave parasites and no bodies in the systems read (48, 66) |
| **D. A gene regulatory network of variable length** | Each gene is switched by the products of other genes and by the unit's state, and makes a product that acts in turn | The format of real development (55). Bodies of several cells arose under it in one simulation (54). Reported harder to search when one network must both build the body and run it (54) |

## The choice: D

**A gene** has two parts.

- **What switches it:** a short list of terms. Each term has a tag and a weight. A term responds to
  every product, and every reading of the unit's state, whose tag is close to its own; the closer,
  the stronger.
- **What it makes:** a product with its own tag, a rate of production and a rate of decay.

**The network** is all the genes of all the genomes a unit holds, acting on one another through
their products. Each of the unit's state readings, and each thing the unit can change (choice 4),
has a fixed tag. A product whose tag is close to that of something the unit can change, drives it.

**Why matching by tag and not by position.** If a gene referred to others by their place in the
list, inserting or removing one gene would rewire all the rest. With tags, a duplicated gene is at
first an exact spare, and small changes to its tags give it new connections. That is how new parts
arise from old in real genomes (K13). It is the format of one family of artificial gene networks
already in use (54).

**What changes at mutation.** A weight, a tag, a rate; a term gained or lost; a gene duplicated or
deleted; a stretch of genes moved.

**Length is not fixed, and it is not free.** A genome is matter, made of element C in proportion
to its length (choice 4). A longer genome costs more to carry and to copy.

**Memory and acquired behaviour.** A product that decays slowly holds the past. Two genes that
switch each other on hold a state until something resets it. So what a unit has experienced is
kept as the activity of its products: state, not a changed network (K23). Nothing more is built
for plasticity. Whether learning arises from this is an observation of chapter 10, not something
we provide (Q14).

**No transcendental functions.** The response of a gene to its inputs is piecewise and exact in
whole-number arithmetic (choice 9).

## What this biases

- The tags of the unit's own readings and of the things it can change are placed by us. Which are
  near each other in tag space makes some connections easier to evolve than others.
- One network both builds the body and runs it. The one study that compared found this harder for
  evolution than separating the two (54).
- A gene network of this kind computes slowly changing quantities well. It is not known whether it
  can evolve fast, precise control of movement.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| Real development is controlled by genes regulating one another; small recurring circuits give delay, pulse, memory and oscillation | Established | A reader (55), mainly from primary sources |
| New parts arise by duplication and change of existing genes | Established, mostly from secondary sources | Readers (51, 55) |
| Bodies of several cells arose in a simulation in which one gene network set growth, digestion and division | Demonstrated, once | A reader (54), from the paper |
| A network that must both build and run the body is harder to search | Demonstrated, in one study | A reader (54) |
| A tag-matched gene network evolves usefully under duplication and deletion | Argued. The lead has not found a measurement | |

## How we would learn it was wrong

- **Step 2:** most single mutations to the starting genome either do nothing or kill. Then the
  format gives selection nothing to work with.
- **Step 4:** the share of mutations that leave a developing body able to live is too small for
  bodies to change (Q5). This is the first real evidence on the format, and it comes late. If it
  fails, steps 2 to 4 are rerun under a revised format.
- **Step 6:** nothing that depends on timing or memory ever arises, though the positive control
  shows it would pay.

## What it leaves open

- How many terms a gene may have, and the size of the starting genome (choice 8).
- Where in tag space the unit's readings and actions sit. This is fixed with choice 11 and reported.

## Change log

- 2 Dec 2026: written.
