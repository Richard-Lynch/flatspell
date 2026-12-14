# Use the template hooks and allow a human to review the staged files before a commit.
HOST_TARGETS += status diff branch stage commit push pr checks merge sync ci
HOST_TARGETS += ci-watch ci-log pr-view staged
HOST_TARGETS += issues issue issue-view issue-note issue-edit issue-close pr-edit
HOST_TARGETS += pr-note action-pin revision verify-records
export NAME MSG FILE PR RUN ISSUE
revision: ## print HEAD commit and tree IDs
	git show --no-patch --format='%H %T %s' HEAD
action-pin: ## look up the latest released GitHub Action tag and full commit with NAME=org/action
	tag="$$(gh api "repos/$$NAME/releases/latest" --jq .tag_name)" && \
	  echo "$$tag" && gh api "repos/$$NAME/commits/$$tag" --jq .sha
pr-note: ## post release evidence with PR=number FILE=proof.md
	gh pr comment "$$PR" --body-file "$$FILE"
verify-records: ## show the review, checks, and merge commit for PR=number
	gh pr view "$$PR" --json headRefOid,mergeCommit,mergedAt,url,body,comments,statusCheckRollup
issues: ## list the open backlog with issue numbers
	gh issue list --state open --limit 100
issue: ## open a tracked task with MSG=title and FILE=body.md
	gh issue create --title "$$MSG" --body-file "$$FILE"
issue-view: ## inspect scope and progress with ISSUE=number
	gh issue view "$$ISSUE" --comments
issue-edit: ## refresh a task description and links with ISSUE=number FILE=body.md
	gh issue edit "$$ISSUE" --body-file "$$FILE"
issue-note: ## record progress with ISSUE=number FILE=update.md
	gh issue comment "$$ISSUE" --body-file "$$FILE"
issue-close: ## close a delivered issue after verification with ISSUE=number
	gh issue close "$$ISSUE" --reason completed
pr-edit: ## update the current pull request summary with PR=number FILE=body.md
	gh pr edit "$$PR" --body-file "$$FILE"
status: ## show the branch and changed files
	git status --short --branch
diff: ## inspect tracked changes since the current commit
	git diff HEAD --stat
	git diff HEAD -- . ':!game/Cargo.lock' ':!game/art/package-lock.json'
branch: ## before stable only, create and switch to a branch with NAME=feat/...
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

HOST_TARGETS += stable-check stable-tag stable-push worktree worktrees adopt-tested test-workflow
.PHONY: require-primary require-topic before-stable

sync deploy deploy-tested deploy-revision live probe-live: require-primary
stage commit push pr merge: require-topic
branch: before-stable
test-deploy: test-workflow

require-primary:
	python3 game/tools/workflow.py primary
require-topic:
	python3 game/tools/workflow.py topic
before-stable:
	python3 game/tools/workflow.py branch
stable-check: ## verify the menu merge, push CI and local packages with PR=number
	python3 game/tools/workflow.py stable-check
stable-tag: ## create the one fixed annotated stable tag locally with PR=number
	python3 game/tools/workflow.py stable-tag
stable-push: ## publish only the verified stable tag with PR=number
	python3 game/tools/workflow.py stable-push
worktrees: ## list registered worktrees and their branches
	git worktree list
worktree: sync ## create feat/NAME from updated main in a linked Codex checkout
	python3 game/tools/workflow.py worktree
adopt-tested: ## import tested outputs from NAME=topic for this exact main tree
	python3 game/tools/workflow.py adopt-tested
test-workflow: ## test release and worktree guards offline using fixtures
	python3 game/tools/workflow.py test
