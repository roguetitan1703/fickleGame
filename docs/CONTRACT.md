# The contract between a body and its brain (version 1, 28 Nov 2026; to be frozen after review)

What a brain is given, what it gives back, and what it may never have. `WORLD-AND-MEASURES.md`
section 6a: this is settled once and then does not change; worlds grow by their settings, not
by changing this page. The code is `pen/src/boundary.rs`; world A with every setting on
(`--world a --decay on --food rate --reach on --readings plain --tired cost --looks dealt`) is
the world this page describes. Where the code and this page differ, that is a fault to fix
before the freeze.

## 1. Given at each decision

**The body's readings**, six plain amounts, none clipped at the top:

| # | Reading | What it is |
|---|---|---|
| 0 | reserve | fat plus what is in the gut, over the founder's starting reserve (1.0 at the start; more is more) |
| 1 | water missing | litres short, over a tenth of body weight |
| 2 | damage | 0 unhurt; the body dies at 1 |
| 3 | tiredness | 0 rested to 1; a tired body is weaker and moves at greater cost |
| 4 | cold | heat the body cannot make up, over its resting rate |
| 5 | fullness | share of the gut that is full |

**Inner senses**, nine: light (day or night); the inner day length; the temperature where it
stands; wet or dry; fullness again; weight held over body weight; minutes rested without a
break; its own place east and south of where it was born.

**Things perceived**: every thing and animal within reach (nearest first, up to 24), then the
8 nearest beyond reach within sense range (12 m by day, 3 m at night), then the nearest water
in range. Each is a row of ten amounts: length over own trunk length; distance; offset east;
offset south; height against own bare reach; minutes since it last moved; a colour number; a
smell number; hardness if this animal has touched it (else unknown); wet or dry. Each also
carries a token by which this animal can know the same thing again; the token means nothing
to another animal or in another world.

**The acts the body offers now**, each as: which act (rest, approach, move on, go to a
remembered place, strike, push, grip, take in, release), which part of the body does it (with
that part's length, strength as a mover, whether it is lined to take food in, and the amounts
of what it holds), and which perceived thing it is aimed at.

## 2. Given back, and returned to the brain

The brain gives one of the offered acts. At its next decision it is told what that act did:
the change in each reading, what entered the gut (energy and water), damage done to it, and
whether the thing it acted on changed or broke.

## 3. What a brain never has

- No name, kind or label of anything; no number that means the same thing in two worlds.
  Colour and smell numbers are dealt afresh in every world.
- No reward. What counts as good or bad is the brain's own to form from the readings, starting
  from its inborn numbers.
- Nothing about a thing it does not perceive: not what is inside a thing, not where food or
  water is beyond its senses, not where other animals are beyond its senses.
- No calendar: only light, the inner day length and temperature.
- Nothing of the measures, the judge, the scripted animals' workings, or which world it is in.

## 4. What a brain must be

Repeatable: the same world and seed give the same life; all chance from the world's seeded
draws. Saved and loaded with the world. Only + − × ÷ sqrt min max abs; no outside libraries.
Able to have its learning switched off from a given day (for the frozen copy of measure 2).
Its inborn numbers are a plain list that inheritance inside the world can later vary.

## 5. Known limits of version 1, kept on purpose and to be revisited only as a measured change

- Perception beyond reach is "the eight nearest". Om's design (things that stand out, a tilt
  from the animal's state, fading of what never matters) is not built. It would change what a
  brain is given, so it is a new version of this page with its own before-and-after runs, not
  an edit.
- Colour and smell are bare numbers though they are kinds. A brain should treat them as
  unordered.
- A thing shows nothing of its contents until it is opened.
- The six readings are the lead's choice of what a body reports. They are the body's physics,
  and each now has a cost in the body; they are still a choice.
