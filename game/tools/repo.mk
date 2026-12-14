# Use the template hooks and allow a human to review the staged files before a commit.
HOST_TARGETS += status diff branch stage commit push pr checks merge sync ci
HOST_TARGETS += ci-watch ci-log pr-view staged
export NAME MSG FILE PR RUN
status: ## show the branch and changed files
	git status --short --branch
diff: ## inspect tracked changes since the current commit
	git diff HEAD --stat
	git diff HEAD -- . ':!game/Cargo.lock' ':!game/art/package-lock.json'
branch: ## create and switch to a topic branch with NAME=feat/...
	git switch -c "$$NAME"
stage: ## stage changes and review the list of files to commit
	git add --all
	git diff --cached --stat
	git diff --cached --check
staged: ## list the index for publication review, with whitespace checks
	git diff --cached --name-status
	git diff --cached --check
commit: ## commit the reviewed index with MSG=...
	git commit --message "$$MSG"
push: ## publish the current topic branch
	git push --set-upstream origin HEAD
pr: ## open a pull request with MSG=title FILE=logs/description.md
	gh pr create --title "$$MSG" --body-file "$$FILE" --base main
checks: ## watch the current pull request checks
	gh pr checks --watch --fail-fast
merge: ## squash a reviewed green PR using the local head SHA and PR=number
	gh pr merge "$$PR" --squash --match-head-commit "$$(git rev-parse HEAD)"
sync: ## return to main and fast-forward it
	git switch main
	git pull --ff-only origin main
ci: ## show recent check results
	gh run list --limit 8
ci-watch: ## wait for an Actions run with RUN=number
	gh run watch "$$RUN" --exit-status --interval 30
ci-log: ## inspect failures with RUN=number
	gh run view "$$RUN" --log-failed
pr-view: ## review PR metadata, status and checks with PR=number
	gh pr view "$$PR" --json state,url,mergeable,mergeStateStatus,headRefOid,statusCheckRollup
