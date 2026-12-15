# Seeded by template-core. Bevy needs the host GPU. Keep the toolchain private to this checkout.
include game/tools/repo.mk
include game/tools/deploy.mk
include game/tools/share.mk
include game/server/server.mk
ifneq ($(IN_DEVCONTAINER),1)
include game/tools/visitors.mk
include game/tools/enemies.mk
ifneq ($(wildcard /opt/homebrew/bin/python3),)
export PATH := /opt/homebrew/bin:$(PATH)
endif
ifeq ($(MAKE_VERSION),3.81)
# Apple's Make ignores .SHELLFLAGS and can resolve executables before the
# recipe's PATH takes effect. Run every recipe through the same strict shell.
override SHELL := /bin/bash -euo pipefail
endif
export CARGO_HOME := $(CURDIR)/data/cargo
export RUSTUP_HOME := $(CURDIR)/data/rustup
export CARGO_TARGET_DIR := $(CURDIR)/data/target
export PATH := $(CARGO_HOME)/bin:$(PATH)
export CARGO_BUILD_JOBS ?= 5
HOST_TARGETS += init setup rust-setup web-setup game-setup build run debug release web serve \
  sim-test format-sim test lint lint-game format fix check game-check bump-deps \
  art art-actors art-rooms art-setup art-props art-check test-native test-web verify

HOST_TARGETS += linux-setup preview preview-web test-gallery stats test-remote
.PHONY: preview-web
HOST_TARGETS += fidelity-native fidelity-web fidelity-compare
.PHONY: fidelity-native fidelity-web fidelity-compare
fidelity-compare: ## compare two capture sets and crop 1:1 details (BEFORE and AFTER labels)
	cd game/art && node fidelity-compare.mjs
fidelity-native: $(if $(filter 1,$(FIDELITY_RELEASE)),release,build) ## measure desktop at two resolutions (FIDELITY_RELEASE=1 for release)
	python3 game/tools/smoke.py fidelity "$${LABEL:-after}" "$<"
fidelity-web: $(if $(FIDELITY_SITE),,web) ## benchmark the browser build at 1080p and smaller
	cd game/art && FIDELITY_LABEL="$${LABEL:-after}" node fidelity-web.mjs
HOST_TARGETS += app bundle web-zip test-app trim-tools trim-build trim-release serve-built probe
app: release ## package the native release for this Mac or Linux host
	python3 game/tools/bundle.py native
test-app: app ## launch the packaged executable and play to the end
	python3 game/tools/smoke.py packaged
	python3 game/tools/deploy.py tested native
web-zip: web ## create the standalone WebAssembly site archive
	python3 game/tools/bundle.py web
bundle: app web-zip ## package the native app and browser site in data/dist/
HOST_TARGETS += trim-client trim-web
trim-client: ## rebuild project debug outputs after an interrupted link, keep dependencies
	cd game && cargo clean --profile dev --package flatspell
trim-web: ## free browser compiler cache without deleting any packaged builds
	cd game && cargo clean --target-dir ../data/web-target
trim-tools: ## discard temporary compiler files from installing wasm-bindgen
	cd game && cargo clean --target-dir ../data/tools-target
trim-release: ## clear the native release compiler cache after packaging
	cd game && cargo clean --release
trim-build: trim-tools trim-release trim-web ## free release and WebAssembly compiler caches, keep exports and dev builds
probe: ## compare a running local server with the contents of data/site
	python3 game/tools/site.py probe $(PORT)
serve-built: ## serve the last make web output on loopback without compiling
	python3 game/tools/site.py serve $(PORT)
linux-setup: ## install Ubuntu build libraries and the software Vulkan renderer
	sudo apt-get update
	sudo apt-get install -y --no-install-recommends build-essential curl pkg-config libudev-dev libx11-dev libxkbcommon-dev libasound2-dev python3-venv mesa-vulkan-drivers libvulkan1

init: setup ## initialize a clone, including build tools and hooks
setup: game-setup ## prepare the native and web toolchains and the template devcontainer
	python3 tools/dev.py run make setup
