HOST_TARGETS += share-setup share share-status share-probe share-stop share-play test-share
.PHONY: share-setup share share-status share-probe share-stop share-play test-share

share-setup: ## cache the verified Quick Tunnel helper without going online with the game
	python3 game/tools/share.py setup
share: require-primary ## share only the installed game via a temporary Quick Tunnel until Ctrl+C
	python3 game/tools/share.py run
share-status: ## print the active temporary URL
	python3 game/tools/share.py status
share-probe: ## verify the game and private path restrictions over the public HTTPS link
	python3 game/tools/share.py probe
share-stop: ## stop this project's tunnel without stopping the local game
	python3 game/tools/share.py stop
share-play: ## test the shared game with a fresh Chrome profile
	primary="$$(git rev-parse --path-format=absolute --git-common-dir)/.." && \
	  node game/art/test-share.mjs "$$primary/data/edge/url" "$$primary/data/live/current.json"
test-share: ## test the sharing lifecycle and allowlist without contacting Cloudflare
	python3 game/tools/test_share.py

test-deploy: test-share
