//! The first expansion keeps old campaigns and makes motion part of the world clock.
mod route;

use flatspell::{
    Game, Hazard, HazardKind, Input, PLAYER_WIDTH, PickupKind, Platform, PlatformKind, Room, Status,
};

const KITCHEN_WIN: &str = include_str!("fixtures/kitchen-0.1.16.json");

fn resume(g: &Game) -> Game {
    let raw = g.save_json().unwrap();
    let restored = Game::from_save(&raw).unwrap();
    assert_eq!(restored.save_json().unwrap(), raw);
    restored
}

#[test]
fn old_kitchen_victory_keeps_the_party_and_opens_the_two_new_rooms() {
    let mut g = Game::from_save(KITCHEN_WIN).unwrap();
    assert_eq!((g.active, g.nugs, g.buddy), (1, 505, true));
    for (room, name) in [(3, "Bathroom"), (4, "Balcony")] {
        assert_eq!(g.room.name, name);
        assert_eq!(
            (g.room_index, g.status, g.tick, g.stars),
            (room, Status::Playing, 0, 0)
        );
        let entry = g.save_json().unwrap();
        for _ in 0..600 {
            g.step(Input::default());
            assert_eq!(g.player.hp, g.tuning.max_hp);
        }
        // A retry before the first high chest restores exactly this door.
        g = resume(&g);
        g.respawn();
        assert_eq!(g.save_json().unwrap(), entry);
        for _ in 0..2700 {
            g.step(route::input(&g));
            if g.room_index != room || g.status != Status::Playing {
                break;
            }
        }
        assert!(g.buddy && g.nugs > 505);
        g = resume(&g);
    }
    assert_eq!((g.room_index, g.status), (5, Status::Playing));
    assert!(Game::from_save(&KITCHEN_WIN.replace("\"nugs\":505", "\"nugs\":600")).is_err());
}

#[test]
fn previous_balcony_victory_enters_the_dream_once() {
    let old = include_str!("fixtures/balcony-0.1.17.json");
    let game = Game::from_save(old).unwrap();
    assert_eq!(
        (game.room_index, game.status, game.tick, game.stars),
        (5, Status::Playing, 0, 0)
    );
    assert_eq!((game.active, game.buddy, game.nugs), (1, true, 799));
    assert_eq!(game.room.name, "Clockwork");
    let mut resumed = resume(&game);
    resumed.respawn();
    assert_eq!(resumed.save_json().unwrap(), game.save_json().unwrap());
    assert!(Game::from_save(&old.replace("\"nugs\":799", "\"nugs\":800")).is_err());
}

fn first_pot(r: &Room) -> Platform {
    *r.platforms
        .iter()
        .find(|p| matches!(p.kind, PlatformKind::Planter { .. }))
        .unwrap()
}

#[test]
fn each_planter_carries_a_rider_out_and_back_without_drift() {
    let game = Game::practice(4).unwrap();
    let mut tested = 0;
    for pot in &game.room.platforms {
        let PlatformKind::Planter {
            swing,
            ticks,
            offset,
        } = pot.kind
        else {
            continue;
        };
        tested += 1;
        let period = u64::from(ticks) * 2;
        let start = period - u64::from(offset);
        assert_eq!(pot.at(start).x, pot.x - f32::from(swing));
        assert_eq!(pot.at(start + period / 2).x, pot.x + f32::from(swing));
        assert_eq!(pot.at(u64::MAX).x, pot.at(u64::MAX % period).x);
        let mut g = game.clone();
        g.enemies.clear();
        g.pickups.clear();
        g.player.x = pot.at(0).x + pot.w / 2.;
        g.player.y = pot.top();
        for tick in 1..=period * 3 {
            g.step(Input::default());
            assert!(g.player.grounded && g.player.y == pot.top());
            assert_eq!(g.player.vx, 0.);
            assert!((g.player.x - pot.at(tick).x - pot.w / 2.).abs() < 0.002);
            assert_eq!(g.player.hp, g.tuning.max_hp);
        }
    }
    assert!(tested > 0);
}

#[test]
fn resume_on_a_moving_edge_and_jump_off_without_inheriting_the_swing() {
    let mut g = Game::practice(4).unwrap();
    let p = first_pot(&g.room);
    g.player.y = p.top();
    // At entry the basket is left of its authored rectangle.
    g.player.x = p.x + p.w - 1.;
    assert!(g.save_json().is_err());
    g.player.x = p.at(0).x + 1.;
    assert!(g.player.x + PLAYER_WIDTH / 2. < p.x);
    let mut saved = resume(&g);
    for tick in 1..=40 {
        let input = Input {
            jump: tick == 24,
            jump_held: tick >= 24,
            ..Input::default()
        };
        saved.step(input);
        g.step(input);
        assert_eq!(g.save_json().unwrap(), saved.save_json().unwrap());
        let expected = p.at(tick.min(24)).x + 1.;
        assert!((g.player.x - expected).abs() < 0.002);
        assert_eq!(g.player.grounded, tick < 24);
    }
}

