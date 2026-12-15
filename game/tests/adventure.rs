//! Coverage for the room mechanics shown during the input-only F8 replay.
mod route;

use flatspell::{
    Effect, Enemy, EnemyKind, EnemySpawn, Game, HazardKind, Input, PickupKind, Platform,
    PlatformKind, RELEASE_TICK, ROOM_COUNT, Room, STARS_PER_ROOM, Status, TICKS_PER_SECOND,
};

fn practice_room() -> Game {
    let mut game = Game::new();
    game.enemies.clear();
    game.pickups.clear();
    game.room.platforms.clear();
    game.room.hazards.clear();
    game
}

#[test]
fn a_mushroom_launches_on_landing_unless_you_duck() {
    let mut game = practice_room();
    let cap = Platform {
        kind: PlatformKind::Spring,
        x: game.player.x - 24.,
        y: game.room.floor,
        w: 48.,
        h: 20.,
        solid: false,
    };
    game.room.platforms.push(cap);
    // Jump through the cap as Iulia so a fresh down press cannot start Richie's slam.
    game.step(Input {
        switch: true,
        jump: true,
        jump_held: true,
        ..Input::default()
    });
    for _ in 0..TICKS_PER_SECOND {
        game.step(Input {
            jump_held: true,
            ..Input::default()
        });
        assert!(!game.player.bounced);
        if game.player.vy <= 0. {
            break;
        }
    }
    assert!(game.player.y > cap.top());
    let mut ducking = game.clone();
    for _ in 0..TICKS_PER_SECOND {
        game.step(Input::default());
        ducking.step(Input {
            crouch: true,
            ..Input::default()
        });
        if game.player.bounced {
            break;
        }
    }
    assert!(game.player.bounced && !game.player.grounded);
    assert_eq!(game.player.y, cap.top());
    assert!(game.player.vy > game.tuning.jump_speed);
    assert!(game.impacts.iter().any(|i| i.kind == Effect::Spring));
    game.step(Input::default());
    assert!(game.player.y > cap.top() && !game.player.bounced);
    assert_eq!(ducking.player.y, cap.top());
    assert!(ducking.player.grounded && ducking.player.crouching);
    assert!(ducking.impacts.is_empty());
}

#[test]
fn a_wisp_reverses_in_its_patrol_and_only_hurts_when_low_enough() {
    let mut game = practice_room();
    let patrol = EnemySpawn {
        kind: EnemyKind::Wisp,
        x: game.player.x + 80.,
        y: game.room.floor,
        range: 10.,
    };
    game.enemies.push(Enemy::spawn(patrol));
    let mut high = None;
    let mut turned = false;
    for _ in 0..TICKS_PER_SECOND * 5 {
        game.step(Input::default());
        let wisp = game.enemies[0];
        assert!((wisp.x - patrol.x).abs() <= patrol.range);
        assert!(wisp.y >= patrol.y);
        turned |= wisp.facing > 0.;
        if wisp.y > game.player.y + game.player.height() && high.is_none() {
            high = Some(game.clone());
        }
    }
    assert!(turned);
    let mut under = high.expect("Wisp should rise clear of the player's head");
    under.player.x = patrol.x;
    under.step(Input::default());
    assert_eq!(under.player.hp, under.tuning.max_hp);
    for _ in 0..TICKS_PER_SECOND * 3 {
        under.step(Input::default());
        if under.player.hurt > 0 {
            break;
        }
    }
    assert_eq!(under.player.hp, under.tuning.max_hp - 1);
    assert!(under.enemies[0].y < under.player.y + under.player.height());
}

#[test]
fn each_trail_draws_a_single_chain_between_its_endpoints() {
    for i in 0..ROOM_COUNT {
        let room = Room::load(i);
        assert!(!room.trails.is_empty());
        for line in &room.trails {
            for index in 0..line.count {
                let x = line.x + f32::from(index) * line.spacing;
                let t = f32::from(index) / f32::from(line.count - 1);
                let lift = line.arc * (1. - (2. * t - 1.).powi(2));
                let y = line.y + t * line.rise + lift;
                let count = room
                    .pickups
                    .iter()
                    .filter(|item| {
                        item.kind == PickupKind::Nug && item.x == x && (item.y - y).abs() < 0.01
                    })
                    .count();
                assert_eq!(count, 1, "Expected one nug at ({x}, {y}) in {}", room.name);
            }
        }
    }
}

