# Changing Flatspell

Try one small change first. In [bedroom.json](../game/levels/bedroom.json), move
the first star from `x: 203` to `x: 220`. Run `make sim-test` from the checkout
root. If the automated player can still clear the apartment, run `make run` and
try collecting it yourself. The level files are compiled into the game, so
restart the build after editing them.

## Follow a single jump

Start with `make run`. Toggle **F3** and change `gravity` or `jump_speed`.
Pause with **P** and press **.** to see a single tick at a time. **F4** marks
solid sides, one-way tops, hazards, enemies, pickups and the active spell.
Edits are temporary. To keep a value, set it in `Tuning::default` in
[movement.rs](../game/src/movement.rs). **F8** starts a fresh replay with
the default tuning. Press **F8** again to take over at the current location.

The client translates a button press into `Input`. Once per simulation tick,
[`Game::step`](../game/src/sim.rs) passes it to
[`Player::advance`](../game/src/movement.rs). At 60 ticks per second, pressing
jump gives an upward speed of 340 pixels per second. Gravity removes about
12.67 pixels per second of that speed every tick. After movement, the game
checks for Buddy, collectibles, spell hits, contact damage and the door in that order.

| Tweak | Where | What to watch for |
| --- | --- | --- |
| Increase `jump_speed` | `Tuning::default` | Higher apex and more horizontal travel |
| Increase `gravity` | `Tuning::default` | Shorter hops and quicker falls |
| Increase `run_speed` | `Tuning::default` | Longer jumps with less time to react |
| Change the short jump | `Player::advance` | Releasing jump caps upward speed at 45% of takeoff speed |
| Change input forgiveness | `COYOTE_TICKS`, `BUFFER_TICKS` | Six ticks to jump after leaving an edge, eight ticks to remember an early press |

A held jump from rest rises about 73 pixels. At full running speed you travel
about 128 pixels before returning to the same height. Put the next ledge closer
if it is higher. To wall jump, brush a solid side while airborne and press jump
again. You slide down at up to 72 pixels per second and kick off away from the
wall. The game briefly locks steering so holding towards the wall still works.

Movement lives in the simulation. Keep the client's update focused on drawing
that position. Moving the player a second time using the display frame rate
would give different jumps on different screens.

## Rearrange furniture and stars

Each room spans 960 by 270 logical pixels, with a 480 by 270 view. The origin is
the bottom left. X increases rightwards and Y increases upwards. The spawn and exit sit
on the floor at Y = 36. The two flatmates share a position, health, movement
and spells. Switching changes who leads. Only the leader collides with objects.

Each entry in `platforms` uses its bottom-left corner and size. For example, the
bedroom bookshelf has a landing surface at Y = 116 + 10 = 126.

```json
{ "kind": "shelf", "x": 291, "y": 116, "w": 98, "h": 10, "solid": false }
```

- Use `books`, `box`, `cushion`, `table` or `shelf` for the artwork. A solid
  platform starts on the floor and blocks movement from the sides. A one-way
  platform with `solid` set to `false` catches a player falling through its top.
- Add a `spill` or `steam` rectangle to `hazards` using the same four dimensions
  and omit `solid`. Contact costs one heart and grants 80 ticks of protection.
- Place three `star` entries in `pickups`. Use their centre coordinates and leave
  about 25 pixels between a platform and a star. A `heart` pickup stays put until
  someone needs healing.
- Keep a way back for missed stars. A doorway opens after collecting all three.
  Crossing it on the floor starts the next room with full health. Retrying
  resets just the current room, including defeated enemies and collected stars.

## Wake Buddy

The optional `buddy` object in [lounge.json](../game/levels/lounge.json)
sets a resting point in world coordinates. Place it near the centre of the
sofa at the height of the seat. The back wall moves more slowly than the
floor. While perched, Buddy shares its scroll correction in
[draw.rs](../game/src/draw.rs).

A new cast within 138 units horizontally and 104 vertically wakes Buddy.
Edit `Game::can_wake_buddy` for the trigger and `Game::collect` for the
one-heart bonus on stars. He stays through a retry or a doorway and leaves
on a new run. The game can be completed without him. His visual position
and reactions live in [animation.rs](../game/src/animation.rs). Test the
rule with `make sim-test ARGS=buddy` and the visuals with `make test-native`.
Inspect `logs/native-sofa.png`, `logs/native-buddy.png` and
`logs/native-kitchen.png`. The replay depends on a cast near his perch.

## Add a room

1. Duplicate a JSON file in [game/levels](../game/levels) as `attic.json`. Set its
   name to `Attic` and edit the layout. Start with the same dimensions so the
   backdrop, walls and floor still line up.