#[test]
fn invalid_timing_or_an_obstruction_at_either_turn_is_rejected() {
    let r = Room::load(4);
    let p = first_pot(&r);
    let idx = r.platforms.iter().position(|v| v.x == p.x).unwrap();
    for (swing, ticks, offset) in [
        (0, 80, 0),
        (12, 0, 0),
        (16, 40, 0),
        (12, 80, 160),
        (50, 180, 0),
    ] {
        let mut bad = r.clone();
        bad.platforms[idx].kind = PlatformKind::Planter {
            swing,
            ticks,
            offset,
        };
        assert!(bad.validate().is_err());
    }
    for x in [p.x - 12., p.x + p.w + 10.] {
        let mut bad = r.clone();
        bad.hazards.push(Hazard {
            kind: HazardKind::Steam,
            x,
            y: p.top(),
            w: 4.,
            h: 18.,
        });
        assert!(bad.validate().unwrap_err().contains("Planters"));
        bad.hazards.pop();
        bad.platforms.push(Platform {
            kind: PlatformKind::Bamboo,
            x,
            y: p.y,
            w: 4.,
            h: p.h,
            solid: false,
        });
        assert!(bad.validate().unwrap_err().contains("Planters"));
    }
}

#[test]
fn every_new_reward_has_its_own_space_outside_the_swing_and_shelves() {
    for room in 3..flatspell::ROOM_COUNT {
        let r = Room::load(room);
        for (i, a) in r.pickups.iter().enumerate() {
            for b in r.pickups.iter().skip(i + 1) {
                let gap = if a.kind == PickupKind::Nug && b.kind == PickupKind::Nug {
                    15.
                } else {
                    19.
                };
                assert!(
                    (a.x - b.x).hypot(a.y - b.y) >= gap,
                    "{a:?} too close to {b:?}"
                );
            }
            for p in &r.platforms {
                let dx = if let PlatformKind::Planter { swing, .. } = p.kind {
                    f32::from(swing)
                } else {
                    0.
                };
                assert!(
                    a.x + 6. <= p.x - dx
                        || a.x - 6. >= p.x + p.w + dx
                        || a.y - 6. >= p.top()
                        || a.y + 6. <= p.y,
                    "{a:?} in {p:?}"
                );
            }
        }
    }
}

// Test the original contact area even for a heart at full HP or a nug
// that a magnet would already have lifted. No teleport or damage boost.
fn reached(game: &Game, item: &flatspell::Pickup) -> bool {
    let p = game.player;
    let r = flatspell::PICKUP_RADIUS;
    (p.x - item.x).abs() < PLAYER_WIDTH / 2. + r
        && p.y + p.height() > item.y - r
        && p.y < item.y + r
}

// If both straight runs miss a reward, try letting go of D near it,
// stepping off a ledge or jumping. Each attempt starts from a real input
// prefix. Only the buttons change. The room clock and enemies stay live.
fn detour(g: &Game, branches: u8, item: &flatspell::Pickup) -> bool {
    if !(item.x - 155. ..=item.x + 10.).contains(&g.player.x) {
        return false;
    }
    for (jump, stop) in [(false, true), (false, false), (true, true)] {
        if jump && !g.player.grounded {
            continue;
        }
        let mut copy = g.clone();
        for frame in 0..80 {
            let input = Input {
                axis: if stop && copy.player.x > item.x - 10. {
                    0.
                } else {
                    1.
                },
                jump: jump && frame == 0,
                jump_held: jump,
                crouch: false,
                attack: true,
                ..route::plan(&copy, branches)
            };
            copy.step(input);
            if copy.room_index != g.room_index
                || copy.player.hurt > 0
                || copy.status != Status::Playing
                || copy.player.x > item.x + 16.
            {
                break;
            }
            if reached(&copy, item) {
                return true;
            }
        }
    }
    false
}

#[test]
fn every_new_pickup_can_be_reached_individually_with_normal_inputs() {
    for room in 3..flatspell::ROOM_COUNT {
        let mut pending = Room::load(room).pickups;
        let mut previous = Vec::new();
        for branch in [0, 3] {
            let mut g = Game::practice(room).unwrap();
            for _ in 0..2700 {
                if g.room_index != room || g.status != Status::Playing {
                    break;
                }
                assert_eq!(g.player.hurt, 0);
                pending.retain(|p| !reached(&g, p));
                if g.tick.is_multiple_of(4) {
                    previous.push((branch, g.clone()));
                }
                g.step(route::plan(&g, branch));
            }
        }
        for item in pending {
            assert!(
                previous.iter().rev().any(|(b, g)| detour(g, *b, &item)),
                "Room {room} missed {item:?}"
            );
        }
    }
}
