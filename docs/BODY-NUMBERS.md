# The body's own numbers (the physics-only list, 29 Nov 2026)

`ML-TASK.md` section 4.4: every figure is given twice, once with the agent's own inborn list
and once with a list built from **these numbers and nothing else**. This page is handed to
every agent alike. It holds the animal's own lengths, strengths, costs, gut, stores and death
lines, under the exam's settings. It holds nothing about any thing in the world, the ground,
the weather or the calendar, and a physics-only list may use none of those.

Taken from the code by a worker and spot-checked by the lead against `pen/src/body.rs`,
`world.rs`, `mind.rs`, `meet.rs` and `boundary.rs`. Where this page and the code differ, the
code wins and the difference is reported. Values marked (worked out) are arithmetic from the
constants, not program output.

## The body at birth

| part | length m | width m | thickness m | edge | freedom | mover | weight kg |
|---|---|---|---|---|---|---|---|
| trunk | 0.35 | 0.12 | 0.10 | 0 | 0 | 0 | 4.2 |
| jaw (the only part that takes in) | 0.10 | 0.08 | 0.06 | 0.6 | 0.3 | 0.4 | 0.48 |
| forelimb, two | 0.25 | 0.03 | 0.03 | 0.1 | 0.9 | 0.5 | 0.225 each |
| hindlimb, two | 0.30 | 0.05 | 0.05 | 0 | 0.5 | 0.6 | 0.75 each |
| tail | 0.40 | 0.02 | 0.02 | 0 | 1.0 | 0.3 | 0.16 |

- Weight of a part: length x width x thickness x 1000. Whole body 6.79 kg (worked out).
- Full lean mass 0.9 x 6.79 = 6.111 kg. Hardness of flesh 2.0, of the jaw's tooth 6.0.

## Reach and senses

- A part reaches length + 0.3 m + the length of what it holds. Bare: jaw 0.40, forelimb
  0.55, hindlimb 0.60, tail 0.70 m.
- The jaw takes in nothing wider than itself (0.08 m).
- Things and water are perceived within 12 cells by day and 3 by night.
- It can act on what lies within 1 cell (up to 24 things, nearest first); 8 more beyond are
  listed.
- Walking covers up to 3 cells a minute.

## Strength

- Push force: mover x width x thickness x 300,000 N. Grip: push x freedom. Strike energy:
  push x (length + held length) x freedom.
- Worked out: jaw push 576 N, grip 173 N, strike 17.3 J; forelimb 135 N, 121.5 N, 30.4 J;
  hindlimb 450 N, 225 N, 67.5 J; tail 36 N, 36 N, 14.4 J.
- To lift a thing: grip at least its weight x 9.8 N; a part holds one thing. To push a thing
  or an animal: force at least its weight x 9.8 x 0.6 N.
- Strength follows lean mass (mover x lean / full lean) and tiredness (x (1 - 0.3 x tired)).
- A strike hurts the striker by (depth driven back into the part / the part's thickness) x 0.05.

## What a minute costs

- Basal rate: 293 x mass^0.75 kJ a day = about 0.856 kJ a minute.
- Rest 1 x basal (0.86 kJ/min). Strike, push, grip, take in, let go: 2 x basal (1.71). Moving:
  3 x basal (2.57), scaled by (body + carried weight) / body, and by 1 + 0.3 x tired.
- Water: 0.18 ml per kJ spent (rest about 0.15 ml a minute, moving about 0.46).
- Tiredness: up 1/960 per minute not resting, down 1/360 per minute resting, between 0 and 1.
- Acts last: approach, move on, go to, rest 10 minutes; retreat 5; all others 1.

## Gut

- Room: 0.026 x mass = 0.1765 kg of dry matter. A take-in that does not fit is refused.
- Each minute a share of the gut leaves it; how long a food takes belongs to the food.
- A drink is at most 0.2 l and takes no gut room.

## Stores

- Fat at birth: 22,519 kJ. Fat holds 33,500 kJ a kg; 0.73 of a surplus is laid down.
- Fat cap: about 163,800 kJ. Fat line: about 6,140 kJ; below it lean is burned faster.
- Lean burns at 4,000 kJ a kg and rebuilds at 13,000 kJ a kg, at most 1% of full lean a day.
- Body temperature 38 degrees. Heat lost per degree: 13.23 x sqrt(mass) = about 34.5 kJ a
  day. Heat-making stops at 5 x basal.

## Death lines and healing

- Hunger: lean under 0.6 of full lean (3.67 kg).
- Thirst: water owed reaches 0.15 x mass (1.02 l). The water reading is owed / (0.10 x mass).
- Damage: reaches 1.0. It heals 0.1 a day.
- Cold: when the heat needed passes 5 x basal, damage of 0.5 a day per basal rate short.
