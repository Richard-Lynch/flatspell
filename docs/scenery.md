# Drawing the apartment

Edit [rooms.mjs](../game/art/rooms.mjs). Run `make art-setup` once on a fresh
checkout, then `make art-rooms` from the repository root after each edit.
The generator draws three SVG scenes and saves the resulting PNG files in
[game/assets](../game/assets). Use `make run` to see them behind the players.

## Try moving a lamp

In `bedroom()`, change `bedsideLamp(80, 155, 1.03)` to
`bedsideLamp(68, 155, 0.9)`. The lamp moves 12 units to the left and shrinks.
Its base stays on the bedside table because the drawing uses the centre of
the base as its origin. Run `make art-rooms` and inspect
[bedroom.png](../game/assets/bedroom.png).

## Arrange a room

Each room spans 960 × 270 units. The camera shows 480 units at a time.
Measure x from the left and y **down** from the top. The floor covers the
bottom 36 units. Leave space near the upper corners for the HUD. Each PNG
measures 1440 × 405 pixels, so you can keep using game coordinates while
drawing.

The functions `bedroom()`, `lounge()` and `kitchen()` draw from back to front.
Combine shapes with `+` and move a group with `place(x, y, shapes, angle, scale)`.
Angles are clockwise in degrees. For a new colour, use a hex value or a
gradient name from `gradients`. The shared `room()` function darkens the lower
part of the scene to make the players easier to see.

Background furniture is decorative. The [level files](../game/levels) set
collision surfaces and use y measured **up** from the bottom. A shelf whose
base is at 116 and whose height is 10 has a top edge at 270 − 116 − 10 = 144
in the drawing.

The sofa is scenery. Brush Buddy has his own [sprite sheet](../game/assets/brush-buddy.png)
and can move independently. When rearranging the sofa, also move the `buddy`
point in [lounge.json](../game/levels/lounge.json) and check the
[interaction](gameplay.md#wake-buddy) in the actual game. The room artwork
in the viewer shows the background layer alone.

## Change a prop

Use [props.mjs](../game/art/props.mjs) for platforms, pickups and HUD tiles.
Each tile draws on a 64 × 64 grid. For a new tile add its drawing to `tiles`
and add its lowercase name to `propNames` at the same position in
[layout.mjs](../game/art/layout.mjs). Run `make art-props art-export` and check
the viewer. Reference the generated `prop::NAME` from `draw.rs` for sprites
or `stage.rs` for a textured mesh. The sheet grows by whole rows.
The eight furniture faces must share a sheet because they use one material.

Run `make art-check` to verify the generated art and `make check` for the full
project checks. Keep the PNG files and their source together when committing.
