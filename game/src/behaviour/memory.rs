use super::*;

impl Enemy {
    /// Only after validating the old layout. An added ledge can obstruct a
    /// chase target or an active flight. Prefer keeping the current position.
    pub(crate) fn adapt_to_ledges(&mut self, room: &Room) {
        if self.valid_position(room) {
            return;
        }
        if let Some(mut b) = self.brain
            && let Some(enc) = catalog::get(room, b.spawn)
        {
            if !navigation::valid(room, self.kind, enc.limits, self.at()) {
                *self = Self::authored(room, b.spawn);
                b = self.brain.expect("authored patrol");
            }
            b.recover(enc);
            self.brain = Some(b);
        }
    }

    /// Keep an old in-progress visit on its original patrols until the next room
    /// entry. Upgrading an airborne legacy actor in place could snap it into a wall.
    pub(crate) fn valid_position(&self, room: &Room) -> bool {
        let p = self.patrol;
        if self.kind != p.kind || self.facing.abs() != 1. {
            return false;
        }
        let Some(b) = self.brain else {
            return (p.x - p.range..=p.x + p.range).contains(&self.x)
                && (p.y..=p.y + 42.).contains(&self.y);
        };
        if room.enemies.get(b.spawn) != Some(&p) {
            return false;
        }
        let Some(enc) = catalog::get(room, b.spawn) else {
            return false;
        };
        b.valid(self, room, enc)
    }
}

impl Brain {
    fn valid(&self, e: &Enemy, room: &Room, enc: &Encounter) -> bool {
        let p = &enc.profile;
        let Some(next) = enc.path.points.get(self.next) else {
            return false;
        };
        if self.ticks > self.duration
            || self.cooldown > p.cooldown
            || self.wait > 600
            || self.refresh > p.refresh
            || self.unseen > p.forget_ticks
            || self
                .action
                .is_some_and(|a| !p.rules.iter().any(|r| r.action == a))
            || self
                .target
                .is_some_and(|pt| !navigation::valid(room, e.kind, enc.limits, pt))
            || (self.reverse && enc.path.mode == catalog::Traversal::Loop)
        {
            return false;
        }
        let at = e.at();
        if let Some(s) = self.step {
            let speed = if matches!(self.mode, Mode::Patrol | Mode::Return) {
                enc.path.speed
            } else {
                p.speed
            };
            if s.duration != s.leg.duration(speed)
                || s.elapsed == 0
                || s.elapsed >= s.duration
                || s.leg.from == s.leg.to
                || (e.kind != EnemyKind::Bunny && s.leg.lift != 0.)
                || s.leg.at(f32::from(s.elapsed) / f32::from(s.duration)) != at
                || !navigation::clear(room, e.kind, enc.limits, s.leg)
                || !navigation::open(room, e.kind, enc.limits, at)
            {
                return false;
            }
        } else if !navigation::valid(room, e.kind, enc.limits, at) {
            return false;
        }

        if self.mode != Mode::Patrol && self.wait != 0 {
            return false;
        }
        if self.mode != Mode::Pursuit && self.unseen != 0 {
            return false;
        }
        match self.mode {
            Mode::Patrol | Mode::Return => {
                self.action.is_none()
                    && self.duration == 0
                    && self.target == Some(next.point())
                    && (self.wait == 0
                        || self.step.is_none()
                            && enc
                                .path
                                .points
                                .iter()
                                .any(|node| node.point() == at && node.wait >= self.wait))
            }
            Mode::Warning => {
                self.action.is_some()
                    && self.target.is_some()
                    && self.step.is_none()
                    && self.duration == p.alert_ticks
                    && self.ticks < self.duration
                    && self.cooldown == 0
            }
            Mode::Pursuit => {
                matches!(self.action, Some(Action::Pursue | Action::Pounce))
                    && self.target.is_some()
                    && self.duration == p.max_chase
                    && self.cooldown == 0
            }
            Mode::Dodge => {
                self.action == Some(Action::Dodge)
                    && self.cooldown == 0
                    && self.step.is_some_and(|s| {
                        self.target == Some(s.leg.to)
                            && self.duration == s.duration
                            && self.ticks + 1 == s.elapsed
                    })
            }
            Mode::Recover => {
                self.action.is_none()
                    && self.target.is_none()
                    && self.step.is_none()
                    && self.duration == p.recover_ticks
                    && self.ticks < self.duration
            }
        }
    }
}

/// A new checkpoint stores all live authored brains, in patrol order.
/// The absence of the entire field is the legacy representation.
pub(crate) fn restore(
    room: &Room,
    enemies: &mut [Enemy],
    brains: Vec<Brain>,
) -> Result<(), String> {
    if brains.is_empty() {
        return Ok(());
    }
    let mut brains = brains.into_iter();
    let mut spawns = room.enemies.iter().enumerate();
    for e in enemies {
        let (index, _) = spawns
            .find(|(_, spawn)| **spawn == e.patrol)
            .ok_or("Unknown enemy patrol")?;
        if catalog::get(room, index).is_some() {
            let b = brains.next().ok_or("Missing enemy behaviour")?;
            if b.spawn != index {
                return Err("Unexpected enemy behaviour".into());
            }
            e.brain = Some(b);
        }
    }
    if brains.next().is_some() {
        return Err("Unused enemy behaviour".into());
    }
    Ok(())
}
