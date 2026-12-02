# The dossier: thirteen documents for an outside reader (30 Nov 2026)

These documents answer a brief the owner passed to the lead on 30 Nov 2026. The reader has never
seen this project. Each document answers the questions listed at its top and nothing else.

## How these were written, and what to hold against them

Documents 1 and 13 were written by the lead (the AI session that directs the work for the
owner). Documents 2 to 12 were each drafted by a separate AI reader working from the records
alone, under the rules below, on 30 Nov 2026. The lead checked the main figures of document 3
against the raw output files and read each reader's summary; it has not checked every figure
in documents 2 to 12 line by line. A figure marked "worked out here" is the reader's own sum.

**Status on 30 Nov, which overrides any "still running" in the documents.** Nothing is
running. The lead's earlier session ended at about 01:54 on 30 Nov and the three runs it had
going stopped with it: Builder A's run 2.1 ("on" half, 8 of 12 worlds written), Builder B's
selection of its third design (stopped in generation 2 of 12), and experiment E41 (both output
files empty). The two folders on the second machine are empty. On the owner's word of 30 Nov
nothing has been restarted.

**Where the documents disagree with the project's own pages**, the documents quote both. The
ones a reader should know first:

- `research/28` says no untold animal has been shown alive at day 160. One was, in one of
  Builder B's runs (documents 5 and 7).
- The exam sheet states two "known keys" of the world that the code contradicts (document 2).
- The selection results the present plan rests on were each run once (documents 6 and 8).
- For Builder A's brain, the "frozen from birth" check switches off more than learning
  (document 8; read from the code, not run).

**Corrected after an outside review** (`research/31-outside-review-of-the-dossier.md`; the
lead's answer is in `LOG.md`, "The outside review of the dossier"): the water reading of
0.0000 in documents 4 and 13 is a throwaway copy of the brain, not a fault; document 13's
sentence that moving less works against laying up fat is withdrawn; of the exam sheet's two
"wrong" keys in document 2, only the overlapping heights is wrong ("only stones have an edge
of 0.3" is true, though the flat stone has none).

Document 12 quotes the lead's messages to the builders word for word and so contains the name
of the second machine and folder paths on both machines. Remove them before the dossier leaves
the owner's hands if that matters.

## Rules for whoever writes one

1. Raw numbers and real logs come before any interpretation, and the two are kept apart. Every
   document has a part headed **The record** (figures, tables, quoted log lines, quoted code, each
   with where it comes from) and, after it, a part headed **Reading** (what the writer makes of it).
   Nothing in **The record** is the writer's opinion.
2. Write "unknown" or "never measured" instead of guessing. If the record is silent, say it is
   silent and say where you looked. A figure you worked out yourself is marked "worked out here"
   with the sum shown.
3. Do not tidy. Results that are awkward for the plan, wrong predictions, reversals, and things
   the record contradicts itself on all go in, with both versions quoted.
4. Define every project term the first time it appears in each document (pen, told finder, list,
   held-back worlds, the exam, the sheet, and so on). The reader knows none of them.
5. Give the source of every figure: file and section heading, or branch and commit, or the file
   under `pen/out`. Say when a figure was reported by a builder and not rerun by the lead.
6. Plain language, full sentences, no project shorthand left unexplained. Tables for numbers.
7. End each document with a list headed **Not known**: every question in the brief the record
   could not answer, and the run or reading that would answer it.

## What a writer may and may not do

- Read anything. Change no code, no existing document, no branch. Write only your own file(s)
  in `docs/dossier/` in this worktree. Do not commit, push, or write to Work OS.
- Start no runs, no builds and no agents, unless your own instructions name an exception.
- No web search is needed. If you make one, nothing about the owner or the project goes into it.
- Do not put Windows paths inside Python or JS string literals; use forward slashes.

## Where the record is

All paths are under `D:/Work/games/fickleGame/.claude/worktrees/`.

| what | where |
|---|---|
| The main line of work (branch `pen-a2`): all documents, the pen's code, the built program | `agent-acf5103d36a9a52e5/` |
| The running log of every experiment, prediction first, result after (2,197 lines) | `agent-acf5103d36a9a52e5/docs/LOG.md` |
| Start here: the goal, what failed, the owner's idea in the owner's words | `docs/HANDOVER.md`, `docs/STORY.md` |
| The task as given to the two brain builders, the exam and its rules | `docs/ML-TASK.md`, `docs/CONTRACT.md`, `docs/WORLD-AND-MEASURES.md` |
| The body | `docs/BODY.md`, `docs/BODY-NUMBERS.md`, `pen/src/body.rs` |
| The world of the pen | `pen/src/world.rs`, `season.rs`, `supply.rs`, `things.rs`, `materials.rs`, `kit.rs` |
| Earlier brains (the old "table" mind, C1 to C7, N1, N2, the told finder, the knower) | `docs/CANDIDATES.md`, `docs/BRAIN.md`, `docs/TESTS.md`, `pen/src/*.rs` |
| The programme and plans as they stood at different dates | `docs/PROGRAMME.md`, `docs/PLAN.md`, `docs/PROBLEM.md`, `docs/DESIGN.md` |
| Reading notes and the six outside reviews | `docs/research/00` to `25`, `28` |
| Builder A (branch `brain-a`): plan, log, reading record, its brain | `agent-a5781f3f600cdd615/docs/research/26-agent-a-plan.md`, `27-agent-a-log.md`, `29-agent-a-reading.md`, `pen/src/brains/brain_a.rs`, `pen/out/a/` |
| Builder B (branch `brain-b`): the same | `agent-a2660f8038b78f530/docs/research/26-agent-b-plan.md`, `27-agent-b-log.md`, `29-agent-b-reading.md`, `docs/research/agentb/`, `pen/src/brains/agentb.rs`, `agentb_ep.rs`, `pen/out/` |
| E41, the last experiment, cut off with no numbers (branch `pen-a2-open`) | `agent-a34f66f5a8145e7af/` |
| The older world-map simulation (before the pen) | `D:/Work/games/fickleGame/core/`, `docs/ENGINE.md`, `docs/LIFE.md`, `docs/KERNEL.md` |
| Git history (the commit messages are a dated record in plain words) | `git log` in any of the worktrees |
| The transcripts of the lead's sessions, including the briefs it gave to agents word for word | `C:/Users/VICTUS/.claude/projects/D--Work-games-fickleGame/*.jsonl` (large; search them, do not read them whole) |

The built program is `agent-acf5103d36a9a52e5/target/release/fickle-pen.exe` (branch `pen-a2`).
Its commands are listed in `pen/src/main.rs`.

## The documents

1. Purpose and bets
2. The world
3. The body
4. One decision in full
5. The brains
6. The inherited numbers
7. Lives and deaths
8. Selection
9. History
10. Constraints
11. The plan ahead
12. How the work is run
13. Doubts
