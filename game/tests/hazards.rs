use flatspell::{
    Game, GameEvent, Hazard, HazardFrame, HazardKind, Input, PLAYER_WIDTH, Room, Status,
};

fn tap() -> Hazard {
    Room::load(2)
        .hazards
        .into_iter()
        .find(|h| matches!(h.kind, HazardKind::Tap { .. }))
        .unwrap()
}

fn rail() -> Hazard {
    Room::load(1)
        .hazards
        .into_iter()
        .find(|h| matches!(h.kind, HazardKind::Rail { .. }))
        .unwrap()
}

fn isolated(h: Hazard, tick: u64, x: f32) -> Game {
    let mut g = Game::new();
    g.room.platforms.clear();
    g.room.hazards = vec![h];
    g.enemies.clear();
    g.pickups.clear();
    g.tick = tick;
    g.player.x = x;
    g
}

#[test]
fn tap_warns_fills_drains_and_goes_dry() {
    let h = tap();
    for t in 0..42 {
        assert!(matches!(h.frame(t), HazardFrame::Drip(p) if (0.0..1.0).contains(&p)));
        assert!(h.frame(t).contact().is_none());
    }
    let mut last = 0.;
    for t in 42..48 {
        let b = h.frame(t).contact().unwrap();
        assert!(b.h > last);
        assert!((b.y + b.h - h.y - h.h).abs() < 0.001);
        last = b.h;
    }
    for t in 47..86 {
        let b = h.frame(t).contact().unwrap();
        assert_eq!((b.x, b.y, b.w, b.h), (h.x, h.y, h.w, h.h));
    }
    for t in 86..92 {
        let b = h.frame(t).contact().unwrap();
        assert_eq!(b.y, h.y);
        assert!(b.h < last && b.h > 0.);
        last = b.h;
    }
    for t in 92..194 {
        assert_eq!(h.frame(t), HazardFrame::Dry);
    }
    assert_eq!(h.frame(0), h.frame(194));
    assert_eq!(h.frame(u64::MAX), h.frame(u64::MAX % 194));
}

#[test]
fn only_the_current_water_column_hurts() {
    let h = tap();
    for (t, hit) in [
        (41, 0),
        (42, 0),
        (47, 1),
        (85, 1),
        (91, 1),
        (92, 0),
        (120, 0),
    ] {
        let mut g = isolated(h, t - 1, h.x + h.w * 0.5);
        g.step(Input::default());
        assert_eq!(g.tuning.max_hp - g.player.hp, hit, "tick {t}");
    }
    for (x, hits) in [
        (h.x - PLAYER_WIDTH / 2., 0),
        (h.x - PLAYER_WIDTH / 2. + 0.1, 1),
        (h.x + h.w + PLAYER_WIDTH / 2., 0),
        (h.x + h.w + PLAYER_WIDTH / 2. - 0.1, 1),
    ] {
        let mut g = isolated(h, 55, x);
        g.step(Input::default());
        assert_eq!(g.tuning.max_hp - g.player.hp, hits);
    }
    let mut g = isolated(h, 41, h.x + 2.);
    g.player.y = h.y + h.h - 14.;
    g.player.grounded = false;
    g.step(Input::default());
    assert_eq!(
        g.tuning.max_hp - g.player.hp,
        1,
        "near the spout before the floor gets wet"
    );
    g.step(Input::default());
    assert_eq!(
        g.tuning.max_hp - g.player.hp,
        1,
        "ordinary contact immunity still applies"
    );
}

