# The specification of the small world

**Step 0 of [the plan](../plan/README.md). No code.** This folder holds the choices that are ours
to make before anything is built: the physics, the unit, heredity, and what is placed at the start.
Each choice is one file, written by the lead and brought to Om for a yes or no.

What Fickle is stays in [`docs/vision/`](../vision/README.md). A choice refers to it by section,
by question (Q1 ...) and by concept (K1 ...), and does not restate it.

## The choices, in the order they are written

Each rests on the ones above it.

| # | Choice | Questions | Status |
|---|---|---|---|
| 1 | [The tests the engine must pass](01-tests.md) | Q30, Q1, Q2 | **Agreed 2 Dec** |
| 2 | [Space, and how matter is represented](02-space-and-matter.md) | Q15 | **Agreed 2 Dec** |
| 3 | [Which quantities propagate and which substances exist](03-quantities-and-substances.md) | Q10 | Written 2 Dec; waits for Om |
| 4 | The unit: its properties, its state, what it can do | Q1, Q14 | Not written |
| 5 | The genome and the network in each unit | Q11 | Not written |
| 6 | Mutation, and how genetic material passes between units | Q8, Q12 | Not written |
| 7 | The budget, what kills a unit, breakdown of the dead, how harsh the world is | Q20, Q13 | Not written |
| 8 | What is placed at the start | Q7 | Not written |
| 9 | Arithmetic and exact repeatability | Q3 | Not written |
| 10 | How versions of the engine relate from step to step | | Not written |
| 11 | The list of functions we expect to see | Q1, Q23 | Not written |

Left open on purpose, and not to be made impossible by any choice: how few units a body can have
(Q4). What delimits an organism (Q6) is decided before step 4 of the plan.

## How every choice is written

1. **What is asked of Om**, in one or two sentences.
2. **The alternatives.**
3. **What each is known to bias** (concept K2: whatever we choose shapes what can appear).
4. **The choice.**
5. **The evidence**, with its grade and who read the source: a reader, or the lead.
6. **How we would learn it was wrong.**
7. **What it leaves open.**

## Rules

- A choice is **agreed** only by Om's word. Until then it is a proposal.
- An agreed choice changes only as a **revision**, under section 3 of the plan: on evidence that
  does not depend on the outcome we hope for, with Om's decision, counted and reported.
- When all are agreed the specification gets a version number. Every verdict of every experiment
  names the version it was made under.
- Step 0 ends with one independent review of the whole, then Om's yes or no.

## Change log

- 2 Dec 2026: created. Choices 1 and 2 written.
- 2 Dec 2026: choices 1 and 2 agreed by Om. Choice 3 written.
