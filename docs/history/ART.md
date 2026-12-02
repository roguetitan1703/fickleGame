# Art direction

The owner rejected the first two looks (blended blobs, then smooth vector trees). The standard from
here is real pixel art: crisp, deliberate, limited palette, nothing blurred, nothing drawn with
soft circles. This file is the brief for whoever builds it.

## Principles

1. **Pixel perfect.** Art is authored on a pixel grid and shown only at whole-number scales with
   smoothing off. No blending between cells, no blur, no sub-pixel positions, no gradients.
2. **One authored pattern per kind of thing**, with 2 to 3 variants so repeats do not show. The
   pattern is a small matrix of palette indices written in code, so it can be reviewed and edited.
3. **Colour comes from the world.** Each pattern uses a 4-step ramp (dark, mid, light, highlight).
   Plants take their ramp from the plant kind's own colour, snapped to the master palette, so a
   kind that arises by copying error is recoloured automatically and still looks authored.
4. **One master palette** of about 48 colours, warm and slightly desaturated, with matched ramps
   for: cold greens, mild greens, warm greens, dry yellows, soil, sand, rock, clay, shallow to deep
   water, snow, ash, fire. Everything on screen, including the interface, uses only this palette.
5. **Light from the upper left.** Tall things have a 1-pixel darker edge on the lower right and a
   dithered shadow falling to the lower right.
6. **Nothing is decoration.** Every picture is driven by what the simulation holds for that cell.

## Three levels of detail, all pixel art

Zoom moves in steps so every level is crisp. A cell is drawn at one of these art sizes, then scaled
by a whole number.

| Level | Art per cell | What it shows |
|---|---|---|
| Map | 4 by 4 | A mini-tile per kind: tiny crown clusters for woods, flecks for grass, wave marks for water, banded blues for depth, white for snow. Mixed cover is dithered, never blended. |
| Country | 8 by 8 | The same language with more room: small trees, shrubs as 3 by 3 clumps, shore lines. |
| Ground | 16 by 16 | Full tiles and sprites. Trees are taller than a cell (16 by 24 or 24 by 32) and overlap the cell above, drawn back to front. |

Screen sizes of a cell: 4, 8, 16, 32, 48, 64 pixels. The two smallest use the Map and Country art
at 1x; 16 and up use Ground art at 1x, 2x, 3x, 4x.

## What needs a pattern

- **Ground:** soil, sand, rock, clay. Wetness darkens the ramp one step. Borders between materials
  use a dithered edge chosen from the four neighbours, not a straight line.
- **Water:** shallow, mid, deep, each with 4 animation frames; a foam or wet-sand edge where water
  meets land, chosen from the neighbours; ice and snow as an overlay with a dithered edge.
- **Plants, by the observer's shape:** moss, grass, herb (with flowers), shrub, broadleaf tree,
  conifer, cane, reed, waterweed (pads). Cover decides how many and how full. Bare-branched or
  snow-capped versions when frozen.
- **Fire and after:** 4 frames of flame, embers, scorched ground overlay, charred stumps.
- **Weather:** rain as short diagonal strokes, cloud shadow as a dither.

## Interface

- Same palette, 16 by 16 pixel icons authored the same way. Text stays in a readable system font;
  a pixel font is hard to read on a phone.
- **Phone first.** Everything must work at 380 pixels wide. The tool dock is a bottom drawer with a
  handle that collapses to a single row; categories are tabs and tools scroll sideways. The readout
  is a sheet that slides over the map and closes. The top bar holds only pause, speed and a view
  menu. Nothing may cover more than a third of the map when collapsed.
- **Desktop.** Left dock and right readout, both collapsible to an edge tab.
- **What to look at.** A short "Try this" list of experiments, each one sentence, and a feed of
  notable events (a fire started in the north-east, a new kind arose, a lake dried) that jumps to
  the place when tapped. The feed arrives once the observatory is merged.

## Review

Whoever builds this must save screenshots at each level, on desktop and at phone width, and the
lead must look at them and reject anything that reads as blurry, muddy or generic before the owner
sees it.

## Second pass: animals and the things between animals, plants and ground

Decided before any animal exists in the simulation, so the art and the rules grow together.

**How an animal gets its picture.** Same law as plants: the simulation holds only numbers (size,
number and length of legs, body length, shell, wings, fins, upright or not, coat colour, marking
colour, horn and tusk size). The observer names a body shape from those numbers and the picture is
looked up by that name. The shapes drawn so far: crawler, beetle, hopper, slim walker (two sizes),
stout walker (two sizes), giant, shelled, flyer, swimmer, biped. Colours are never drawn in: steps
1 to 4 take the animal's coat colour and steps 5 to 8 its marking colour, so two herds of the same
shape can look nothing alike. Horns, antlers, tusks, crests and spines are separate small pieces
pinned to the head or back and shown only when the animal's numbers call for them.

**Frames.** Two walking frames each; the slim walker also has a feeding frame. Animals face right
and are mirrored for left.

**What animals leave behind** (each one drawn only when the simulation holds it): carcass, bones,
eggs, nest, burrow, dung, tracks, a worn path, grazed-down grass, fruit on a plant, and loose
stones, sticks and bones that a clever animal could later pick up.

**Standards raised in this pass.** Every tall plant and every animal has a one-pixel edge, dark on
the lower right and softer on the lit side, so it stands off the ground. Tall plants cast a
dithered shadow. Canopies are built from clumps of leaves, not bands. Three variants of each tree.
A leafless tree, a burnt trunk and a stump.

**Still to draw** when the simulation needs them: young and old versions, sleeping and fighting
poses, swimming poses for land animals, a flock at map level, and anything made by hands.

## Calm ground and water (November 2026)

The owner found the ground too busy close up: checker-dithered damp patches, a quilt of square
cells, staircase borders, ledge lines on gentle hills, grass on a grid, and rivers as stairs of
squares with foam round each. What the page does now (`web/index.html`, `classifyRow` and
`groundRow`):

- **No cell shows as a square.** Material, water, ice, depth, light, dampness, cover and snow are
  read per art pixel between the four nearest cell centres. Borders also read at a position moved
  by a fixed, smooth wander of the place (a third of a cell for ground, a fifth for water), so they
  curve and hold still when the map moves.
- **Dither only at borders.** Each side of a border, at most 2 art pixels of ordered dither (3 for
  the edge of snow), fading out. Everywhere else a tile is drawn flat. No 50% checker anywhere.
- **One tile per material** (the `_g0` tile), laid by world position so neighbouring cells join.
- **Tone:** lighter or darker by whole ramp steps, from light (height, slope) and dampness read
  between cell centres and rounded, so tone changes follow smooth curves. Damp ground is one step
  darker with no pattern. Thin water below the drawing depth shows no teal at all; from 32 px a
  cell, up to three puddles of 2 to 5 pixels a cell mark it.
- **Water:** a pixel is water where most of the cells around it are; a diagonal chain of wet
  cells joins into one band. Bright foam only on the sea and on lakes (fresh water that fills 2 by
  2 blocks, in a body of more than 3 cells); rivers and ponds get a one-pixel darker bank instead.
- **Height steps** are 300 m, and a ledge is drawn only where neighbouring cells differ by three
  steps (900 m) or more. A gentle step shows only as a tone change.
- **Sparse plants:** under 15% cover, low plants stand at most one to two cells, each anywhere in
  its cell by a fixed hash, never on a lattice.
