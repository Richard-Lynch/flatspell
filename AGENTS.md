<!-- Seeded by template-core: this file is yours. -->
# AGENTS.md

Rules for any agent working in flatspell.

## Find your way: REPO.md → PURPOSE.md → MODULE.md

Read the docs before the code. Three kinds of doc describe this repo, each with validated YAML
frontmatter (a flat subset: `key: value` or `key: [a, b]`, one per line):

- **`REPO.md`** (root): what the repo is, its stacks and entrypoints, and an index of every
  directory and module (between the `dk:index` markers; generated, never edited by hand).
- **`PURPOSE.md`** (every top-level directory): what the directory is for, who owns it (`template`
  or `project`) and whether it is committed.
- **`MODULE.md`** (every module under `python/src/<package>/modules/`): what the module does, its
  status, the interfaces it serves and `depends_on`, the other modules it may import.

## Rules

- **Use `make` for every operation** including Git and GitHub. Run it from the checkout root.
  Use `make setup` once. The desktop GPU, Rust, WebGL and art targets run on the host.
  Keep tools checkout-local under `data/` and `game/art/node_modules/`. Template checks
  and Git hooks run in the devcontainer. Use `make check` before declaring work done.
- Keep the annotated `stable` tag fixed on the verified menu release. **After stable,
  each change needs its own issue, worktree, topic branch and reviewed PR.** From the
  primary checkout run `make worktree NAME=description`. Attach the printed path to the
  conversation, then work in that checkout on `feat/description`. Keep builds sequential
  across worktrees because they share Rust caches. Reserve the primary checkout for
  `main`, `make sync` and deployment. See [workflow](docs/workflow.md).
- Review `make status`, `make stage` and `make staged` before `make commit MSG="..."`.
  Use `make push` and `make pr MSG="..." FILE=logs/pr.md` only when publication is
  authorised. Link the issue, wait for green CI with `make checks`, and record passing
  evidence before closing it. The protected branch accepts squash merges only.
  See [development](docs/development.md).
- **Lifecycles** (add a stack or module, take a template release, clean up...) are listed in
  `docs/template/lifecycles.md`, each with its make target and the `.claude/skills/template-*`
  skill that drives it: use them rather than the tools underneath.
- **Is it the template's problem?** If a failure involves a file headed `managed by template-core`
  or `Seeded by template-core`, `dk`, the make bridge, a hook, the devcontainer, CI or a Renovate
  preset, or began with a template update, `make template-why FILE=<path>` says whose it is. Don't
  patch an owned file: report it with the `template-friction` skill (`make friction`), and work
  around it only in a project-owned place, with a comment linking the issue.
- Every development operation is a make target (`make` lists them). Add this project's own to
  `project.mk`, with a `## ` description; never edit the template-owned `Makefile` or `stack.mk`.
- **Ownership.** Files headed `managed by template-core` are the template's: never edit them here;
  change the template and take it with `make update`. Files headed `Seeded by template-core` (this
  one, README.md, REPO.md, the config overlays such as `python/ruff.toml`) were written once and
  are yours. Answers change through `make update ARGS="-d <question>=<value>"`.
- For each feature PR bump the package version and append one player-facing entry to
  `game/releases.json`. Follow [version and release notes](docs/workflow.md#version-and-release-notes).
- Use Rust for game code, Python stdlib for host tools and JavaScript for the vector artwork
  and browser tests. Keep the game rules independent of the renderer.
- Session output and scratch files go in `logs/`. Cache builds and exports in `data/`.
  Keep personal reference images and machine-specific paths out of commits.

## Game changes

1. Read [game/PURPOSE.md](game/PURPOSE.md) and the appropriate guide under `docs/`.
   The Rust library owns the 60 Hz simulation. `game/src/main.rs` owns the Bevy client.
2. Add a test for each new rule. Use `make sim-test` as you work. When a jump or room
   changes, update the input-only route in `game/tests/route/mod.rs`. The same route must
   win in tests, desktop and the browser. Keep F8 free of teleports and invulnerability.
3. Treat `game/art/*.mjs` as the drawing source. Edit poses and layout there, run `make art`
   and commit the generated PNG files and `game/assets/atlas.json` with their sources. Use
   `make sprites` to inspect an export or `make timing` to retime existing drawings. See [sprites](docs/sprites.md) and [scenery](docs/scenery.md).
4. Run `make format` and `make check`. Use `make verify` after changing input, play,
   rendering, the gallery or artwork. Use `make test-app` to check packaging. Inspect the saved frames in `logs/`. Document any
   new procedure in a guide and expose it through `project.mk`.
