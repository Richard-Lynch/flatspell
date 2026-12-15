# Changing Flatspell

Try one small change first. In [bedroom.json](../game/levels/bedroom.json),
move the first star from X = 350 to X = 363, keeping Y = 151. Run
`make sim-test` from the checkout root. If the automated player can still clear
the apartment, run `make run` and try collecting it yourself. Level data is
compiled into the game, so rebuild after editing it.

## Play the route

Select **New game** or **Continue**. [The opening scene](story.md) leads
directly to the first jump. Hold D and jump with W to land on the stack
of books. Follow the nuggets to find good jumping spots.

**After Dark** takes you through the Bedroom, Lounge, Kitchen, Bathroom
and Balcony. **Lucid Dream** revisits those five rooms in the same order
with new layouts. Collect three stars per visit and walk through the
glowing door on the right. A full run takes ten doors and 30 stars.

To practise a jump, open **Choose room** from the title or pause menu.
Use **Switch** above the cards to change stages, then select a room. Try
[Bedroom · Clockwork](rooms-dream.png). The strip at the top reads **2·1 Bedroom**.
It keeps those numbers when a climb name replaces the room name.
[Practice](saves.md#play-a-different-room) leaves your campaign alone.

Only the leader collides with the world. Richie and Iulia share hearts and
loot. Their spells recharge separately, including while the other hero leads.

| Key | Action |
| --- | --- |
| **A / D** or **← / →** | Move left or right, including in the air |
| **W** or **↑** | Jump. Release early for a short hop. Press again while touching a wall to kick away |
| **S** or **↓** | Crouch, then move to sneak. Press while running to slide under an electric arc. Press in mid-air as Richie to slam down |
| **Space** | Cast a die as Richie or a forward missile as Iulia. Hold to repeat |
| **E** | Cast Iulia's missile straight up |
| **J** | Strike forward in the direction you face |
| **I** | Strike above your head |
| **K** | Strike down while airborne. On the ground this strikes forward |
| **T** | Start a conversation |
| **Q** | Switch the leader once per press, including mid-jump |
| **M** or **N** | Toggle [music or effects](audio.md) independently |
| **R** | Return to the last raised flag or the room entrance. After winning, use the title screen to start another run |
| **F8** | Start the replay or take over in practice. Hold either **Shift** key during replay for 4× speed |

The [controls panel](controls.png) shows the current bindings. Tap Q to
[put Iulia in the lead](swap.png) and tap again to switch back. Holding Q
keeps the same leader until you release it and press again.

On a controller, use the left stick or D-pad for movement and ducking. The
four face buttons jump (bottom), cast (left), switch (top) and cast upwards
(right). Start pauses play. Tap the right bumper to strike forward, or aim the
right stick up or down as you tap it. Keep steering with the left stick.

## Fight between casts

Try holding Space, then tapping J while the die is still in the air.
[Richie sweeps an orange arc](strike.png). Tap Q and I to try
[Iulia's rising ribbon](strike-up.png), then jump and press K just above an
enemy. A [downward hit](strike-down.png) bounces you clear. A forward hit
pushes you back slightly. Pressing S in the air still starts Richie's slam.

Each tap immediately restarts the 12-tick swing. Holding the button gives
one strike. The first five ticks can hit. Press F4 to see the gold outline
while contact is active. Turning after a tap preserves the swing direction.
Changing leaders cancels the swing. Pausing freezes the swing and both timers.
If a slow frame spans a whole strike, the renderer still shows its arc and
any contact flash once. Damage and saves use the actual simulation tick.

Read the long meter under the hearts for the current spell and the short
one for your partner. The die is Richie's and the flower is Iulia's. A full
meter means you can cast again. A pair of notes plays when a spell is ready.

## Talk to each other

Press **T** or the left bumper in a live room. The apartment freezes while
[Iulia](talk.png) and [Richie](talk-next.png) chat. You can read at your own
pace even in mid-jump. Try the Lounge before and after collecting Brush Buddy.
Talk is unavailable during the replay and movement inspector.

- Advance with Space, Enter or the bottom face button. Use Escape or the right
  face button to skip. You can also click or tap the buttons.
- P or Start closes the exchange and opens Pause. A held jump or cast needs
  a fresh press after you return to play.
- Press T again during play to start from the first line. The conversation
  position is temporary and stays out of your save.

To change an exchange, edit [dialogue.json](../game/dialogue.json). Each room
needs a default entry with its exact level name. Add another with `"buddy": true`
to change the conversation after Buddy joins. Give each of the 1–12 turns a
`speaker` from the player manifest and a `text` array of one or two rows.
Choose the break yourself and keep each row to 45 characters or fewer.
The build checks room names, speakers and row limits. `make test-web`
measures the actual text with the game font to catch wide lines.

## Follow a single jump

Start with `make run`. Toggle **F3** and change `gravity` or `jump_speed`.
Pause with **P** and press **.** to see a single tick at a time. **F4** marks
solid sides, one-way tops, hazards, enemies, pickups and the active spell.
[Practice](saves.md) keeps your tuning experiments out of the campaign save.
To change a default, set it in `Tuning::default` in
[movement.rs](../game/src/movement.rs). **F8** starts a fresh replay with
the default tuning. **Shift** runs four ordinary ticks per replay step, with
fresh input on each tick. While paused, **.** still advances a single tick.
Press **F8** again to take over at the current location.

The viewport covers 480 × 270 units. At 1920 × 1080, one game unit spans
four display pixels. Resizing the window leaves jump distances unchanged.

The [client](../game/src/controls.rs) translates a button press into `Input`.
Once per simulation tick, [`Game::step`](../game/src/sim.rs) passes it to
[`Player::advance`](../game/src/movement.rs). At 60 ticks per second, pressing
jump gives an upward speed of 340 units per second. Gravity removes about
12.67 units per second of that speed every tick. After movement the game
checks for Buddy, collects loot, marks a newly unlocked door, resolves spells
and checks for damage before allowing the player through the door.

| Tweak | Where | What to watch for |
| --- | --- | --- |
| Increase `jump_speed` | `Tuning::default` | Higher apex and more horizontal travel |
| Increase `gravity` | `Tuning::default` | Shorter hops and quicker falls |
| Increase `run_speed` | `Tuning::default` | Longer jumps with less time to react |
| Change the short jump | `Player::advance` | Releasing jump caps upward speed at 45% of takeoff speed |
| Change input forgiveness | `COYOTE_TICKS`, `BUFFER_TICKS` | Six ticks to jump after leaving an edge, eight ticks to remember an early press |

A held jump from rest rises about 73 units. At full running speed you travel
about 128 units before returning to the same height. Put the next ledge closer
if it is higher. To wall jump, brush a solid side while airborne and press jump
again. You slide down at up to 72 units per second and kick off away from the
wall. The game briefly locks steering so holding towards the wall still works.

Hold **S** before moving to sneak. Half stick deflection slows the footwork
along with your movement. Stop or press against a solid wall to stay in a
planted crouch. Press **S** at speed for a 31-tick slide, then keep holding
down and forward to carry on low. Both characters can slip under an arc.
See [the Sneak drawing notes](sprites.md#sneak) for the footwork.

A mushroom is a `spring` platform. Jump onto its cap and land from above to
take off again at 1.36 times the ordinary jump speed. This can reach shelves
more than 100 units above the cap. Hold **S** on landing to stay on it.
With Richie, holding **S** before takeoff avoids an accidental slam. A fresh
press in the air starts his dive, which also prevents a bounce on landing.

Movement lives in the simulation. Keep the client's update focused on drawing
that position. Moving the player a second time using the display frame rate
would give different jumps on different screens.

## Passing timed obstacles

Watch for two drops and listen for two soft plinks. The tap's amber light
turns blue as it opens. Only the water column can hurt you. Wait for the
last splash to disappear and the green lights to come on before crossing.

| Warning | Running | Clear |
| --- | --- | --- |
| ![Two warning drops](tap-warning.png) | ![Running kitchen tap](tap-flow.png) | ![Dry crossing](tap-safe.png) |

In the lounge, watch the spark slide back and forth along the violet rail.
Duck below its path, slide through it or wait for it to move away.

![Rail spark in the lounge](rail.png)

Press **F4** to check the red damage boundaries. **P** holds everything in
place. Press **.** to move it forward by one tick. A save at that point restores the
same location and phase. A doorway retry resets the clock. A flag retry keeps it running.

| Spark in motion | Full water column |
| --- | --- |
| ![Red box around the spark](rail-bounds.png) | ![Red box around flowing water](tap-bounds.png) |

After a native and web replay, `make check-crossings` finds the four red
edges in each screenshot and checks their size and height against the room.
It runs automatically at the end of `make verify`.

### Tuning cycles

Use a timed `kind` in a room’s `hazards` list. For example, the kitchen
uses the following settings. All times are 60 Hz simulation ticks.

```json
{
  "kind": { "tap": { "warning": 42, "flow": 44, "edge": 6, "dry": 102, "offset": 0 } },
  "x": 763, "y": 36, "w": 24, "h": 160
}
```

The full area runs from the floor at `y` to the nozzle at `y + h`. The
warning takes 42 ticks. The first six ticks of flow fill the column from
above. The last six ticks of water after shutoff fall to the floor. The
next 102 ticks are dry. The complete cycle takes 194 ticks, just over three seconds.

For a rail use `{"rail":{"travel":36,"ticks":48,"offset":0}}` as its
`kind`. Set the spark rectangle at the left end. It travels 36 units to
the right in 48 ticks, then reverses for the same duration. Only the
moving rectangle does damage. Keep both ends clear of the exit.

An offset starts the obstacle partway through its cycle. Keep it smaller
than the full period. [Hazard timing](../game/src/hazard.rs) drives
the drawing, F4 boundaries and contact from the same frame. Run
`make sim-test` for [cycle checks](../game/tests/hazards.rs), then
`make verify` to exercise the crossings on both clients.

The [patrol editor](enemies.md) hatches the whole track and water column.
Enemy routes leave that space clear even during the dry interval.
The player can safely use the parts that have no active water or spark.

## Bathroom and Balcony

In the [Bathroom](../game/levels/bathroom.json), follow the soap dishes
and folded towels. Count two warning drops, wait for the stream to stop and
run through. Halfway across, the two showers start at different times.
There is a dry gap between them. The higher shelves can also take you over the water.

On the [Balcony](../game/levels/balcony.json), twelve planters sway under
their fixed hooks. Land near the centre, let a basket carry you to the edge,
then jump toward the next one. The Balcony door leads straight to the
Bedroom in Lucid Dream. Like any doorway, it restores your hearts. You
keep the same leader, your nugs and Buddy if you woke him.

| Room | Mac | WebGL |
| --- | --- | --- |
| Bathroom | [Folded towels](bathroom.png) | [Soap dishes](web-bathroom.png) |
| Balcony | [First planter](balcony.png) | [Crossing the deck](web-balcony.png) |

## Lucid Dream

Compare the [two stages](dream.png). The clock faces, jellyfish and
saucers all carry you. Watch them for a full swing before jumping.
Gravity and the controls stay the same, even with water overhead.

| Visit | What to try | Capture |
| --- | --- | --- |
| 2·1 Bedroom · [Clockwork](../game/levels/clockwork.json) | Ride the clock faces towards the second star. Duck under the spark after Cuckoo loft. | [Mac](clockwork.png) |
| 2·2 Lounge · [Vinyl](../game/levels/vinyl.json) | Let the first mushroom bounce you towards Side B. Look for the first star just past its landing. | [WebGL](web-vinyl.png) |
| 2·3 Kitchen · [Kettle](../game/levels/kettle.json) | Wait out the first tap. The two near the middle run on different cycles. Check the second before leaving the gap. | [WebGL](web-kettle.png) |
| 2·4 Bathroom · [Lagoon](../game/levels/lagoon.json) | At the second star, jump from the marked ledge onto Inverted sea to pass over a tap. | [Mac](lagoon.png) |
| 2·5 Balcony · [Orbit](../game/levels/orbit.json) | Duck under the spark, bounce towards the saucers and look for the last star beyond Spore shower. Walk out for the [ending](web-won.png). | [Mac](orbit.png) |

From the Bathroom onwards, the [input checks](../game/tests/rooms.rs)
visit each reward position, including hearts that stay put at full health.
They try short detours from the low and high paths while the enemies
keep moving.

## Take the high road

A teal arrow marks a takeoff. Hold **W** while running right to catch
the next ledge. Follow the arch of nugs up to a folded flag and open its
chest. A check appears on the raised flag. Follow the descending nugs and
the landing marker to rejoin the lower path. Both routes lead to the same
three stars. You can finish with either hero.

| Room | First climb | Second climb |
| --- | --- | --- |
| Bedroom | **The book ladder** rises in three jumps to a spare heart. | **Moonlit library** puts a magnet high above the short route. |
| Lounge | **Over the sofa** starts with a narrow cushion. Take the magnet down the other side. | **Patchwork ridge** offers a heart and a way over the sliding spark. |
| Kitchen | **Spice rack** takes eight handles to cross, with a heart on the highest one. | **Brass express** uses five handles and a magnet for a quick crossing. |
| Bathroom | **Vanity lights** climbs past the taps to a heart. | **Linen ladder** leads to a magnet above the laundry. |
| Balcony | **Washing line** rises above the planters to a magnet. | **The night garden** leads to a heart on a high bamboo shelf. |
| Clockwork | **Minute hand** starts just after the first star. Take the magnet. | **Cuckoo loft** has a heart beside the flag at Y = 402. |
| Vinyl | **Side B** leads to a heart above the cushions. | **Bass line** offers a magnet after the second star. |
| Kettle | **Sugar spiral** takes you over the second tap to a magnet. | **Cloud nine** gives you a heart before the last tap. |
| Lagoon | **Pearl diver** has a heart before the first star. | **Inverted sea** has a magnet on the highest flag ledge. |
| Orbit | **The other moon** leads to a magnet above the saucers. | **Spore shower** gives you a heart before the last star. |

![Native and WebGL views of a takeoff, midair swap and descent in the Lounge](climb-small.png)

Press **R** to return to the last raised flag in this room with full
hearts. You keep your leader, Buddy, collected stars, held nugs, opened
chests, enemy progress and the room clock. Loose drops, spells and timed
powers expire. Before the first flag, retrying starts the room afresh at
the door. [Continue](saves.md) resumes the exact saved tick during play.

![A checkpoint chest at 1080p on native and WebGL](climb-large.png)

### Author and test a climb

Open the [patrol editor](enemies.md) and choose **Fit climb** to inspect
the ledges and their position relative to the hazards and enemies.
Edit the room's `routes` array in [levels](../game/levels). Set
`height` to leave room above the highest jump. The camera starts rising
above Y = 166, looks down during a fall and stops at the room limits.

![Offline editor framing a climb and its three landmarks](paths-climb.png)

- Choose a unique name up to 22 characters. Put `entry` and `landing`
  on fixed platforms on the main route. Avoid springs and moving rides.
  All three landmarks refer to the centre of the player's feet. Leave room
  for a standing player along the entire sweep of any nearby moving hazard.
- Order the one-way `platforms` from left to right. Use a maximum gap of
  78, a rise of at most 65 and a drop of at most 90. The gap to the
  final landing can be up to 112. Leave at least 104 above `checkpoint`.
- Put a single chest in `rewards` exactly 12 above the checkpoint.
  Keep stars on the main route. Supply `trails` in the same format as
  the room. The loader appends these rewards after the original pickups.
- Run `make sim-test` to check the data, all four pairs of route choices
  per leader, a missed jump on each climb, retries and saves at height.
  Update the [replay](../game/tests/route/mod.rs) if a jump has moved.
  Use **F8** to watch it and press **F8** again to take over.
- Run `make test-paths test-climbs test-web preview-climbs` for these
  images. Both clients resume the same [gameplay snapshot](../game/tests/route/climb.rs).
  The comparison reads five full frames at each size before cropping the
  1080p detail. `make verify` includes `make check-climbs`.

## Rearrange furniture and stars

All ten layouts span 4,800 logical units. Check the level’s `height` before
moving a high ledge. Ceilings range from 500 to 588. The camera shows
480 by 270, so a room covers ten screen widths. Five illustrated panels
form the back wall. Level coordinates start at the bottom left. X increases
rightwards and Y increases upwards. The spawn at X = 65 and exit at
X = 4744 sit on the floor at Y = 36. The [backdrop drawings](scenery.md)
measure Y downwards instead.

Each entry in `platforms` uses its bottom-left corner and size. For example, the
bedroom bookshelf has a landing surface at Y = 116 + 10 = 126.

```json
{ "kind": "shelf", "x": 291, "y": 116, "w": 98, "h": 10, "solid": false }
```

- Use `books`, `box`, `cushion`, `table`, `shelf`, `spring`, `bookstep`,
  `stitch`, `handle`, `dish`, `towel`, `terracotta` or `bamboo`. A solid
  platform starts on the floor and blocks movement from the sides. A one-way
  platform with `solid` set to `false` catches a player falling through its top.
- To sway a one-way platform, set its `kind` to
  `{"planter":{"swing":16,"ticks":84,"offset":4}}`. The left edge moves
  between X − 16 and X + 16, taking 84 ticks each way, four ticks into the
  first leg at spawn. Keep twice the swing smaller than the platform width
  and allow at least three ticks per unit of swing. Use an offset smaller
  than the full cycle. Keep both turnarounds clear of walls, hazards and
  neighbouring landings. The [path editor](enemies.md) shows the full sweep.
  The optional `rides` map in [stages.json](../game/stages.json) sets the
  sprite for that level. The clock face, jellyfish and saucer all use the
  same `planter` movement and collision rules.
- Add a `spill`, `steam` or `arc` rectangle to `hazards` with the same four
  dimensions and omit `solid`. Leave 15 or 16 units of clearance under an arc.
  The standing player is 24 units tall and ducking reduces that to 13.
  Contact costs one heart and grants 80 ticks of protection.
- Place three `star` entries in `pickups`, one in each third of the room.
  Use centre coordinates and leave about 25 units between a platform and a
  star. Leave a way back for any missed stars. A `heart` stays put until
  someone needs healing.
- The final star records `unlocked_at` once so the door can animate. Leave on
  foot at floor height. The next room starts at full health with the same
  leader, Buddy if awake and the nuggets you carried through. A doorway
  retry restores the entry nug count, enemies and loot. Each room has
  its own flags. Both retrying and crossing a door clear temporary powers.

## Draw a trail and place treasure

Add a row to `trails` in the bedroom. This example draws five nuggets between
(865, 70) and (945, 92), with the middle nugget 15 units above the line
between them.

```json
{ "x": 865, "y": 70, "count": 5, "spacing": 20, "arc": 15, "rise": 22 }
```

`count` includes both endpoints and must be at least two. Horizontal
`spacing` is at least 11. Use a negative `rise` to suggest a descent.
Omitting `rise` and `arc` gives a flat row. [`Room::load`](../game/src/level.rs)
turns each trail into individual `nug` pickups before checking room bounds.
You can also add single nuggets directly to `pickups`.

[loot.rs](../game/src/loot.rs) handles three related rules.

- Taking damage scatters all carried nuggets. Up to 24 bouncing objects share
  their full value. Collection resumes after 32 ticks. Drops expire after
  390 ticks, or 6.5 seconds. Losing nuggets leaves collected stars intact.
- A `magnet` draws in nearby nuggets for eight seconds, including recoverable
  drops. Its range is 96 units. Stars and hearts stay where you put them.
- A `chest` opens on contact and powers spells for 12 seconds. Another chest
  refreshes the timer. To change these durations, edit `MAGNET_TICKS` or
  `POWER_TICKS`. Each second takes 60 ticks.

## Change a spell or effect

Look at [combat.rs](../game/src/combat.rs). A cast starts with an 11-tick
counter. When it counts down to `RELEASE_TICK`, the shot leaves the hand.
Switching before release cancels that cast. After release, the projectile
keeps its spell and power even after a switch or the chest timer expires.
Each hero normally waits 54 ticks (0.9 seconds) between casts. A charged
cast takes 32 ticks (about 0.53 seconds) to recharge. Both directions of
Iulia's missile use the same meter. Opening a chest affects casts from
that tick onward. A shot already winding up keeps its original power and
timer. See [movement.rs](../game/src/movement.rs) for the two durations
and [melee.rs](../game/src/melee.rs) for contact bounds and recoil.

- Richie's die arcs under gravity, bounces and bursts on impact or expiry.
  Change `blast_radius` in the inspector to test the area of effect. A powered
  die can bounce a second time and its burst reaches 50% farther.
- Iulia's missiles travel on one axis and pass through one-way platforms.
  Solid furniture stops them. A powered missile can pierce multiple enemies.
- Richie's slam clears enemies along his dive and within `SLAM_RADIUS` on
  landing. Contact with a hazard still hurts.

`Game::fight` resolves hits before enemy contact. Each shot stores seven past
positions for its trail. Short-lived `Impact` records carry an `Effect`, a
position, a radius and an age. For a new effect, create its record when the
event happens, select the drawing in [effects.rs](../game/src/effects.rs) and
check both its start and expiry in a simulation test. See [sprites](sprites.md)
for drawing and timing a clip.

## Wake Buddy

The optional `buddy` object in [lounge.json](../game/levels/lounge.json)
sets a resting point in world coordinates. Place it near the centre of the
sofa at the height of the seat. The back wall moves more slowly than the
floor. While perched, Buddy shares its scroll correction in
[draw.rs](../game/src/draw.rs).

A new cast within 138 units horizontally and 104 vertically wakes Buddy.
Edit `Game::can_wake_buddy` in `sim.rs` for the trigger and `Game::collect`
in `loot.rs` for the one-heart bonus on stars. He stays with you through
retries and doors, including the one into Lucid Dream. Only the After Dark
Lounge has his perch. A fresh practice run in Vinyl starts without Buddy.

Try a swap to make Buddy spin or a slide to send him dashing.
He puffs out his cheeks when you take a hit and relaxes again.
The movement and damage rules are the same either way.

You can finish both stages without Buddy. His position and reactions live
in [animation.rs](../game/src/animation.rs). Test the rule with
`make sim-test ARGS=buddy` and the visuals with `make test-native`.
Inspect `logs/native-sofa.png`, `logs/native-buddy.png` and
`logs/native-kitchen.png`. The replay depends on a cast near his perch.

## Add a room

Start by changing one visit. To move a clock face in the dream Bedroom,
edit [clockwork.json](../game/levels/clockwork.json) and keep its `name`
as `Clockwork`. Use `make sim-test`, then `make run` and practise
**Bedroom · Clockwork**. The first Bedroom still uses `bedroom.json`.

[stages.json](../game/stages.json) sets the campaign order. Each stage
has one visit per physical room in the same order. The first stage supplies
the physical names. [Location](../game/src/level.rs) splits a zero-based
save index into a stage and a room. For example, index 7 means the third
room in the second stage, **Kitchen · Kettle**.

To extend the campaign, append a complete stage. Inserting a room in the
middle changes the meaning of existing saves.

1. Give the stage a unique lowercase alphabetic `id`, a unique `name` up
   to 16 characters and five new lowercase room keys. For each key create
   a [level](../game/levels) with a unique `name` that lowercases to the
   key. Keep the filename and scene key identical, apart from `.json`.
2. Add each level name to [dialogue.json](../game/dialogue.json) and
   [encounters.json](../game/encounters.json). In
   [visitors.json](../game/visitors.json) add a roster under the stage ID
   and a `rooms` entry for each visit. For example, the dream Kitchen
   uses `stages.dream.rooms.Kettle`. Check [patrols](enemies.md) against
   the new platforms and hazards.
3. Draw five panels per key. [rooms.mjs](../game/art/rooms.mjs) delegates
   the dream layouts to [dream.mjs](../game/art/dream.mjs). For `kettle`
   the remaining panels are `kettle-2` through `kettle-5`. Both
   [layout.mjs](../game/art/layout.mjs) and [build.rs](../game/build.rs)
   read the stage list. Run `make art manifest` after changing scenes or
   props. For the current two stages, `make preview-dream` compares the
   first panels.
4. Add the next zero-based indices to [the replay](../game/tests/route/mod.rs).
   Its three lists specify jumps, casts and down presses. For example,
   `(82., 227.)` requests a jump from the Bedroom books at X = 227.
   Casts use X alone. Each down interval has a start and end X. The
   planner also reads climb signs, checks for dry crossings and strikes
   nearby enemies in Lucid Dream. Keep both the high and low paths open.
5. Keep a [fixture](../game/tests/fixtures) of the previous victory. Teach
   [the save reader](../game/src/save.rs) to cross that former final door
   only after validating the entire file. A completed Kitchen from v0.1.16
   resumes in the Bathroom. A completed Balcony from v0.1.17 resumes in
   Clockwork. An unfinished run stays in its saved room.
6. Run `make sim-test` and try the route. The [playthrough](../game/tests/playthrough.rs)
   checks a clean run, a swap, a fight and a hazard crossing in every
   room. Update the stage count and labels in the victory screen,
   [editor tests](../game/art/test-routes.mjs) and preview scripts. Extend
   the [desktop](../game/tools/smoke.py) and [browser](../game/art/test-web.mjs)
   replays and [frame checks](../game/art/check-frames.mjs), then run
   `make verify`. Compare captures such as `logs/native-clockwork.png`
   and `logs/web-clockwork.png`. Use `make preview-stages` to refresh
   the picker, dream rooms and ending after the two replays.

## Add an enemy

To add another patrol, place an entry in the level's `enemies` array. This moth
sweeps from X = 380 to X = 440 above the floor.

```json
{ "kind": "moth", "x": 410, "y": 74, "range": 30 }
```

For an unassigned enemy, `x` is the centre of the patrol. `range` is the
distance travelled either way.
`y` is the lowest point of the enemy's feet. A `bunny` pauses between hops.
A `moth` flies continuously. A `wisp` follows a slower, taller arc so the
player can slip underneath or use an upward missile. Keep patrols clear
of solid objects and leave an escape route.

For a longer route or a reaction, assign the spawn under its level
name in [encounters.json](../game/encounters.json). For the dream Lounge,
choose `Vinyl`. Run `make paths` to preview the route. The
[route guide](enemies.md) covers waits, responses, priorities, debug
colours, movement limits and how to check an exported file.

For a new species, add a variant to `EnemyKind` in `level.rs`. Add its motion in
`Enemy::advance` and collision height in `EnemyKind::height` in `sim.rs`. The current
motion tuple means cycle length in ticks, moving ticks, rise in units and
speed in units per second. A fluttering beetle could start at
`(48, 48, 8.0, 60.0)`. Budget for the body height plus rise in
`Room::validate`. Wisps use 60 units and the other species use 36.

To animate the beetle, add this entry to `characters` in
[layout.mjs](../game/art/layout.mjs) and put `'beetle'` into the `actors`
list for the `pests` group. The four holds below produce four drawings.

```js
{ id:'beetle', name:'Beetle', role:'enemy', actions:{fly:[6,6,6,6]} }
```

Add a drawing function to [actors.mjs](../game/art/actors.mjs), then dispatch
`actor.id === 'beetle'` to the function in the frame lookup. The `fly` action
already loops. Run `make sprites manifest`. In [draw.rs](../game/src/draw.rs)
select `crate::atlas::beetle::FLY.frame(g.tick)` in the `EnemyKind` match.
Use an existing graphic for a quick behaviour experiment. Include the new
enemy in a room and test its patrol bounds, contact damage and spell response.

## Add a stat

Use `Tuning` for a configurable rule and `Player` for state that changes during
play. For example, to make the wall slide speed adjustable, add
`pub wall_slide_speed: f32` to `Tuning` and initialise it to `72.0` in its default.
Pass `tuning` into `move_vertically` in place of the single gravity value. The
first few lines of its body become

```rust
self.vy -= tuning.gravity * DT;
if self.wall != 0 && !self.slamming {
    self.vy = self.vy.max(-tuning.wall_slide_speed);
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
without launching Bevy. To focus on one behaviour, run
`make sim-test ARGS="--test adventure"`, `make sim-test ARGS="--test spells"`
or `make sim-test ARGS="--test loot"`. Run `make check` for the complete gate
and `make verify` after gameplay or artwork changes. Inspect the native and
browser captures under `logs/`.
