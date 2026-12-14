use flatspell::{
    DROP_TICKS, Game, Hazard, HazardKind, Input, LOCKOUT_TICKS, MAGNET_TICKS, POWER_TICKS, Pickup,
    PickupKind, STARS_PER_ROOM,
};

fn empty() -> Game {
    let mut g = Game::new();
    g.pickups.clear();
    g.enemies.clear();
    g.room.hazards.clear();
    g.room.platforms.clear();
    g.player.x = 300.;
    g
}

fn item(g: &mut Game, kind: PickupKind, dx: f32) {
    g.pickups.push(Pickup {
        kind,
        x: g.player.x + dx,
        y: g.player.y + 10.,
    });
}

fn hit(g: &mut Game) {
    g.room.hazards = vec![
        Hazard {
            kind: HazardKind::Spill,
            x: 295.,
            y: 36.,
            w: 20.,
            h: 10.
        };
        2
    ];
    g.step(Input::default());
    g.room.hazards.clear();
}

#[test]
fn collect_scatter_and_recover_a_large_haul_exactly_once() {
    let mut g = empty();
    for _ in 0..117 {
        item(&mut g, PickupKind::Nug, 0.);
    }
    g.step(Input::default());
    assert_eq!(g.nugs, 117);
    hit(&mut g);
    assert_eq!(g.player.hp, g.tuning.max_hp - 1);
    assert_eq!(g.nugs, 0);
    assert_eq!(g.drops.len(), 24);
    assert_eq!(g.drops.iter().map(|d| d.value).sum::<u32>(), 117);
    for _ in 1..LOCKOUT_TICKS {
        g.step(Input::default());
        assert_eq!(g.nugs, 0);
    }
    assert!(g.drops.iter().any(|d| d.x < 285.));
    assert!(g.drops.iter().any(|d| d.x > 315.));
    // Chase both halves as they bounce.
    for i in 0..200 {
        g.step(Input {
            axis: if i < 73 { 1. } else { -1. },
            ..Input::default()
        });
        assert_eq!(g.nugs + g.drops.iter().map(|d| d.value).sum::<u32>(), 117);
    }
    assert!(g.nugs > 0);
    g.player.x = 620.;
    for _ in 0..DROP_TICKS {
        g.step(Input::default());
    }
    assert!(g.drops.is_empty());
}

#[test]
fn pickups_do_not_duplicate_on_doors_or_retries() {
    let mut g = empty();
    g.nugs = 19;
    g.stars = STARS_PER_ROOM;
    g.player.x = g.room.exit;
    g.step(Input::default());
    assert_eq!((g.room_index, g.nugs), (1, 19));
    item(&mut g, PickupKind::Nug, 0.);
    g.step(Input::default());
    assert_eq!(g.nugs, 20);
    g.respawn();
    assert_eq!(g.nugs, 19);
    g.restart();
    assert_eq!(g.nugs, 0);
}

#[test]
fn treasure_opens_once_and_magnet_leaves_stars_in_place() {
    let mut g = empty();
    item(&mut g, PickupKind::Chest, 0.);
    item(&mut g, PickupKind::Magnet, 0.);
    item(&mut g, PickupKind::Nug, 76.);
    item(&mut g, PickupKind::Star, 50.);
    g.step(Input::default());
    assert_eq!(g.power_ticks, POWER_TICKS);
    assert_eq!(g.magnet_ticks, MAGNET_TICKS);
    assert_eq!(g.opened.len(), 1);
    for _ in 0..15 {
        g.step(Input::default());
    }
    assert_eq!((g.nugs, g.stars), (1, 0));
    assert_eq!(g.power_ticks, POWER_TICKS - 15);
    for _ in 0..POWER_TICKS {
        g.step(Input::default());
    }
    assert_eq!((g.power_ticks, g.magnet_ticks), (0, 0));
    assert_eq!(g.opened.len(), 1);
}

#[test]
fn low_electric_arcs_allow_crouching_or_sliding_underneath() {
    let mut g = empty();
    g.room.hazards.push(Hazard {
        kind: HazardKind::Arc,
        x: 296.,
        y: 51.,
        w: 16.,
        h: 16.,
    });
    for vx in [0., g.tuning.run_speed] {
        let mut low = g.clone();
        low.player.vx = vx;
        low.step(Input {
            crouch: true,
            ..Input::default()
        });
        assert_eq!(low.player.hurt, 0);
    }
    g.step(Input::default());
    assert_ne!(g.player.hurt, 0);
}
