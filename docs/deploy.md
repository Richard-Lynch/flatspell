# Installing Flatspell locally

Run these commands from the checkout root after [setup](development.md#first-run).
Quit the installed game before replacing it. Keep the development server on a
different port with `make serve PORT=8080` if you need both builds running.

## First installation or update

1. After the merge passes CI, run `make sync`. This updates the local copy of
   `origin/main`. Run `make deploy-revision` to see the commit eligible for
   installation. It requires a clean checkout on main at that revision.
2. Run `make deploy`. This runs the isolated installer tests, packages and
   replays the native game, and builds and replays the Web game in Chrome.
   Both replays must succeed. The installer checks the revision again before
   changing the live build.
3. Start the [local service](#local-game-and-art-book) with `make local-up` or
   `make live`. Both use [the local game](http://127.0.0.1:8040/). After each update, restart the host server or rerun
   `make local-up` to load the matching checker. Reload the tab and choose **Continue** to return to your save.
4. In another terminal, run `make probe-service`. It checks the installed native
   files, Git revision, response types, cache settings and SHA-256 hashes of
   the game and every art file against the tested build. A stale development
   server on port 8040 will fail this check.

On macOS, launch `~/Applications/Flatspell.app` from Finder. The installer
uses your account and the local ad hoc signature. It checks the executable,
bundle identifier, signed contents and file hashes after copying. A different
app or a symbolic link at the destination stops the installation. If the
final validation or Web switch fails, the previous app is restored.

On Linux, launch `data/dist/Flatspell/flatspell`. Packaging writes directly
to this checkout-local path. The installer checks it in place and leaves
the system applications directories alone.

Both installation commands refresh the standalone four-file ZIP from the
verified browser build. The tab icon is part of the launcher.

## Reuse passing tests

`make test-app` and `make test-web` record the Git tree and file hashes under
`data/` when the checkout is clean. If both ran successfully for the same
source tree, use `make deploy-tested` after `make sync`. This also works after
a squash merge that changed only the commit ID. If either tree or any
artifact differs, run `make deploy` to rebuild and retest.

## What the server exposes

The game-only fallback `make live-basic` binds only to `127.0.0.1:8040`. It serves `index.html`,
`flatspell.js`, `flatspell_bg.wasm` and `OFL.txt`. The root opens the HTML
page. Each response carries `Cache-Control: no-store`. Successful responses
identify the deployed revision in `X-Flatspell-Commit`.

The installer copies the tested site from `data/site/` into a versioned
directory under `data/live/`, then atomically replaces `data/live/current.json`.
The server reads that pointer for each request. Older directories remain
available for requests already in progress. Editing or rebuilding the
development site leaves the live site unchanged.

`make test-deploy` tests both native package layouts, rollback, stale test
receipts and the HTTP allowlist with temporary fixtures. It uses a private
socket pair and leaves the installed game and server alone.

## Local game and art book

The Mac app and the browser game are separate clients. The local service
serves the browser game and the art book on the same loopback port.

| Address | Contents |
| --- | --- |
| [Play](http://127.0.0.1:8040/) | The tested WebAssembly client, launcher, JavaScript and font licence |
| [Art book](http://127.0.0.1:8040/art/) | Sprite frames, timing controls, PNG and SVG sheets and scenery |
| [Buddy](http://127.0.0.1:8040/art/#brush-buddy/cheer) | A deep link into the viewer |
| [Health](http://127.0.0.1:8040/api/health) | The current commit, number of art files and local save readiness |

Use **one** of these commands in the primary checkout after installing a release.

- `make local-up` runs FastAPI in Docker Compose in the background.
  The process uses your numeric user and group IDs for read-only releases
  and a separate writable private directory. If a rootless Docker daemon maps
  your user to UID 0 in the container, pass `FLATSPELL_UID=0 FLATSPELL_GID=0`
  to `make local-up` and `make test-container` to match that mapping.
  It publishes only `127.0.0.1:8040`. Stop it with `make local-down`.
  If an existing Docker network overlaps the small private subnets, use
  `FLATSPELL_SUBNET` for the service or `FLATSPELL_TEST_SUBNET` for its test
  to choose unused CIDR ranges. The defaults are `10.253.253.0/28` and `10.253.253.16/28`.
  Rerun `make local-up` after every install to refresh the validator.
- `make live` starts FastAPI directly on the host with the same URLs. Leave
  the terminal open. Ctrl+C stops it. The first launch installs the pinned
  wheels in `data/service/`. For a game-only fallback use `make live-basic`.

If you already run a game-only server on port 8040, stop that server with
Ctrl+C before switching to the combined service. Leave `make share` running.
Its origin has a separate port. Switching the local server preserves both
the temporary URL and your browser save at the same local address.

Open **Art book** on the installed browser title screen, then use **Play game**
in the book to return. Use the direct link above if your browser does not
support Server Timing. The game also runs on static hosts and the temporary
link without requesting any gallery files. Keep the exported `data/art/`
directory together to use its `index.html` offline.

| Game | Art book |
| --- | --- |
| ![Title screen with Art book above Release notes](service-title.png) | ![The book opens on the run cycle with Play game in the top bar](service-book.png) |

`make deploy` and `make deploy-tested` regenerate the art book from source.
The installer checks its embedded atlas against the game atlas. It takes
only the named frames, sheets and panels from the export. An unlisted file
in `data/art/` stays private. Installation stages all of these files in the
new release directory before atomically switching `data/live/current.json`.
The server verifies content hashes on each request and returns the build
ID in `X-Flatspell-Commit`. If Docker sees the new pointer before its
directory becomes visible, the server retries the lookup for up to 1.13
seconds. A missing release or a failed file hash returns HTTP 503.
No directory listing or source checkout is exposed.

Run `make probe-service` after each deployment. Both local server options
read the same pointer. Reload the game or viewer to see the latest release.
The temporary link stays up through local service restarts. Rebuild the container
after each installation so its optional save validator matches the game.
The browser keeps its current game in memory until you reload it. Pause first.

If an art file fails verification, rerun `make deploy-tested` from the
same clean, tested main revision. The installer can stage a replacement
book alongside a damaged one without rewriting any running game files.
Confirm the repair with `make probe-service`.

Run `make test-validator-image` to catch a missing stage or level file early.
The native CI job uses the same Dockerfile and restricted build context as
Compose. It feeds a Balcony victory to the final image without a network or
mounted player data. The validator must open Clockwork with Iulia, Buddy
and 799 nugs and reject an empty save.

For development use `make test-service` or `make test-container`. Each
starts an isolated copy on an unused loopback port, validates every served
file, checks private paths and replays the game and art book in Chrome. The
tests use temporary directories, separate Compose projects and fresh browser
profiles. After either test passes, `make preview-service` refreshes the
screenshots in this guide and `make preview-slot` updates the save guide.
Use `make service-lock` with uv to update server dependencies
deliberately. Review the hashes and repeat both tests before committing.

The centre of the title footer shows the saved room with the star and nug counts.
If storage is unavailable, the warning uses this same space. The two links on
the right stay clear when focused. The static game omits the Art book button.

| [Keyboard focus at 1200 × 675](web-local-saved.png) | [Pointer focus at 480 × 270](web-local-saved-small.png) |
| --- | --- |
| ![Saved Bedroom with Art book selected by keyboard](web-local-saved.png) | ![Saved Bedroom with Art book under the pointer](web-local-saved-small.png) |

Run `make test-service preview-service` to refresh these images. The browser
test compares the saved room before and after moving focus and verifies
the same footer on the standalone game with `make test-web`. The 1920 × 1080
Bathroom capture is in `logs/web-local-saved-1080p.png` and the `webgl-replay`
CI artifact. `make test-native` also captures `logs/native-title-saved.png`
after pausing in the Bedroom. The same frame from `make test-app` is in
`logs/app-title-saved.png`.

## Browser saves on this computer

The [local server slot](saves.md#optional-local-server-save) and its backup
survive releases in `data/private/`. Both launch methods use the same SQLite
file. Only the game and artwork live under the read-only site mount. The
container runs as the host user's numeric identity, without capabilities.
`make live` builds a headless Rust save checker. Docker builds it in a separate
stage. Each validator checks the game version. Rebuild with `make local-up` or
restart `make live` after every installation. During a mismatch the optional slot
is unavailable. This prevents the previous validator from processing a new run.

Check `storage` at [the health endpoint](http://127.0.0.1:8040/api/health).
If it is false, the game and viewer remain available. Check the database
version, file access and the validator before retrying. Do not overwrite the
working database to recover the service.

## Sharing the game temporarily

Start `make share` in the **primary checkout** after a
[verified local installation](#first-installation-or-update). The installed
commit must be on the history of main and match its Git tree.
Keep that terminal open. The command downloads the pinned cloudflared
archive into the primary checkout on its first run and checks its SHA-256
digest. To cache it without starting a tunnel, run `make share-setup`.

1. In another terminal run `make share-status` for the temporary HTTPS link.
   Run `make share-probe` before sending it. New DNS records may need a
   moment. Retry the probe if the hostname is still propagating.
2. Anyone with the link can play the installed game. Keep the URL out
   of issues, pull requests and public logs. Share it privately.
3. After each deployment run `make probe-service share-probe`. Reload the
   same URL to pick up the new release. An already open game keeps its
   loaded code until reloaded. Pause before reloading to save. If a load overlaps a release
   switch and fails to start, reload when the checks finish.
4. Use Ctrl+C in the sharing terminal or `make share-stop` from any linked
   checkout to end sharing. Local play remains available.

The [Quick Tunnel](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/)
lasts for this process. Keep the Mac awake and connected. Restarting the
tunnel gives you a new address and a fresh browser storage origin. Export
the save before the old link goes away if you want to move it.

Development in a topic checkout cannot change the public game. Even on
the primary checkout, building into `data/site/` or importing a candidate
with `make adopt-tested` leaves the live copy alone. After merging and
passing main checks, the installer verifies all files and switches a
single pointer in `data/live/` as its final step. If the switch fails,
players still get the last successful installation. Keep the tunnel
running during development and deployment. No URL update is needed.

The helper binds its own loopback port and serves the same four
hash-checked files from the primary installation. Application restarts and
local port changes leave this listener alone. It never forwards requests
to the local server, art book, API or debug ports. Saves stay in the
player's browser. `make test-share` checks this boundary and a release
switch offline. `make share-probe` checks HTTPS, content types, commit
headers, cache settings, exact hashes and that private paths are denied.
Use `make share-play` for a fresh Chrome session through the link. It checks
WebGL 2, starts a game, walks, swaps, pauses and verifies the browser save.
