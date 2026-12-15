# Build the pinned baseline separately or supply prebuilt clients.
HOST_TARGETS += visitors-before test-visitors test-visitors-native test-visitors-web preview-visitors
.PHONY: visitors-before test-visitors test-visitors-native test-visitors-web preview-visitors

visitors-before: ## build #62 in scratch space and capture both baseline runs
	python3 game/tools/visitors_before.py
test-visitors: test-visitors-native test-visitors-web ## run both visitor proofs (VISITOR_BASELINE=1 for the earlier build)
test-visitors-native: ## check visitors using VISITOR_EXE or the current debug build
	node game/art/test-visitors.mjs native
test-visitors-web: ## check visitors using VISITOR_SITE or the current WebGL build
	node game/art/test-visitors.mjs web
preview-visitors: ## make proof sheets from both completed visitor runs
	node game/art/test-visitors.mjs preview
