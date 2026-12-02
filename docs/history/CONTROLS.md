# Controls for the whole world

Asked by the owner on 24 Nov 2026: more things to control, for the whole world and not only the
shape of the land, because what happens follows directly from them.

## Rules for a control

1. **A control is always a cause, never a result.** There is a control for how strong the sun is.
   There is none for "more forest" or "smarter animals". If you want more forest you must find the
   causes that give it, which is the game.
2. **Every control is a real quantity with a unit and a range**, kept in the engine's one table of
   settings (ENGINE.md, decision 6). The panel shows the important ones; an "everything" view shows
   the whole table.
3. **Three moments of control.** *Birth* controls are fixed when a world is made (its size, its
   land). *Live* controls can be turned while it runs (the sun, the air). *Brushes* change one
   place. Each control below is marked B or L.
4. **Any change can be forked.** Turn one control in a copy of the world and watch the two drift
   apart side by side.
5. **Presets and dice.** Named starting points (below), a "surprise me" that rolls every control
   within believable ranges, and locks to keep some fixed while rolling the rest.

## The controls

Marked **now** if the present simulation can already obey it, **engine** if it needs the new
engine, **later** if it needs a part of the game not built yet.

### Sky
| Control | | What it is | What should follow |
|---|---|---|---|
| Sun strength | L, now | energy arriving | heat, evaporation, growth, ice |
| Sun harshness | L, now | share of light that damages living matter | copying errors, life hiding by day or under water |
| Year length | L, engine | days per year | long winters, migrations, plants that live fast |
| Day length | L, engine | hours per day | swing between day and night heat, wind |
| Tilt | L, now | how strong the seasons are | seasonal ice, sleep through seasons |
| Moon pull | L, engine | height of tides | width of the tidal shore, the ladder out of the sea |
| Sun's slow change | L, later | brightening or dimming over ages | deep-time climate drift |

### The body of the world
| Control | | What it is | What should follow |
|---|---|---|---|
| World size | B, engine | width and height in kilometres | room for separate histories |
| Pull of the ground | B/L, engine | gravity | body shapes, flight, tree height, how steeply rivers cut |
| Spin | L, engine | strength of the turning of winds | bands of wet and dry, storm tracks |
| Inner heat | L, later | how active the ground is | volcanoes, new land, hot springs, quakes |
| Land shape | B, now | the ten controls of the land generator (settings group "land (birth)") | everything downstream |
| Sea level | L, now | metres above or below the coasts the land generator drew | land bridges, drowned coasts |

### Air and water
| Control | | What it is | What should follow |
|---|---|---|---|
| Air thickness | L, engine | pressure | flight made easy or impossible, heat held, boiling point |
| Heat-trapping gas | L, engine | how much warmth the air keeps | hothouse or snowball |
| Oxygen | L now; a stock later | share of the air that feeds fire and fast animals | fire, body size, pace of life |
| Wetness of incoming air | L, engine | how damp the air beyond the map edge is | deserts or rain everywhere |
| Salt in the sea | L, engine | salinity | freezing point of the sea, who can drink, salt flats |
| Freezing and boiling points | B, engine | of the world's main liquid | a world of a different liquid |

### Ground and matter
| Control | | What it is | What should follow |
|---|---|---|---|
| Rock to soil rate | L, engine | how fast rock feeds the soil | rich or starved land |
| Wearing-down rate | L, engine | how fast water and ice move ground | canyons, deltas, flat old worlds |
| Richness of the rock | B, engine | share of each substance in the crust | metal-poor or metal-rich histories |
| Speed of reactions | L, engine | how fast rot, rust and burning go | peat piling up, slow or sudden fires |
| Chemistry of life | B, engine | which table of reactions living things use | a different kind of life |

### Life
| Control | | What it is | What should follow |
|---|---|---|---|
| Copying error rate | L, now | base chance of error per offspring | pace of change against stability |
| Size of an error | L, engine | how far one error moves a gene | smooth drift or leaps |
| Chance of a doubled part | L, engine | how often a part or gene is copied whole | how often something truly new appears |
| Cost of living | L, engine | food needed per weight | how many animals a land can hold |
| Pace of life | L, engine | how fast bodies grow, breed and age | generations per century |
| Starting life | B, now | bare, seeded with a few kinds, or seeded rich | a slow dawn or a running start |
| Mixing | L, engine | how easily kinds that differ can still breed | few broad kinds or many narrow ones |

### Minds and peoples (later)
| Control | | What it is | What should follow |
|---|---|---|---|
| Cost of a brain | L, later | food a brain needs for its size | whether thinking ever pays |
| Length of childhood | L, later | how long the young learn before they must fend | how much can be passed on |
| Memory | L, later | how long things learned and grudges held last | feuds, traditions, forgetting |
| Copying of habits | L, later | how faithfully one learns from another | traditions that hold or drift |
| Trust of strangers | L, later | starting willingness to deal outside the group | trade or raiding |

### Chance and catastrophe
| Control | | What it is | What should follow |
|---|---|---|---|
| Rocks from the sky | L, engine | how often and how large | mass dyings and the bursts after them |
| Wild weather | L, engine | how far a year may stray from the usual | droughts, floods, hard winters |
| Luck | B, now | the world code | everything, repeatably |

### Time
| Control | | What it is |
|---|---|---|
| Clock | L, now and engine | paused, live, ages, deep time (ENGINE.md) |
| Stop when | L, engine | run until a first: first kind to leave the water, first fire kept, first story about you |

## Presets

Starting points, each only a set of control values:
- **Home:** all defaults.
- **Hothouse:** strong sun, much heat-trapping gas, high sea.
- **Snowball:** weak sun, low sea, strong tilt.
- **Heavy world:** twice the pull, thick air.
- **Small moonless sea:** mostly water, no tides, scattered islands.
- **Harsh star:** high harshness, thin air.
- **Slow year:** a year four times as long, strong tilt.
- **Young world:** bare, hot inside, no oxygen yet.
- **Other life:** the other chemistry table.

## What the lab does with these

Every control added here is automatically swept by the lab (seven values, alone and in pairs with
the others) and its outcomes tabled, so we learn what each one really does and catch any that do
nothing, do the opposite of what its row says, or flip the world suddenly at one value.

## Where the controls are on the page

The World tab has two places. **This world** holds the controls that act on the running world at once (sun, tilt, sea level, oxygen, air wetness and the rest), with a short line under any row that was moved saying what should follow. **Next world** holds the birth rows (map size, land shape) and the one button, "Make this world". Experiments (top bar) are cards that set live controls, pick a view and follow one number from start to now; Stop puts the controls back.
