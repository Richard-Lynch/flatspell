//! Repeatable playthrough for headless tests and visual smoke tests.
//! This driver only reads the game and chooses buttons a player could press.
use flatspell::{Game, Input};

pub fn input(game: &Game) -> Input {
    // Walk right. At each (platform top, launch point) make one full jump.
    let launches: &[(f32, f32)] = match game.room_index {
        0 => &[(36., 107.), (82., 227.), (36., 515.), (84., 624.)],
        1 => &[
            (36., 176.),
            (78., 292.),
            (122., 424.),
            (36., 630.),
            (94., 722.),
        ],
        2 => &[
            (36., 96.),
            (82., 246.),
            (128., 376.),
            (36., 625.),
            (93., 730.),
        ],
        _ => panic!("Add a launch sequence for {}", game.room.name),
    };
    let p = &game.player;
    let jump = p.grounded
        && launches
            .iter()
            .any(|&(height, x)| p.y == height && (x..x + 40.0).contains(&p.x));
    let attack = game
        .enemies
        .iter()
        .any(|enemy| (0.0..=45.0).contains(&(enemy.x - p.x)) && (enemy.y - p.y).abs() < 23.0);
    Input {
        axis: 1.0,
        jump,
        jump_held: jump || p.vy > 0.0,
        attack,
        switch: game.tick == 120,
    }
}
