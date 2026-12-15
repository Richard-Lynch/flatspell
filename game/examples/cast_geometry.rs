//! Export contact and reach in world units alongside the sprite study.
use flatspell::{Direction, Game, Input, PLAYER_WIDTH, Player, Swing};
use serde_json::{Value, json};

fn stance(mut player: Player, low: bool) -> Value {
    player.crouching = low;
    let strikes = [Direction::Forward, Direction::Up, Direction::Down].map(|direction| {
        player.swing = Some(Swing {
            direction,
            facing: 1.,
            age: 0,
        });
        let (x, y, hw, hh) = player.strike_bounds().expect("active first tick");
        json!({
            "direction": direction,
            "center": [x - player.x, y - player.y],
            "halfSize": [hw, hh]
        })
    });
    json!({
        "body": [PLAYER_WIDTH, player.height()],
        "minClearance": player.height(),
        "strikes": strikes
    })
}

fn main() {
    let mut game = Game::new();
    let mut result = json!({});
    for (id, name) in ["richie", "iulia"].into_iter().enumerate() {
        if game.active != id {
            game.step(Input {
                switch: true,
                ..Input::default()
            });
        }
        assert_eq!(game.active, id);
        result[name] = json!({
            "standing": stance(game.player, false),
            "crouching": stance(game.player, true)
        });
    }
    println!("{result}");
}
