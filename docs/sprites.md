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

Open `#magic/roll` to inspect the tumbling die. Pause on a frame and switch
on **1:1 pixels** to map each PNG pixel to one display pixel. The caption
shows the PNG size, logical size and pixels per drawing unit. Switch to the
light grid to see dark edges. Click a prop to preview it or its name to
download it. Filter by stage, by room or both. Use **All stages** and
**Bedroom** to see the original bedroom and Clockwork together. Pick a
panel and scroll inside the full-resolution view.

## What to edit

| Source | Purpose |
| --- | --- |
| [layout.mjs](../game/art/layout.mjs) | Characters, actions, frame holds, loops and sheet layout |
| [stages.json](../game/stages.json) | Campaign order, theme names and moving platform art |
| [quality.json](../game/art/quality.json) | Render target, profiles, cell sizes, page grids, anchors, portrait crop and padding |
| [packing.mjs](../game/art/packing.mjs) | Edge padding and room panel slices |
| [motion.mjs](../game/art/motion.mjs) | Joint tracks, easing between poses and facial expressions |
| [actors.mjs](../game/art/actors.mjs) | Sprite sheets, dust bunnies and moths |
| [figure.mjs](../game/art/figure.mjs) and [faces.mjs](../game/art/faces.mjs) | Clothing, joint positions, expressions and hair |
| [studies.mjs](../game/art/studies.mjs) | Independent comparisons of the ten builds in the book |
| [buddy.mjs](../game/art/buddy.mjs) | Coiled and airborne poses, eyes, paws, tail, turn, zoom and a separate cheek puff |
| [outline.mjs](../game/art/outline.mjs) | Thin character and enemy edge highlights baked into each sheet |
| [magic.mjs](../game/art/magic.mjs) | Tumble the die, draw the comet and animate the seven spell clips |
| [melee.mjs](../game/art/melee.mjs) | Pose each strike, trace the orange and mint arcs and draw the contact spark |
| [sky.mjs](../game/art/sky.mjs) and [sleepover.mjs](../game/art/sleepover.mjs) | [Opening](story.md) moon, alarm, quilt and duck |
| [objects.mjs](../game/art/objects.mjs) | Treasure, doors, hazards, mushroom springs and small visitors |
| [effects.rs](../game/src/effects.rs) | Align effects to impacts, rotate missiles and react to a passing player |
| [props.mjs](../game/art/props.mjs) and [rooms.mjs](../game/art/rooms.mjs) | [Furniture, objects and backgrounds](scenery.md) |
| [animation.rs](../game/src/animation.rs) | Switch poses on movement, cast, injury, landing, pickups and idle reactions |

Each player has 165 drawings across 19 clips. The dust bunny and moth have
eight drawings each, the wisp has ten and Buddy has 84. The other 378
drawings cover magic, melee, treasure, fixtures, visitors and the opening.
The whole book has 818 animated frames in 90 clips, 51 static tiles and 50 background panels.
Layout and timing come from the manifest and these counts can change.
[The client](../game/src/atlas.rs) checks at compile time that all six hero
swings and three effects play once and last exactly `SWING_TICKS`. Change
the frame count or holds together in the `swipe` array in layout.mjs.

## Sneak

