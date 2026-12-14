HOST_TARGETS += deploy deploy-tested test-deploy deploy-revision live probe-live
.PHONY: deploy deploy-tested test-deploy deploy-revision live probe-live

deploy-revision: ## show the clean, synchronised main revision eligible for local deployment
	python3 game/tools/deploy.py revision
deploy: ## rebuild, replay and install both clients from clean main
	revision="$$(python3 game/tools/deploy.py revision)" && \
	  $(MAKE) test-deploy test-app test-web && \
	  python3 game/tools/deploy.py deploy "$$revision"
	python3 game/tools/bundle.py web
deploy-tested: ## install clients whose tests match this exact main tree and artifact bytes
	python3 game/tools/deploy.py deploy
	python3 game/tools/bundle.py web
test-deploy: ## check rollback, deployment guards and HTTP responses using temporary fixtures
	python3 game/tools/deploy.py test
live: ## serve only the installed Web build at http://127.0.0.1:8040
	python3 game/tools/deploy.py serve
probe-live: ## compare the installed app and live HTTP responses with the tested main build
	python3 game/tools/deploy.py probe
