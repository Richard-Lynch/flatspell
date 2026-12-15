//! The optional FILE comes from make's environment. Keep the working directory
//! at the repository root so even relative paths with spaces work as entered.
use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let source = match env::var_os("FILE").filter(|p| !p.is_empty()) {
        Some(path) => {
            fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.to_string_lossy()))
        }
        None => Ok(include_str!("../encounters.json").to_owned()),
    };
    let result = source.and_then(|text| {
        if env::args().nth(1).as_deref() == Some("--preview") {
            // One read for both the path and its checked playback. Keep the
            // original profile overrides intact when the editor exports it.
            let preview = flatspell::behaviour::preview(&text)?;
            println!(r#"{{"encounters":{text},"preview":{preview}}}"#);
        } else {
            let count = flatspell::behaviour::validate(&text)?;
            println!("Checked {count} enemy routes including waits, return legs, and geometry.");
        }
        Ok(())
    });
    if let Err(error) = result {
        eprintln!("Enemy route check failed: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