Open [Richie](http://127.0.0.1:8040/art/#richie/sneak) or
[Iulia](http://127.0.0.1:8040/art/#iulia/sneak) on the local server.
Each loop has two steps in 16 drawings. The book holds each drawing for two
ticks, so the preview lasts 32 ticks. In play, horizontal distance sets the
pace. The planted shoe moves back 1.75 drawing units per frame, exactly
offsetting 28 units of travel per loop on the 48-unit drawing grid. A full
stride covers 21 world units for the leader and 19.5 for the smaller follower.
Both use their own travel, including after a direction change.

| [Richie](richie-sneak.png) | [Iulia](iulia-sneak.png) |
| --- | --- |
| ![Richie, fourth drawing and both rows of footwork](richie-sneak.png) | ![Iulia, twelfth drawing and both rows of footwork](iulia-sneak.png) |

`make art-check` tests the planted sole and raised foot against the generated
pixels and motion tracks. Use `make test-native test-gallery test-web preview-sneak`
to reproduce the pictures. Both clients start at [one Bedroom checkpoint](../game/tests/route/sneak.rs).
Richie creeps forward and stops. Q hands the lead to Iulia. She runs,
slides and keeps walking low under the first arc. The numbers show the
elapsed 60 Hz ticks, with the held keys beside each one. The browser test
holds the clock before Continue, advances exactly the recorded ticks for
each chord and checks the saved tick at the end. This keeps the starting
camera and the timing independent of the screenshot speed.

[Native replay](native-sneak.png) · [WebGL replay](web-sneak.png)

![Nine successive native captures from crouch to clearing the arc](native-sneak.png)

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

## Compare the cast

![Ten builds at rest and in motion](cast-studies.png)

Open [Studies](http://127.0.0.1:8040/art/#studies) on the local server or
use the same tab in the offline book. Compare pairs on a common baseline.
Step through the run with Previous and Next, switch to silhouettes, or put
them against the Bedroom furniture. Choose **42 px** to judge a lead at
the logical play size. The smaller follower uses 39 units. The scale here
describes the drawing cell, including its transparent margins. The two
leads have their in-game rim colours. The controls step through Richie's
frames. Each character follows its own holds at 60 Hz, so a 24-tick zoom
plays twice during a 48-tick run.

![The two runners and Buddy, from the packed sheets](cast-run.png)

1. **Lucky charm and Button mushroom** make the faces very readable. The
   oversized heads squeeze out most of the leg movement on the low steps.
2. **Long stride and High kick** have the longest shins. The glasses and
   mushroom clip get harder to read on the small follower.
3. **Power roll and Spring loaded** give the elbows room. The low hips make
   the normal stance too close to the start of a slide.
4. **Natural twenty and Kick turn** are the selected pair. The broad chest
   and the tilted hip still read without colour. They leave room for the
   foot to swing through on a step and for the arms to clear the chin.
5. **Low rider and On the beat** carry their weight forward. A big lean at
   rest makes acceleration less apparent.

Change one `chosen` flag per lead in [builds.mjs](../game/art/builds.mjs).
The two picks are independent. Each build fits the arms, knees and head
to the same motion keys. The [movement rules](../game/src/movement.rs)
still determine player collision. The outer edge of a curl, a belt loop or
a raised hand is part of the drawing. Reach and clearance use the physical
body and the attack rules. The sprite anchor is (24, 46).

Run `make cast-bounds` to compare both sets of measurements in
`logs/cast-bounds.json`. Each drawing records its logical canvas, anchor
and ink bounds (left, top, right, bottom from the top left, including the
rim). The simulation reports standing and crouching bodies, vertical
clearance and the three strike rectangles per lead. Those positions are
relative to the feet in world units, with positive Y up and facing right.
Both leads still use the same collision dimensions in this release.
A taller haircut or a wider flourish changes only the ink bounds.

The studies are embedded in the book so they also work offline. Packaging
checks the book’s icon link separately from those images and compares it
with the 32 px star in the Mac app. Run `make test-deploy` to check missing,
duplicate and mismatched icons alongside the rollback tests.

Richie has a die on his black tee, a full moustache that overlaps his beard
and lifts as he speaks and a loop of leather that follows his wrist on the ember strike.
Iulia's checked skirt fans out with her turn. Look for mint nails at the
leading edge of the petal swipe. Their strike windows stay the same and
the party carries one shared nug count in the HUD. The mushroom clip and
die badge are decorative.

![Two speech poses with their HUD crops](cast-talk.png)

Use `make art-actors preview-cast` to redraw the sheets and the studies,
running loop and portrait exchange above. The motion example uses the actual atlas crops and
their original 60 Hz holds. Run `make test-gallery` to rebuild and check
the interactive version, including the mobile row and reduced motion.
Only the two selected builds ship in the playable atlas.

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
sheets, `make art-props` for static HUD and object tiles or `make art-rooms` for
backdrops. `make art-export` refreshes only the local preview. `make sprites`
regenerates the checked-in character sheets and the preview.

Each group in `layout.mjs` uses the cell size and page grid from
[quality.json](../game/art/quality.json). For example, a 48 × 48 player
drawing fills a 240 × 240 pixel crop. Two extra pixels on each side repeat
the edge colour to keep neighbouring poses out of the filtered image.
A full page of four rows and four columns measures 976 × 976 pixels.
Each player uses eleven pages. The drawing checks cover crown clearance,
foot contact, moustache overlap on both sides and mouth visibility.

Keep a transparent margin inside each character crop. If a sheet reaches
500 KiB, reduce its row count. Keep the furniture tiles together for their
shared material. Run `make art` after repacking so the generator can
retire files listed in the previous manifest.

[generate.mjs](../game/art/generate.mjs) renders SVG paths using the locked
resvg dependency with system fonts disabled. The recipe is offline once
installed. `make art-check` compares two fresh renders byte for byte,
checks nonempty cells and transparent margins, then compares the results
with the committed files. It allows a small anti-aliasing difference between
architectures and requires an exact manifest match.

## How the clients read the manifest

[atlas.json](../game/assets/atlas.json) contains one entry per sheet with
its file, dimensions and named rectangles in `[left, top, width, height]`
source pixels, excluding the border. Each actor has a role and named clips
with ordered frame keys, tick holds and a loop flag. A clip can reuse frames
or span sheets. Keep the same logical anchor across an actor’s pages.

[build.rs](../game/build.rs) runs the [validator](../game/tools/manifest.rs)
before compiling. Crops can vary in position and size. Keep them square
with even coordinates, even sides and at least two pixels of padding on
each edge. The padding must also be even so the lighter profile can halve
the sheet without rounding. The checks cover overlaps including padding,
PNG sizes, anchors, portrait bounds, frame links, timing and room slices.
The build pairs `levels/NAME.json` with its ordered [panels](scenery.md)
and generates the tables used by [both clients](../game/src/atlas.rs).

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

## Viewing the installed artwork

[Local game and art book](deploy.md#local-game-and-art-book) share one
loopback server. A successful installation regenerates the gallery automatically.
Use [the viewer](http://127.0.0.1:8040/art/) to see the installed build or
open `data/art/index.html` for work in progress.
