HOST_TARGETS += preview-service service-setup service-lock live local-up local-down probe-service test-service test-container test-validator-image
.PHONY: preview-service service-setup service-lock live local-up local-down probe-service test-service test-container test-validator-image
SERVICE = data/service/bin/python
LOCAL_COMPOSE = FLATSPELL_UID=$${FLATSPELL_UID:-$$(id -u)} FLATSPELL_GID=$${FLATSPELL_GID:-$$(id -g)} docker compose --project-name flatspell-local -f game/server/compose.yml

preview-service: ## refresh the two deployment guide images from a passing service test
	cd game/art && node preview.mjs --service
service-lock: ## update the hash-pinned server dependency set with uv
	UV_CACHE_DIR=data/uv uv pip compile game/server/requirements.in --universal --python-version 3.11 --no-header --generate-hashes -o game/server/requirements.txt
service-setup: data/service/.ready ## install the pinned FastAPI tools in a private virtual environment
data/service/.ready: game/server/requirements.txt
	python3 -m venv data/service
	$(SERVICE) -m pip install --disable-pip-version-check --no-cache-dir --only-binary=:all: --require-hashes -r $<
	touch $@

live: require-primary service-setup ## run the installed game and art book on loopback without Docker
	PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=game/tools:game/server $(SERVICE) -m uvicorn flatspell_site:app --host 127.0.0.1 --port 8040 --no-access-log --no-server-header --no-proxy-headers
local-up: require-primary ## build and run the local game and art book with Docker Compose
	$(LOCAL_COMPOSE) up --detach --build --wait
local-down: require-primary ## stop the local Flatspell Compose project
	$(LOCAL_COMPOSE) down
probe-service: probe-live ## verify both routes against the installed release
	PYTHONPATH=game/tools python3 -B game/server/check.py probe
test-service: service-setup art-export web ## exercise a private loopback FastAPI deployment and both browser clients
	PYTHONPATH=game/tools $(SERVICE) -B game/server/check.py host
test-validator-image: ## check the shipped Docker save validator against a real Balcony victory
	PYTHONPATH=game/tools python3 -B game/server/check.py validator
test-container: art-export web ## test the Docker service on an ephemeral loopback port
	PYTHONPATH=game/tools python3 -B game/server/check.py container

HOST_TARGETS += db-seed test-seed validator-build save-validator private-data
.PHONY: db-seed test-seed validator-build save-validator private-data

db-seed: ## regenerate only the empty SQLite starter from schema.sql
	python3 -B game/server/storage.py build
test-seed: ## verify the SQLite seed contains the expected schema and no player data
	python3 -B game/server/storage.py check
validator-build: ## build the server-side Rust save checker without the renderer
	cd game && cargo build --no-default-features --locked --target-dir ../data/sim --example validate_save
save-validator: validator-build require-primary ## install a host checker separately from the integration test copy
	# Only the build cache is shared between worktrees. Run an installed copy.
	mkdir -p data/validator
	install -m 700 data/sim/debug/examples/validate_save data/validator/validate_save.tmp
	mv data/validator/validate_save.tmp data/validator/validate_save
private-data: require-primary ## create a new private data directory if absent
	python3 -B -c 'from pathlib import Path; p=Path("data/private"); p.mkdir(mode=0o700,exist_ok=True); assert not p.is_symlink()'

test-deploy: test-seed
live: save-validator test-seed
test-service: validator-build test-seed
test-container: test-seed
local-up: private-data test-seed

HOST_TARGETS += preview-slot
.PHONY: preview-slot
preview-slot: ## refresh the local save screen from a passing service test
	cd game/art && node preview.mjs --slot
