//! Desktop persistence. Every save uses a same-directory temporary file.
//! The OS file chooser is only launched from an explicit transfer action.
use flatspell::MAX_SAVE_BYTES;
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

fn directory() -> Option<PathBuf> {
    let path = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if let Some(custom) = path("FLATSPELL_SAVE_DIR") {
        return Some(custom);
    }
    if cfg!(target_os = "macos") {
        Some(path("HOME")?.join("Library/Application Support/Flatspell"))
    } else if cfg!(target_os = "windows") {
        Some(path("APPDATA")?.join("Flatspell"))
    } else {
        let base =
            path("XDG_DATA_HOME").or_else(|| path("HOME").map(|h| h.join(".local/share")))?;
        Some(base.join("flatspell"))
    }
}

const AUDIO_FILE: &str = "audio.json";

pub fn read_audio() -> Option<String> {
    load(&directory()?.join(AUDIO_FILE)).ok()
}

pub fn write_audio(json: &str) {
    if let Some(dir) = directory() {
        let _ = save(&dir.join(AUDIO_FILE), json);
    }
}

fn file(backup: bool) -> Result<PathBuf, ()> {
    Ok(directory()
        .ok_or(())?
        .join(if backup { "backup.json" } else { "save.json" }))
}

fn load(path: &Path) -> io::Result<String> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut json = String::new();
    fs::File::open(path)?
        .take(MAX_SAVE_BYTES as u64 + 1)
        .read_to_string(&mut json)?;
    if json.len() > MAX_SAVE_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(json)
}

