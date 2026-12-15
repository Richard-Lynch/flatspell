//! A replay may finish several renders before its last GPU readback.
//! Only call ready after the frame that enqueued the final screenshot.
use bevy::{ecs::system::SystemParam, prelude::*, render::view::screenshot::Screenshot};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(20);

#[derive(SystemParam)]
pub struct Readback<'w, 's> {
    pending: Query<'w, 's, (), With<Screenshot>>,
    since: Local<'s, Option<Instant>>,
}

impl Readback<'_, '_> {
    pub(super) fn ready(&mut self) -> bool {
        // Bevy removes the request on the frame after ScreenshotCaptured
        // and its save_to_disk observer. A fixed render count can get ahead
        // of that observer, especially with the accelerated smoke clock.
        if self.pending.is_empty() {
            return true;
        }
        let start = self.since.get_or_insert_with(Instant::now);
        assert!(
            start.elapsed() < LIMIT,
            "GPU readback timed out with {} outstanding screenshot(s)",
            self.pending.iter().count()
        );
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemState;

    #[test]
    fn wait_until_every_capture_has_finished_even_after_many_renders() {
        let mut world = World::new();
        let a = world.spawn(Screenshot::primary_window()).id();
        let b = world.spawn(Screenshot::primary_window()).id();
        let mut state = SystemState::<Readback>::new(&mut world);
        assert!(!state.get_mut(&mut world).unwrap().ready());
        world.despawn(b);
        for _ in 0..120 {
            assert!(!state.get_mut(&mut world).unwrap().ready());
        }
        world.despawn(a);
        assert!(state.get_mut(&mut world).unwrap().ready());
    }

    #[test]
    #[should_panic(expected = "GPU readback timed out with 1 outstanding")]
    fn a_lost_screenshot_fails_instead_of_hanging_the_replay() {
        let mut world = World::new();
        world.spawn(Screenshot::primary_window());
        let mut state = SystemState::<Readback>::new(&mut world);
        let mut wait = state.get_mut(&mut world).unwrap();
        *wait.since = Some(Instant::now() - LIMIT);
        wait.ready();
    }
}
