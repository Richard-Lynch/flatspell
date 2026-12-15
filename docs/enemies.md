# Enemy routes and reactions

A gold **!** over a dust bunny gives you time to jump. A pouncer aims at
the spot where it first saw you. A sentry can adjust its aim. A mint **!**
means a moth has spotted a spell. Aim again once it settles. A rose **!**
warns of a wisp’s next move. Break its line of sight behind solid furniture
if it gives chase. The Kitchen wisp can also dodge a spell.

| The Bedroom bunny loads a hop | A wisp follows the leader | A Kitchen moth banks away from a die |
| --- | --- | --- |
| ![Bunny crouching below a gold warning](enemy-warn.png) | ![Wisp chasing Iulia over the books](enemy-hunt.png) | ![Moth moving below the path of a die](enemy-dodge.png) |

**F8** plays both stages with normal inputs. Hold **Shift** for 4× speed,
release it to watch an approach and press **F8** again to take over.
**F3** shows the closest assigned enemy, its current state and target
coordinates. **F4** shows each visible actor's state above it, mint squares
at the authored stops, gold dots along its next leg and a red cross on the
goal. Pause with **P** and press **.** for one tick at a time.

## Edit a route offline

Run `make paths` and open `data/routes/index.html`. The file works
offline. It contains its own sprites, level geometry and checked playback.

The room list groups 35 patrols and 20 optional climbs by stage.
**After Dark** has 19 patrols. For **Lucid Dream**, select the second
version of a room, such as **Bedroom · Clockwork**. Each visit has
its own stops and hazards.

The editor reserves the full swing of each moving platform, including the
Balcony planters, Clockwork dials, Lagoon jellyfish and Orbit saucers.
Leave the whole sweep clear. A bunny needs a fixed landing. Keep flights
clear of water columns and spark tracks even when the way looks dry.

Select a climb in the second toolbar and press **Fit climb** to see the
whole detour. **Entry**, **Checkpoint** and **Landing** centre the
corresponding landmarks. Use **Fit path** to return to the patrol. The
fields, pointer and import use the room’s ceiling. Leave space for the
enemy’s head and the peak of a hop. The Rust validator checks both.

![The Lounge sentry hopping onto the box, with its two stops and waits](paths.png)

1. Choose **Lounge** and **cushion-steps**. Press **Play** or drag the time
   slider. The bunny waits twelve ticks at the start and forty-six at the top.
2. Drag the second stop or change its numbers. The first stop stays at
   the spawn. Drag the grid to pan. Use **Fit path** to centre the route.
3. Choose **Reverse** to visit the stops in reverse order on the way back.
   **Loop** returns directly from the last stop to the first. Add or delete
   points, change speed or change a wait. **Undo** restores a previous edit.
4. A dashed line after an edit estimates direct travel. **Export JSON** saves
   the entire book, including other rooms, profiles and overrides. Test the
   downloaded copy against the real solver before using it.

```sh
make check-paths FILE="$HOME/Downloads/encounters.json"
make paths FILE="$HOME/Downloads/encounters.json"
```

Reload the editor for the solid line showing the checked path. Use
**Import** to continue a previous export. When ready, replace
[`game/encounters.json`](../game/encounters.json) in your feature worktree.
Run `make sim-test` and `make verify` before shipping. The editor runs
locally and never writes a deployed game or a player's save.

### Follow a dream moth

Choose **Bedroom · Clockwork** and **dial-1**. The moth waits 12 ticks
at (362, 219), flies right to (390, 209), then rises to (368, 238).
Its fourth stop is (334, 224). Scrub past that point to see it retrace
the path. Compare **Balcony · Orbit** and **moons-4**. That patrol
loops directly back to its start.

All 16 named dream patrols use the `silk` moth profile. In play, an
incoming spell can interrupt the patrol. The moth gives 13 ticks of
warning before trying to dodge. The editor shows the uninterrupted
path. To see an interruption, practise a room and cast towards the moth.

| Visit | Patrol names |
| --- | --- |
| Bedroom · Clockwork | `dial-1` to `dial-3` |
| Lounge · Vinyl | `beat-1` to `beat-3` |
| Kitchen · Kettle | `sugar-1` to `sugar-3` |
| Bathroom · Lagoon | `tide-1` to `tide-3` |
| Balcony · Orbit | `moons-1` to `moons-4` |

## Author a new patrol

