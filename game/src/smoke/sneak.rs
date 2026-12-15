//! Pose checks for the crouched-walk sequence.
use crate::{Session, atlas::actor};
use flatspell::{HazardKind, PLAYER_WIDTH};

pub fn check(s: &Session, name: &str, part: usize) {
    let p = s.game.player;
    let id = s.game.active;
    assert_eq!(p.hp, s.game.tuning.max_hp);
    let clips = match name {
        "still" | "stop" => {
            assert_eq!(p.vx, 0.);
            actor::CROUCH
        }
        "run" => actor::RUN,
        "slide" => {
            assert!(p.slide_ticks > 0);
            actor::SLIDE
        }
        _ => {
            assert_eq!(p.slide_ticks, 0);
            assert!(p.crouching && p.vx > 0.);
            actor::SNEAK
        }
    };
    assert_eq!(id, usize::from(part >= 4));
    let frame = s.animation[0].frame(id);
    assert!(clips[id].frames.contains(&frame), "Wrong {name} drawing");
    if name == "under" || name == "clear" {
        let arc = s
            .game
            .room
            .hazards
            .iter()
            .find(|h| h.kind == HazardKind::Arc)
            .unwrap();
        assert!(p.y + p.height() <= arc.y);
        if name == "under" {
            assert!((p.x - arc.x - arc.w * 0.5).abs() < 4.);
        } else {
            assert!(p.x - PLAYER_WIDTH * 0.5 > arc.x + arc.w);
        }
    }
}
