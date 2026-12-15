# Drawing the apartment

Use [rooms.mjs](../game/art/rooms.mjs) for After Dark and
[dream.mjs](../game/art/dream.mjs) for Lucid Dream. Run `make art-setup` once on a fresh
checkout, then `make art-rooms` from the repository root after each edit.
The generator draws 50 SVG panels and saves the resulting PNG files in
[game/assets](../game/assets). Use `make run` to see them behind the players.

## Compare stages

![Stage landmarks in matching columns](dream.png)

Run `make preview-dream` to rebuild this comparison from the first panels.
The order comes from [stages.json](../game/stages.json). Each column
represents a physical room. The first row supplies the names players know.
The second supplies a separate level key, a new drawing and five panels
for that same place. Keep the order stable for saves.

Each `rides` entry maps a level key to a prop in [layout.mjs](../game/art/layout.mjs).
The build checks both names. The game and path editor use the same art
and the same moving surface. The Balcony uses the default hanging basket.
Clockwork, Lagoon and Orbit use a clock, jellyfish and saucer respectively.
When changing this art keep the landing edge flush with the top of the tile.

## Try moving a lamp

In `bedroom()`, change `bedsideLamp(80, 155, 1.03)` to
`bedsideLamp(68, 155, 0.9)`. The lamp moves 12 units to the left and shrinks.
Its base stays on the bedside table because the drawing uses the centre of
the base as its origin. Run `make art-rooms` and inspect
[the first strip](../game/assets/bedroom-part-1.png).

## Arrange a room

The ground-level panorama spans 4,800 × 270 units. Its backdrop uses five 960 × 270 panels.
The camera shows 480 units at a time. Measure x from the left and y **down**
from the top. The floor covers the bottom 36 units. Leave space near the
upper corners for the HUD.

At the [1080p target](fidelity.md), each panel measures 3840 × 1080 pixels.
The generator cuts it into four 960 × 1080 strips. The first Bedroom panel
uses `bedroom-part-1.png` through `bedroom-part-4.png`. The next starts with
`bedroom-2-part-1.png`. Run `make art-export` to see whole panels in
`data/art/index.html` and check their edges at **1:1 pixels**. The book
asks browsers to defer offscreen panoramas and thumbnails so you can
inspect an animation without first decoding all 50 full panels.

Choose a drawing function using the table below. Each draws from back to
front. The shared `passage()` helper adds a wooden post to the left edge of
each new panel so the change of scenery reads as a doorway.

| Panel | Bedroom | Lounge | Kitchen |
| --- | --- | --- | --- |
| 1 | `bedroom()` | `lounge()` | `kitchen()` |
| 2 | `wardrobe()` | `listeningRoom()` | `pantry()` |
| 3 | `vanity()` | `greenhouse()` | `breakfast()` |
| 4 | `observatory()` | `playroom()` | `bakehouse()` |
| 5 | `study()` | `fireplace()` | `conservatory()` |

For the last two rooms, use `bathroom()` through `bathroom5()` and
`balcony()` through `balcony5()`. Look for the bath, vanity, shower,
laundry and orchids indoors. Outside, the sky lightens from moonrise to
dawn. Keep the game’s swinging baskets separate from drawn plants.

Start x at zero for each new panel. For instance, the telescope in
`observatory()` sits 181 units from the left edge of panel four. Moving it
in the drawing leaves the platforms and collectibles where they are.

Combine shapes with `+` and move a group with `place(x, y, shapes, angle, scale)`.
Angles are clockwise in degrees. For a new colour, use a hex value or a
gradient name from `gradients`. The shared `room()` function darkens the lower
part of the scene to make the players easier to see.

Background furniture is decorative. The [level files](../game/levels) set
collision surfaces and use y measured **up** from the bottom. A shelf whose
base is at 116 and whose height is 10 has a top edge at 270 − 116 − 10 = 144
in the drawing.

The sofas are scenery. Brush Buddy moves independently. His poses span
[sheet one](../game/assets/brush-buddy-1.png),
[sheet two](../game/assets/brush-buddy-2.png),
[sheet three](../game/assets/brush-buddy-3.png) and
[sheet four](../game/assets/brush-buddy-4.png).
When rearranging the first sofa, also move the `buddy`
point in [lounge.json](../game/levels/lounge.json) and check the
[interaction](gameplay.md#wake-buddy) in the actual game. The room artwork
in the viewer shows the background layer alone.

## Change a prop

For animated objects, use [objects.mjs](../game/art/objects.mjs) and adjust
clip timing in [layout.mjs](../game/art/layout.mjs). Run `make sprites`.
The [effect renderer](../game/src/effects.rs) places doors, hazards,
and pickups in game coordinates. [Little visitors](visitors.md) have their own
stage rosters, anchor rules and reactions. Keep each hazard's
visible bounds aligned with the F4 collision overlay.

Use [props.mjs](../game/art/props.mjs) for static platforms and HUD tiles.
Each 64 × 64 drawing fills a 256 × 256 pixel crop on the
[prop sheet](../game/assets/props.png). For a new tile add its drawing to `tiles`
and add its lowercase name to `propNames` at the same position in
[layout.mjs](../game/art/layout.mjs). Run `make art-props art-export` and check
the viewer. Reference the generated `prop::NAME` from `draw.rs` for sprites
or `stage.rs` for a textured mesh. The sheet grows by whole rows.
The furniture faces must share a sheet because they use one material.

Run `make art-check` to verify the generated art and `make check` for the full
project checks. Keep the PNG files and their source together when committing.
