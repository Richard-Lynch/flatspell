# Drawing and timing sprites

Start at the repository root. The game includes ready-to-use sprites, so
players can build it without installing the drawing tools.

```sh
make art-setup
make sprites
make manifest
make art-check
```

Open `data/art/index.html` directly. The offline viewer offers a character
selector, named actions, frame stepping, mirroring and speed controls. Use
the thumbnails to pause on a drawing. Download a single transparent PNG
below the preview or follow the top links to the current sheet, vector
source or manifest. Bookmarks such as `#brush-buddy/peek` select a clip.
The export also contains all individual frames. Switch to the light grid to
check edges, or click any of the five panels in a room strip to inspect its
full-size illustration.

## What to edit

| Source | Purpose |
| --- | --- |
| [layout.mjs](../game/art/layout.mjs) | Characters, actions, frame holds, loops, sheet packing and room order |
| [motion.mjs](../game/art/motion.mjs) | Joint tracks, easing between poses and facial expressions |
| [actors.mjs](../game/art/actors.mjs) | Body construction, clothing, accessories, dust bunnies and moths |
| [buddy.mjs](../game/art/buddy.mjs) | Coiled and airborne poses, eyes, paws, tail and the brief cheek puff in Peek |
| [outline.mjs](../game/art/outline.mjs) | Thin character and enemy edge highlights baked into each sheet |
| [magic.mjs](../game/art/magic.mjs) | Tumble the die, draw the comet and animate the seven spell clips |
| [objects.mjs](../game/art/objects.mjs) | Treasure, doors, hazards, mushroom springs and small visitors |
| [effects.rs](../game/src/effects.rs) | Align effects to impacts, rotate missiles and react to a passing player |
| [props.mjs](../game/art/props.mjs) and [rooms.mjs](../game/art/rooms.mjs) | [Furniture, objects and backgrounds](scenery.md) |
| [animation.rs](../game/src/animation.rs) | Switch poses on movement, cast, injury, landing, pickups and idle reactions |

Each player has 120 drawings across 14 clips. The dust bunny and moth have
eight drawings each, the wisp has ten and Buddy has 48. The other 286
drawings cover magic, treasure, fixtures and visitors. The whole book has
600 animated frames in 64 clips, 32 static tiles and 15 background panels.
Layout and timing come from the manifest and these counts can change.

## Change the tempo

Each value in an action array is the number of 60 Hz ticks to hold one
drawing. Total seconds equal the sum of the values divided by 60. At full
speed `regular(16,3)` takes 48 ticks or 0.80 seconds. To slow the run to
about 1.07 seconds, change it to `regular(16,4)`. To emphasise a particular
pose, give that drawing a longer hold and shorten a neighbour. Run
`make timing`. This prints durations, checks that the frame layout still
matches, rewrites the manifest, runs its tests and refreshes the art book.
The committed PNG files stay untouched. Rebuild the game to see the change.

The viewer shows the clip duration at 100% and the adjusted duration when
slowed down. Single actions have an optional 0.65 second rest between repeats.
The rest belongs to the preview. In the game, a single action finishes or
gives way to the next movement. A held action such as a fall stays on its
last pose until the state changes. Continuous actions wrap at the total
duration. Pausing the game freezes all animation clocks.

Gameplay windows are independent of visual recovery. For example, a cast
has 11 active ticks, 24 animation ticks and a 26-tick cooldown. For rule
changes see [movement.rs](../game/src/movement.rs). Use `make test` to
check timing at boundaries and `make test-gallery` for the browser clock.

## Add a pose or an action

1. Edit the timing array in `characters` or the shared `actions` table.
   Each entry produces a named frame. Adding four frames to a 16-frame
   cycle changes its length unless you also rebalance the holds.
2. Player tracks in `motion.mjs` use a 48 × 48 drawing area, centred at
   x = 0 with y increasing downwards. Each key records hip height, lean,
   head tilt, hair sway, two legs and two arms. A leg has knee x/y, foot
   x/y and shoe angle. An arm has elbow x/y and hand x/y. The sampler
   interpolates the keys and selects the expression for each frame.
   Add a blink or glance in `expression`. For the enemies and Buddy check
   any pose arrays indexed by frame when changing their lengths.
3. For a new action give both players the same action name, add its track
   and expression, and decide if it loops. For a looping player movement
   update both `cyclic` for key interpolation and `loops` for playback.
   Select the generated `actor::ACTION[id]` in `animation.rs` and exercise
   its transition in a test. Actors can have different frame counts and
   timings. Avoid relying on an action's row number.
4. Run `make sprites`, inspect the start, midpoint and last drawing, then
   `make manifest art-check test-gallery`. Run `make verify` before a PR.
   Commit the drawing sources, [atlas.json](../game/assets/atlas.json),
   changed sheets, tests and game code together. Keep exports under `data/`
   and never add personal photos or copied reference material.

## Repack or regenerate the sheets

Use `make art` for the whole apartment, `make art-actors` for character
sheets, `make art-props` for HUD and objects or `make art-rooms` for
backdrops. `make art-export` refreshes only the local preview. `make sprites`
regenerates the checked-in character sheets and the preview.

Each `groups` entry specifies actor IDs, columns, maximum rows per page
and cell size in source pixels. Players use six 5 × 4 sheets each at 192 px
per cell. Dust bunnies and moths share a 4 × 4 sheet, wisps use 5 × 2 at
160 px and Buddy uses 8 × 6 at 152 px.
The generator splits pages automatically. Reduce the rows if a PNG would
exceed 500 KiB. Keep transparent padding around each character. Mesh faces
share a single material, so keep their tiles together.

[generate.mjs](../game/art/generate.mjs) renders SVG paths using the locked
resvg dependency with system fonts disabled. The recipe is offline once
installed. `make art-check` compares two fresh renders byte for byte,
checks nonempty cells and transparent margins, then compares the results
with the committed files. It allows a small anti-aliasing difference between
architectures and requires an exact manifest match.

## How the clients read the manifest

[atlas.json](../game/assets/atlas.json) contains one entry per sheet with
its file, dimensions and named rectangles in `[left, top, width, height]`
source pixels. Each actor has a role and named clips with ordered frame keys,
tick holds and a loop flag. A clip can cross sheets. The schema allows
different cell sizes, arbitrary non-overlapping crops and frame reuse.

[build.rs](../game/build.rs) runs the [validator](../game/tools/manifest.rs)
before compiling. It checks PNG headers and sizes, identifiers, links,
timing, crops, overlaps, unused frames, matching player actions and the
shared terrain material. Room keys pair `levels/NAME.json` with the ordered
`panels` list, starting with `assets/NAME.png`. The build generates typed Rust tables in Cargo's output
directory. [atlas.rs](../game/src/atlas.rs) samples those tables. Both
clients use the same data, with no runtime manifest fetch.

`make manifest` tests the parser against the real files, bad manifests and
a deliberately irregular layout. `make check` adds generated-file comparisons
and both builds. The [game workflow](../.github/workflows/game.yml) runs
these checks and rendered playthroughs for pull requests and pushes to main.

## App and browser icons

[The star renderer](../game/art/star-icon.mjs) draws the gold star from the
prop sheet at each Finder size. The 32-pixel PNG also goes into the game
and gallery HTML as a data URL. Run `make art-setup` once. `make app`,
`make web` and `make art-export` regenerate their icons automatically.
`make test-web test-gallery` checks both icons in Chrome against the same
drawing, including the transparent corners.
