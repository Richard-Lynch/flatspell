//! Snapshots must preserve the *next* tick, including private movement buffers.
mod route;

use flatspell::{Game, Input, MAX_SAVE_BYTES, PickupKind, PlatformKind, ROOM_COUNT, Status};
use serde_json::{Value, json};

fn resume(game: &Game) -> Game {
    let json = game.save_json().unwrap();
    assert!(json.len() <= MAX_SAVE_BYTES);
    let loaded = Game::from_save(&json).unwrap();
    assert_eq!(loaded.save_json().unwrap(), json);
    assert_eq!(loaded.hits, game.hits);
    assert_eq!(loaded.stars, game.stars);
    loaded
}

#[test]
fn practice_starts_fresh_in_any_authored_room() {
    for index in 0..ROOM_COUNT {
        let g = resume(&Game::practice(index).unwrap());
        assert_eq!(g.room_index, index);
        assert_eq!(g.player.x, g.room.spawn);
        assert_eq!(g.player.hp, g.tuning.max_hp);
        assert_eq!((g.tick, g.active, g.stars, g.nugs), (0, 0, 0, 0));
        assert!(!g.buddy);
    }
    assert!(Game::practice(ROOM_COUNT).is_none());
    assert!(Game::practice(usize::MAX).is_none());
}

#[test]
fn held_down_survives_a_jump_without_becoming_a_new_slam_press() {
    let mut game = Game::new();
    let held = Input {
        axis: 0.37,
        crouch: true,
        jump_held: true,
        ..Input::default()
    };
    game.step(held);
    game.step(Input { jump: true, ..held });
    let mut loaded = resume(&game);
    for _ in 0..8 {
        loaded.step(held);
        game.step(held);
        assert!(!loaded.player.slamming);
        assert_eq!(loaded.player.x, game.player.x);
        assert_eq!(loaded.player.y, game.player.y);
    }
    // Releasing jump must still cut the ascent after loading.
    loaded.step(Input::default());
    game.step(Input::default());
    assert!(loaded.player.vy < loaded.tuning.jump_speed * 0.5);
    assert_eq!(loaded.save_json().unwrap(), game.save_json().unwrap());
}

#[test]
fn repeatedly_resuming_the_input_only_route_matches_an_uninterrupted_win() {
    let mut original = Game::new();
    let mut loaded = resume(&original);
    let mut checkpoint_nugs = 0;
    let mut retries = 0;
    let mut mid_cast = false;
    let mut mid_slide = false;
    for _ in 0..ROOM_COUNT * 2700 {
        let input = route::input(&original);
        original.step(input);
        loaded.step(input);
        if original.tick == 0 {
            checkpoint_nugs = original.nugs;
        }
        let casting = !mid_cast && !original.projectiles.is_empty();
        let sliding = !mid_slide && original.player.slide_ticks > 0;
        mid_cast |= casting;
        mid_slide |= sliding;
        if casting
            || sliding
            || original.tick.is_multiple_of(97)
            || original.status != Status::Playing
        {
            loaded = resume(&loaded);
            assert_eq!(loaded.save_json().unwrap(), original.save_json().unwrap());
            if original.tick == 97 && original.room_index > 0 {
                let mut retry = loaded.clone();
                retry.respawn();
                assert_eq!(retry.nugs, checkpoint_nugs);
                assert_eq!(retry.active, original.active);
                assert_eq!(retry.buddy, original.buddy);
                assert!(retry.drops.is_empty());
                retries += 1;
            }
        }
        if original.status != Status::Playing {
            break;
        }
    }
    assert_eq!(retries, ROOM_COUNT - 1);
    assert!(mid_cast && mid_slide && loaded.buddy);
    assert_eq!(loaded.status, Status::Won);
}

