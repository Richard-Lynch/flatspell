use super::*;
use crate::{Game, Hazard, HazardKind, Input, ROOM_COUNT, Spell, Status};
use serde_json::{Value, json};

const RAW: &str = include_str!("../../encounters.json");

#[test]
fn route_preview_matches_the_game_at_every_tick_including_waits_and_turns() {
    assert!(validate(RAW).unwrap() >= 13);
    let frames: Value = serde_json::from_str(&preview(RAW).unwrap()).unwrap();
    let config: Value = serde_json::from_str(RAW).unwrap();
    for room in (0..ROOM_COUNT).map(Room::load) {
        let Some(actors) = config["rooms"][&room.name]["actors"].as_array() else {
            continue;
        };
        for actor in actors {
            let index = actor["spawn"].as_u64().unwrap() as usize;
            let name = actor["path"].as_str().unwrap();
            let mut e = Enemy::authored(&room, index);
            let mut p = Game::new().player;
            p.x = -1000.;
            let cycle = &frames[&room.name][name];
            for (tick, sample) in cycle.as_array().unwrap().iter().enumerate() {
                if tick > 0 {
                    e.think(&room, tick as u64, p, &[], &mut |_| {
                        panic!("unexpected signal")
                    });
                }
                let pair: [f32; 2] = serde_json::from_value(sample.clone()).unwrap();
                assert_eq!(pair, [e.x, e.y], "{name} tick {tick}");
            }
            assert_eq!(e.at(), Point::new(e.patrol.x, e.patrol.y));
        }
    }
}

#[test]
fn bad_routes_and_overrides_report_the_actor_or_setting() {
    fn rejects(path: &str, value: Value, why: &str) {
        let mut config: Value = serde_json::from_str(RAW).unwrap();
        *config.pointer_mut(path).unwrap() = value;
        let err = validate(&config.to_string()).unwrap_err();
        assert!(err.contains(why), "{err} should mention {why}");
    }
    rejects(
        "/rooms/Bedroom/paths/bedside-hop/points/1/x",
        json!(-30),
        "point 2",
    );
    rejects(
        "/rooms/Bedroom/paths/bedside-hop/points/0/x",
        json!(473),
        "spawn",
    );
    rejects(
        "/rooms/Bedroom/paths/bedside-hop/points/1/wait",
        json!(601),
        "wait",
    );
    rejects("/rooms/Bedroom/paths/bedside-hop/speed", json!(0), "speed");
    rejects(
        "/rooms/Lounge/actors/1/tuning",
        json!({"rise":0}),
        "point 1 to 2",
    );
    rejects(
        "/rooms/Lounge/actors/1/tuning",
        json!({"drop":20}),
        "point 2 to 1",
    );
    rejects(
        "/rooms/Lounge/actors/1/tuning",
        json!({"runaway":1}),
        "runaway",
    );
    rejects(
        "/rooms/Lounge/actors/1/tuning",
        json!({"kind":"wisp"}),
        "kind",
    );
    rejects("/rooms/Lounge/actors/1/spawn", json!(1), "repeated spawn");
    rejects("/profiles/lantern/budget", json!(0), "budget");
    rejects("/profiles/silk/alert_ticks", json!(4), "alert_ticks");
    rejects(
        "/profiles/pouncer/rules/0/action",
        json!("dodge"),
        "invalid",
    );
    rejects(
        "/rooms/Kitchen/actors/2/tuning/rules/1/priority",
        json!(1),
        "priorities",
    );
}

fn shot(x: f32, y: f32) -> Projectile {
    Projectile {
        spell: Spell::Missile,
        powered: false,
        x,
        y,
        vx: 345.,
        vy: 0.,
        age: 0,
        bounces: 0,
        trail: [(x, y); 7],
    }
}

#[test]
fn only_a_blocked_enemy_plan_recovers_when_loading_a_new_shelf() {
    let room = Room::load(1);
    let old = room.without_routes();
    let mut game = Game::practice(1).unwrap();
    game.room = old;
    game.pickups = game.room.pickups.clone();
    let e = &mut game.enemies[4];
    let mut b = e.brain.unwrap();
    let enc = catalog::get(&game.room, b.spawn).unwrap();
    b.phase(Mode::Warning, enc.profile.alert_ticks);
    b.action = Some(Action::Pursue);
    b.target = Some(Point::new(1376., 209.));
    e.brain = Some(b);
    assert!(e.valid_position(&game.room));
    assert!(!e.valid_position(&room));
    let at = e.at();
    let new = Game::from_save(&game.save_json().unwrap()).unwrap();
    assert_eq!(new.enemies[4].mode(), Mode::Recover);
    assert_eq!(new.enemies[4].at(), at);
    assert_eq!(new.enemies[1].brain, game.enemies[1].brain);

    // A flyer *inside* the new shelf cannot wait there either.
    game.enemies[4].x = 1376.;
    game.enemies[4].y = 209.;
    let new = Game::from_save(&game.save_json().unwrap()).unwrap();
    assert_eq!(new.enemies[4].mode(), Mode::Recover);
    assert_eq!(new.enemies[4].at(), at);
    assert!(new.enemies[4].valid_position(&room));
}

