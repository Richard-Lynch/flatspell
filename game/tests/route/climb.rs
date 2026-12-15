//! This fixture starts on the second cushion, reached through gameplay.
//! Both GPU clients resume the snapshot, climb, swap in the air, open
//! the chest and run down the far side with the same keys.
use flatspell::Game;

pub fn departure() -> Game {
    let mut g = Game::new();
    for _ in 0..5000 {
        let p = g.player;
        if g.room_index == 1 && (3428. ..3432.).contains(&p.x) && p.grounded && p.y == 263. {
            assert!(g.buddy && g.checkpoint().is_none());
            return g;
        }
        g.step(crate::route::input(&g));
    }
    panic!("The replay missed the cushion below the flag");
}

pub const STEPS: &[(u32, &str, &str)] = &[
    (8, "D", "edge"),
    (24, "WD", "rise"),
    (4, "WDQ", "swap"),
    (40, "D", "flag"),
    (60, "D", "return"),
];
