mod route;

use flatspell::{Game, Input, ROOM_COUNT, STARS_PER_ROOM, Status};

#[test]
fn clear_the_apartment_using_only_controller_inputs() {
    let mut game = Game::new();
    for index in 0..ROOM_COUNT {
        assert_eq!(game.room_index, index);
        assert_eq!(game.tick, 0);
        assert_eq!(game.player.hp, game.tuning.max_hp);
        let active_at_entry = game.active;
        let mut fought = false;
        let mut cleared_hazard = false;
        let mut collected = 0;
        for _ in 0..2700 {
            let input = route::input(&game);
            let p = game.player;
            game.step(input);
            assert_eq!(
                game.player.hurt,
                0,
                "Took damage in room {index} at tick {} from {p:?}, active {}, nearby {:?}",
                game.tick,
                game.active,
                game.enemies
                    .iter()
                    .filter(|e| (e.x - p.x).abs() < 45.)
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                game.player.hp, game.tuning.max_hp,
                "Hurt in room {index} at {p:?}"
            );
            if game.room_index != index || game.status != Status::Playing {
                break;
            }
            collected = game.stars;
            fought |= game.hits > 0;
            cleared_hazard |= game
                .room
                .hazards
                .iter()
                .any(|h| p.x >= h.x && p.x <= h.x + h.w && p.y > h.y + h.h);
        }
        assert_ne!(game.active, active_at_entry);
        assert!(fought, "No combat in room {index}");
        assert!(cleared_hazard, "No hazard crossed in room {index}");
        assert_eq!(collected, STARS_PER_ROOM, "Room {index}: {:?}", game.player);
        assert!(
            game.room_index == index + 1 || game.status == Status::Won,
            "Stuck in room {index}: {:?}",
            game.player
        );
    }
    assert!(
        game.buddy,
        "The replay should wake Buddy and bring him through the door"
    );
    assert_eq!(game.status, Status::Won);
    let finished_at = game.tick;
    game.step(Input::default());
    assert_eq!(game.tick, finished_at);
    game.restart();
    assert!(!game.buddy);
    assert_eq!(
        (game.room_index, game.active, game.status),
        (0, 0, Status::Playing)
    );
}

#[test]
fn wading_into_the_kitchen_spill_costs_hearts_then_retries_at_the_checkpoint() {
    let mut game = Game::new();
    for _ in 0..5000 {
        if game.room_index == 2 {
            break;
        }
        game.step(route::input(&game));
    }
    assert_eq!(game.room.name, "Kitchen");
    let mut hits = Vec::new();
    // Steer back into the spill after every knockback.
    for _ in 0..600 {
        let hp = game.player.hp;
        game.step(Input {
            axis: (145.0 - game.player.x).clamp(-1.0, 1.0),
            switch: game.tick == 0,
            ..Input::default()
        });
        if game.player.hp < hp {
            hits.push(game.tick);
        }
    }
    assert_eq!(game.status, Status::Dead);
    assert_eq!(hits.len(), usize::from(game.tuning.max_hp));
    assert!(hits.windows(2).all(|pair| pair[1] - pair[0] >= 80));
    assert_eq!(hits.last(), Some(&game.tick), "Death freezes the room");
    let active = game.active;
    game.respawn();
    assert_eq!(game.status, Status::Playing);
    assert_eq!(game.room_index, 2);
    assert_eq!(game.active, active);
    assert_eq!(game.player.x, game.room.spawn);
    assert_eq!(game.player.hp, game.tuning.max_hp);
    assert_eq!((game.stars, game.hits, game.tick), (0, 0, 0));
}
