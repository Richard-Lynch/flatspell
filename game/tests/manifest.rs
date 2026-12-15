#[path = "../tools/manifest.rs"]
mod manifest;

use manifest::{Atlas, panel_file};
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
    assert_eq!(panel_file("lounge-3", 1), "lounge-3-part-2.png");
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
fn profiles_and_panel_sizes_match_both_graphics_tiers() {
    invalid(|a| a.version = 1, "version");
    invalid(|a| a.profiles.default = "fast".into(), "profiles");
    invalid(|a| a.profiles.full = 2, "profiles");
    invalid(|a| a.profiles.lite = 0, "profiles");
    invalid(|a| a.viewport[1] += 1, "viewport");
    invalid(|a| a.target = [1280, 720], "whole multiple");
    invalid(|a| a.target[1] += 1, "whole multiple");
    invalid(|a| a.panel_logical[0] += 1, "logical panels");
    invalid(|a| a.panel_size[0] -= 2, "two side-by-side");
    invalid(|a| a.panel_size[0] = 4098, "4096");
    invalid(|a| a.panel_columns = 0, "columns");
    invalid(|a| a.panel_columns = 7, "columns");
    invalid(|a| a.panel_columns = a.panel_size[0], "even widths");
    invalid(
        |a| a.panel_columns = if a.panel_columns == 1 { 2 } else { 1 },
        "expected",
    );
}

#[test]
fn anchors_and_portrait_stay_inside_their_logical_drawings() {
    invalid(|a| a.sheets[0].logical = [48, 50], "48x48");
    invalid(|a| a.sheets.last_mut().unwrap().logical = [48, 48], "64x64");
    invalid(|a| a.sheets[0].anchor[0] = 48, "outside");
    invalid(|a| a.sheets[0].anchor[0] ^= 1, "Inconsistent anchor");
    invalid(|a| a.portrait[0] = -0.5, "portrait");
    invalid(|a| a.portrait[1] = 47.5, "portrait");
    invalid(|a| a.portrait[0] = f32::NAN, "portrait");
    invalid(|a| a.portrait[2] = 0.0, "portrait");
    invalid(|a| a.portrait[3] -= 0.25, "portrait");
}

#[test]
fn invalid_sizes_crops_names_and_overlap_are_rejected() {
    invalid(|a| a.sheets[0].size[0] += 2, "expected");
    invalid(|a| a.sheets[0].size[1] += 1, "even sides");
    invalid(|a| a.sheets[0].size[0] = 4098, "4096");
    invalid(|a| a.sheets[0].cell += 1, "even cell");
    invalid(|a| a.sheets[0].cell -= 2, "padded cell");
    invalid(|a| a.sheets[0].padding = 0, "padding");
    invalid(|a| a.sheets[0].padding = 3, "padding");
    invalid(|a| a.sheets[0].padding = u32::MAX - 1, "padding");
    invalid(|a| a.sheets[0].frames[0].rect[2] = u32::MAX, "outside");
    invalid(|a| a.sheets[0].frames[0].rect[1] = u32::MAX, "outside");
    invalid(|a| a.sheets[0].frames[0].rect[0] = 0, "outside");
    invalid(
        |a| {
            let sheet = &mut a.sheets[0];
            sheet.frames[0].rect[1] = sheet.size[1] - sheet.cell;
        },
        "outside",
    );
    invalid(|a| a.sheets[0].frames[0].rect[3] -= 2, "square crop");
    invalid(
        |a| {
            let rect = &mut a.sheets[0].frames[0].rect;
            rect[0] += 1;
            rect[2] -= 2;
            rect[3] -= 2;
        },
        "even coordinates",
    );
    // Only the gutters overlap. The visible drawings have no pixels in common.
    invalid(|a| a.sheets[0].frames[1].rect[0] -= 2, "overlaps");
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
    invalid(|a| a.panels[0].push("missing".into()), "missing-part-1.png");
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
    invalid(
        |a| {
            a.actors[1]
                .clips
                .iter_mut()
                .find(|c| c.name == "sneak")
                .unwrap()
                .looping = false;
        },
        "sneak needs a loop",
    );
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
    assets.sheets[0].frames[0].rect = [x + 4, y + 2, w - 8, h - 8];
    for sheet in &mut assets.sheets {
        if sheet.file.starts_with("richie") {
            sheet.anchor = [23, 45];
        }
    }
    let clip = &mut assets.actors[0].clips[0];
    clip.frames.push(clip.frames[1].clone());
    clip.ticks.push(5);
    for profile in ["auto", "full", "lite"] {
        assets.profiles.default = profile.into();
        assets.validate(Path::new("assets")).unwrap();
    }
}
