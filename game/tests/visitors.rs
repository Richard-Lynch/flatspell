mod route;

use flatspell::{
    Game, GameEvent, Input, Status,
    visitors::{BOB_TICKS, Kind, Pose, SCATTER_TICKS, Visitors},
};

#[test]
fn same_inputs_finish_with_and_without_visitors() {
    let mut control = Game::new();
    let mut observing = control.clone();
    let mut visitors = Visitors::in_room(&control.room);
    let mut cues = Vec::new();
    for _ in 0..flatspell::ROOM_COUNT * 2700 {
        let old = control.room_index;
        let input = route::input(&control);
        control.step(input);
        observing.step(input);
        if old == observing.room_index {
            visitors.advance(&observing, |e| cues.push(e));
        } else {
            visitors = Visitors::in_room(&observing.room);
        }
        assert_eq!(control.player.x, observing.player.x);
        assert_eq!(control.player.y, observing.player.y);
        assert_eq!(control.status, observing.status);
        if control.tick.is_multiple_of(120) || control.status != Status::Playing {
            assert_eq!(control.save_json().unwrap(), observing.save_json().unwrap());
        }
        if control.status != Status::Playing {
            break;
        }
    }
    assert!(cues.contains(&GameEvent::Squeak) && cues.contains(&GameEvent::Flutter));
    assert_eq!(observing.status, Status::Won);
}

#[test]
fn forward_missile_scatters_once_and_keeps_flying_while_an_upcast_or_high_die_misses() {
    for (leader, upcast, hit) in [(1, false, true), (1, true, false), (0, false, false)] {
        let mut g = Game::new();
        g.active = leader;
        let mut visitors = Visitors::in_room(&g.room);
        let x = visitors.actors[0].x;
        let mut events = vec![];
        let mut past = false;
        for i in 0..115 {
            g.step(Input {
                attack: i == 0 || i == 72,
                upcast,
                ..Input::default()
            });
            visitors.advance(&g, |cue| events.push((g.tick, cue)));
            past |= g.projectiles.iter().any(|p| p.x > x + 15.);
        }
        let page = visitors.actors[0];
        assert_eq!(page.kind, Kind::Page);
        if hit {
            assert!(past);
            assert_eq!(events.len(), 1);
            let (tick, cue) = events[0];
            assert_eq!(cue, GameEvent::Flutter);
            assert_eq!(page.at(tick).unwrap().pose, Pose::Scatter { age: 0 });
            assert!(page.at(tick + SCATTER_TICKS - 1).is_some());
            assert!(page.at(tick + SCATTER_TICKS).is_none());
            assert!(page.at(u64::MAX).is_none());
            let reloaded = Game::from_save(&g.save_json().unwrap()).unwrap();
            let fresh = Visitors::in_room(&reloaded.room);
            assert_eq!(fresh.actors[0].at(reloaded.tick).unwrap().pose, Pose::Rest);
        } else {
            assert!(events.is_empty(), "{leader} {upcast} {events:?}");
            assert_eq!(page.at(g.tick).unwrap().pose, Pose::Rest);
        }
    }
}

#[test]
fn bump_once_per_contact_and_never_hit_scenery() {
    let mut g = Game::practice(2).unwrap();
    let mut visitors = Visitors::in_room(&g.room);
    let duck = visitors.actors[0];
    assert_eq!(duck.kind, Kind::Duck);
    let mut cues = vec![];
    g.player.x = duck.x;
    for _ in 0..(BOB_TICKS + 5) {
        g.step(Input::default());
        visitors.advance(&g, |e| cues.push(e));
    }
    assert_eq!(cues, [GameEvent::Squeak]);
    assert_eq!(visitors.actors[0].at(1).unwrap().pose, Pose::Bob { age: 0 });
    assert_eq!(
        visitors.actors[0].at(1 + BOB_TICKS).unwrap().pose,
        Pose::Rest
    );
    for x in [g.room.spawn, duck.x] {
        g.player.x = x;
        g.step(Input::default());
        visitors.advance(&g, |e| cues.push(e));
    }
    assert_eq!(cues, [GameEvent::Squeak; 2]);
    assert_eq!(g.player.hp, g.tuning.max_hp);
    for v in visitors.actors.clone() {
        if v.kind.responsive() {
            continue;
        }
        g.player.x = v.x;
        g.player.y = v.base;
        visitors.advance(&g, |_| panic!("Decorative actor reacted at {}", v.x));
    }
}
