# The stable release and feature worktrees

Run Make targets from the root of the checkout named in each step.
The **primary checkout** keeps `main`, the local installation and the
browser server. Each subsequent change gets a fresh linked checkout, its
own `feat/` branch, a tracked issue and a reviewed pull request.

## Mark the menu release once

1. Merge the reviewed menu PR after the gameplay and menu work has passed
   CI. Check the linked issues. Keep #19 open until the tag is published.
2. In the primary checkout run `make sync`, then `make deploy`. You can
   substitute `make deploy-tested` when both clients passed their replays
   on the exact merged tree. Run `make live` if needed, then `make probe-live`.
3. Run `make stable-check PR=number` with the actual menu PR number. It checks
   that the clean checkout, remote main and squash commit match, #3 and #4
   are closed, the core, native and browser jobs passed **on that main
   commit**, and both local packages match their test receipts.
4. Once authorised, run `make stable-tag PR=number` to create the annotated
   tag locally, then `make stable-push PR=number` to publish just that tag.
   Each command repeats the checks. The publisher verifies both the remote
   tag object and the commit it names. Record these IDs and CI links on #19
   alongside the installation evidence. Leave `stable` fixed on this release.

## Start a feature

From the primary checkout, run `make worktree NAME=audio`. Choose a new short
name with lowercase letters, digits and hyphens. The target syncs main,
checks the published milestone, and creates `feat/audio` from `origin/main`
at `$HOME/.codex/worktrees/audio/flatspell`. Use `make worktrees` to inspect
the paths. Attach the printed directory to the Codex conversation, then run
`make setup` from the **new worktree**.

The worktree's `.git` file points into the primary checkout. The existing
devcontainer mounts both the worktree and the common Git directory at their
host paths. Each checkout has its own Compose project. Git hooks run against
the current checkout and index. Keep the primary checkout in place.

The host reuses `data/cargo`, `data/rustup`, `data/target`, `data/sim` and
`data/web-target` through directory links. Run builds and play tests in one
checkout at a time because the final executables share names. A toolchain
update or cache trim affects all linked checkouts. Logs, node modules,
generated art books, packages, Web sites and receipts stay local to each.

## Test and release

In the feature worktree, use `make status`, `make stage`, `make staged`,
`make diff` and `make commit MSG="..."`. Run `make verify` and `make test-app`
on the clean commit. For the local service, run `make test-service` and
`make test-container` in the same worktree. They never replace the installed build.
Follow [review and publication](development.md#review-and-publish)
through the squash merge. Link the issue and include passing evidence in the
PR. Run `make down` there when finished. Keep the checkout until its evidence
and tested packages have been collected.

Back in the **primary checkout**, run `make sync`. After the main checks pass,
use `make adopt-tested NAME=audio` to copy the tested packages and receipts.
This verifies the source tree and every package file before import. It leaves
the running site and installed Mac app untouched. Run `make deploy-tested`
and then `make local-up` on each release to refresh the server’s matching
save validator. For the host version, relaunch `make live` instead. Check
`make probe-service` to [verify the installation](deploy.md). If the merge changed
the tree or any package differs, use `make deploy` instead. Post the results
on the PR and check the issue state. Subsequent releases keep the original
`stable` tag.

## Version and release notes

Each feature PR gets a manual patch bump unless a larger change is planned.
Change the package version in [Cargo.toml](../game/Cargo.toml) and append
an entry to [releases.json](../game/releases.json). Use a player-facing
title of up to 32 characters and one to four lines of up to 54 characters.
Then run `make lock` and check that only Flatspell’s version changed in
`game/Cargo.lock`. The browser test measures the text in the game font.
Keep the existing entries in order. Each entry’s position is its permanent
release number. The first three shipped as 0.1.0 and have separate numbers.

Both clients check the catalogue at compile time, and the last version must
match the package. The Mac bundle uses that same version. Run `make preview`
and inspect the title and notes captures before staging. Run `make verify`
and `make test-app` on the final tree. Check the newest and oldest pages,
the Back action, and unchanged progress in a browser after deployment.
The save format and the fixed `stable` tag have independent lifecycles.
