---
name: game
purpose: Rust simulation, Bevy client, apartment content and game tests.
owner: project
committed: true
contents: [src, tests, examples, levels, assets, art, tools, web, server, build.rs, Cargo.toml, Cargo.lock, releases.json, dialogue.json, opening.json, visitors.json, stages.json]
---

# Game

Start at the checkout root with `make run` for the desktop game or `make serve`
for the WebAssembly client. [Development](../docs/development.md) covers
setup, release packaging, template updates and testing.

- [Opening](opening.json) sets the scene, shot order, poses, timings and triggers.
- [Stages](stages.json) orders the campaign and assigns the moving platforms.
- [Visitors](visitors.json) defines groups, timing and room placements for each stage.
- [Dialogue](dialogue.json) supplies the optional room conversations.
- [Simulation](src/sim.rs) advances the [player](src/movement.rs), [timed obstacles](src/hazard.rs),
  [spells](src/combat.rs), [treasure](src/loot.rs) and enemy patrols at 60 Hz. [Level data](levels) uses JSON.
- [Bevy client](src/main.rs) samples [controls](src/controls.rs), advances
  [animation](src/animation.rs), renders the [stage](src/stage.rs),
  [characters](src/draw.rs), [effects](src/effects.rs) and [HUD](src/hud.rs) and records [stats](src/debug.rs).
- [Drawing scripts](art) emit [assets](assets) and an [atlas manifest](assets/atlas.json).
  [build.rs](build.rs) validates it and generates the room list and Rust tables.
- [Local server](server) delivers the installed game and regenerated [art book](tools/artbook.py).
- [Menu screens](src/menu_view.rs) and [navigation](src/menu.rs) share selectable actions.
  The [release catalogue](releases.json) is [checked during compilation](src/releases.rs).
  [Campaign files](src/save.rs) preserve a simulation tick. [Save slots](src/slot.rs)
  connect to [macOS and Linux](src/native_save.rs) and the [browser](src/web_save.rs).
- [Tests](tests) include a full playable input route. The [transfer fixture](examples/exchange.rs)
  checks saves in both directions. [Host tools](tools)
  set up and verify the clients and package the [browser launcher](web).

See [gameplay](../docs/gameplay.md), [sprites](../docs/sprites.md) and
[scenery](../docs/scenery.md) before changing content.
