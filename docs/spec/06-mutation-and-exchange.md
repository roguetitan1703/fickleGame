# Choice 6. Heredity: mutation, fusion and reductive division

**Status: part of the one proposal (draft 2, 2 Dec 2026).**

## What it decides

1. **Reproduction from one parent and from two are both possible from the first living world.**
   Which a lineage uses, and how often, is not set by us (D7).
2. **Copying a genome has a lowest fidelity set by us; a unit can copy more exactly only at a
   cost.**

## Part one: one parent and two

### What reading showed (note 70)

- Many lineages in nature do both, and change mode on a cue of stress or crowding.
- Reproduction from two parents has separable parts: two cells fuse; their genomes recombine; a
  reductive division returns to one genome per cell.
- In every simulation opened, exchange between two genomes was an operation written by the
  designers; only how often it was used evolved. Ours is the same in that respect.

### The alternatives

| | What it is | Bias |
|---|---|---|
| **A. One parent only** | Division with mutation | Excluded by D7. Recombination measurably changes what evolution fixes (63) |
| **B. Passing a stretch of genome through a contact** | As in bacteria: exchange without reproduction | No stage with two genomes in one unit, so nothing like dominance or gene dosage. An exchange of this kind persisted once available, in one cellular-automaton system (70) |
| **C. Fusion of two units, and division that is either mitotic or reductive** | Two units fuse and hold both genomes. A later division either copies both to each daughter, or recombines them and gives one to each | The cycle of nearly all organisms with nuclei. Brings a stage with two genomes |

### The choice: C

- **Fusion.** Two touching units that are both competent to fuse, and that each hold one genome,
  become one unit holding two. Competence is an action of the unit (choice 4) and costs energy.
- **Mitotic division.** Each daughter receives a copy of every genome the parent held.
- **Reductive division.** Possible only for a unit holding two genomes. The two are recombined and
  each daughter receives one.
- **Recombination.** Both genomes are cut after a gene, at places where the genes on either side
  are alike in their patterns, and the parts are exchanged. Where no like place is found the cut
  falls unevenly, and one daughter receives a gene twice and the other not at all. Unequal
  crossing-over duplicates genes this way in nature.

**So:** a lineage that never fuses reproduces from one parent. Two units of one lineage fusing is
self-fertilisation. Two of different lineages is outcrossing. The engine does not know the
difference (test 6).

**Why fusion is an act of both units and not a general law of matter.** Draft 1 made it one: any
two pieces with fully open surfaces would merge. The review showed what followed (finding 11): a
starved unit would be merged with against its interest, and its genes taken; and sister units in a
body, which need open surfaces to share matter, would fuse into one. So fusion needs both units to
act. It is the one law in the specification that in effect concerns living units only, and choice 1
says so.

**At most two genomes in a unit.** A unit already holding two cannot fuse. This is a limit we set,
and it excludes units with three or more sets of genes.

**Left out:** passing a stretch of genome without fusing (B). It can be added as a revision.

## Part two: mutation

| | Bias |
|---|---|
| **A. One rate, fixed by us** | Simple. The rate cannot adapt, and the right value is unknown (Q8) |
| **B. A rate the genome sets freely** | In one digital system such a rate fell far below the useful level, because fidelity was free and safe in the short term (68, K16) |
| **C. A lowest fidelity set by us; higher fidelity bought with energy** | Lower mutation is possible but never free |

**The choice: C.**

- Each gene copied has a chance of error, greatest at the lowest fidelity.
- A unit can spend usable energy at division to copy more exactly (choice 4).
- **How the lowest fidelity is set, written now:** so that at the starting genome's length, between
  one in ten and one in three new units carry at least one change. Fixed before the first run; not
  adjusted by what evolves.
- **Mutation can be turned off** (D9): every copy is exact. **Recombination can be turned off**:
  no unit can become competent to fuse.

**Left out:** damage to genomes from light or heat. It would give shade a protective value. It can
be added as a revision.

## The evidence

| Claim | Grade | Read by |
|---|---|---|
| One lineage often uses both modes and changes on a cue | Established; the cues themselves are from snippets | A reader (70) |
| How often reproduction from two parents is used evolves with conditions | Demonstrated in yeast, rotifers and a nematode | A reader (70), in the papers' own text |
| An evolvable mutation rate fell far below the useful level | Demonstrated in one digital system | A reader (68) |
| The mutation rate must stay below a threshold tied to genome length for heredity to hold | Established as theory (the error threshold) | A reader (66) |
| Reproduction from two parents arising where the exchange itself was not written | Not shown | A reader (70) |

## How we would learn it was wrong

- **Step 2:** no lineage ever fuses in any condition, though a hand-made variant that fuses when
  starved spreads in the positive control. Or every unit fuses at once and populations collapse.
- **Step 2:** units with two genomes are so altered by the doubled dose of every gene that they
  die. Then pooling all genes into one network is wrong.
- **Any step:** the measured fidelity of evolved lineages sits at the lowest in every world, or at
  the highest in every world. Then the cost of fidelity is set badly.

## What it leaves open

- The cost of fidelity, as a number.
- Whether anything like two sexes arises. That is chapter 22, an observation.

## Change log

- 2 Dec 2026: written.
- 2 Dec 2026, draft 2: fusion made an act of both units; at most two genomes; how recombination
  finds its place stated; mutation and recombination can each be turned off (review 74, findings
  9 and 11).