#[test]
fn rail_reverses_and_only_the_spark_can_hit() {
    let mut h = rail();
    let x = |t| h.frame(t).contact().unwrap().x;
    assert_eq!(x(0), h.x);
    assert_eq!(x(48), h.x + 36.);
    for t in 0..48 {
        assert_eq!(x(t), x(96 - t));
        assert!(x(t + 1) > x(t));
    }
    for (tick, crouch, hits) in [(48, false, 0), (96, false, 1), (96, true, 0)] {
        let mut g = isolated(h, tick - 1, h.x + h.w * 0.5);
        g.step(Input {
            crouch,
            ..Input::default()
        });
        assert_eq!(g.tuning.max_hp - g.player.hp, hits);
    }
    let original = h;
    if let HazardKind::Rail { ref mut offset, .. } = h.kind {
        *offset = 47;
    }
    assert_eq!(h.frame(1), original.frame(48));
}

#[test]
fn hazards_freeze_resume_and_restart_from_the_room_clock() {
    for (room, h) in [(1, rail()), (2, tap())] {
        let mut g = Game::practice(room).unwrap();
        for _ in 0..58 {
            g.step(Input::default());
        }
        let saved = g.save_json().unwrap();
        let mut resumed = Game::from_save(&saved).unwrap();
        for _ in 0..194 {
            assert_eq!(h.frame(g.tick), h.frame(resumed.tick));
            g.step(Input::default());
            resumed.step(Input::default());
        }
        g.status = Status::Dead;
        let paused = g.tick;
        for _ in 0..60 {
            g.step(Input::default());
        }
        assert_eq!(g.tick, paused);
        g.respawn();
        assert_eq!(g.tick, 0);
        assert_eq!(g.room_index, room);
        assert_eq!(h.frame(g.tick), h.frame(0));
    }
}

#[test]
fn validate_cycle_durations_and_full_sweep_before_play() {
    let mut room = Room::load(1);
    let mut h = rail();
    h.x = room.exit - 52.;
    room.hazards = vec![h];
    assert!(room.validate().is_err(), "far end reaches door");
    let mut bad = rail();
    for kind in [
        HazardKind::Rail {
            travel: 36,
            ticks: 0,
            offset: 0,
        },
        HazardKind::Rail {
            travel: 36,
            ticks: 1,
            offset: 0,
        },
        HazardKind::Rail {
            travel: 36,
            ticks: 6,
            offset: 12,
        },
        HazardKind::Tap {
            warning: 0,
            flow: 10,
            edge: 2,
            dry: 12,
            offset: 1,
        },
        HazardKind::Tap {
            warning: 42,
            flow: 10,
            edge: 10,
            dry: 12,
            offset: 1,
        },
        HazardKind::Tap {
            warning: 42,
            flow: 10,
            edge: 2,
            dry: 0,
            offset: 0,
        },
        HazardKind::Tap {
            warning: 42,
            flow: 10,
            edge: 2,
            dry: 1,
            offset: 55,
        },
    ] {
        bad.kind = kind;
        room.hazards = vec![bad];
        assert!(room.validate().is_err(), "accepted {bad:?}");
    }
    assert!(
        serde_json::from_str::<HazardKind>(
            r#"{"rail":{"travel":36,"ticks":48,"offset":0,"other":0}}"#
        )
        .is_err()
    );
}
#[test]
fn warning_sounds_once_per_drop_and_only_near_the_tap() {
    let mut h = tap();
    if let HazardKind::Tap { ref mut offset, .. } = h.kind {
        *offset = 193;
    }
    for (distance, near) in [(240., true), (270., false), (-270., false)] {
        let mut game = isolated(h, 0, h.x + distance);
        let mut cues = vec![];
        for tick in 1..=388 {
            game.step_with_events(Input::default(), |event| {
                if matches!(event, GameEvent::Drip | GameEvent::Pour) {
                    cues.push((tick, event));
                }
            });
        }
        if near {
            use flatspell::GameEvent::{Drip, Pour};
            assert_eq!(
                cues,
                [
                    (1, Drip),
                    (22, Drip),
                    (43, Pour),
                    (195, Drip),
                    (216, Drip),
                    (237, Pour)
                ]
            );
        } else {
            assert!(cues.is_empty());
        }
    }
}
