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