2. Append `'attic'` to `scenes` in [layout.mjs](../game/art/layout.mjs).
   [build.rs](../game/build.rs) uses that list to pair each level with its
   backdrop and generate `ROOMS` in order. `ROOM_COUNT` and the win condition
   follow the list length. Use a matching lowercase scene key and JSON filename.
3. Add `attic()` in [rooms.mjs](../game/art/rooms.mjs) and register it in
   `room(name)`. Reuse an existing room drawing while designing the map.
   Run `make art-rooms manifest`. `Room::validate` checks basic bounds, patrols,
   doors and star count. The replay will check whether the jumps are possible.
4. Add its zero-based index to the match in [the replay](../game/tests/route/mod.rs).
   Each pair is a platform's top Y and a takeoff X. For example, `(82., 227.)`
   tells the player to jump from the bedroom books as they pass X = 227.
   The replay can only press controls. The [playthrough test](../game/tests/playthrough.rs)
   also checks for a fight, a hazard crossing and a clean run in every room.
   Adjust those expectations deliberately if the new room is a peaceful one.
5. Run `make sim-test`, then play through with `make run`. Add a frame check
   in [smoke.py](../game/tools/smoke.py) and [check-frames.mjs](../game/art/check-frames.mjs),
   and a marker and capture in [test-web.mjs](../game/art/test-web.mjs).
   `make verify` must now play through the extra room. Keep room names short
   for the HUD. Use a safe lowercase filename for capture labels.

## Add an enemy

To add another patrol, place an entry in the level's `enemies` array. This moth
sweeps from X = 380 to X = 440 above the floor.

```json
{ "kind": "moth", "x": 410, "y": 74, "range": 30 }
```

`x` is the centre of the patrol. `range` is the distance travelled either way.
`y` is the lowest point of the enemy's feet. Bunnies pause between hops and
moths fly continuously. The paths are hand placed. Keep them clear of solid
objects and leave an escape route. A spell can hit several enemies in front
of the player. A hit on the same tick as contact defeats the enemy first.

For a new species, add a variant to `EnemyKind` in `level.rs`. Add its motion in
`Enemy::advance` and collision height in `Enemy::height` in `sim.rs`. The current
motion tuple means cycle length in ticks, moving ticks, rise in pixels and
speed in pixels per second. A fluttering firefly could start at
`(48, 48, 8.0, 60.0)`. Update the patrol bounds check in `Room::validate` if
the height plus rise exceeds 36.

To animate the firefly, add this entry to `characters` in
[layout.mjs](../game/art/layout.mjs) and put `'firefly'` into the `actors`
list for the `pests` group. The four holds below produce four drawings.

```js
{ id:'firefly', name:'Firefly', role:'enemy', actions:{fly:[6,6,6,6]} }
```

Add a drawing function to [actors.mjs](../game/art/actors.mjs), then dispatch
`actor.id === 'firefly'` to the function in the frame lookup. The `fly` action
already loops. Run `make sprites manifest`. In [draw.rs](../game/src/draw.rs)
select `crate::atlas::firefly::FLY.frame(g.tick)` in the `EnemyKind` match.
Use an existing graphic for a quick behaviour experiment. Include the new
enemy in a room and test its patrol bounds, contact damage and spell response.

## Add a stat

Use `Tuning` for a configurable rule and `Player` for state that changes during
play. For example, to make the wall slide speed adjustable, add
`pub slide_speed: f32` to `Tuning` and initialise it to `72.0` in its default.
Pass `tuning` into `move_vertically` in place of the single gravity value. The
first few lines of its body become

```rust
self.vy -= tuning.gravity * DT;
if self.wall != 0 {
    self.vy = self.vy.max(-tuning.slide_speed);
}
```

The desktop inspector reflects `Tuning` automatically. Add a sensible clamp
next to the gravity limit in [debug.rs](../game/src/debug.rs) so a live edit
cannot push the value outside the range the simulation accepts.
Test a different speed on each wall and check the new limit. To count wall
jumps instead, give `Player` a `u32` counter initialised to zero in `spawn` and
increment it in the wall-jump branch. A fresh player starts each room, so
the count resets automatically. Mirror the value in `Stats` in `debug.rs`
and assign it in `record`. Display it in `desktop::panel` and `compact`.
The reflected resource also feeds `make stats`. Check its value after
one jump and a retry in a `make debug` session.

## Verify a change

Use `make format-sim`, `make lint-sim` and `make sim-test` for quick feedback
without launching Bevy. Run `make check` for the complete gate. Use
`make test-native` and `make test-web` to watch for rendering or input regressions
after a client or artwork change.
