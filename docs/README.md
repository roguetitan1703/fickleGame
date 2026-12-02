# What is in `docs/`

Six folders. Five are current. One is history.

| Folder | What it holds | Start at |
|---|---|---|
| [`vision/`](vision/README.md) | **What Fickle is.** Purpose, world, rules, what we hope to see, open questions (Q), what is understood (K), sources | [`vision/README.md`](vision/README.md) |
| [`plan/`](plan/README.md) | **The steps of building**, the question each answers, and how we work. `plan/checks/` holds each check of the work against the plan; the newest says where we are. `plan/builds/` holds the orders given to builders | [`plan/README.md`](plan/README.md), then the newest file in [`plan/checks/`](plan/checks/) |
| [`spec/`](spec/00-the-whole.md) | **The choices that are ours.** `00-the-whole.md` keeps the whole in view; `laws.md` holds each law of the world as arithmetic, with its status; `worked/` holds the lead's own programs that work each law by hand | [`spec/00-the-whole.md`](spec/00-the-whole.md), [`spec/laws.md`](spec/laws.md) |
| [`experiments/`](experiments/README.md) | **Every test**, written before it is run, with its predictions and its result. The table of verdicts is the measure of progress | [`experiments/README.md`](experiments/README.md) |
| [`research/`](research/) | **The reading** the vision and the laws rest on: notes 00 to 18 and 46 onward. How far each can be trusted: [`vision/9-sources.md`](vision/9-sources.md) | The note a law or choice cites |
| [`history/`](history/README.md) | Everything from the approach Om stopped on 2 Dec 2026. **Not a basis for any decision** | Nowhere, unless you want to know what was tried |

## How they fit

The vision says what is to be made and by what test it succeeds. The plan orders the work in
steps. Each choice that is ours is written in the specification, and each law becomes final when
it is written as arithmetic in `spec/laws.md` and has passed its experiment in the engine. A law
is derived from what is to be seen, then from how it arises in real organisms (a research note),
then from what the unit must be able to do.

Status (the current step, what is next, decisions) lives in Work OS State, not in these files.
