# Testing the browser build

Run `make test-web` at the repository root. It builds the site, then plays
the game in a fresh, headless Chrome window. On a new checkout run
`make game-setup` first. The test uses the installed Google Chrome.
Set `CHROME_BIN` to an executable path to select a different installation.

To repeat the test on the existing `data/site` build, run `make smoke-web`.
This skips compilation, so changes to the Rust game or its assets require
`make test-web` before they appear. Run `make syntax-web` for a quick syntax
check of [the test script](../game/art/test-web.mjs).

Run `make test-gallery` to open the art book offline in Chrome. For a full
test of [the local service](deploy.md#local-game-and-art-book), use
`make test-service` for the host or `make test-container` for Docker.
Each runs the gallery checks and game replay against one temporary
installation. Chrome follows the **Art book** and **Play game** links, downloads
a sprite and compares it with the exported drawing. The checks also verify
the response hashes, reject corrupt content switch to a second release
and roll back while the service is running.

## What a passing run covers

The test serves the built files on an ephemeral loopback port and blocks
requests outside that origin. Chrome renders WebGL 2 through SwiftShader.
The gameplay checks start at 1200 × 675 and the compact menu checks use
480 × 270.

1. Check the title and browse every release. Measure the labels and notes with
   the bundled semibold font. Check Back and Escape restore the release notes
   button and leave both saves untouched. Visit Controls, switch stages and
   practise all ten rooms with the pointer. Return to the Bedroom. Talk with T, advance the exchange and verify
   the text width, speaker order, frozen tick and paused soundtrack. Hold jump
   and cast through dismissal, then reopen and skip with Escape. Check for
   stray actions and sounds. Return to the title without creating a save.
   Use Space to start [the opening](story.md). Check the speaker text,
   pause and resume, switch between still shots and animation, toggle audio
   and advance with Enter, Space and a simulated standard gamepad. Hold
   jump and cast through the handoff. Compare each shot above the
   captions, check the tick-zero save, then inspect `logs/web-intro-*.png`
   and `logs/web-bedroom.png` and confirm a live WebGL 2 context.
2. In the Kitchen, verify both recharge sounds from the output of the mixer.
   Tap J for [Richie's strike](web-strike.png) and I for [Iulia's rising
   arc](web-strike-up.png). Measure each sound on a normal press. On a
   second press, hold the test page's clock and advance 50 ms (three ticks)
   so even a slow software renderer can capture the active swing. Compare
   orange and mint pixels against the idle frame at the spawn. Restore the
   clock before continuing, including on capture failure. Run
   `make preview-web` after a passing test to refresh the lossless captures.
   Send D, W, S, Space, Q, E and P to move, jump, duck, cast, switch to Iulia, aim up and pause.
   Each key waits for a fresh acknowledgement in the game console. Hold Q through the swap and check that only one change of leader occurs.
3. Reload the campaign, cancel New game, make a backup, export a JSON file and
   test malformed, oversized and invalid UTF-8 imports. Confirm import of a
   jump with a live missile from the [Rust fixture](../game/examples/exchange.rs).
   After Chrome exits, Rust must restore the browser download byte for byte.
4. Press F8 to replay the recorded route without changing the save.
   Check all ten rooms in order, Buddy joining in the Lounge, 30 star sounds
   and victory in Orbit. After the Kitchen hold Shift to fast-forward the
   replay. Compare every enemy sample to the headless route. Each room must have at least 100 distinct sampled colours after
   quantisation, and more than 10% of samples must change substantially between rooms.
   Then continue a one-heart save on a spill. The last damage cue must start
   once, produce a signal at its own gain and finish even if the game reaches
   the defeat menu in one displayed frame.
5. Resume the [Lounge climb](gameplay.md#take-the-high-road) at 480 × 270
   and 1920 × 1080. Hold D, jump, swap in the air, open the chest and check
   the saved tick on the way down. Repeat the save replacement path from
   v0.1.15 without playing first. Compare the recovery file byte for byte.
6. Reload at 480 × 270 with the saved campaign and backup. Open Release notes,
   check the compact frame and return to the title. With browser audio disabled
   and reduced motion requested, choose Watch intro, check the still default,
   compare two still frames, pause and resume with the pointer, then
   advance, skip back to the title and compare both slots byte for byte.
7. Launch Chrome again with the Lite profile and a 960 × 540 viewport at
   double pixel density. Check that the physical canvas and WebGL drawing
   buffer both measure 1920 × 1080. Click **Choose room** and inspect
   `logs/web-rooms-2x.png` at that resolution.

## Compare display sizes

Run `make fidelity-web` separately to compare 1920 × 1080 and 960 × 540.
It also checks 960 × 540 at double pixel density and tests pointer targets
after resizing. See [display quality](fidelity.md) for the captures and
measurements. SwiftShader timings reflect software rendering.

The replay passes the moving spark and the kitchen tap. Compare
`logs/web-rail-bounds.png` and `logs/web-tap-bounds.png` with the native
F4 outlines. Check the warning, flowing and safe moments in the tap
captures. The input-only test must pass both crossings without damage.
The WebGL test holds the test page clock while taking each picture.
Between warning, flow and safe it advances by at most eight ticks at a
time. A slow readback cannot skip the flow. Both clients measure all four
F4 edges in their respective test jobs. Run `make check-crossings` to
repeat those measurements on the last two sets of pictures.

## Diagnosing failures

Read `logs/web-test.log` for the console transcript and the last expected
event. Check `logs/web-failure.png` if Chrome was able to capture a frame.
Successful checkpoints write `logs/web-bedroom.png`, `logs/web-paused.png`,
`logs/web-lounge.png`, `logs/web-kitchen.png`, `logs/web-bathroom.png`,
`logs/web-balcony.png`, all five dream rooms and `logs/web-won.png`.
After both replays run `make preview-stages` to save lossless previews.
Separate reloads check that old Kitchen and Balcony wins continue in the
Bathroom and Clockwork respectively. Iulia, Buddy, 505 or 799 nugs and
the original backup must survive.

Startup and controls have a six-minute budget. F8 gets another six minutes
through Kitchen and four more for the remaining rooms at 4×. The HiDPI
check has a separate 90 seconds.

The marker checks use console messages containing `FLATSPELL`. Update the
matching expectations in the test when renaming these events or rooms.
