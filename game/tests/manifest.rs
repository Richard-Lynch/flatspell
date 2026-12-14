#[path = "../tools/manifest.rs"]
mod manifest;

use manifest::Atlas;
use std::path::Path;

fn atlas() -> Atlas {
    serde_json::from_str(include_str!("../assets/atlas.json")).unwrap()
}

fn invalid(edit: impl FnOnce(&mut Atlas), expected: &str) {
    let mut example = atlas();
    edit(&mut example);
    let message = example.validate(Path::new("assets")).unwrap_err();
    assert!(message.contains(expected), "{message}");
}

#[test]
fn room_order_and_every_sheet_match_the_game() {
    let assets = atlas();
    let regions = assets.validate(Path::new("assets")).unwrap();
    assert_eq!(assets.tick_hz, flatspell::TICKS_PER_SECOND);
    assert!(
        assets
            .actors
            .iter()
            .flat_map(|actor| &actor.clips)
            .any(|clip| clip.looping)
    );
    assert_eq!(assets.scenes.len(), flatspell::ROOM_COUNT);
    for (i, name) in assets.scenes.iter().enumerate() {
        assert_eq!(*name, flatspell::Room::load(i).name.to_lowercase());
    }
    assert!(regions.len() > assets.props.len());
}

#[test]
fn invalid_sizes_crops_names_and_overlap_are_rejected() {
    invalid(|a| a.sheets[0].size[0] += 1, "expected");
    invalid(|a| a.sheets[0].frames[0].rect[2] = u32::MAX, "outside");
    invalid(|a| a.sheets[0].frames[1].rect[0] = 1, "overlaps");
    invalid(
        |a| {
            a.sheets[0].frames[1]
                .name
                .clone_from(&"richie-idle-1".to_string())
        },
        "duplicate",
    );
    invalid(|a| a.sheets[0].file = "../other.png".into(), "Invalid");
}

#[test]
fn missing_and_duplicated_room_panels_are_rejected() {
    invalid(
        |a| {
            a.panels.pop();
        },
        "Missing scene panels",
    );
    invalid(|a| a.panels[0].clear(), "Missing first panel");
    invalid(
        |a| a.panels[0].push("bedroom".into()),
        "Invalid scene panel",
    );
    invalid(
        |a| a.panels[0].push("../unsafe".into()),
        "Invalid scene panel",
    );
}

#[test]
fn broken_animation_links_or_timings_are_rejected() {
    invalid(|a| a.tick_hz = 120, "clock");
    invalid(|a| a.scenes.clear(), "scene");
    invalid(|a| a.actors[0].id = "actor".into(), "Reserved");
    invalid(|a| a.actors[0].clips[0].looping = false, "loop");
    invalid(|a| a.actors[0].clips[0].ticks[0] = 0, "timing");
    invalid(
        |a| {
            a.actors[0].clips[0].ticks.pop();
        },
        "timing",
    );
    invalid(
        |a| a.actors[0].clips[0].frames[0] = "nowhere".into(),
        "Missing frame",
    );
    invalid(
        |a| {
            a.actors[0].clips.pop();
        },
        "matching actions",
    );
}

#[test]
fn irregular_packing_and_alternate_clip_lengths_are_supported() {
    let mut assets = atlas();
    let [x, y, w, h] = assets.sheets[0].frames[0].rect;
    assets.sheets[0].frames[0].rect = [x + 3, y + 1, w - 7, h - 2];
    let clip = &mut assets.actors[0].clips[0];
    clip.frames.push(clip.frames[1].clone());
    clip.ticks.push(5);
    assets.validate(Path::new("assets")).unwrap();
}