#[test]
fn invalid_nug_trail_lengths_and_spacing_are_rejected() {
    let mut room = Room::load(0);
    let original = room.trails[0];
    room.trails[0].count = 1;
    assert!(room.validate().is_err());
    room.trails[0] = original;
    room.trails[0].spacing = 0.;
    assert!(room.validate().is_err());
}

#[test]
fn the_room_layout_guides_players_to_stars_across_all_three_sections() {
    for i in 0..ROOM_COUNT {
        let room = Room::load(i);
        let section = room.width / STARS_PER_ROOM as f32;
        for j in 0..STARS_PER_ROOM {
            let span = section * j as f32..section * (j + 1) as f32;
            for kind in [PickupKind::Star, PickupKind::Nug] {
                assert!(
                    room.pickups
                        .iter()
                        .any(|p| p.kind == kind && span.contains(&p.x)),
                    "{} section {} has no {kind:?}",
                    room.name,
                    j + 1
                );
            }
        }
    }
}

#[test]
fn replay_demonstrates_special_moves_treasure_and_each_door_unlocking() {
    let mut game = Game::new();
    let mut unlocked = [None; ROOM_COUNT];
    let mut effects = Vec::new();
    let mut passed_spark = false;
    let mut crossed_tap = false;
    let mut passed_over_spout = false;
    let mut slide_under_arc = false;
    let mut die = false;
    let mut missile = false;
    let mut upcast = false;
    let mut powered = false;
    let mut magnet = false;
    for _ in 0..ROOM_COUNT * 2700 {
        game.step(route::input(&game));
        let door = &mut unlocked[game.room_index];
        if game.unlocked() {
            door.get_or_insert(game.tick);
        }
        assert_eq!(game.unlocked_at, *door, "Door in {}", game.room.name);
        let player = game.player;
        for h in &game.room.hazards {
            let gap = (h.x + h.w * 0.5 - player.x).abs();
            match h.kind {
                HazardKind::Tap { .. } if gap < h.w * 0.5 => {
                    assert_eq!(player.hurt, 0);
                    if player.y > h.y + h.h + 44. {
                        passed_over_spout = true;
                    } else {
                        assert_eq!(
                            h.frame(game.tick),
                            flatspell::HazardFrame::Dry,
                            "{} tick {} at {}/{} under {}",
                            game.room.name,
                            game.tick,
                            player.x,
                            player.y,
                            h.x
                        );
                        crossed_tap = true;
                    }
                }
                HazardKind::Rail { .. }
                    if h.frame(game.tick)
                        .contact()
                        .is_some_and(|b| (b.x..b.x + b.w).contains(&player.x)) =>
                {
                    assert!(player.y + player.height() <= h.y && player.slide_ticks > 0);
                    assert_eq!(player.hurt, 0);
                    passed_spark = true;
                }
                _ => (),
            }
        }
        slide_under_arc |= player.slide_ticks > 0
            && game.room.hazards.iter().any(|h| {
                h.kind == HazardKind::Arc
                    && (h.x..h.x + h.w).contains(&player.x)
                    && player.y + player.height() <= h.y
            });
        // A shot can hit its target on the release tick and disappear immediately.
        if player.attack == RELEASE_TICK {
            die |= game.active == 0;
            missile |= game.active == 1 && !player.upcast;
            upcast |= game.active == 1 && player.upcast;
        }
        powered |= game.projectiles.iter().any(|shot| shot.powered);
        magnet |= game.magnet_ticks > 0;
        effects.extend(game.impacts.iter().filter(|i| i.age == 0).map(|i| i.kind));
        if game.status != Status::Playing {
            break;
        }
    }
    assert!(unlocked.iter().all(Option::is_some));
    assert!(
        passed_spark && crossed_tap && passed_over_spout,
        "Replay missed a timed crossing"
    );
    assert!(slide_under_arc, "Replay missed sliding beneath a live arc");
    assert!(
        die && missile && upcast,
        "Released die={die}, missile={missile}, upcast={upcast}"
    );
    assert!(powered && magnet && game.nugs > 0);
    for kind in [
        Effect::Slam,
        Effect::Spring,
        Effect::Bounce,
        Effect::Ember,
        Effect::Bloom,
        Effect::Treasure,
        Effect::Pickup,
    ] {
        assert!(effects.contains(&kind), "Replay did not show {kind:?}");
    }
}
