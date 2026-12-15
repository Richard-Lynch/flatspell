//! Real inputs only. Every pair of low and high choices must work with each
//! leader alone, including a full-health exit through the three-star gate.
mod route;

use flatspell::{Direction, Game, Input, ROOM_COUNT, STARS_PER_ROOM, Status};

/// A solo run needs a few different parries, since missiles fly straight
/// and dice fall. Iulia can jump the low spark where Richie would slam.
fn solo(game: &Game, branches: u8) -> Input {
    let mut input = route::plan(game, branches);
    input.switch = false;
    let p = game.player;
    let near = |at: f32| (at..at + 4.).contains(&p.x) && p.swing.is_none();
    let first_high = branches & 1 != 0;
    let second_high = branches & 2 != 0;
    match (game.room_index, game.active) {
        (0, 0) if (!second_high && near(2862.)) || near(3798.) => {
            input.melee = Some(Direction::Forward)
        }
        (1, 1) => {
            if near(if first_high { 2135. } else { 2138. })
                || near(if first_high { 4092. } else { 4089. })
            {
                input.melee = Some(Direction::Forward);
            }
            if near(if first_high { 2787. } else { 2784. }) || near(4668.) {
                input.melee = Some(Direction::Down);
            }
            if !second_high && (3720. ..3930.).contains(&p.x) {
                input.crouch = false;
                input.jump = p.grounded && p.x >= 3740.;
                if p.x > 3786. && p.vy > 0. {
                    input.jump_held = false;
                }
            }
        }
        (2, 0) if near(773.) || (!second_high && near(2821.)) => {
            input.melee = Some(Direction::Forward)
        }
        _ => (),
    }
    input
}

#[test]
fn climb_or_pass_under_every_pair_without_swapping_or_taking_damage() {
    for room in 0..ROOM_COUNT {
        for leader in 0..2 {
            for branches in 0..4 {
                let mut g = Game::practice(room).unwrap();
                // Choose the leader at the door and leave them in control.
                g.active = leader;
                let mut stars = 0;
                let mut exits = 0;
                let mut flags = 0;
                for _ in 0..2700 {
                    let p = g.player;
                    assert_eq!(g.active, leader);
                    assert_eq!(
                        p.hurt, 0,
                        "Room {room} / {leader} / {branches} at x {}",
                        p.x
                    );
                    stars = g.stars;
                    for (i, r) in g.room.routes.iter().enumerate() {
                        if g.checkpoint() == Some(r.checkpoint) {
                            flags |= 1 << i;
                        }
                        if p.grounded && p.y == r.landing.y && (p.x - r.landing.x).abs() < 34. {
                            exits |= 1 << i;
                        }
                    }
                    g.step(solo(&g, branches));
                    if g.room_index != room || g.status != Status::Playing {
                        break;
                    }
                }
                assert_eq!(stars, STARS_PER_ROOM);
                assert_eq!(
                    flags, branches,
                    "Wrong chests in room {room}, leader {leader}"
                );
                assert_eq!(
                    exits & branches,
                    branches,
                    "Missed a marked landing in room {room}, leader {leader}"
                );
                assert!(
                    g.room_index == room + 1 || g.status == Status::Won,
                    "Stuck in room {room} at {:?}",
                    g.player
                );
            }
        }
    }
}

#[test]
fn the_live_demo_opens_a_flag_in_each_room_and_can_resume_there() {
    let mut g = Game::new();
    let mut saved = [false; ROOM_COUNT];
    for _ in 0..ROOM_COUNT * 2700 {
        let i = g.room_index;
        g.step(route::input(&g));
        if !saved[i]
            && let Some(flag) = g.checkpoint()
        {
            let mut retry = Game::from_save(&g.save_json().unwrap()).unwrap();
            let progress = (g.nugs, g.stars, g.hits, g.tick);
            retry.respawn();
            assert_eq!((retry.nugs, retry.stars, retry.hits, retry.tick), progress);
            assert_eq!((retry.player.x, retry.player.y), (flag.x, flag.y));
            saved[i] = true;
        }
        if g.status != Status::Playing {
            break;
        }
    }
    assert_eq!(saved, [true; ROOM_COUNT]);
}

#[test]
fn missing_a_step_returns_to_a_playable_lower_surface() {
    for index in 0..ROOM_COUNT {
        for route in flatspell::Room::load(index).routes {
            let mut g = Game::practice(index).unwrap();
            for _ in 0..2500 {
                if g.player.grounded
                    && g.player.y == route.platforms[0].top()
                    && (route.entry.x..route.checkpoint.x).contains(&g.player.x)
                {
                    break;
                }
                g.step(route::plan(&g, 3));
            }
            let first = route.platforms[0];
            assert_eq!(g.player.y, first.top(), "{}", route.name);
            // Walk off the first step instead of jumping to the second.
            // A missed step above Vinyl's bass drum can bounce us again.
            // Keep the usual limit unless we actually hit a spring.
            let mut bounced = false;
            for tick in 0..160 {
                if tick >= 100 && !bounced {
                    break;
                }
                g.step(Input {
                    axis: 1.,
                    ..Input::default()
                });
                bounced |= g.player.bounced;
                if g.player.grounded && g.player.y < first.top() {
                    break;
                }
            }
            assert!(
                g.player.grounded && g.player.y < first.top(),
                "{}",
                route.name
            );
            assert_eq!(g.status, Status::Playing);
            assert_ne!(g.checkpoint(), Some(route.checkpoint));
            assert!(g.save_json().is_ok());
        }
    }
}
