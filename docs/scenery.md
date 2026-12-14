# Drawing the apartment

Edit [rooms.mjs](../game/art/rooms.mjs). Run `make art-setup` once on a fresh
checkout, then `make art-rooms` from the repository root after each edit.
The generator draws 15 SVG panels and saves the resulting PNG files in
[game/assets](../game/assets). Use `make run` to see them behind the players.

## Try moving a lamp

In `bedroom()`, change `bedsideLamp(80, 155, 1.03)` to
`bedsideLamp(68, 155, 0.9)`. The lamp moves 12 units to the left and shrinks.
Its base stays on the bedside table because the drawing uses the centre of
the base as its origin. Run `make art-rooms` and inspect
[bedroom.png](../game/assets/bedroom.png).

## Arrange a room

Each room spans 4,800 × 270 units. Its backdrop uses five 960 × 270 panels.
The first file uses just the room name, such as `bedroom.png`. The remaining
ones use suffixes from `-2` through `-5`. The camera shows 480 units at a time.
Measure x from the left and y **down** from the top. The floor covers the
bottom 36 units. Leave space near the upper corners for the HUD. Each PNG
measures 1440 × 405 pixels, so you can keep using game coordinates while
drawing.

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

The sofas are scenery. Brush Buddy has his own [sprite sheet](../game/assets/brush-buddy.png)
and can move independently. When rearranging the first sofa, also move the `buddy`
point in [lounge.json](../game/levels/lounge.json) and check the
[interaction](gameplay.md#wake-buddy) in the actual game. The room artwork
in the viewer shows the background layer alone.

## Change a prop

For animated objects, use [objects.mjs](../game/art/objects.mjs) and adjust
clip timing in [layout.mjs](../game/art/layout.mjs). Run `make sprites`.
The [effect renderer](../game/src/effects.rs) places doors, hazards,
pickups, and cosmetic visitors in game coordinates. Keep each hazard's
visible bounds aligned with the F4 collision overlay.

Use [props.mjs](../game/art/props.mjs) for static platforms and HUD tiles.
Each tile draws on a 64 × 64 grid. For a new tile add its drawing to `tiles`
and add its lowercase name to `propNames` at the same position in
[layout.mjs](../game/art/layout.mjs). Run `make art-props art-export` and check
the viewer. Reference the generated `prop::NAME` from `draw.rs` for sprites
or `stage.rs` for a textured mesh. The sheet grows by whole rows.
The eight furniture faces must share a sheet because they use one material.

Run `make art-check` to verify the generated art and `make check` for the full
project checks. Keep the PNG files and their source together when committing.
