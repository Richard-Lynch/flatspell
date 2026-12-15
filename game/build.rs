//! Check dimensions and animation references before either client can compile.
//! Only the small, typed tables are used during play. No runtime JSON lookup.
#[path = "src/dialogue.rs"]
mod dialogue;
#[path = "tools/manifest.rs"]
mod manifest;
#[path = "src/opening.rs"]
mod opening;
#[path = "src/releases.rs"]
mod releases;

use manifest::{Atlas, Clip, Regions, Role};
use std::{env, fmt::Write, fs, path::Path};

fn name(id: &str) -> String {
    id.replace('-', "_").to_ascii_uppercase()
}

fn region(regions: &Regions, key: &str) -> String {
    let (page, rect) = regions[key];
    format!("Region {{ page: {page}, rect: {rect:?} }}")
}

fn clip(regions: &Regions, clip: &Clip) -> String {
    let frames = clip
        .frames
        .iter()
        .map(|key| region(regions, key))
        .collect::<Vec<_>>();
    let ticks = &clip.ticks;
    let looping = clip.looping;
    let duration = ticks.iter().map(|&t| u64::from(t)).sum::<u64>();
    format!(
        "Clip {{ frames: &[{}], ticks: &{ticks:?}, duration:{duration}, looping:{looping} }}",
        frames.join(",")
    )
}

