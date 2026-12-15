//! The footer has two rows. The middle column is always informational,
//! including on the local site where the art book fills the top right.
use super::*;

const fn pill(x: f32, y: f32, width: f32) -> Rect {
    Rect {
        min: vec2(x - width / 2., y - 8.5),
        max: vec2(x + width / 2., y + 8.5),
    }
}

const VERSION: Rect = pill(83., 13., 128.);
const HELP: Rect = pill(240., 13., 156.);
const SAVE: Rect = pill(240., 34., 156.);

fn background(f: &mut Frame, a: &Art, bounds: Rect) -> Vec2 {
    let at = bounds.center();
    f.tile(a, prop::PILL, at.x, at.y, bounds.width(), bounds.height());
    at
}

pub(super) fn help(f: &mut Frame, a: &Art, title: bool, text: &str) {
    let bounds = if title { HELP } else { pill(240., 13., 206.) };
    let at = background(f, a, bounds);
    f.text(text, at.x, at.y + 0.5, 8., CREAM);
}

// A temporary file-picker or export notice must never obscure a storage
// warning after leaving Save files.
fn warning(slot: &Slot) -> Option<&'static str> {
    if slot.offline {
        Some(if slot.current.is_some() {
            "Memory only. Export to keep it."
        } else {
            "Storage unavailable. Memory only."
        })
    } else if slot.damaged {
        Some("Unreadable save. See Save files.")
    } else {
        None
    }
}

pub(super) fn title(f: &mut Frame, a: &Art, slot: &Slot) {
    let notes = crate::releases::catalogue();
    let last = notes.len() - 1;
    let at = background(f, a, VERSION);
    f.text(notes[last].label(last), at.x, at.y + 0.5, 8.6, MINT);

    if let Some(message) = warning(slot) {
        let at = background(f, a, SAVE);
        f.text(message, at.x, at.y + 0.5, 8.2, GOLD);
    } else if let Some(game) = &slot.current {
        let at = background(f, a, SAVE);
        let y = at.y + 0.5;
        let name = if game.status == Status::Won {
            "Cleared".to_owned()
        } else {
            Location::at(game.room_index).label()
        };
        // Keep the same symbols as the in-game HUD. Seven digits are valid
        // on an imported save, so reserve extra room for long counts.
        let nugs = game.nugs.to_string();
        let wide = nugs.len() > 4;
        f.text(name, at.x - 39., y, 9., MINT);
        f.tile(a, loot::STAR.frame(0), at.x + 3., y, 14., 14.);
        f.text(game.stars.to_string(), at.x + 15., y, 9., CREAM);
        f.tile(
            a,
            loot::NUG.frame(0),
            at.x + if wide { 30. } else { 37. },
            y,
            14.,
            14.,
        );
        f.text(nugs, at.x + 55., y, if wide { 8. } else { 9. }, CREAM);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatspell::Game;

    #[test]
    fn storage_messages_survive_unrelated_file_actions() {
        let mut slot = Slot::default();
        assert_eq!(warning(&slot), None);
        slot.damaged = true;
        slot.notice = "Import cancelled";
        assert_eq!(warning(&slot), Some("Unreadable save. See Save files."));
        slot.offline = true;
        assert_eq!(warning(&slot), Some("Storage unavailable. Memory only."));
        slot.current = Some(Game::new());
        assert_eq!(warning(&slot), Some("Memory only. Export to keep it."));
    }

    #[test]
    fn title_focus_and_labels_have_separate_space() {
        let screen = Rect::from_corners(Vec2::ZERO, vec2(crate::WIDTH, crate::HEIGHT));
        for saved in [false, true] {
            for book in [false, true] {
                let mut s = Session::title(true);
                s.menu.local_book = book;
                s.menu.slot.current = saved.then(Game::new);
                let buttons = s.menu.buttons();
                for focus in 0..buttons.len() {
                    // Reserve SAVE even with no campaign. It can hold an error.
                    let mut boxes = vec![VERSION, HELP, SAVE];
                    for (i, b) in buttons.iter().enumerate() {
                        let mut bounds = Rect::from_center_size(b.centre, b.size);
                        if i == focus {
                            // The visible rim and shadow extend beyond the hit box.
                            for (dy, extra, _) in FOCUS_LAYERS {
                                bounds = bounds.union(Rect::from_center_size(
                                    b.centre + Vec2::Y * dy,
                                    b.size + Vec2::splat(2. * extra),
                                ));
                            }
                        }
                        boxes.push(bounds);
                    }
                    for (i, a) in boxes.iter().enumerate() {
                        assert!(screen.contains(a.min) && screen.contains(a.max));
                        for b in &boxes[..i] {
                            let gap = (a.center() - b.center()).abs() - (a.size() + b.size()) * 0.5;
                            assert!(
                                gap.max_element() > 0.,
                                "Focus {:?} overlaps {a:?} and {b:?}",
                                buttons[focus].action
                            );
                        }
                    }
                }
            }
        }
    }
}