#[test]
fn dropping_a_nug_and_running_out_of_hearts_both_round_trip() {
    let mut game = Game::new();
    game.tuning.gravity = 805.;
    let nug = game
        .pickups
        .iter()
        .find(|p| p.kind == PickupKind::Nug)
        .unwrap();
    game.player.x = nug.x;
    game.player.y = nug.y;
    game.step(Input::default());
    assert!(game.nugs > 0);
    let spill = game.room.hazards[0];
    game.player.x = spill.x + spill.w / 2.;
    game.player.y = spill.y;
    let mut last_heart = game.clone();
    last_heart.player.hp = 1;
    last_heart.step(Input::default());
    assert_eq!(resume(&last_heart).status, Status::Dead);
    game.step(Input::default());
    assert!(!game.drops.is_empty());
    let mut loaded = resume(&game);
    for _ in 0..40 {
        game.step(Input::default());
        loaded.step(Input::default());
    }
    assert_eq!(loaded.save_json().unwrap(), game.save_json().unwrap());
}

#[test]
fn a_save_never_supplies_the_room_layout() {
    let mut game = Game::new();
    let hazards = game.room.hazards.len();
    game.room.hazards.clear();
    game.room.platforms[0].kind = PlatformKind::Box;
    let saved = game.save_json().unwrap();
    assert!(!saved.contains("platforms"));
    let restored = Game::from_save(&saved).unwrap();
    assert_eq!(restored.room.hazards.len(), hazards);
    game.room.platforms[0].w += 1.;
    assert!(Game::from_save(&game.save_json().unwrap()).is_err());
}

#[test]
fn reject_truncation_excess_data_and_edits_to_otherwise_valid_progress() {
    let good = Game::new().save_json().unwrap();
    assert!(Game::from_save(&good[..good.len() - 1]).is_err());
    assert!(Game::from_save(&(good.clone() + &" ".repeat(MAX_SAVE_BYTES))).is_err());
    let mut file: Value = serde_json::from_str(&good).unwrap();
    file["state"]["player"]["extra"] = json!(true);
    assert!(Game::from_save(&file.to_string()).is_err());
    file["state"]["player"]
        .as_object_mut()
        .unwrap()
        .remove("extra");
    file["state"]["player"]["hp"] = json!(3);
    assert!(Game::from_save(&file.to_string()).is_err());
    file = serde_json::from_str(&good).unwrap();
    file["version"] = json!(999);
    assert!(Game::from_save(&file.to_string()).is_err());
}

#[test]
fn a_contact_tick_preserves_the_swing_hit_and_both_spell_clocks() {
    use flatspell::{Direction, Effect, GameEvent};
    let mut game = Game::new();
    game.player.x = game.enemies[0].x - 24.;
    let cast = Input {
        attack: true,
        ..Input::default()
    };
    game.step(cast);
    game.step(Input {
        switch: true,
        melee: Some(Direction::Forward),
        ..cast
    });
    assert_eq!(game.hits, 1);
    assert!(game.impacts.iter().any(|i| i.kind == Effect::Strike));
    assert!(game.player.cooldown > 0 && game.player.reserve_cooldown > 0);
    let mut restored = resume(&game);
    for _ in 0..=game.player.cooldown {
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        game.step_with_events(cast, |event| expected.push(event));
        restored.step_with_events(cast, |event| actual.push(event));
        assert_eq!(actual, expected);
        assert!(
            !actual
                .iter()
                .any(|e| matches!(e, GameEvent::Strike | GameEvent::Swing(_)))
        );
    }
    assert_eq!(game.save_json().unwrap(), restored.save_json().unwrap());
}

#[test]
fn two_charged_shots_per_hero_can_overlap_and_resume() {
    use flatspell::{CAST_TICKS, CHARGED_TICKS, RELEASE_TICK};
    let mut game = Game::new();
    let chest = game
        .pickups
        .iter()
        .find(|item| item.kind == PickupKind::Chest)
        .unwrap();
    game.player.x = chest.x;
    game.player.y = chest.y - 12.;
    let windup = CAST_TICKS - RELEASE_TICK + 1;
    for tick in 0..CHARGED_TICKS + 2 * windup {
        game.step(Input {
            attack: true,
            switch: tick == windup || tick == CHARGED_TICKS || tick == CHARGED_TICKS + windup,
            ..Input::default()
        });
    }
    assert_eq!(game.projectiles.len(), 4);
    assert!(game.projectiles.iter().all(|q| q.powered));
    resume(&game);
}
