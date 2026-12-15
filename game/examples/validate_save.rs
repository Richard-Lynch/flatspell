//! Validate a bounded snapshot with the game's exact parser.
//! No paths, network access or player data in diagnostic output.
use flatspell::{Game, MAX_SAVE_BYTES};
use std::{
    io::{self, Read},
    process::ExitCode,
};

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let mut text = String::new();
    if io::stdin()
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_string(&mut text)
        .is_err()
    {
        return ExitCode::from(2);
    }
    match Game::from_save(&text).and_then(|game| game.save_json()) {
        Ok(value) => {
            print!("{value}");
            ExitCode::SUCCESS
        }
        Err(_) => ExitCode::from(2),
    }
}
