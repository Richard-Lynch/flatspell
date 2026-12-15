//! Checkpoint progress is derived from the room's opened treasure.
//! Place the player at authored rewards here. Traversal is tested by input.
use flatspell::{
    CAST_TICKS, Game, GameEvent, HazardKind, Input, PickupKind, RELEASE_TICK, ROOM_COUNT, Room,
    Spot, Status,
};

fn resume(game: &Game) -> Game {
    let json = game.save_json().unwrap();
    let restored = Game::from_save(&json).unwrap();
    assert_eq!(restored.save_json().unwrap(), json);
    restored
}

fn at(spot: Spot) -> (f32, f32) {
    (spot.x, spot.y)
}

fn open(game: &mut Game, spot: Spot) {
    (game.player.x, game.player.y) = at(spot);
    let mut chests = 0;
    game.step_with_events(Input::default(), |event| {
        if event == GameEvent::Pickup(PickupKind::Chest) {
            chests += 1;
        }
    });
    assert_eq!(chests, 1);
    assert_eq!(game.checkpoint().map(at), Some(at(spot)));
}

fn cast_missile(game: &mut Game) {
    game.step(Input {
        switch: game.active == 0,
        attack: true,
        ..Input::default()
    });
    for _ in RELEASE_TICK..CAST_TICKS {
        game.step(Input::default());
    }
    assert!(!game.projectiles.is_empty());
}

#[test]
fn every_route_resumes_mid_jump_with_a_live_spell_at_height() {
    for index in 0..ROOM_COUNT {
        let room = Room::load(index);
        assert!(!room.routes.is_empty());
        for route in room.routes {
            let mut g = Game::practice(index).unwrap();
            open(&mut g, route.checkpoint);
            cast_missile(&mut g);
            g.step(Input {
                jump: true,
                jump_held: true,
                ..Input::default()
            });
            assert!(!g.player.grounded && g.player.y > route.checkpoint.y);
            assert!(!g.projectiles.is_empty());
            let mut restored = resume(&g);
            assert_eq!(restored.checkpoint().map(at), Some(at(route.checkpoint)));
            for tick in 0..60 {
                let input = Input {
                    jump_held: tick < 10,
                    ..Input::default()
                };
                g.step(input);
                restored.step(input);
            }
            assert_eq!(g.save_json().unwrap(), restored.save_json().unwrap());
        }
    }
}

fn collect(game: &mut Game, kind: PickupKind) {
    let item = *game.pickups.iter().find(|p| p.kind == kind).unwrap();
    game.player.x = item.x;
    game.player.y = item.y - 12.;
    game.step(Input::default());
    assert!(!game.pickups.contains(&item));
}

#[test]
fn retry_preserves_permanent_progress_and_never_pays_out_a_chest_twice() {
    let mut g = Game::new();
    g.buddy = true;
    g.enemies.remove(0);
    g.hits = 1;
    collect(&mut g, PickupKind::Nug);
    collect(&mut g, PickupKind::Star);
    collect(&mut g, PickupKind::Magnet);
    let high = g.room.routes[0].checkpoint;
    open(&mut g, high);
    cast_missile(&mut g);
    assert!(g.magnet_ticks > 0 && g.power_ticks > 0 && g.nugs > 0);
    assert!(!g.impacts.is_empty());
    let mut retry = resume(&g);
    retry.respawn();
    assert_eq!((retry.player.x, retry.player.y), at(high));
    assert_eq!(
        (retry.player.hp, retry.player.cooldown),
        (g.tuning.max_hp, 0)
    );
    assert_eq!((retry.power_ticks, retry.magnet_ticks), (0, 0));
    assert!(retry.projectiles.is_empty() && retry.impacts.is_empty());
    assert_eq!((retry.tick, retry.active, retry.nugs), (g.tick, 1, g.nugs));
    assert_eq!((retry.stars, retry.hits), (1, 1));
    assert!(retry.buddy);
    assert_eq!(retry.pickups, g.pickups);
    let state = |game: &Game| {
        serde_json::from_str::<serde_json::Value>(&game.save_json().unwrap()).unwrap()
    };
    let (before, after) = (state(&g), state(&retry));
    for key in ["opened", "enemies", "brains"] {
        assert_eq!(before["state"][key], after["state"][key]);
    }

    // A fatal hit scatters the carried nuggets. Retrying cannot bring the
    // scattered drops, their original pickups or the chest boost back.
    let spill = g
        .room
        .hazards
        .iter()
        .find(|h| h.kind == HazardKind::Spill)
        .unwrap();
    retry.player.x = spill.x + spill.w / 2.;
    retry.player.y = spill.y;
    retry.player.hp = 1;
    retry.step(Input::default());
    assert_eq!(retry.status, Status::Dead);
    assert!(!retry.drops.is_empty());
    let mut again = resume(&retry);
    for _ in 0..2 {
        again.respawn();
        assert_eq!(again.status, Status::Playing);
        assert_eq!((again.player.x, again.player.y), at(high));
        assert_eq!(again.player.hp, g.tuning.max_hp);
        assert_eq!(again.player.hurt, 0);
        assert!(again.player.grounded && again.drops.is_empty());
        again.step_with_events(Input::default(), |event| {
            assert_ne!(event, GameEvent::Pickup(PickupKind::Chest));
        });
        assert_eq!((again.power_ticks, again.nugs), (0, 0));
        assert_eq!(again.opened.len(), g.opened.len());
        again = resume(&again);
    }
}

#[test]
fn ordinary_chests_neither_set_nor_replace_the_latest_route_checkpoint() {
    let mut g = Game::new();
    collect(&mut g, PickupKind::Chest);
    assert!(g.checkpoint().is_none());
    g.respawn();
    assert_eq!((g.player.x, g.tick), (g.room.spawn, 0));
    assert!(g.opened.is_empty());

    for route in Room::load(0).routes.into_iter().rev() {
        open(&mut g, route.checkpoint);
    }
    let latest = g.room.routes[0].checkpoint;
    collect(&mut g, PickupKind::Chest);
    assert_eq!(resume(&g).checkpoint().map(at), Some(at(latest)));
    g.opened.reverse();
    assert!(g.save_json().is_err());
}
