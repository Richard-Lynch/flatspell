//! Events describe accepted actions on this tick, even if the room changes.
mod route;

use flatspell::{
    Game, GameEvent, Hazard, HazardKind, Input, LOCKOUT_TICKS, Pickup, PickupKind, RELEASE_TICK,
    ROOM_COUNT, SPELL_TICKS, STARS_PER_ROOM, Spell, Status,
};

fn tick(game: &mut Game, input: Input) -> Vec<GameEvent> {
    let mut events = Vec::new();
    game.step_with_events(input, |event| events.push(event));
    events
}

#[test]
fn jump_sounds_on_takeoff_including_a_buffered_press() {
    let mut g = Game::new();
    let held = Input {
        jump_held: true,
        ..Input::default()
    };
    let press = Input { jump: true, ..held };
    assert_eq!(tick(&mut g, press), [GameEvent::Jump]);
    assert!(tick(&mut g, held).is_empty());
    assert!(tick(&mut g, press).is_empty(), "no double jump");
    for _ in 0..60 {
        if g.player.vy < 0. && g.player.y < g.room.floor + 8. {
            break;
        }
        assert!(tick(&mut g, held).is_empty());
    }
    assert!(!g.player.grounded);
    assert!(tick(&mut g, press).is_empty(), "still airborne at input");
    for _ in 0..3 {
        if g.player.grounded {
            break;
        }
        assert!(tick(&mut g, held).is_empty());
    }
    assert!(g.player.grounded);
    assert_eq!(tick(&mut g, held), [GameEvent::Jump]);
    assert!(g.player.vy > 0.);
}

#[test]
fn a_cancelled_cast_is_silent_and_holding_fires_once_per_release() {
    let mut g = Game::new();
    let attack = Input {
        attack: true,
        ..Input::default()
    };
    assert!(tick(&mut g, attack).is_empty());
    let switch = Input {
        switch: true,
        ..Input::default()
    };
    assert_eq!(tick(&mut g, switch), [GameEvent::Swap]);
    let mut releases = 0;
    let mut ready = Vec::new();
    for _ in 0..2 * SPELL_TICKS {
        let events = tick(&mut g, attack);
        if g.player.attack == RELEASE_TICK {
            assert_eq!(events, [GameEvent::Cast(Spell::Missile)]);
            releases += 1;
        } else {
            ready.extend(events);
        }
    }
    assert_eq!(releases, 2);
    assert_eq!(ready, [GameEvent::Ready(0), GameEvent::Ready(1)]);
}

#[test]
fn overlapping_spills_hurt_once_and_the_scattered_nug_can_be_collected_again() {
    use PickupKind::{Chest, Heart, Magnet, Nug};
    let mut g = Game::new();
    let idle = Input::default();
    let item = |kind| Pickup {
        kind,
        x: g.player.x,
        y: g.player.y + 10.,
    };
    g.pickups = vec![item(Heart), item(Chest), item(Magnet), item(Nug)];
    let events = tick(&mut g, idle);
    assert_eq!(events.len(), 3);
    for kind in [Chest, Magnet, Nug] {
        assert!(events.contains(&GameEvent::Pickup(kind)));
    }
    assert!(
        tick(&mut g, idle).is_empty(),
        "full hearts leave the pickup alone"
    );
    let spill = Hazard {
        kind: HazardKind::Spill,
        x: g.player.x - 12.,
        y: g.room.floor,
        w: 24.,
        h: 8.,
    };
    g.room.hazards = vec![spill; 2];
    assert_eq!(tick(&mut g, idle), [GameEvent::Hurt]);
    assert_eq!(g.nugs, 0);
    assert_eq!(tick(&mut g, idle), [GameEvent::Pickup(Heart)]);
    let mut recovered = Vec::new();
    for age in 2..=60 {
        recovered.extend(tick(&mut g, idle));
        if age < LOCKOUT_TICKS {
            assert!(recovered.is_empty());
        }
    }
    assert_eq!(recovered, [GameEvent::Pickup(Nug)]);
    assert_eq!(g.nugs, 1);
}

#[test]
fn collecting_the_last_star_while_crossing_the_door_still_unlocks_it() {
    let mut g = Game::new();
    g.stars = STARS_PER_ROOM - 1;
    g.player.x = g.room.exit - 16.;
    g.pickups = vec![Pickup {
        kind: PickupKind::Star,
        x: g.room.exit - 1.,
        y: g.room.floor + 12.,
    }];
    let right = Input {
        axis: 1.,
        ..Input::default()
    };
    assert!(tick(&mut g, right).is_empty());
    let events = tick(&mut g, right);
    assert_eq!(g.room_index, 1);
    assert_eq!(
        events,
        [GameEvent::Pickup(PickupKind::Star), GameEvent::Unlock]
    );
    assert!(tick(&mut g, right).is_empty());
}

#[test]
fn replay_and_resumed_games_emit_the_same_events_without_repeating_cues() {
    use GameEvent::{Buddy, Cast, Hurt, Slam, Spring, Swap, Unlock};
    let mut g = Game::new();
    let mut restored = g.clone();
    let mut seen = Vec::new();
    for _ in 0..ROOM_COUNT * 2700 {
        let input = route::input(&g);
        let events = tick(&mut g, input);
        assert_eq!(tick(&mut restored, input), events);
        assert_eq!(events.contains(&Unlock), g.unlocked_at == Some(g.tick));
        if !events.is_empty() {
            restored = Game::from_save(&g.save_json().unwrap()).unwrap();
            seen.extend(events);
        }
        if g.status == Status::Won {
            break;
        }
    }
    assert_eq!(restored.status, Status::Won);
    assert!(
        tick(
            &mut restored,
            Input {
                switch: true,
                ..Input::default()
            }
        )
        .is_empty()
    );
    let count = |event| seen.iter().filter(|&&e| e == event).count();
    assert_eq!(count(Buddy), 1);
    assert_eq!(count(Swap), ROOM_COUNT);
    assert_eq!(count(Unlock), ROOM_COUNT);
    assert_eq!(
        count(GameEvent::Pickup(PickupKind::Star)),
        ROOM_COUNT * STARS_PER_ROOM
    );
    assert_eq!(count(Hurt), 0);
    for event in [Slam, Spring, Cast(Spell::Die), Cast(Spell::Missile)] {
        assert!(seen.contains(&event), "Missing {event:?} in replay");
    }
}
