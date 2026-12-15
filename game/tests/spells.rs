use flatspell::{
    CAST_TICKS, CHARGED_TICKS, Effect, EnemyKind, EnemySpawn, Game, GameEvent, Input, Pickup,
    PickupKind, RELEASE_TICK, SPELL_TICKS, Spell,
};

fn sandbox() -> Game {
    let mut g = Game::new();
    g.room.platforms.clear();
    g.room.hazards.clear();
    g.enemies.clear();
    g.pickups.clear();
    g
}

fn cast(g: &mut Game, upward: bool) {
    g.step(Input {
        attack: !upward,
        upcast: upward,
        ..Input::default()
    });
    for _ in 0..6 {
        assert!(g.projectiles.is_empty());
        g.step(Input::default());
    }
}

fn enemy(g: &mut Game, x: f32, y: f32) {
    g.enemies.push(flatspell::Enemy::spawn(EnemySpawn {
        kind: EnemyKind::Bunny,
        x,
        y,
        range: 2.,
    }));
}

#[test]
fn roll_has_a_ballistic_apex_bounce_and_finite_splash() {
    let mut g = sandbox();
    cast(&mut g, true);
    assert_eq!(g.player.cooldown, 0, "E belongs to Iulia");
    cast(&mut g, false);
    let die = g.projectiles[0];
    assert_eq!(die.spell, Spell::Die);
    assert!(die.vy > 0.);
    let mut peak = die.y;
    let mut bounced = false;
    for i in 0..65 {
        g.step(Input {
            switch: i == 0,
            ..Input::default()
        });
        if let Some(p) = g.projectiles.first() {
            assert_eq!(p.spell, Spell::Die);
            peak = peak.max(p.y);
            bounced |= p.bounces == 1 && p.vy > 0.;
        }
    }
    assert!(peak > die.y + 16. && bounced);
    assert!(g.projectiles.is_empty());
    assert!(g.impacts.iter().any(|i| i.kind == Effect::Ember));
}

#[test]
fn die_bursts_hit_groups_but_a_normal_missile_stops_at_the_first() {
    for id in 0..=1 {
        let mut g = sandbox();
        g.active = id;
        enemy(&mut g, 86., 36.);
        enemy(&mut g, 101., 36.);
        enemy(&mut g, 211., 43.);
        cast(&mut g, false);
        for _ in 0..40 {
            g.step(Input::default());
        }
        assert_eq!(g.hits, if id == 0 { 2 } else { 1 });
        assert!(g.enemies.iter().any(|e| e.x > 200.));
    }
}

#[test]
fn missiles_preserve_one_axis_and_pierce_only_when_enchanted() {
    for up in [true, false] {
        let mut g = sandbox();
        g.active = 1;
        g.power_ticks = 8;
        if up {
            enemy(&mut g, 65., 100.);
            enemy(&mut g, 65., 150.);
        } else {
            enemy(&mut g, 166., 36.);
            enemy(&mut g, 193., 36.);
        }
        cast(&mut g, up);
        let first = g.projectiles[0];
        assert_eq!(first.spell, Spell::Missile);
        for _ in 0..29 {
            g.step(Input::default());
            let s = g.projectiles[0];
            assert_eq!(first.vy, s.vy);
            assert_eq!(first.vx, s.vx);
            if up {
                assert_eq!(first.x, s.x);
            } else {
                assert_eq!(first.y, s.y);
            }
        }
        assert_eq!(g.hits, 2);
        assert_eq!(g.power_ticks, 0);
    }
}

#[test]
fn a_wall_blocks_missiles_and_a_shelf_catches_dice() {
    let mut g = Game::new();
    g.active = 1;
    cast(&mut g, false);
    for _ in 0..20 {
        g.step(Input::default());
    }
    assert!(g.projectiles.is_empty());
    assert!(
        g.impacts
            .iter()
            .any(|i| i.kind == Effect::Bloom && i.x < 155.)
    );
    let mut g = sandbox();
    g.room.platforms.push(flatspell::Platform {
        kind: flatspell::PlatformKind::Shelf,
        x: 138.,
        y: 47.,
        w: 100.,
        h: 9.,
        solid: false,
    });
    cast(&mut g, false);
    for _ in 0..31 {
        g.step(Input::default());
    }
    assert_eq!(g.projectiles[0].bounces, 1);
    assert!(g.projectiles[0].y > 56.);
}