Place a [regular spawn](gameplay.md#add-an-enemy) in the room first. Leaving it
unassigned keeps the original short patrol. Give a selected spawn a named
path and a profile under its level name in
[encounters.json](../game/encounters.json). For example,
`rooms.Clockwork.actors[0]` refers to the first moth in
[clockwork.json](../game/levels/clockwork.json). The original Bedroom
has its own `rooms.Bedroom` entry. This excerpt describes the After Dark
Lounge box.

```json
{
  "paths": {
    "cushion-steps": {
      "mode": "reverse",
      "speed": 62,
      "points": [
        { "x": 608, "y": 36, "wait": 12 },
        { "x": 704, "y": 94, "wait": 46 }
      ]
    }
  },
  "actors": [
    {
      "spawn": 2,
      "profile": "sentry",
      "path": "cushion-steps",
      "tuning": { "leash": 185, "rise": 78, "span": 145 }
    }
  ]
}
```

`spawn` starts at zero and refers to the room's original enemy list.
Each assigned enemy owns a path with 2–32 distinct consecutive stops.
Use level units measured at the centre of the feet, with Y increasing
upwards. Patrol speed is 8–144 units per second. A wait is 0–600 ticks
and defaults to zero. One second is 60 ticks. Include the starting stop once.
The checker follows every leg in both directions for a reversing path.
A drop that strands the bunny fails the return check.

## Tune decisions

Choose `pouncer`, `sentry`, `silk`, `lantern` or `drifter` as a starting
profile. The kind must match the spawn. Set individual fields on an actor's
`tuning` object to override the profile locally. A `rules` override replaces
the whole list. Empty rules give a path-only patrol.

| Field | Range | What it changes |
| --- | --- | --- |
| `sight` | 24–360 | Detection radius for the leader or an incoming spell |
| `leash` | 24–480 | Maximum horizontal distance from spawn, including patrol and detours |
| `speed` | 12–210 | Movement per second during a chase, pounce or dodge |
| `alert_ticks` | 12–120 | Time in the warning pose before reacting |
| `forget_ticks` | 1–240 | Grace time without sight of the leader |
| `max_chase` | 12–600 | Chase duration before recovery. A committed jump finishes first |
| `recover_ticks` | 6–240 | Pause before moving back to the route |
| `cooldown` | 6–600 | Ticks on patrol before another warning |
| `refresh` | 4–90 | Ticks between refreshed targets or retries after an obstruction |
| `budget` | 1–192 | Maximum search expansions per decision, including the start |
| `rise`, `span`, `drop` | 0–125, 0–220, 0–160 | Bunny lift and climb, horizontal jump distance and downward reach |
| `hop`, `dodge` | 4–96, 8–110 | Pounce lift on flat ground and distance perpendicular to a spell |

Each rule has a trigger, an action and a unique integer priority from 0 to
255. The largest matching priority wins. An `approach` can start a
`pursue` action for any species or a committed `pounce` for a bunny.
A `projectile` can trigger `dodge` for a moth or wisp. The Kitchen's
`dishwater` wisp prioritises dodging over chasing. Each warning has a
[distinct sound](audio.md) controlled by the Effects switch.

The [planner](../game/src/navigation.rs) first tries the direct leg. When
blocked it searches a bounded set of takeoff, landing or corner points
with A*. It checks the full swept body along the line or parabola. Bunnies
can rise through a one-way shelf and must land on top when descending.
Flying enemies need space around the whole shelf. A tight gap or a low
budget may prevent a route even when a different curve could fit. Use
a closer stop or a more generous budget. A blocked actor waits and tries
again. It never snaps to the goal. A swap keeps the same physical target.

Saves from before the introduction of enemy reactions keep their original
patrols until a fresh room entry. A flag retry preserves the current visit.
New saves preserve the leg, progress, wait, action, target and recovery
clocks. The same validation runs on desktop, WebAssembly and the optional
local save service.

## Reproduce the checks

| Command | Result |
| --- | --- |
| `make test-paths` | Playwright checks both stages, every patrol and climb, platform sweeps, edits, undo and import/export |
| `make trace-enemies` | Print warning and damage ticks during the input-only playthrough |
| `make time-enemies` | Measure 6,000 headless Kitchen steps after 600 warm-up ticks, including 32 extra actors |
| `make replay-alerts` | Write the ordered samples from the headless playthrough to `logs/encounter-replay.txt` |
| `make test-native test-web` | Compare enemy state with that playthrough at each warning and every 120 ticks across all ten visits. Check the three warning sounds in Chrome |
| `make preview-enemies` | Rebuild the four screenshots in this guide from the editor and the native game |

The stress test measures simulation work only. The desktop smoke log
reports offscreen render intervals. The browser log reports animation-frame
intervals during the Kitchen replay. Both smoke runs use normal speed
through the Kitchen and hold Shift from the Bathroom onwards. Each tick
still runs the same enemy decisions. Render timings include display
scheduling and screenshot overhead.
