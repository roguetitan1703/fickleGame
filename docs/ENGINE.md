# The engine under the rules

Said by the owner on 23 Nov 2026: the rules need an engine and mathematics that hold up at scale,
because on a poor base good behaviour can neither be seen emerging nor tuned. This file is the
plan for that base. It replaces rules written one by one with hand-picked constants.

## What is wrong with the base today

Found by measurement, not guessed:

- Constants have no units. Nothing says what a step, a cell or a depth of 0.02 stands for, so
  changing the map size or the step length silently changes the world.
- Some stocks have an income and no limit: the sea refills at once, snow only piled up, soil on
  land grows richer for centuries.
- Some effects are flat cuts written by hand (radiation takes 60% off growth) and do not come from
  the thing they claim to model.
- To learn where nutrients go, a worker had to add prints by hand. The engine itself should answer.
- Rows are visited in a fixed order with one shared stream of random numbers, so the work cannot be
  split across processor cores, and a larger map is slower in direct proportion.

## Six decisions

1. **Real units everywhere.** A cell has a width in metres, a step has a length in days, water is
   a depth in metres, heat is in degrees, living mass is kilograms per square metre. Every rule is
   written as a rate per day and per square metre. Test: the same world at twice the resolution, or
   at half the step, gives the same yearly totals within a few percent.

2. **Every rule is a flow between named stocks.** Stocks: water (sea, standing, ice, soil, air),
   heat, nutrients (rock, soil, living, dead), living mass, dead mass. A rule declares "from, to,
   how much"; the engine moves it. Nothing can be created or lost except through declared sources
   and sinks (the sun, the map edge), so the books balance by construction, and the engine records
   every flow per area and per year. The budget tables come for free, for any stock, at any time.

3. **A small set of formula shapes, and no others.** Uptake that saturates as supply grows; a
   tolerance curve for too little and too much; rates that rise with warmth and fall again;
   growth that slows as a limit nears; body costs that scale with size (energy use grows slower
   than weight, which is what makes large and small animals live differently). Every income
   meets a limit and every stock has a way out. No flat cuts and no hard caps.

4. **Boundaries are things, not rules.** The sea is a body of water with a finite amount of heat
   and water in it. The air above the map edge has a stated wetness. The sun is the only income of
   energy. Then "what if the sun were hotter" has an answer that follows, not one I chose.

5. **Built to grow.**
   - Random numbers come from the place and the day (cell, day, purpose), not from one shared
     stream, so the order of work no longer matters and the map can be worked in pieces on many
     cores, with the same result in the browser and on a PC.
   - Fast things step often and slow things rarely: water and air daily, plants weekly, soil
     yearly, each rule written as a rate so its step can change.
   - Animals live in a grid of buckets so each one only looks at its neighbourhood.
   - Target: a map sixteen times today's area at today's speed.

6. **One table of settings, tuned by machine.** Every number in the rules sits in one table with a
   name, a unit, a believable range and a sentence on what it does. A harness runs many worlds
   across those ranges and reports which setting moves which outcome, and searches for the
   settings that meet written targets (rain reaches inland, forests take decades, fires return
   every so many years, soil levels off). Tuning stops being guesswork.

## How it is checked

- Books balance for every stock, every year.
- Same result at double resolution and at half step, within tolerance.
- Same result on one core and many, and in the browser and natively.
- Each dial moves each outcome in the written direction, alone and in pairs.
- A world left alone for 500 years stops drifting: no stock climbs or falls without end.

## Order of work

1. Units, the stock-and-flow core, place-based random numbers; move water, heat and air onto it.
2. Move plants and fire onto it; settings table; budget report from the engine.
3. The tuning harness and the five checks above.
4. Only then animals, written on this base from their first line.

The pictures do not wait for this: the art and the view read the same quantities either way.