fn embed(file: &str) -> String {
    format!(r#"include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/{file}"))"#)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Campaign {
    stages: Vec<Stage>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    id: String,
    name: String,
    rooms: Vec<String>,
    #[serde(default)]
    rides: std::collections::BTreeMap<String, String>,
}

// The stage list supplies both the physical room order and the immutable
// indices used in saves. Repaints can keep the same level and room key.
fn campaign(atlas: &Atlas, names: &[String], out: &mut String) -> String {
    let scenes = &atlas.scenes;
    let config: Campaign =
        serde_json::from_str(include_str!("stages.json")).expect("Invalid stages.json");
    let stages = config.stages;
    let count = stages.first().expect("Missing stage").rooms.len();
    assert!(count > 0);
    for (i, stage) in stages.iter().enumerate() {
        assert_eq!(
            stage.rooms.len(),
            count,
            "Every stage must revisit all rooms"
        );
        for (room, ride) in &stage.rides {
            assert!(stage.rooms.contains(room), "Ride outside stage: {room}");
            assert!(
                atlas.props.contains(ride),
                "Unknown platform for {room}: {ride}"
            );
        }
        assert!(!stage.id.is_empty() && stage.id.bytes().all(|c| c.is_ascii_lowercase()));
        assert!(!stage.name.trim().is_empty() && stage.name.chars().count() <= 16);
        assert!(
            !stages[..i]
                .iter()
                .any(|s| s.id == stage.id || s.name == stage.name)
        );
    }
    assert!(
        stages.iter().flat_map(|s| &s.rooms).eq(scenes),
        "Stage and scenery order disagree. Run make art"
    );
    for (i, name) in names.iter().enumerate() {
        assert_eq!(name.to_lowercase(), scenes[i], "Level key must match scene");
        assert!(!names[..i].contains(name), "Duplicate level key {name}");
    }
    // A ride is a cosmetic override. Its position and riding rules stay
    // entirely in the platform simulation shared with the route editor.
    let rides = stages
        .iter()
        .flat_map(|stage| {
            stage.rooms.iter().map(|room| match stage.rides.get(room) {
                Some(key) => format!("Some(prop::{})", name(key)),
                None => "None".to_owned(),
            })
        })
        .collect::<Vec<_>>()
        .join(",");
    writeln!(
        out,
        "pub const RIDES: [Option<Region>;flatspell::ROOM_COUNT] = [{rides}];"
    )
    .unwrap();
    let stage_names = stages.iter().map(|s| &s.name).collect::<Vec<_>>();
    let ids = stages.iter().map(|s| &s.id).collect::<Vec<_>>();
    format!(
        "pub const ROOMS_PER_STAGE: usize = {count};\n\
        pub const STAGE_NAMES: &[&str] = &{stage_names:?};\n\
        pub(crate) const STAGE_IDS: &[&str] = &{ids:?};\n\
        pub const ROOM_KEYS: &[&str] = &{names:?};\n"
    )
}

fn main() {
    println!("cargo:rerun-if-changed=stages.json");
    println!("cargo:rerun-if-changed=releases.json");
    releases::catalogue();
    println!("cargo:rerun-if-changed=dialogue.json");
    println!("cargo:rerun-if-changed=opening.json");
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=levels");
    println!("cargo:rerun-if-changed=tools/manifest.rs");
    let root = Path::new("assets");
    let atlas: Atlas = serde_json::from_slice(&fs::read(root.join("atlas.json")).unwrap())
        .expect("Invalid assets/atlas.json. Run make art");
    let regions = atlas
        .validate(root)
        .unwrap_or_else(|e| panic!("Bad sprite manifest: {e}. Run make art"));
    let mut out = String::new();
    writeln!(
        out,
        "const _: () = assert!(flatspell::TICKS_PER_SECOND == {});",
        atlas.tick_hz
    )
    .unwrap();
    let sheets = atlas
        .sheets
        .iter()
        .map(|s| embed(&s.file))
        .collect::<Vec<_>>()
        .join(",");
    let sizes = atlas.sheets.iter().map(|s| s.size).collect::<Vec<_>>();
    let rooms = atlas
        .panels
        .iter()
        .map(|row| {
            let files = row
                .iter()
                .map(|n| {
                    let strips = (0..atlas.panel_columns)
                        .map(|col| embed(&manifest::panel_file(n, col)))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!("&[{strips}]")
                })
                .collect::<Vec<_>>()
                .join(",");
            format!("&[{files}]")
        })
        .collect::<Vec<_>>()
        .join(",");
    writeln!(out, "pub const SHEETS: &[&[u8]] = &[{sheets}];").unwrap();
    writeln!(out, "pub const SIZES: &[[u32;2]] = &{sizes:?};").unwrap();
    writeln!(
        out,
        "pub const ROOMS: [&[Panel];flatspell::ROOM_COUNT] = [{rooms}];"
    )
    .unwrap();
    let anchors = atlas
        .sheets
        .iter()
        .map(|s| {
            [
                s.anchor[0] as f32 / s.logical[0] as f32,
                s.anchor[1] as f32 / s.logical[1] as f32,
            ]
        })
        .collect::<Vec<_>>();
    let portrait = atlas.portrait.map(|n| n / 48.);
    let widest = sizes
        .iter()
        .flatten()
        .copied()
        .chain(atlas.panel_size)
        .max()
        .unwrap();
    writeln!(out, "pub const MAX_EDGE:u32={widest};").unwrap();
    writeln!(out, "pub const QUALITY:&str={:?};", atlas.profiles.default).unwrap();
    writeln!(out, "pub const ANCHORS:&[[f32;2]]=&{anchors:?};").unwrap();
    writeln!(out, "pub const PORTRAIT:[f32;4]={portrait:?};").unwrap();
    writeln!(
        out,
        "const _:()=assert!(crate::WIDTH as u32=={} && crate::HEIGHT as u32=={});",
        atlas.viewport[0], atlas.viewport[1]
    )
    .unwrap();
    // Keep stills available to the gallery even where the client uses a clip.
    writeln!(
        out,
        "#[allow(dead_code)] pub mod prop {{ use super::Region;"
    )
    .unwrap();
    for key in &atlas.props {
        writeln!(
            out,
            "pub const {}: Region = {};",
            name(key),
            region(&regions, key)
        )
        .unwrap();
    }
    writeln!(out, "}}").unwrap();

    let players = atlas
        .actors
        .iter()
        .filter(|a| a.role == Role::Player)
        .collect::<Vec<_>>();
    let names = players.iter().map(|p| &p.name).collect::<Vec<_>>();
    let mut rooms = Vec::new();
    for id in &atlas.scenes {
        let file = fs::read_to_string(format!("levels/{id}.json")).unwrap();
        let room = serde_json::from_str::<serde_json::Value>(&file).unwrap();
        let name = room["name"].as_str().expect("Missing room name");
        dialogue::lines(name, false);
        rooms.push(name.to_owned());
    }
    for beat in &opening::script().beats {
        assert!(
            names.contains(&&beat.line.speaker),
            "Unknown speaker in opening beat {}",
            beat.id
        );
        if beat.shot == opening::Shot::Kitchen {
            assert!(
                rooms.iter().any(|room| room == "Kitchen"),
                "Opening needs the Kitchen"
            );
        }
        for (player, pose) in players.iter().zip(beat.poses) {
            let clip = format!("{pose:?}").to_lowercase();
            assert!(
                player.clips.iter().any(|a| a.name == clip),
                "Missing {clip} for {}",
                player.name
            );
        }
    }
    for scene in dialogue::catalogue() {
        assert!(
            rooms.contains(&scene.room),
            "Unknown room in dialogue.json: {}",
            scene.room
        );
        for line in &scene.lines {
            assert!(
                names.contains(&&line.speaker),
                "Unknown speaker in dialogue.json: {}",
                line.speaker
            );
        }
    }
    writeln!(out, "pub const NAMES: [&str;2] = {names:?};").unwrap();
    writeln!(out, "pub mod actor {{ use super::{{Clip,Region}};").unwrap();
    for action in &players[0].clips {
        let pair = players
            .iter()
            .map(|p| {
                let motion = p.clips.iter().find(|c| c.name == action.name).unwrap();
                clip(&regions, motion)
            })
            .collect::<Vec<_>>();
        writeln!(
            out,
            "pub const {}: [Clip;2] = [{}];",
            name(&action.name),
            pair.join(",")
        )
        .unwrap();
    }
    writeln!(out, "}}").unwrap();
    for actor in atlas.actors.iter().filter(|a| a.role != Role::Player) {
        writeln!(
            out,
            "pub mod {} {{ use super::{{Clip,Region}};",
            actor.id.replace('-', "_")
        )
        .unwrap();
        for c in &actor.clips {
            writeln!(
                out,
                "pub const {}: Clip = {};",
                name(&c.name),
                clip(&regions, c)
            )
            .unwrap();
        }
        writeln!(out, "}}").unwrap();
    }
    let path = env::var_os("OUT_DIR").unwrap();
    let dest = Path::new(&path);
    let stages = campaign(&atlas, &rooms, &mut out);
    fs::write(dest.join("atlas.rs"), out).unwrap();

    // Generate the headless room list separately so the simulation never
    // links Bevy or any image data. One order for levels and backdrops.
    let levels = atlas
        .scenes
        .iter()
        .map(|scene| {
            format!(r#"include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/levels/{scene}.json"))"#)
        })
        .collect::<Vec<_>>()
        .join(",");
    fs::write(
        dest.join("levels.rs"),
        format!("const ROOMS: &[&str] = &[{levels}];\n{}", stages),
    )
    .unwrap();
}