#[test]
fn slam_hits_both_sides_of_the_landing_and_expires() {
    let mut g = sandbox();
    enemy(&mut g, 30., 36.);
    enemy(&mut g, 100., 36.);
    enemy(&mut g, 185., 36.);
    for i in 0..32 {
        g.step(Input {
            jump: i == 0,
            jump_held: true,
            crouch: i == 19,
            ..Input::default()
        });
    }
    assert_eq!((g.hits, g.enemies.len()), (2, 1));
    assert_eq!(
        g.impacts.iter().filter(|i| i.kind == Effect::Slam).count(),
        1
    );
    for _ in 0..30 {
        g.step(Input::default());
    }
    assert!(g.impacts.is_empty());
}

#[test]
fn both_heroes_recharge_offstage_and_iulias_two_directions_share_one_timer() {
    let mut g = sandbox();
    let forward = Input {
        attack: true,
        ..Input::default()
    };
    g.step(forward);
    g.step(Input {
        switch: true,
        upcast: true,
        ..Input::default()
    });
    assert_eq!(
        (g.active, g.player.cooldown, g.player.reserve_cooldown),
        (1, SPELL_TICKS, SPELL_TICKS - 1)
    );
    for _ in RELEASE_TICK..CAST_TICKS {
        g.step(forward);
    }
    assert_eq!(g.projectiles.len(), 1, "the interrupted die never releases");
    assert!(g.projectiles[0].vy > 0. && g.projectiles[0].vx == 0.);
    // Return to Richie. Holding cast can start a new spell exactly at ready.
    g.step(Input {
        switch: true,
        ..forward
    });
    while g.tick < u64::from(SPELL_TICKS) {
        assert_eq!(g.player.attack, 0);
        g.step(forward);
    }
    assert_eq!((g.player.cooldown, g.player.reserve_cooldown), (1, 2));
    let mut events = Vec::new();
    g.step_with_events(forward, |event| events.push(event));
    assert_eq!(events, [GameEvent::Ready(0)]);
    assert_eq!(
        (g.player.attack, g.player.cooldown),
        (CAST_TICKS, SPELL_TICKS)
    );
    g.step_with_events(forward, |event| events.push(event));
    assert_eq!(events, [GameEvent::Ready(0), GameEvent::Ready(1)]);
    assert_eq!(
        (g.player.reserve_cooldown, g.player.reserve_cooldown_total),
        (0, 0)
    );
}

#[test]
fn a_chest_powers_the_cast_that_starts_on_pickup_even_if_power_expires_before_release() {
    for hero in [0, 1] {
        let mut g = sandbox();
        g.active = hero;
        g.pickups.push(Pickup {
            kind: PickupKind::Chest,
            x: g.player.x,
            y: g.player.y + 5.,
        });
        g.step(Input {
            attack: hero == 0,
            upcast: hero == 1,
            ..Input::default()
        });
        assert_eq!(
            (g.player.cooldown, g.player.cooldown_total),
            (CHARGED_TICKS, CHARGED_TICKS)
        );
        g.power_ticks = 1;
        let held = Input {
            attack: true,
            ..Input::default()
        };
        for elapsed in 1..CHARGED_TICKS {
            g.step(held);
            assert_eq!(g.player.cooldown, CHARGED_TICKS - elapsed);
            if elapsed == CAST_TICKS - RELEASE_TICK {
                assert_eq!(g.power_ticks, 0);
                assert!(g.projectiles[0].powered);
            }
        }
        g.step(held);
        assert_eq!(
            (g.player.cooldown, g.player.cooldown_total),
            (SPELL_TICKS, SPELL_TICKS)
        );
        assert_eq!(g.player.attack, CAST_TICKS);
        assert!(!g.player.upcast);
    }
}
