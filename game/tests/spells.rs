use flatspell::{Effect, EnemyKind, EnemySpawn, Game, Input, Spell};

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