#[test]
fn incoming_spell_beats_approach_and_the_warning_fires_once() {
    let game = Game::practice(2).unwrap();
    let room = &game.room;
    let mut p = game.player;
    let mut e = game.enemies[4];
    p.x = 1110.;
    p.y = 90.;
    let shot = shot(1105., e.y + 6.);
    let mut ordinary = e;
    ordinary.think(room, 0, p, &[], &mut |_| {});
    assert_eq!(ordinary.brain.unwrap().action, Some(Action::Pursue));
    let mut warnings = Vec::new();
    for t in 0..17 {
        e.think(room, t, p, &[shot], &mut |ev| warnings.push(ev));
        assert_eq!(e.mode(), Mode::Warning);
        assert_eq!(e.at(), game.enemies[4].at());
        assert_eq!(e.brain.unwrap().action, Some(Action::Dodge));
    }
    let target = e.target().unwrap();
    let mut dodged = false;
    for t in 17..80 {
        e.think(room, t, p, &[shot], &mut |ev| warnings.push(ev));
        assert!(e.valid_position(room));
        dodged |= e.mode() == Mode::Dodge;
        if e.mode() == Mode::Recover {
            break;
        }
    }
    assert!(dodged);
    assert_eq!(e.mode(), Mode::Recover);
    assert_eq!(target, e.at());
    assert_eq!(warnings, [GameEvent::Alert(EnemyKind::Wisp)]);
}

#[test]
fn follows_a_moving_leader_loses_contact_and_returns_without_warping() {
    let game = Game::new();
    let mut e = game.enemies[8];
    let mut p = game.player;
    p.x = 2870.;
    let mut sightings = Vec::new();
    for tick in 0..58 {
        if tick >= 30 {
            p.x = 2910.;
        }
        e.think(&game.room, tick, p, &[], &mut |_| {});
        if e.mode() == Mode::Pursuit {
            sightings.push(e.target().unwrap().x);
        }
    }
    assert!(sightings.contains(&2870.) && sightings.contains(&2910.));
    assert!((e.x - e.patrol.x).abs() > e.patrol.range);
    p.x = 30.;
    let mut states = Vec::new();
    for tick in 58..370 {
        let before = e.at();
        e.think(&game.room, tick, p, &[], &mut |_| {});
        assert!(before.distance(e.at()) < 2.);
        assert!(e.valid_position(&game.room));
        if states.last() != Some(&e.mode()) {
            states.push(e.mode());
        }
    }
    assert_eq!(
        states,
        [Mode::Pursuit, Mode::Recover, Mode::Return, Mode::Patrol]
    );
}

#[test]
fn moving_obstruction_stalls_then_releases_a_patrol_without_teleporting() {
    let mut g = Game::new();
    let mut e = g.enemies[0];
    for t in 0..30 {
        e.think(&g.room, t, g.player, &[], &mut |_| {});
    }
    let here = e.at();
    assert!(here.x > 465.);
    g.room.hazards.push(Hazard {
        kind: HazardKind::Steam,
        x: 487.,
        y: 36.,
        w: 5.,
        h: 200.,
    });
    for t in 30..78 {
        e.think(&g.room, t, g.player, &[], &mut |_| {});
        assert_eq!(e.at(), here);
    }
    g.room.hazards.last_mut().unwrap().x = 800.;
    for t in 78..130 {
        let at = e.at();
        e.think(&g.room, t, g.player, &[], &mut |_| {});
        assert!(at.distance(e.at()) <= 1.);
    }
    assert!(e.x > here.x + 18.);
}

#[test]
fn blocked_sight_and_high_shelves_never_produce_chase_jitter() {
    let mut g = Game::new();
    let mut e = g.enemies[0];
    g.player.x = 564.;
    g.player.y = 36.;
    assert!(
        catalog::get(&g.room, 0)
            .unwrap()
            .leader(&e, &g.room, g.player)
            .is_none()
    );
    // Remove the neighbouring box or the bunny can climb via a second hop.
    g.room.platforms.clear();
    // A high one-way top can be seen through but cannot be jumped to.
    g.room.platforms.push(crate::Platform {
        kind: crate::PlatformKind::Shelf,
        x: 490.,
        y: 128.,
        w: 40.,
        h: 10.,
        solid: false,
    });
    g.player.x = 510.;
    g.player.y = 138.;
    let start = e.at();
    for t in 0..37 {
        e.think(&g.room, t, g.player, &[], &mut |_| {});
        assert_eq!(e.at(), start);
    }
    assert_eq!(e.mode(), Mode::Recover);
}

#[test]
fn swap_and_reload_during_chase_preserve_future_ticks_and_sounds() {
    let mut g = Game::new();
    g.player.x = 2867.;
    for tick in 0..52 {
        g.step(Input {
            switch: tick == 34,
            ..Input::default()
        });
    }
    assert_eq!(g.active, 1);
    assert_eq!(g.enemies[8].mode(), Mode::Pursuit);
    assert!((g.enemies[8].x - g.room.enemies[8].x).abs() > g.room.enemies[8].range);
    let bytes = g.save_json().unwrap();
    let mut copy = Game::from_save(&bytes).unwrap();
    assert_eq!(copy.save_json().unwrap(), bytes);
    for tick in 0..220 {
        let input = Input {
            axis: if tick < 38 { -1. } else { 1. },
            jump: tick == 32,
            jump_held: (32..54).contains(&tick),
            switch: tick == 64,
            ..Input::default()
        };
        let step = |g: &mut Game| {
            let mut cues = Vec::new();
            g.step_with_events(input, |ev| cues.push(ev));
            (g.save_json().unwrap(), cues)
        };
        assert_eq!(step(&mut g), step(&mut copy));
    }
}

#[test]
fn death_freezes_the_warning_and_retry_restores_spawn_waits() {
    let mut g = Game::new();
    g.player.hp = 1;
    g.player.x = g.enemies[0].x;
    g.step(Input::default());
    assert_eq!(g.status, Status::Dead);
    let dead = g.save_json().unwrap();
    for _ in 0..80 {
        g.step(Input::default());
    }
    assert_eq!(dead, g.save_json().unwrap());
    g.respawn();
    assert_eq!(g.save_json().unwrap(), Game::new().save_json().unwrap());
}
