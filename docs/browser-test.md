# Testing the browser build

Run `make test-web` at the repository root. It builds the site, then plays
the game in a fresh, headless Chrome window. On a new checkout run
`make game-setup` first. The test uses the installed Google Chrome.
Set `CHROME_BIN` to an executable path to select a different installation.

To repeat the test on the existing `data/site` build, run `make smoke-web`.
This skips compilation, so changes to the Rust game or its assets require
`make test-web` before they appear. Run `make syntax-web` for a quick syntax
check of [the test script](../game/art/test-web.mjs).

## What a passing run covers

The test serves the built files on an ephemeral loopback port and blocks
requests outside that origin. Chrome renders WebGL 2 through SwiftShader
at a viewport size of 1200 × 675. This exercises the browser graphics path
even on a machine without a GPU. It does not benchmark hardware performance.

1. Focus the game canvas, confirm a live WebGL 2 context and sample the bedroom pixels.
2. Send D, W, S, Space, J, E and P twice to move, jump, duck, cast, switch to Iulia, aim up, pause and resume.
   Each key waits for a fresh acknowledgement in the game console.
3. Press F8 to replay the recorded route. Check for the lounge, Buddy joining, kitchen and victory
   in order. Each room must have at least 100 distinct sampled colours after
   quantisation, and more than 10% of samples must change substantially between rooms.

## Diagnosing failures

Read `logs/web-test.log` for the console transcript and the last expected
event. Check `logs/web-failure.png` if Chrome was able to capture a frame.
Successful checkpoints write `logs/web-bedroom.png`, `logs/web-paused.png`,
`logs/web-lounge.png`, `logs/web-kitchen.png` and `logs/web-won.png`.
The test allows six minutes for startup, controls and replay.

The marker checks use console messages containing `FLATSPELL`. Update the
matching expectations in the test when renaming these events or rooms.
