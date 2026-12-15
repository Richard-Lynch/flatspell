# Five more minutes

**New game** starts a ten-shot scene in the Bedroom. **Watch intro** plays it
from the title screen and takes you back there. You can watch before your
first run. Both save slots stay as they were.

| In the opening | Keyboard | Controller |
| --- | --- | --- |
| Advance one line | Enter or Space | Bottom face button |
| Skip to play or back to the title | Escape | Right face button |
| Pause or resume | P | Start |
| Switch between still shots and animation | R | Left face button |

You can click or tap the buttons, too. No line has a time limit. While paused,
Next resumes the same line. Audio is optional. The browser starts in still
mode when you request reduced motion in your system settings. For a still
desktop launch, use `FLATSPELL_REDUCE_MOTION=1 make run`.

### Storyboard

| Shot | On screen |
| --- | --- |
| [1 · Bedside](intro.png) | A bedside alarm rings under a moon in a nightcap. |
| [2 · Snooze](intro-snooze.png) | A spark taps the clock. The moon shuts its eyes, the room dims and the pair lean in. |
| [3 · Melt](intro-melt.png) | The clock slumps, then the mushroom steals the duvet. |
| 4 · Roll | A stray ember lands on the wishing die. |
| 5 · Wish | Iulia asks Richie to come closer. |
| [6 · Tiny](intro-small.png) | The die hits the shelf. The camera moves in as the two shrink. |
| [7 · Duck](intro-duck.png) | Give the question a moment before a duck strolls in upside down. |
| 8 · Ceiling | The pair look up. The duck overtakes them. |
| 9 · Kitchen | They picture a second die and a very big breakfast. |
| [10 · Stars](intro-stars.png) | Three stars lead to the door. [Control passes to the player](intro-play.png) as the curtains part. |

## Edit and preview a shot

1. Open [opening.json](../game/opening.json). The order of `beats` is the
   shooting order. Each has a unique lowercase `id`. The `line` uses the same
   speaker and short rows as [room conversations](gameplay.md#talk-to-each-other).
   The font test measures each line, including punctuation.
2. Pick a `shot` from the storyboard, using its lowercase name. The
   [renderer](../game/src/menu_view/intro.rs) cues the [moon and alarm](../game/art/sky.mjs)
   and the [mushroom and duck](../game/art/sleepover.mjs) from the same clips as
   **Effects → Five more minutes** in the art book. Edit the vector source,
   then run `make art` to regenerate the sheets, manifest and book. Use the
   character's own animation timings in `poses`, Richie first and Iulia second.
   The current choices are `idle`, `wave`, `look` and `cheer`.
3. Change `stage.zoom` to push in on the lamp. `pan` moves the set left.
   `size` is the size of each actor's square in the 480 × 270 playfield.
   `centres` anchors their feet horizontally. Keep the lamp base, the feet
   and the shelf aligned. `ticks` sets how long the transition takes at
   60 ticks per second. The final view holds until the next press. Still shots
   use the final stage and prop poses with the idle clock held at zero.
4. Use `make run` and choose **Watch intro**. Run `make preview-intro` to
   capture just the scene as `logs/native-intro-*.png` and assemble a
   storyboard at `logs/intro-board.png`. Run `make preview` to refresh the
   linked previews.
   Use `make test-web` for Chrome and `make test-app` for the packaged Mac build.
   Check both the entrance and the held pose after moving an actor.

The build validates speakers, room references, poses, IDs, timing, camera
bounds and caption limits. Native and browser tests compare the illustration
above each caption, using the shot count and timings in the script.
A fresh animated start has a 26-tick wipe. Skipping,
using stills or returning to the title bypasses it.

### Entry and save behaviour

The `triggers` object enables `new_game` and `title_replay`. With `skip_seen`
enabled, the first Bedroom checkpoint serves as the seen flag. New game writes
it before the first line. Closing the app or tab during the scene and choosing
Continue starts at that checkpoint. No extra save field is required. Choosing
to start over still asks for confirmation before replacing a campaign.

Turning off `skip_seen` lets a zero-tick Bedroom checkpoint play the opening
on Continue. A game already in motion still resumes immediately. Retrying,
practising, restoring an imported run and watching the automated route all
bypass the scene. The [first jump](intro-play.png) starts the first of ten
[room visits](gameplay.md#play-the-route).

## Story arc

A snooze spell puts the moon to bed. Ash lands on a wishing die just
as Iulia asks Richie to come a little closer. Now they’re an inch tall,
with another die in the Kitchen and an upside-down duck for company.
Three stars open each door on the way there.

Press **T** or the left bumper to read what the pair make of each room.
These [conversations](../game/dialogue.json) are optional. They pause
the action and start again from the first line whenever you ask.

### Stage 1 · After Dark

- **Bedroom.** Richie still owes Iulia pancakes. She’s picked out a
  blueberry big enough to have a shady side.
- **Lounge.** Richie lost a twenty-sided die under the sofa in March.
  Iulia suggests rolling it. If they roll a one, they’ll be walking home
  on a smaller carpet. [Wake Brush Buddy](gameplay.md#wake-buddy) with
  a spell and talk again to find out what blinked in Richie’s beard.
- **Kitchen.** Richie has a grain of rice and plans to make risotto.
  They disagree about what to do with the rope.
- **Bathroom.** Richie talks through his coding problems with the bath
  duck. Iulia volunteers the duck for the next one about servers.
- **Balcony.** Richie sees the whole city. Iulia sees her basil. It’s
  the first time in six months he’s called it basil.

### Stage 2 · Lucid Dream

The Balcony door opens straight into their Bedroom again. All
[five rooms](gameplay.md#lucid-dream) have changed. Buddy comes
along if he joined in the Lounge.

- **Clockwork.** Richie recognises the alarm clock. Iulia hit snooze
  for five rooms. The mushrooms have been counting too.
- **Vinyl.** The turntable plays backwards. At last Iulia can dance
  the second verse. The needle gets a declaration of love.
- **Kettle.** A steamed dumpling is in orbit. To turn it over, Richie
  suggests waiting half a revolution. The whisk has taken up running.
- **Lagoon.** Richie thinks the duck is upside down. Iulia points out
  that they’re on the ceiling. That explains his hair.
- **Orbit.** A moon grows out of the flowerpot meant for basil. Iulia
  keeps the seeds. Richie remembers the spot he missed.

Walk through the last door for the [ending](web-won.png). Both stages are
clear and Richie still owes Iulia pancakes.

To revisit a conversation, open **Choose room**, switch stages above the
cards and select the matching room. The automatic replay skips all the
dialogue. Press **F8** to take over during the replay, then **T** to talk.
