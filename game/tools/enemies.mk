# The offline route editor and the shipped game share the same encounter file.
HOST_TARGETS += paths check-paths test-paths time-enemies trace-enemies replay-alerts preview-enemies
.PHONY: paths check-paths test-paths time-enemies trace-enemies replay-alerts preview-enemies
CHECK_ENCOUNTERS = cargo run --quiet --manifest-path game/Cargo.toml --target-dir data/sim --locked --no-default-features --example check_paths
paths: ## build the offline waypoint editor, optionally using FILE=path/to/encounters.json
	$(CHECK_ENCOUNTERS) -- --preview | node game/art/routes.mjs
check-paths: ## check all routes, optionally FILE=path/to/encounters.json
	$(CHECK_ENCOUNTERS)
preview-enemies: test-paths test-native ## refresh the editor, warning, pursuit and dodge in the route guide
	cd game/art && node preview.mjs --enemies
test-paths: paths ## exercise route editing, playback and export in Chrome
	cd game/art && node test-routes.mjs
test-gallery: test-paths
test-native smoke-web: replay-alerts
replay-alerts: ## generate the ordered headless enemy samples for both clients
	cd game && cargo run --quiet --target-dir ../data/sim --locked --no-default-features --example time_enemies -- --signatures > ../logs/encounter-replay.txt
trace-enemies: ## inspect warning and contact ticks during a replay
	cd game && cargo run --quiet --target-dir ../data/sim --locked --no-default-features --example time_enemies -- --trace
time-enemies: ## measure fixed-tick simulation in a crowded room
	cd game && cargo run --release --target-dir ../data/sim --locked --no-default-features --example time_enemies