game-setup: rust-setup web-setup art-setup ## prepare just the game tools (also used by CI)
rust-setup: ## prepare the checkout-local Rust toolchain
	python3 game/tools/setup.py rust
web-setup: rust-setup ## match wasm-bindgen to the Cargo lockfile
	python3 game/tools/setup.py bindgen

build: ## build the native client including the live inspector
	cd game && cargo build --locked
run: ## play on desktop (F3 for development tools)
	cd game && cargo run --locked
debug: ## local development only, enable Bevy Remote Protocol
	cd game && cargo run --locked --features remote
stats: ## print live game state from make debug over loopback
	python3 game/tools/stats.py
test-remote: ## read live Bevy Remote snapshots during a desktop replay
	cd game && cargo build --locked --features remote
	python3 game/tools/stats.py test
release: ## native release for this computer, without debug plugins
	cd game && cargo build --locked --release --no-default-features --features client
web: ## compile a static WebGL 2 site into data/site
	# Avoid embedding the local account name in shared WebAssembly panic locations.
	cd game && RUSTFLAGS="$${RUSTFLAGS:-} --remap-path-prefix=$$HOME=/builder" cargo build --locked --no-default-features --features client --profile web --target wasm32-unknown-unknown --target-dir ../data/web-target
	python3 game/tools/site.py build
serve: web ## serve the web build on loopback (override PORT=...)
	python3 game/tools/site.py serve $(PORT)

HOST_TARGETS += lint-sim smoke-web syntax-web lock manifest soundtrack
HOST_TARGETS += test-audio-device
.PHONY: soundtrack test-audio-device
test-audio-device: ## verify a full loop via the default audio device while sending silence
	cd game && cargo test --locked --bin flatspell audio::native::tests::device_loop -- --ignored --exact --nocapture
soundtrack: ## render the theme, separate cues and a sound check to WAV files in data/audio
	cd game && cargo run --locked --no-default-features --example soundtrack
manifest: ## compile and test the atlas manifest against every source image
	cd game && cargo test --locked --no-default-features --target-dir ../data/sim --test manifest
lock: ## resolve manifest edits without updating unrelated Rust packages
	cd game && cargo check --all-features
syntax-web: ## check the Chrome smoke test syntax
	cd game/art && node --check test-web.mjs && node --check test-slot.mjs && node --check fidelity-web.mjs
lint-sim: ## check simulation lints without compiling the client
	cd game && cargo clippy --target-dir ../data/sim --locked --all-targets --no-default-features -- -D warnings
sim-test: ## fast headless simulation tests, no Bevy build
	cd game && cargo test --target-dir ../data/sim --locked --no-default-features $(ARGS)