fn save(path: &Path, json: &str) -> io::Result<()> {
    if json.len() > MAX_SAVE_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(dir)?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut output = fs::File::create_new(&temp)?;
    let result = (|| {
        output.write_all(json.as_bytes())?;
        output.sync_all()?;
        drop(output);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

// The old campaign stays in a staging file during a confirmed exchange.
// A crash before the primary rename leaves both slots untouched. After the
// rename, the staged file is the new backup. Finish before any further save.
fn recover(primary: &Path, backup: &Path) -> io::Result<()> {
    let pending = primary.with_file_name("exchange.json");
    let previous = match load(&pending) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        result => result?,
    };
    if load(primary)? == previous {
        fs::remove_file(pending)
    } else {
        fs::rename(pending, backup)
    }
}

fn swap(primary: &Path, backup: &Path, old: &str, new: &str) -> io::Result<()> {
    recover(primary, backup)?;
    if load(primary)? != old {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let pending = primary.with_file_name("exchange.json");
    save(&pending, old)?;
    if let Err(err) = save(primary, new) {
        let _ = fs::remove_file(pending);
        return Err(err);
    }
    if let Err(err) = fs::rename(&pending, backup) {
        // Revert even on a full disk, using the already synced file.
        fs::rename(pending, primary)?;
        return Err(err);
    }
    Ok(())
}

pub fn exchange(old: &str, new: &str) -> Result<(), ()> {
    swap(&file(false)?, &file(true)?, old, new).map_err(|_| ())
}

fn ready(backup: bool) -> Result<PathBuf, ()> {
    recover(&file(false)?, &file(true)?).map_err(|_| ())?;
    file(backup)
}

pub fn read(backup: bool) -> Result<Option<String>, ()> {
    match load(&ready(backup)?) {
        Ok(json) => Ok(Some(json)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(()),
    }
}

pub fn write(json: &str, backup: bool) -> Result<(), ()> {
    save(&ready(backup)?, json).map_err(|_| ())
}

#[cfg(target_os = "macos")]
fn choose(export: bool) -> Result<Option<PathBuf>, ()> {
    // Constant AppleScript code. Paths and save contents never become commands.
    let script = if export {
        r#"POSIX path of (choose file name with prompt "Export Flatspell save" default name "flatspell-save.json")"#
    } else {
        r#"POSIX path of (choose file with prompt "Import Flatspell save" of type {"public.json"})"#
    };
    let result = Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .output()
        .map_err(|_| ())?;
    if !result.status.success() {
        return if String::from_utf8_lossy(&result.stderr).contains("(-128)") {
            Ok(None)
        } else {
            Err(())
        };
    }
    selected(&result.stdout)
}

#[cfg(not(target_os = "macos"))]
fn choose(export: bool) -> Result<Option<PathBuf>, ()> {
    let mut dialog = Command::new("zenity");
    dialog.args(["--file-selection", "--file-filter=JSON | *.json"]);
    if export {
        dialog.args([
            "--save",
            "--confirm-overwrite",
            "--filename=flatspell-save.json",
        ]);
    }
    let result = dialog.output().map_err(|_| ())?;
    match result.status.code() {
        Some(0) => selected(&result.stdout),
        Some(1) => Ok(None),
        _ => Err(()),
    }
}

// A portable export must never collide with the game's own files, even on a
// case-insensitive disk or via an alias for the application data directory.
fn reserved(path: &Path, dir: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return true;
    };
    let same = parent == dir
        || matches!((parent.canonicalize(), dir.canonicalize()),
        (Ok(a), Ok(b)) if a == b);
    same && path.file_name().is_some_and(|file| {
        ["save.json", "backup.json", "exchange.json", AUDIO_FILE]
            .iter()
            .any(|name| file.eq_ignore_ascii_case(std::ffi::OsStr::new(name)))
    })
}

fn selected(stdout: &[u8]) -> Result<Option<PathBuf>, ()> {
    let path = PathBuf::from(
        std::str::from_utf8(stdout)
            .map_err(|_| ())?
            .trim_end_matches('\n'),
    );
    if !path.is_absolute() || reserved(&path, &directory().ok_or(())?) {
        return Err(());
    }
    Ok(Some(path))
}

pub fn export(json: &str) -> Result<bool, ()> {
    let Some(path) = choose(true)? else {
        return Ok(false);
    };
    save(&path, json).map_err(|_| ())?;
    Ok(true)
}

pub fn import() -> Result<Option<String>, ()> {
    choose(false)?
        .map(|path| load(&path).map_err(|_| ()))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_exports_cannot_replace_preferences_or_internal_slots() {
        let dir = env::temp_dir();
        for name in [
            "audio.json",
            "AuDio.JSON",
            "SAVE.json",
            "backup.json",
            "exchange.json",
        ] {
            assert!(reserved(&dir.join(name), &dir));
        }
        assert!(!reserved(&dir.join("campaign.json"), &dir));
        assert!(!reserved(&dir.join("elsewhere/audio.json"), &dir));
    }

    #[test]
    fn blocked_primary_or_backup_leaves_both_runs_intact() {
        let root = env::temp_dir().join(format!("flatspell-swap-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let primary = root.join("save.json");
        let backup = root.join("backup.json");
        let pending = root.join("exchange.json");
        save(&primary, "run-a").unwrap();
        save(&backup, "run-b").unwrap();
        let collision = primary.with_extension(format!("{}.tmp", std::process::id()));
        fs::File::create_new(&collision).unwrap();
        assert!(swap(&primary, &backup, "run-a", "run-b").is_err());
        fs::remove_file(collision).unwrap();
        assert!(swap(&primary, &root, "run-a", "run-b").is_err());
        assert!(swap(&primary, &backup, "stale", "run-b").is_err());
        assert_eq!(load(&primary).unwrap(), "run-a");
        assert_eq!(load(&backup).unwrap(), "run-b");
        assert!(!pending.exists());
        // Interrupt once before the primary rename and once afterwards.
        save(&pending, "run-a").unwrap();
        recover(&primary, &backup).unwrap();
        assert_eq!(load(&backup).unwrap(), "run-b");
        save(&pending, "run-a").unwrap();
        save(&primary, "run-b").unwrap();
        recover(&primary, &backup).unwrap();
        assert_eq!(load(&backup).unwrap(), "run-a");
        swap(&primary, &backup, "run-b", "run-a").unwrap();
        assert_eq!(load(&primary).unwrap(), "run-a");
        assert_eq!(load(&backup).unwrap(), "run-b");
        fs::remove_file(primary).unwrap();
        fs::remove_file(backup).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn atomic_save_reopens_and_bad_transfers_do_not_clobber_it() {
        let root = env::temp_dir().join(format!("flatspell-save-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("campaign.json");
        let mut game = flatspell::Game::new();
        save(&path, &game.save_json().unwrap()).unwrap();
        game.step(flatspell::Input {
            axis: 1.,
            ..Default::default()
        });
        let updated = game.save_json().unwrap();
        save(&path, &updated).unwrap();
        assert_eq!(load(&path).unwrap(), updated);
        let oversized = "x".repeat(MAX_SAVE_BYTES + 1);
        assert!(save(&path, &oversized).is_err());
        let bad = root.join("bad.json");
        fs::write(&bad, oversized).unwrap();
        assert!(load(&bad).is_err());
        assert!(load(&root).is_err());
        assert_eq!(load(&path).unwrap(), updated);
        assert_eq!(
            flatspell::Game::from_save(&updated).unwrap().player.x,
            game.player.x
        );
        fs::remove_file(bad).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
