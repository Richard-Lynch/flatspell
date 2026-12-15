# Little visitors

At the start of the Bedroom, look for two mint marks beside a sealed page.
Press **J** to knock it into confetti, or switch to Iulia with **Q** and send
a missile through it with **Space**. In the Kitchen, walk into the duck.
It squeaks once and springs back into place. Step away and bump it again.
The mushrooms, herbs, fireflies and leaves are just scenery.

![Mac above WebGL, showing a sealed page, two mushrooms and a duck at floor level](visitors-contact.png)

Nothing here deals damage, blocks a jump, spends a projectile or grants loot.
The [simulation](../game/src/sim.rs) finishes its tick before
[visitors](../game/src/visitors.rs) read the resulting positions.
A page breaks once per room visit. Pause freezes the pieces. Retry, reloading
a saved game or starting another visit restores the page. Passing it and
walking back in the same visit leaves it gone. There is no change to the save
format or the room layout checksum.

## Set the mix

Edit [visitors.json](../game/visitors.json). The stages are `midnight` and `dream`.
Its `roster` gives each kind a default size, count, spacing and stagger.
Each room lists clusters in world coordinates. The gap between clusters controls
density. Leave a whole screen quiet between busy sections. Place a group
explicitly instead of repeating a pattern along a scrolling layer.

```json
{ "kind": "sprig", "x": 1264, "support": "shelf", "count": 2 }
```

This plants two pots on one Kitchen shelf. The second arrives 36 ticks later,
21 units to the right. Sprigs belong in pots, paper near books, and ducks near
water. Use a supported surface kind or leave `support` out for the floor.
The renderer reads the actual surface height. No vertical offset is needed.

- `size` uses world units. A viewport spans 480 × 270. `count` ranges from
  one to three. The second and third members are slightly smaller.
- `start` and `stagger` count room ticks at 60 Hz. A delayed arrival fades in.
  Airborne visitors use `altitude` instead of a supporting surface. They fade in
  and out during `visible` ticks of each `period`. Each kind can use a different
  window. The fixed schedule gives retries the same rhythm.
- A duck bobs for 31 ticks. New contact is required after it settles. Paper
  scatters for 36 ticks. The [view](../game/src/visitor_view.rs) gives responsive
  props the two small mint marks and draws them behind actionable objects.
- Use the stage IDs and level order from [stages.json](../game/stages.json).
  Add each roster and its room lists under `stages`, using the level's own
  name as the room key. For example, the second Bedroom uses
  `stages.dream.rooms.Clockwork`.
  Run `make sim-test` to check every configured stage, room, support,
  hazard gap, item and patrol, plus the input replay with reactions on and off.

## Draw and check

Use [objects.mjs](../game/art/objects.mjs) for the source artwork. Grounded
drawings end on line 60 in a 64-unit square. `make art-actors art-export`
regenerates the sheets and art book. `make art-check` reads the alpha at
the bottom of each drawing to catch a missing footprint or pixels below
the surface. `make test` checks the projection of each grounded clip against
the furniture or floor at both texture scales and fractional scroll positions.

## Reproduce the comparison

Use a full clone with [the v0.1.9 commit](https://github.com/Richard-Lynch/flatspell/commit/81f7125a051028956a8c4db943dbac268caa3591)
in local history. After [setup](development.md#first-run), run the targets
in order on a desktop with Chrome.

```sh
make visitors-before
make build web
make test-visitors
make preview-visitors
```

The [baseline script](../game/tools/visitors_before.py) unpacks that revision
in temporary storage. It uses the old browser build unchanged. On desktop it
registers the same [capture driver](../game/src/smoke/visitors.rs) as the
current build. It leaves the checkout, installed game and live site alone.
To use already built baseline clients, replace the first command with
`make test-visitors VISITOR_BASELINE=1 VISITOR_EXE=/path/to/probe VISITOR_SITE=/path/to/site`.

The [capture harness](../game/art/test-visitors.mjs) uses a separate save
directory and disposable browser context. Both clients stand still for 60
ticks, swing in each practice room that has a responsive visitor at the start,
then run the normal **F8** route to victory. The WebGL test advances the
clock between frames for matching pictures, including the menu cursor's pulse. The separate `make test-web`
checks the replay in real time. Web Audio meters check both short sounds.

The comparison covers the original three rooms. The current replay continues
through the Bathroom ducks and the Balcony leaves into Lucid Dream. The main [room checks](gameplay.md#bathroom-and-balcony)
capture those entrances separately.

Find all 60 full-size frames and the transcripts in `logs/visitors/before/`
and `logs/visitors/after/`. The preview target checks the camera positions
and copies 1:1 crops into the sheets below. For each room, the old build is
on the left and the new build on the right. Read down for the entrance,
the first moving sample and the late section.

| Room | Mac | WebGL | Ticks from the start of F8 |
| --- | --- | --- | --- |
| Bedroom | [Compare](visitors-bedroom-native.png) | [Compare](visitors-bedroom-web.png) | 600 and 1380 |
| Lounge | [Compare](visitors-lounge-native.png) | [Compare](visitors-lounge-web.png) | 2580 and 3360 |
| Kitchen | [Compare](visitors-kitchen-native.png) | [Compare](visitors-kitchen-web.png) | 4560 and 5340 |

The [reaction strip](visitors-reactions.png) shows desktop on the left and
WebGL on the right. Read down for page, scatter, empty floor, retry, resting
duck and bob. The [pause comparison](visitors-paused.png) shows the frozen
paper beside the pause panel. WebGL also checks that this patch stays still
across another 32 ticks of menu time.
