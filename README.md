<!-- Seeded by template-core: this file is yours. -->
# Flatspell

Two friends share a joint. Now they’re tiny, and the kitchen is a very long
walk away. Climb a stack of books, dodge the glowing spills and cast a spell
at the dust bunnies.
Collect three stars in each room to unlock the next door.

![The bedroom with mushroom lamp, two tiny friends and a stack of books](docs/bedroom.png)

A small, single-player 2.5D platformer built with Rust and Bevy. Switch the lead
at any time. The other character follows your path and you share five hearts.

**Stage 1 · After Dark** runs from Bedroom to Lounge, Kitchen, Bathroom and
Balcony. Dodge five streams of water on the way to the orchids, then ride
the hanging planters above the city.

**Stage 2 · Lucid Dream** starts on the other side of the Balcony. Return
to the same five rooms with new routes, patrols and treasure. Catch a ride
on a melting clock, cross a bath full of jellyfish and hop between flying
saucers to reach the last door.

![Five rooms by night and the same five in a dream](docs/dream.png)

[Choose a stage and room](docs/saves.md#play-a-different-room) to practise
any of the ten routes without changing your campaign.
The rooms span ten screens each. Follow the teal signs for [optional climbs](docs/gameplay.md#take-the-high-road)
or stick to the lower route. Cast near the lounge sofa to wake Brush Buddy.
Once he joins, each star can restore one lost heart.

| [Bathroom](docs/gameplay.md#bathroom-and-balcony) | [Balcony](docs/gameplay.md#bathroom-and-balcony) |
| --- | --- |
| ![Iulia on folded towels beside the bath](docs/bathroom.png) | ![Richie jumping toward a hanging planter in the moonlight](docs/balcony.png) |

## Play

From the checkout root, use GNU Make, Python 3.11+, Node 20+ with npm, curl
and a native compiler. On macOS use the Xcode command line tools. On Ubuntu
run `make linux-setup` first to install the system libraries. Full development
setup uses Docker with Compose. The [setup guide](docs/development.md) covers
a smaller installation and troubleshooting.

```sh
make setup
make run
```

**Native app.** `make app` builds `data/dist/Flatspell.app` on macOS or a
standalone executable in `data/dist/Flatspell/` on Linux.

**Browser.** Run `make serve` and open [localhost](http://127.0.0.1:8040/).
Rust compiles to WebAssembly and Bevy renders to a WebGL 2 canvas. Use
`make web-zip` for a portable static site. Serve the extracted files over HTTP.

For the installed release on this machine, [run the local service](docs/deploy.md#local-game-and-art-book)
with Docker or Python. Open the [game](http://127.0.0.1:8040/) or the
[art book](http://127.0.0.1:8040/art/). Choose **Art book** on the local title screen
and **Play game** in the viewer to switch between them. Both update on deployment.

![Title screen with both friends and Brush Buddy](docs/title.png)

The lower left shows the package version and release number. Open **Release notes**
to browse updates, newest first. Use **Older** or **Newer**, then **Back** to
return to the same title selection. The notes are included in both games.

![Release notes](docs/notes.png)

Select **New game** or **Continue**. Use the mouse, arrow keys or WASD,
or move the left stick. Confirm with Enter, Space or the bottom face button.
Escape or the right face button goes back. Open **Choose room** on the title
or pause screen to practise a level without changing your campaign.

**New game** opens with [a wish gone wrong](docs/story.md). Advance with
Space or Enter, skip with Escape, pause with P or use R for still shots.
**Watch intro** lets you replay it without touching a campaign. **Continue**
goes straight back into the game.

**Controls** has separate music and effects switches. In a browser, press a key or click the game to enable audio. Hear [the original theme and all 25 effects](docs/audio.md) with `make soundtrack`.

**Save files** lets you back up, restore or transfer a run between the app
and browser. On this computer, **Save files → Local server** lets you
[share a run between browsers](docs/saves.md#optional-local-server-save).
Browser autosaves stay in the current profile. Press **F8**
to watch a full run, then again to take over. Hold **Shift** to watch at 4×.
Both modes leave your save alone.

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Move | A / D or ← / → | Left stick or D-pad |
| Jump | W or ↑ | South |
| Crouch, sneak while moving, slide at speed | S or ↓ | Stick or D-pad down |
| Cast a spell | Space, hold to repeat | West |
| Strike forward | J | Right bumper |
| Strike up | I | Right bumper + right stick up |
| Strike down in the air | K | Right bumper + right stick down |
| Switch leader | Q | North |
| [Talk](docs/gameplay.md#talk-to-each-other) | T | Left bumper |
| Richie’s fiery slam | S in midair | Down in midair |
| Iulia’s upward missile | E | East |
| Pause or resume | Esc or P | Start |
| Music / effects | M / N | Controls menu |
| Retry room | R | South after defeat |
| Return to title after winning | Esc | East |

Press **T** in any room to read a short exchange. Space advances
the conversation and Escape skips it. Try the Lounge again once Brush Buddy joins.

Hold jump for a higher arc. Press into a solid side to slow your fall, then
press jump again to kick away from the wall. Thin shelves let you jump up
through them. Open a chest beside a folded flag to set a checkpoint.
**Retry** returns you to your last raised flag in this room, or to the
door if you haven’t raised one yet.

Richie lobs a bouncing D20 that bursts on contact. Iulia's magic missile
travels in a straight line. Open a chest to increase the blast radius or pierce
enemies. Grab a magnet to pull in nearby dank nugs. If you take a hit, race
to pick up the scattered nugs before they disappear.

Watch for the **!** before a dust bunny hops, a moth dodges or a wisp
chases you. Each has its own [sound and movement](docs/enemies.md).

Look for two mint marks beside the [little visitors](docs/visitors.md).
Try **J** on the Bedroom page or walk into the Kitchen duck. Retry the room
to bring the paper back.

Slide under the moving spark in the Lounge. In the Kitchen, watch for two
drips and wait for the water to clear. [Timing and routes](docs/gameplay.md#passing-timed-obstacles)

![The kitchen tap in full flow](docs/tap-flow.png)

## Develop

Try `make sim-test` for fast feedback without a window. Use **F3** in
`make run` to edit gravity, speed, spell reach and health while playing.
**F4** shows collision shapes and **.** advances one tick while paused.
Web and release builds show a compact readout on **F3**.

| Task | Start here |
| --- | --- |
| Change the physics, a level, a stat or an enemy | [Gameplay guide](docs/gameplay.md) |
| Regenerate every sprite and browse the poses | [Sprite recipe](docs/sprites.md) · `make sprites` |
| Preview and edit enemy patrols and reactions | [Enemy routes](docs/enemies.md) · `make paths` |
| Place visitors, tune arrivals and check floor contact | [Little visitors](docs/visitors.md) |
| Adjust animation speed and inspect each hold | [Timing](docs/sprites.md#change-the-tempo) · `make timing` |
| Draw a prop or furnish a room | [Scenery guide](docs/scenery.md) |
| Choose a graphics profile and compare desktop and WebGL at 1080p | [Display quality](docs/fidelity.md) |
| Build, test, upgrade dependencies, update Copier, open a PR | [Development guide](docs/development.md) |
| Test real WebGL input and pixels | [Browser checks](docs/browser-test.md) |
| Install a tested local release | [Deployment](docs/deploy.md) |
| See planned changes or file an idea | [Roadmap](https://github.com/Richard-Lynch/flatspell/issues/22) |
| Find the project entrypoints | [Repository map](REPO.md) · [Agent instructions](AGENTS.md) |

Every operation starts with `make`. Run `make check` for the game and template
checks or `make verify` to include rendered desktop, Chrome and art book tests.
The code starts with the [fixed-step simulation](game/src/sim.rs). The
[Bevy client](game/src/main.rs) layers illustrated sprites and a HUD over
textured 3D furniture. Both builds embed the same levels, art and font.

Created with the empty stack selection from
[template-core](https://github.com/Richard-Lynch/template-core).
See [art credits](game/assets/README.md) and the [template lifecycle guide](docs/template/lifecycles.md).
