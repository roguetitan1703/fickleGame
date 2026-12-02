# The specification of the small world

**Step 0 of [the plan](../plan/README.md). No code.** This folder holds the choices that are ours
to make before anything is built: the physics, the unit, heredity, and what is placed at the start.

**Start with [00-the-whole.md](00-the-whole.md).** It shows the design at once, checks the parts
against each other, and lists what is asked of Om. Each choice then has its own file.

What Fickle is stays in [`docs/vision/`](../vision/README.md). A choice refers to it by section,
by question (Q1 ...) and by concept (K1 ...), and does not restate it.

## The choices

| # | Choice | Questions | Status |
|---|---|---|---|
| 0 | [The whole: how the choices fit and where they strain](00-the-whole.md) | | Written 2 Dec |
| 1 | [The tests the engine must pass](01-tests.md) | Q30, Q1, Q2 | **Agreed 2 Dec** |
| 2 | [Space, and how matter is represented](02-space-and-matter.md) | Q15 | **Agreed 2 Dec** |
| 3 | [Which quantities propagate and which substances exist](03-quantities-and-substances.md) | Q10 | Written; waits for Om |
| 4 | [The unit: its matter, its state, what it can do](04-the-unit.md) | Q1, Q2, Q14 | Written; waits for Om |
| 5 | [The genome, and the network in each unit](05-genome-and-network.md) | Q11, Q14 | Written; waits for Om |
| 6 | [Mutation, and how genetic material passes between units](06-mutation-and-exchange.md) | Q8, Q12 | Written; waits for Om |
| 7 | [The budget, what kills a unit, breakdown of the dead, how harsh the world is](07-budget-death-harshness.md) | Q20, Q13 | Written; waits for Om |
| 8 | [What is placed at the start](08-what-is-placed.md) | Q7 | Written; waits for Om |
| 9 | [Arithmetic and exact repeatability](09-arithmetic-and-repeatability.md) | Q3 | Written; waits for Om |
| 10 | [How versions of the engine relate from step to step](10-engine-versions.md) | | Written; waits for Om |
| 11 | [The list of functions we expect to see](11-expected-functions.md) | Q1, Q23 | Written; waits for Om |

Left open on purpose, and not to be made impossible by any choice: how few units a body can have
(Q4). What delimits an organism (Q6) is decided before step 4 of the plan.

## How every choice is written

1. **What is asked of Om.**
2. **The alternatives.**
3. **What each is known to bias** (concept K2: whatever we choose shapes what can appear).
4. **The choice.**
5. **The evidence**, with its grade and who read the source: a reader, or the lead.
6. **How we would learn it was wrong.**
7. **What it leaves open.**

## Rules

- **The choices are judged together.** They were first written one at a time; Om pointed out on
  2 Dec that this hides what one choice does to the next. A change to one choice is checked against
  all the others in `00-the-whole.md` before it is brought to him.
- A choice is **agreed** only by Om's word. Until then it is a proposal.
- An agreed choice changes only as a **revision**, under section 3 of the plan: on evidence that
  does not depend on the outcome we hope for, with Om's decision, counted and reported.
- When all are agreed the specification gets a version number. Every verdict of every experiment
  names the version it was made under.
- Step 0 ends with one independent review of the whole, then Om's yes or no.

## What the specification does not contain

Numbers. Every amount, rate and size is set after step 1 has measured the cost, by the criteria in
choice 7, and published as part of the version.

## Change log

- 2 Dec 2026: created. Choices 1 and 2 written.
- 2 Dec 2026: choices 1 and 2 agreed by Om. Choice 3 written.
- 2 Dec 2026: on Om's word, choices 4 to 11 worked out together and written, with the whole in
  `00-the-whole.md`. Choice 3 corrected in two places as a result.