format-sim: ## format only the simulation and integration tests
	cd game && rustfmt --edition 2024 src/lib.rs tests/*.rs
test: ## run game, simulation and integration tests
	cd game && cargo test --locked $(ARGS)
format: ## format the game code
	cd game && cargo fmt --all
fix: format ## format all project code
lint-game: ## enforce formatting, lint the game, and check generated artwork
	cd game && cargo fmt --all -- --check
	cd game && cargo clippy --locked --all-targets --all-features -- -D warnings
	$(MAKE) art-check
lint: lint-game ## game and template linters
	python3 tools/dev.py run make lint-core
game-check: lint-game test build web ## native and WebGL checks for the game
check: game-check ## full template and game gate
	python3 tools/dev.py run make check-core
HOST_TARGETS += test-climbs
.PHONY: test-climbs
test-climbs: build ## climb, swap and descend at two native viewport sizes
	python3 game/tools/smoke.py climbs
test-native: build ## replay the level solution in the native client and capture frames
	python3 game/tools/smoke.py native
	cd game/art && node check-crossings.mjs native
preview: test-native ## refresh the README screenshot from a passing playthrough
	cd game/art && node preview.mjs
preview-web: ## copy both validated melee screenshots after make test-web
	cd game/art && node preview.mjs --web
test-gallery: art-export ## check the offline sprite viewer in Chrome
	cd game/art && FLATSPELL_TEST_ORIGIN= node test-gallery.mjs
test-web: web ## launch and exercise the WebGL build using Chrome
	FLATSPELL_TEST_ORIGIN= $(MAKE) smoke-web
	python3 game/tools/deploy.py tested web
smoke-web: ## exercise the current static site without rebuilding
	cd game && cargo run --locked --no-default-features --target-dir ../data/sim --example exchange -- write
	cd game/art && node test-web.mjs
	cd game/art && node check-crossings.mjs web
	cd game && cargo run --locked --no-default-features --target-dir ../data/sim --example exchange -- verify
verify: check test-deploy test-native test-gallery test-web test-remote ## all checks including both GPU runs
	$(MAKE) check-climbs
HOST_TARGETS += preview-cast cast-bounds
.PHONY: preview-cast cast-bounds
cast-bounds: ## report per-pose ink, anchors, collision, clearance and reach
	cd game && cargo run --locked --no-default-features --target-dir ../data/sim --quiet --example cast_geometry | node art/cast-bounds.mjs
preview-cast: cast-bounds ## draw the two sets of proportions and animate the packed run cycles
	cd game/art && node preview-cast.mjs

HOST_TARGETS += preview-intro
.PHONY: preview-intro
preview-intro: build ## replay the opening alone and assemble its storyboard in logs/intro-board.png
	python3 game/tools/smoke.py intro
	cd game/art && node preview-intro.mjs
HOST_TARGETS += preview-rooms
.PHONY: preview-rooms
preview-rooms: ## publish the five-room picker, new rooms and ending after test-native and test-web
	cd game/art && node preview.mjs --rooms
HOST_TARGETS += preview-stages
.PHONY: preview-stages
preview-stages: ## save stage picker, dream platforms and ending after both replays
	cd game/art && node preview.mjs --stages
HOST_TARGETS += preview-dream
.PHONY: preview-dream
preview-dream: ## compare the first panel of each room in both stages
	cd game/art && node preview-dream.mjs
HOST_TARGETS += check-climbs preview-climbs
.PHONY: check-climbs preview-climbs
check-climbs: ## compare five native and WebGL poses at both window sizes
	cd game/art && node check-climbs.mjs
preview-climbs: ## refresh the route previews after test-climbs, test-web and test-paths
	cd game/art && node check-climbs.mjs --publish
HOST_TARGETS += preview-sneak check-crossings
.PHONY: preview-sneak check-crossings
preview-sneak: ## assemble motion sheets after test-native, test-gallery and test-web
	cd game/art && node preview-sneak.mjs
check-crossings: ## compare F4 screenshots with the room data after native and web replays
	cd game/art && node check-crossings.mjs

bump-deps: ## update compatible Cargo and npm dependencies, resync tools, then run the gate
	cd game && cargo update
	cd game/art && npm update --ignore-scripts --no-audit --no-fund
	$(MAKE) web-setup art-setup
	$(MAKE) check

art-setup: ## install the locked asset build tools locally
	cd game/art && npm ci --no-fund --no-audit --ignore-scripts
HOST_TARGETS += art-export sprites timing
timing: ## update the manifest and art book after changing frame holds only
	cd game/art && node generate.mjs timing
	$(MAKE) manifest art-export
art: ## regenerate all artwork and Bevy atlas indices from source
	cd game/art && node generate.mjs all
	$(MAKE) art-export
art-export: ## create an offline animation viewer, SVGs, frames and manifest in data/art
	cd game/art && node generate.mjs export
sprites: art-actors ## draw sprite sheets and preview all poses
art-actors: ## draw the character sprite atlas
	cd game/art && node generate.mjs actors
	$(MAKE) art-export
art-rooms: ## draw the apartment backdrops
	cd game/art && node generate.mjs rooms
	$(MAKE) art-export
art-props: ## draw the platforms, pickups, controls and effects
	cd game/art && node generate.mjs props
	$(MAKE) art-export
art-check: ## verify that assets match their sources
	cd game/art && node generate.mjs check
endif
