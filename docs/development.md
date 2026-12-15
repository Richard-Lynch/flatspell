# Building and maintaining Flatspell

Run every command from the checkout root. `make` lists the targets.
[project.mk](../project.mk) holds the game commands. The template provides
the core checks and [repository lifecycles](template/lifecycles.md).

## First run

Use an Apple Silicon or Intel Mac with Xcode command line tools, or Ubuntu
on x86-64 or ARM64. Install GNU Make, Python 3.11 or newer, curl, Node 20+
with npm and a C/C++ linker. On Ubuntu `make linux-setup` installs the native
development libraries, compiler and Mesa Vulkan driver via sudo. Use Docker
with Compose for template checks and Git hooks, Google Chrome for browser
tests, and an authenticated GitHub CLI for publishing.

| What you want | Commands |
| --- | --- |
| Initialise the whole checkout, repeatably | `make setup` or `make init` |
| Only play on desktop | `make rust-setup` then `make run` |
| Build both clients and edit art without Docker | `make game-setup` |
| Work only on art | `make art-setup` then `make sprites` |
| Start the template devcontainer | `make up` |
| See all commands | `make` |

The game runs on the host so that it can use the graphics device and native
window system. [setup.py](../game/tools/setup.py) checks the Rust installer
checksum, installs the pinned toolchain and WebAssembly target under `data/`,
and builds the exact wasm-bindgen CLI version in [Cargo.lock](../game/Cargo.lock).
No shell profile changes are required. The art tools use a separate
[lockfile](../game/art/package-lock.json) and live under `game/art/node_modules`.
The first Rust build can take several minutes and consume several gigabytes.
Subsequent builds reuse the local cache. Use `make build CARGO_BUILD_JOBS=2`
on a low-memory machine.

## Run, inspect and ship a local build

