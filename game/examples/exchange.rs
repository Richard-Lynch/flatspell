//! Cross-platform fixture for make smoke-web. This never touches a player profile.
#[path = "../tests/route/climb.rs"]
mod climb;
#[path = "../tests/route/mod.rs"]
mod route;
#[path = "../tests/route/sneak.rs"]
mod sneak;
use flatspell::{Game, Input};
use std::{env, fs};

fn main() {
    match env::args().nth(1).as_deref() {
        Some("write") => {
            let mut game = Game::practice(1).unwrap();
            game.step(Input {
                switch: true,
                jump: true,
                jump_held: true,
                attack: true,
                ..Input::default()
            });
            for _ in 0..12 {
                game.step(Input {
                    axis: 0.7,
                    jump_held: true,
                    ..Input::default()
                });
            }
            assert!(game.buddy && !game.player.grounded && !game.projectiles.is_empty());
            fs::write("../logs/from-native.json", game.save_json().unwrap()).unwrap();

            let checkpoint = sneak::checkpoint().save_json().unwrap();
            let route = serde_json::to_vec(&(checkpoint, sneak::STEPS)).unwrap();
            fs::write("../logs/sneak-route.json", route).unwrap();

            let perch = climb::departure().save_json().unwrap();
            let steps = serde_json::to_vec(&(perch, climb::STEPS)).unwrap();
            fs::write("../logs/climb-route.json", steps).unwrap();

            // A restored game can enter and leave play in the very same frame.
            let mut last = Game::new();
            let spill = &last.room.hazards[0];
            last.player.x = spill.x - flatspell::PLAYER_WIDTH / 2. - 0.5;
            last.player.vx = last.tuning.run_speed;
            last.player.hp = 1;
            let snapshot = last.save_json().unwrap();
            last.step(Input::default());
            assert_eq!(last.status, flatspell::Status::Dead);
            fs::write("../logs/last-step.json", snapshot).unwrap();
        }
        Some("verify") => {
            let file = fs::read_to_string("../logs/from-browser.json").unwrap();
            let game = Game::from_save(&file).unwrap();
            assert_eq!(game.active, 1);
            assert_eq!(game.room_index, 0);
            assert_eq!(game.save_json().unwrap(), file);
            println!("Native reader verified the Chrome download and all saved fields.");
        }
        _ => panic!("Run make smoke-web from the checkout root"),
    }
}
