use flatspell::{
    CAST_TICKS,
    Direction::{self, Down, Forward, Up},
    Effect, Enemy, EnemyKind, EnemySpawn, Game, GameEvent, Input, SLIDE_TICKS, STRIKE_TICKS,
    SWING_TICKS,
};

fn arena() -> Game {
    let mut game = Game::new();
    game.enemies.clear();
    game.pickups.clear();
    game
}

fn target(game: &mut Game, dx: f32, dy: f32) {
    game.enemies.push(Enemy::spawn(EnemySpawn {
        kind: EnemyKind::Bunny,
        x: game.player.x + dx,
        y: game.player.y + dy,
        range: 2.,
    }));
}

fn press(direction: Direction) -> Input {
    Input {
        melee: Some(direction),
        ..Input::default()
    }
}

fn tick(game: &mut Game, input: Input) -> Vec<GameEvent> {
    let mut events = vec![];
    game.step_with_events(input, |event| events.push(event));
    events
}

#[test]
fn forward_hits_before_contact_and_only_in_the_chosen_direction() {
    for hero in [0, 1] {
        for facing in [-1., 1.] {
            let mut g = arena();
            g.active = hero;
            target(&mut g, facing * 13., 0.);
            target(&mut g, facing * 32., 0.);
            target(&mut g, -facing * 35., 0.);
            target(&mut g, facing * 52., 0.);
            let events = tick(
                &mut g,
                Input {
                    axis: facing,
                    ..press(Forward)
                },
            );
            assert_eq!(events, [GameEvent::Swing(hero), GameEvent::Strike]);
            assert_eq!(g.player.hp, g.tuning.max_hp);
            assert!(g.player.vx * facing < 0.);
            assert_eq!((g.hits, g.enemies.len()), (2, 2));
            assert_eq!(
                g.impacts
                    .iter()
                    .filter(|i| i.kind == Effect::Strike)
                    .count(),
                2
            );
            let (x, y, w, h) = g.player.strike_bounds().unwrap();
            assert_eq!(
                (x, y),
                (
                    g.player.x + 20. * facing,
                    g.player.y + g.player.height() * 0.5
                )
            );
            assert_eq!((w, h), (15., 13.));
            for _ in 1..SWING_TICKS {
                assert!(tick(&mut g, Input::default()).is_empty());
            }
            assert_eq!(g.hits, 2);
        }
    }
}

#[test]
fn vertical_strikes_recoil_away_from_the_target_and_down_beats_a_new_slam() {
    for hero in [0, 1] {
        for direction in [Up, Down] {
            let mut g = arena();
            g.active = hero;
            g.player.grounded = false;
            g.player.y += 60.;
            target(&mut g, 0., 30.);
            target(&mut g, 0., -26.);
            target(&mut g, 30., 0.);
            let mut miss = g.clone();
            let input = Input {
                crouch: direction == Down,
                ..press(direction)
            };
            miss.enemies.clear();
            miss.step(input);
            assert!(!miss.player.slamming && miss.player.vy < 0.);
            assert_eq!(
                tick(&mut g, input),
                [GameEvent::Swing(hero), GameEvent::Strike]
            );
            assert_eq!(g.hits, 1);
            assert!(!g.player.slamming);
            let (x, y, w, h) = g.player.strike_bounds().unwrap();
            assert_eq!((x, w, h), (g.player.x, 13., 15.));
            if direction == Down {
                assert_eq!(y, g.player.y - 10.);
                assert!(g.enemies.iter().all(|e| e.y >= g.player.y));
                assert!(g.player.vy > 0. && g.player.vy < g.tuning.jump_speed);
                g.step(Input::default());
                assert!(g.player.y > miss.player.y);
            } else {
                assert_eq!(y, g.player.y + 33.);
                assert!(
                    g.enemies
                        .iter()
                        .all(|e| e.y < g.player.y + g.player.height())
                );
                assert!(g.player.vy < miss.player.vy);
            }
        }
    }
}

#[test]
fn consecutive_presses_restart_the_arc_during_cast_and_swap_clears_it() {
    let mut g = arena();
    let attack = Input {
        attack: true,
        axis: 1.,
        ..press(Forward)
    };
    assert_eq!(tick(&mut g, attack), [GameEvent::Swing(0)]);
    let left = g.player.cooldown;
    assert_eq!(tick(&mut g, press(Up)), [GameEvent::Swing(0)]);
    let swing = g.player.swing.unwrap();
    assert_eq!((swing.direction, swing.age), (Up, 0));
    assert_eq!(
        (g.player.attack, g.player.cooldown),
        (CAST_TICKS - 1, left - 1)
    );
    assert_eq!(tick(&mut g, press(Up)), [GameEvent::Swing(0)]);
    assert_eq!(g.player.swing.unwrap().age, 0);
    g.step(Input {
        switch: true,
        ..Input::default()
    });
    assert!(g.player.strike_center().is_none());
    assert_eq!(tick(&mut g, press(Up)), [GameEvent::Swing(1)]);
}

#[test]
fn late_contact_hits_during_active_frames_but_not_the_follow_through() {
    let mut g = arena();
    g.step(press(Forward));
    for age in 1..SWING_TICKS {
        if age == STRIKE_TICKS - 1 || age == STRIKE_TICKS {
            target(&mut g, 31., 0.);
        }
        g.step(Input {
            axis: -1.,
            ..Input::default()
        });
        assert_eq!(g.player.facing, -1.);
        assert_eq!(g.player.swing.unwrap().facing, 1.);
        assert_eq!(g.player.swing.unwrap().age, age);
        assert_eq!(g.player.strike_bounds().is_some(), age < STRIKE_TICKS);
        assert!(g.player.strike_center().is_some());
    }
    assert_eq!((g.hits, g.enemies.len()), (1, 1));
    g.step(Input::default());
    assert!(g.player.swing.is_none());
}

#[test]
fn a_grounded_down_press_swings_forward_and_preserves_slide_jump_and_slam() {
    let mut g = arena();
    g.player.vx = g.tuning.run_speed;
    g.step(Input {
        crouch: true,
        ..press(Down)
    });
    assert_eq!(g.player.swing.unwrap().direction, Forward);
    assert_eq!(g.player.slide_ticks, SLIDE_TICKS);
    let jump = Input {
        jump_held: true,
        ..Input::default()
    };
    g.step(Input { jump: true, ..jump });
    for _ in 0..4 {
        g.step(jump);
    }
    assert!(!g.player.grounded && g.player.vy > 0.);
    g.step(Input {
        crouch: true,
        ..Input::default()
    });
    assert!(g.player.slamming && g.player.swing.is_none());
}

#[test]
fn recoil_allows_a_turn_or_dive_on_the_very_next_tick() {
    let mut g = arena();
    target(&mut g, 28., 0.);
    target(&mut g, -28., 0.);
    g.step(press(Forward));
    assert_eq!(g.hits, 1);
    assert!(g.player.vx < 0.);
    g.step(Input {
        axis: -1.,
        ..press(Forward)
    });
    assert_eq!(g.player.swing.unwrap().facing, -1.);
    assert_eq!(g.hits, 2);
    assert!(g.player.vx > 0.);

    let mut air = arena();
    air.player.grounded = false;
    air.player.y += 48.;
    target(&mut air, 28., 0.);
    air.step(press(Forward));
    assert_eq!(air.hits, 1);
    air.step(Input {
        crouch: true,
        ..Input::default()
    });
    assert!(air.player.slamming && air.player.swing.is_none());
}
