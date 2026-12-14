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
3. Start `make live` and leave it running. Open [the local game](http://127.0.0.1:8040/).
   On updates, the existing server picks up the new release. Reload the tab to
   open the updated title screen. Use **Continue** to return to your save. Stop the server with Ctrl+C.
4. In another terminal, run `make probe-live`. It checks the installed native
   files, Git revision, response types, cache settings and SHA-256 hashes of
   all four HTTP responses against the tested build. A stale development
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

`make live` binds only to `127.0.0.1:8040`. It serves `index.html`,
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
