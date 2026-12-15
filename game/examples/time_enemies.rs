//! Profile fixed simulation work separately from GPU and display intervals.
#[path = "../tests/route/mod.rs"]
mod route;

use flatspell::{Game, GameEvent, Input, Status, behaviour::Mode};
use std::{hint::black_box, time::Instant};

fn main() {
    let signatures = std::env::args().any(|a| a == "--signatures");
    let mut g = Game::new();
    for _ in 0..flatspell::ROOM_COUNT * 2700 {
        let input = route::input(&g);
        let p = g.player;
        let mut events = Vec::new();
        g.step_with_events(input, |ev| events.push(ev));
        if signatures {
            if let Some(signal) = g.replay_signal() {
                println!("{signal}");
            }
        } else if events
            .iter()
            .any(|ev| matches!(ev, GameEvent::Hurt | GameEvent::Alert(_)))
        {
            let near = g
                .enemies
                .iter()
                .filter(|e| (e.x - p.x).abs() < 70.)
                .map(|e| format!("{:?} {:?} {:.0} {:.0}", e.kind, e.mode(), e.x, e.y))
                .collect::<Vec<_>>();
            println!(
                "{} {} x={:.1} y={:.1} charge={} lead={} {:?} {:?}",
                g.room.name, g.tick, p.x, p.y, p.cooldown, g.active, events, near
            );
        }
        if g.status != Status::Playing {
            break;
        }
    }
    if signatures {
        assert_eq!(g.status, Status::Won);
        return;
    }
    println!("Replay {:?}", g.status);
    if std::env::args().any(|a| a == "--trace") {
        return;
    }

    // Keep all 23 Kitchen enemies. Crowd the active area with additional
    // copies of its own sentry, pouncer and wisp. No changes to shipped levels.
    let mut busy = Game::practice(2).unwrap();
    let extras: Vec<_> = busy
        .enemies
        .iter()
        .filter(|e| e.has_brain())
        .copied()
        .collect();
    for _ in 0..8 {
        busy.enemies.extend_from_slice(&extras);
    }
    let mut times = Vec::new();
    let mut pursuits = 0;
    for i in 0..6600 {
        let (x, y) = [(551., 36.), (1100., 90.), (3562., 117.)][i / 240 % 3];
        busy.player.x = x + (i % 50) as f32;
        busy.player.y = y;
        busy.player.hurt = 10;
        let start = Instant::now();
        black_box(&mut busy).step(Input::default());
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        if i >= 600 {
            times.push(elapsed);
        }
        pursuits += busy
            .enemies
            .iter()
            .filter(|e| e.mode() == Mode::Pursuit)
            .count();
    }
    assert!(pursuits > 0 && busy.tick == 6600);
    times.sort_by(f64::total_cmp);
    println!(
        "Kitchen | {} live enemies ({} authored) | {} pursuit ticks | {} measured simulation steps | p50 {:.4} ms p95 {:.4} ms p99 {:.4} ms max {:.4} ms",
        busy.enemies.len(),
        busy.enemies.iter().filter(|e| e.has_brain()).count(),
        pursuits,
        times.len(),
        times[3000],
        times[5700],
        times[5940],
        times.last().unwrap()
    );
}