| Command | Result |
| --- | --- |
| `make build` | Development binary in `data/target/debug/flatspell` |
| `make run` | Development window with the editable F3 inspector |
| `make debug` | Same window plus Bevy Remote bound to loopback |
| `make stats` | Print a JSON snapshot from the running debug build |
| `make release` | Optimised native executable in `data/target/release/flatspell` |
| `make app` | Finder app at `data/dist/Flatspell.app` or Linux executable at `data/dist/Flatspell/flatspell` |
| `make web` | Static WebGL 2 site under `data/site/` |
| `make web-zip` | Portable site in `data/dist/Flatspell-web.zip` |
| `make bundle` | Both packaged builds for local testing |
| `make deploy` | Test and install a [verified main release](deploy.md) |
| `make local-up` | [Game and art book](deploy.md#local-game-and-art-book) in a local container |
| `make live` | Same service on the host using Python |
| `make serve-built` | Serve the existing site without recompiling |
| `make probe` | Check a running server against the local files and verify the Wasm MIME type |
| `make serve` | Build and serve the site at http://127.0.0.1:8040/ |
| `make serve PORT=8080` | Use another port. Stop with Ctrl+C. |

On macOS `make app` also needs `make art-setup` to render the app icon from
the existing star tile. Open `Flatspell.app` in Finder. The build uses a local
ad hoc signature, without a developer certificate or notarisation. The Linux
build targets the host architecture and installed graphics libraries.

For the browser, `make web` compiles the client for `wasm32-unknown-unknown`
and uses `wasm-bindgen` to generate the JavaScript loader. The same Rust
simulation runs in WebAssembly. Bevy's renderer uses WebGL 2 to draw onto the
canvas in [index.html](../game/web/index.html). Browser and release builds
omit the editable inspector. The standalone game needs no backend. Extract the web ZIP
to any static server, including a subdirectory, and preserve the relative paths.

The executable embeds its sprites, level data and font. Include
[the font notice](../game/assets/OFL.txt) when distributing it. The static
site needs the entire `data/site/` directory served over HTTP with the
`application/wasm` MIME type. Opening `index.html` directly only works for
the [art book](sprites.md). These targets build locally. They do not publish
a site or upload to a store.

**Development only.** Run `make debug` in one terminal and `make stats` in
another. The reader requests `flatspell::debug::Stats` using
`world.get_resources` on 127.0.0.1 port 15702. The render app may use port
15703. The protocol supports edits to the local game world. Keep the ports
private. The regular run, web and release targets omit the remote plugin.
See [gameplay](gameplay.md) to expose another value or change a default.

## Test a change

1. Use `make sim-test` or `make sim-test ARGS=jump` while changing rules.
   `make lint-sim` and `make format-sim` work without the rendering client.
2. Use `make format`, `make lint-game` and `make test` for the whole Rust
   project. `make fix` also runs the formatter. `make lint` adds template lint.
3. Run `make stage` and review the file list. The template's hooks check
   files known to Git. `make check` runs the formatter check, Clippy, the art
   comparison, Rust tests, desktop and web builds and the Docker core gate.
4. `make verify` adds all the play tests below. Avoid parallel Make goals
   when running the two native targets as they use the same binary path.

| Play test | Evidence |
| --- | --- |
| `make test-native` | Fresh GPU captures in `logs/native-*.png`, including the opening, dialogue, inspector and victory |
| `make test-app` | Play the packaged release through victory in an empty folder and verify the save on relaunch |
| `make manifest` | Validate sheet dimensions, clips, room order, timing and malformed examples |
| `make test-remote` | Changing live stats during a replay, transcript in `logs/remote-test.log` |
| `make test-web` | Real input and rendered pixels in Chrome, see [browser checks](browser-test.md) |
| `make test-visitors` | Compare desktop and browser visitor reactions using [the pinned baseline](visitors.md#reproduce-the-comparison) |
| `make test-gallery` | All exported animations and controls in offline Chrome |
| `make preview` | Refresh the menu, gameplay, melee, opening and dialogue images from the desktop smoke runs |
| `make test-validator-image` | Build the Docker image and migrate a previous Balcony victory with its bundled validator |
| `make test-service` or `make test-container` | Play the game and open the book in a temporary host or Docker installation |
| `make preview-service` | Copy the local game and art book images from a passing service test |
| `make preview-dream` | Pair the five original landmarks with their dream counterparts |
| `make preview-stages` | Save the stage picker, moving platforms and browser ending after both replays |
| `make preview-web` | Copy the two WebGL strikes from the latest passing `make test-web` |

The desktop test renders to a texture and advances four fixed ticks per
frame at normal speed. For the last seven rooms it holds Shift during the
replay. Each extra step uses the same inputs and collision checks. This lets it run without a visible window, so use `make run` for
real frame times and physical gamepad testing. The Rust input test sends a
simulated Bevy controller through the same control system, including stick
dead zone, jump, cast, swap, pause, D-pad and retry. The `--smoke --talk` run checks speaker changes and dismissal separately from the full replay. The `--smoke --opening`
run uses a separate temporary save directory to check preview, pause, still
shots, skip and the [handoff to play](story.md). The automatic player only
sends input. The desktop and packaged replays wait for [all requested screenshots](../game/src/smoke/readback.rs)
to finish before exiting. An outstanding request after 20 seconds of wall time fails the run.
[Its route](../game/tests/route/mod.rs) is shared between F8 and both clients.
Review the captures for composition, text and legibility after art changes.

## Update code, dependencies and Copier

- **New feature** · From the primary checkout run `make worktree NAME=attic`.
  Follow the [worktree guide](workflow.md) to set up the new checkout. Edit
  the source, tests and relevant guide. See [gameplay](gameplay.md) for rooms, enemies
  and stats. Use `make docs-index` after changing directory purpose files.
- **Dependencies** · On a clean topic branch use `make bump-deps`. This
  updates compatible Cargo and npm resolutions, syncs the bindgen tool and
  locked art install, then runs `make check`. Exact pins stay fixed until
  changed explicitly. Review both lockfiles. After editing Cargo.toml, run
  `make lock` and `make web-setup`. For a Rust upgrade change `RUST` in
  `game/tools/setup.py` and run `make game-setup`. After any tool upgrade
  use `make art-check` and `make verify` before merging.
- **Template** · Run `make drift`. From a clean branch use `make update` or
  `make update VERSION=v2.1.0` for a specific tag. Review conflicts, run
  `make docs-index` again if the image changed, then `make setup check`
  from the host. Never edit `.copier-answers.yml` or managed code by hand.
  `make template-why FILE=project.mk` explains ownership. For a deliberate
  reset of template-managed files on a clean branch use `make regenerate`.
- **Original scaffold** · The Copier source and empty stack selection are
  recorded in [the answers](../.copier-answers.yml). To recreate that starting
  point in an empty parent directory with uvx installed, copy
  [create.mk](../game/tools/create.mk) there and run
  `make -f create.mk init NAME=another-game`. This leaves a local repository.
  Only a deliberate `make bootstrap ARGS=--public` there publishes it.

## Review and publish

Use `make status`, `make stage`, `make staged` and `make diff` to review the
index. Staging includes new files. Keep personal images out of the checkout.
Builds, local exports and logs are ignored. Commit only related changes.

```sh
make commit MSG="feat: add an attic"
make push
make pr MSG="Add an attic" FILE=logs/pr.md
make checks
```

Use [the issue tracker](https://github.com/Richard-Lynch/flatspell/issues/22)
as the backlog. List work with `make issues` and read an item with
`make issue-view ISSUE=6`. Add a task with `make issue MSG="..." FILE=logs/item.md`.
Link related work, scope and checks. Update the roadmap with `make issue-edit`
and use `make issue-note` for progress. Include a separate `Closes #N` per
completed task in the PR body. Check the issue state after merging.

Write the PR body to `logs/pr.md` first. Use `make pr-view PR=12`, `make ci`,
`make ci-watch RUN=1234` or `make ci-log RUN=1234` with the actual identifiers.
After review and green core, native and browser checks, use `make merge PR=12`
from the matching branch. In the primary checkout, run `make sync` to
fast-forward main, then [import the tested packages](workflow.md#test-and-release)
with `make adopt-tested NAME=attic`, replacing `attic` with your topic name.
Use `make pr-note PR=12 FILE=logs/proof.md` to post test results, screenshot
links and verification of the [local redeployment](deploy.md) on each release.
Keep private paths, private URLs and player data out of the evidence.
`make repo-check` compares GitHub settings against the template.

## Troubleshooting

- A missing `tomllib` means Python is older than 3.11. Ensure the supported
  Python is on PATH. On Apple Silicon the project also checks /opt/homebrew/bin.
- For a missing WebAssembly target or a bindgen version mismatch, rerun
  `make web-setup`. For missing drawing packages use `make art-setup`.
- On Linux a graphics adapter is needed even for offscreen rendering.
  `make linux-setup` installs the Mesa software Vulkan fallback.
- `make down` stops the devcontainer and retains its volumes. `make clean`
  removes this checkout's Docker resources including volumes. The game build
  cache is separate from those resources. `make trim-tools` clears temporary
  wasm-bindgen compiler files. `make trim-release` discards the native release
  cache. `make trim-build` clears both and the web compile cache. All three
  keep the debug build, `data/dist/` and `data/site/`. The next release or web
  build may take several minutes.
