# A little closer

**New game** starts a six-shot scene in the Bedroom. **Watch intro** plays it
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

[Before the wish](intro.png) · [An inch tall](intro-small.png) ·
[Three stars](intro-stars.png) · [First playable jump](intro-play.png)

## Edit and preview a shot

1. Open [opening.json](../game/opening.json). The order of `beats` is the
   shooting order. Each has a unique lowercase `id`. The `line` uses the same
   speaker and short rows as [room conversations](gameplay.md#talk-to-each-other).
   The font test measures each line, including punctuation.
2. Pick a `shot`. `bedside` establishes the lamp, `roll` brings the die up,
   `wish` adds sparks, `tiny` lands the die, `kitchen` shows the second die
   and `stars` opens a door. Each pose in `poses` uses the matching actor's
   own animation timings. Give Richie the first position and Iulia the second.
   The current choices are `idle`, `wave`, `look` and `cheer`.
3. Change `stage.zoom` to push in on the lamp. `pan` moves the set left.
   `size` is the size of each actor's square in the 480 × 270 playfield.
   `centres` anchors their feet horizontally. Keep the lamp base, the feet
   and the shelf aligned. `ticks` sets how long the transition takes at
   60 ticks per second. The final view holds until the next press.
4. Use `make run` and choose **Watch intro**. Run `make preview` to capture
   the before and after, the star cue and the live handoff again. Use
   `make test-web` for Chrome and `make test-app` for the packaged Mac build.
   The originating script, game atlas and renderer are the only scene sources.

The build validates speakers, room references, poses, IDs, timing, camera
bounds and caption limits. Keep a distinct first shot, a `tiny` shot and a
`stars` shot for the automated before-and-after checks. The test finds these
shots by name when dialogue is inserted between them.

### Entry and save behaviour

The `triggers` object enables `new_game` and `title_replay`. With `skip_seen`
enabled, the first Bedroom checkpoint serves as the seen flag. New game writes
it before the first line. Closing the app or tab during the scene and choosing
Continue starts at that checkpoint. No extra save field is required. Choosing
to start over still asks for confirmation before replacing a campaign.

Turning off `skip_seen` lets a zero-tick Bedroom checkpoint play the opening
on Continue. A game already in motion still resumes immediately. Retrying,
practising, restoring an imported run and watching the automated route all
bypass the scene. The [first jump](intro-play.png) is the handoff point for
[the guided tutorial](https://github.com/Richard-Lynch/flatspell/issues/28).

## Story arc

The opening and the optional conversations are playable. The following beats
outline where to take the rest of the story.

- **Bedroom.** Richie owes Iulia pancakes. A fleck of ash falls on a wishing
  die just as she asks to get a little closer. The first three stars unlock
  the door. A blueberry big enough to cast shade hints at breakfast to come.
- **Lounge.** The pair recognise a die lost under the sofa in March. Casting
  near his perch wakes Brush Buddy. A trail of flour and one tiny paw print could
  explain why he knows the way to the kitchen. The player can miss the trail
  and still reach the exit. The conversation changes once Buddy joins.
- **Kitchen.** One grain of rice looks like dinner for two. The second wishing
  die sits just out of reach on a recipe book. The third star releases a
  measuring spoon that tips the die into Iulia’s hands. She asks to be
  exactly as tall as she was at breakfast.
- **Bathroom.** Iulia asks about the bath duck. Richie explains how the duck
  helps him debug his code. She has a suggestion for the next server problem.
- **Balcony.** The city lights come on. Richie admires Iulia’s basil for once.
  After the final door the pancake debt is still outstanding.
- **Possible ending.** They’re back at the counter. Richie flips a pancake. It lands
  on the ceiling. Buddy is hanging upside down beside it, perfectly content.
  The apartment has a second set of rules.
- **The next walk.** Follow the upside-down flour trail past the
  [Bathroom and Balcony](https://github.com/Richard-Lynch/flatspell/issues/32).
  In the [next stage](https://github.com/Richard-Lynch/flatspell/issues/33),
  gravity follows the nearest lamp. The familiar five rooms need new routes.

Keep the [die rattle, star chime and Buddy cue](audio.md) tied to real
gameplay actions. In later transitions, leave space at the end of the music
phrase for a response. The text, silhouettes and changes of scale carry the
story when both audio switches are off.
