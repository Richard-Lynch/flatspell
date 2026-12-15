use crate::{
    Chest, DT, Direction, DropNug, EnemyKind, EnemySpawn, Impact, Pickup, PickupKind, Player,
    Projectile, ROOM_COUNT, Room, STARS_PER_ROOM, Spell, Spot, Tuning, level::ENEMY_HALF_WIDTH,
};

/// Facts emitted by one fixed tick. They never enter saves or replay input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    /// A patrolling enemy has committed to a warning.
    Alert(EnemyKind),
    Jump,
    Cast(Spell),
    /// A hero finished charging, even if the other hero is leading.
    Ready(usize),
    Swing(usize),
    Strike,
    Slam,
    Spring,
    Pickup(PickupKind),
    Hurt,
    Unlock,
    Swap,
    Buddy,
    /// A player nudged a rubber duck.
    Squeak,
    /// A loose page scattered into confetti.
    Flutter,
    Drip,
    Pour,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    /// Horizontal movement from -1 (left) to 1 (right).
    pub axis: f32,
    /// Pressed this tick, including a tap between ticks.
    pub jump: bool,
    pub jump_held: bool,
    /// Holding attack repeats the spell after its cooldown.
    pub attack: bool,
    /// Iulia's alternate cast, straight up.
    pub upcast: bool,
    /// A fresh press only. The client supplies the direction at that instant.
    pub melee: Option<Direction>,
    /// Held on the ground. A new press in the air can initiate a dive.
    pub crouch: bool,
    /// Pressed this tick.
    pub switch: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Playing,
    Dead,
    Won,
}

#[derive(Debug, Clone, Copy)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub(crate) patrol: EnemySpawn,
    pub(crate) brain: Option<crate::behaviour::Brain>,
}

impl Enemy {
    pub fn spawn(patrol: EnemySpawn) -> Self {
        Self {
            kind: patrol.kind,
            x: patrol.x,
            y: patrol.y,
            facing: -1.0,
            patrol,
            brain: None,
        }
    }

    pub(crate) fn advance(&mut self, tick: u64) {
        // One parabola per hop or wingbeat. Bunnies pause between hops.
        let (period, duration, height, speed) = match self.kind {
            EnemyKind::Bunny => (60, 36, 20.0, 48.0),
            EnemyKind::Moth => (82, 82, 13.0, 42.0),
            EnemyKind::Wisp => (116, 116, 42., 29.),
        };
        let phase = tick % period;
        let t = phase.min(duration) as f32 / duration as f32;
        self.y = self.patrol.y + height * 4.0 * t * (1.0 - t);
        if phase < duration {
            self.x += self.facing * speed * DT;
            let left = self.patrol.x - self.patrol.range;
            let right = self.patrol.x + self.patrol.range;
            if self.x <= left || self.x >= right {
                self.x = self.x.clamp(left, right);
                self.facing = -self.facing;
            }
        }
    }

    pub fn height(&self) -> f32 {
        self.kind.height()
    }
}

impl EnemyKind {
    pub fn height(self) -> f32 {
        match self {
            EnemyKind::Bunny => 16.0,
            EnemyKind::Moth => 14.0,
            EnemyKind::Wisp => 18.,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub room: Room,
    pub room_index: usize,
    pub player: Player,
    pub tuning: Tuning,
    pub status: Status,
    pub tick: u64,
    pub active: usize,
    pub stars: usize,
    pub hits: u32,
    /// Once woken, Buddy stays with the party until the next run.
    pub buddy: bool,
    pub enemies: Vec<Enemy>,
    pub pickups: Vec<Pickup>,
    pub projectiles: Vec<Projectile>,
    pub impacts: Vec<Impact>,
    pub power_ticks: u16,
    pub magnet_ticks: u16,
    pub nugs: u32,
    pub drops: Vec<DropNug>,
    pub opened: Vec<Chest>,
    pub unlocked_at: Option<u64>,
    pub(crate) entry_nugs: u32,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Self {
        Self::enter(0, Tuning::default(), 0, false)
    }

    /// Start the selected room with the same fresh party as a new run.
    pub fn practice(index: usize) -> Option<Self> {
        (index < ROOM_COUNT).then(|| Self::enter(index, Tuning::default(), 0, false))
    }

    fn enter(room_index: usize, tuning: Tuning, active: usize, buddy: bool) -> Self {
        let room = Room::load(room_index);
        Self {
            room_index,
            tuning,
            active,
            buddy,
            player: Player::spawn(&room, tuning),
            enemies: (0..room.enemies.len())
                .map(|index| Enemy::authored(&room, index))
                .collect(),
            pickups: room.pickups.clone(),
            projectiles: vec![],
            impacts: vec![],
            power_ticks: 0,
            magnet_ticks: 0,
            nugs: 0,
            drops: Vec::new(),
            opened: Vec::new(),
            unlocked_at: None,
            entry_nugs: 0,
            room,
            status: Status::Playing,
            tick: 0,
            stars: 0,
            hits: 0,
        }
    }

    /// Start a new run with the current tuning.
    pub fn restart(&mut self) {
        *self = Self::enter(0, self.tuning, 0, false);
    }

    /// Chests are appended in collection order. An ordinary chest never
    /// displaces a route checkpoint, even when opened later in the same room.
    pub fn checkpoint(&self) -> Option<Spot> {
        self.opened.iter().rev().find_map(|chest| {
            self.room
                .routes
                .iter()
                .map(|r| r.checkpoint)
                .find(|spot| spot.x == chest.x && spot.y + 12. == chest.y)
        })
    }

    /// Before a route chest, retry from the doorway with fresh room contents.
    /// Afterwards keep this visit's clock, surviving enemies and collected
    /// rewards. Only the hero and short-lived effects start fresh.
    pub fn respawn(&mut self) {
        let Some(spot) = self.checkpoint() else {
            self.cross_door(self.room_index, self.entry_nugs);
            return;
        };
        self.player = Player::spawn(&self.room, self.tuning);
        self.player.x = spot.x;
        self.player.y = spot.y;
        self.status = Status::Playing;
        self.projectiles.clear();
        self.impacts.clear();
        self.drops.clear();
        self.power_ticks = 0;
        self.magnet_ticks = 0;
    }

    pub(crate) fn cross_door(&mut self, room: usize, nugs: u32) {
        *self = Self::enter(room, self.tuning, self.active, self.buddy);
        self.entry_nugs = nugs;
        self.nugs = nugs;
    }

    pub fn can_wake_buddy(&self) -> bool {
        !self.buddy
            && self.room.buddy.is_some_and(|spot| {
                (self.player.x - spot.x).abs() <= 138. && (self.player.y - spot.y).abs() <= 104.
            })
    }

    pub fn unlocked(&self) -> bool {
        self.stars == STARS_PER_ROOM
    }

    /// Advance exactly 1/60 of a second. Frozen states wait for an explicit retry.
    pub fn step(&mut self, input: Input) {
        self.step_with_events(input, |_| {});
    }

    /// Observe accepted actions even if the same tick ends a room or a run.
    pub fn step_with_events(&mut self, input: Input, mut emit: impl FnMut(GameEvent)) {
        if self.status != Status::Playing {
            return;
        }
        self.tick += 1;
        self.power_ticks = self.power_ticks.saturating_sub(1);
        self.magnet_ticks = self.magnet_ticks.saturating_sub(1);
        self.impacts.retain_mut(|i| {
            i.age += 1;
            i.age < 24
        });
        if input.switch {
            self.active ^= 1;
            self.player.switch_leader();
            emit(GameEvent::Swap);
        }
        self.player.recharge(self.active, &mut emit);
        if self
            .player
            .advance(input, &self.room, self.tuning, self.active, self.tick)
        {
            emit(GameEvent::Jump);
        }
        if self.player.swing.is_some_and(|s| s.age == 0) {
            emit(GameEvent::Swing(self.active));
        }
        if self.player.bounced {
            emit(GameEvent::Spring);
        }
        if self.player.slammed {
            emit(GameEvent::Slam);
        }
        if self.player.attack == crate::CAST_TICKS && self.can_wake_buddy() {
            self.buddy = true;
            emit(GameEvent::Buddy);
        }
        self.collect(|kind| emit(GameEvent::Pickup(kind)));
        if self.unlocked() && self.unlocked_at.is_none() {
            self.unlocked_at = Some(self.tick);
            emit(GameEvent::Unlock);
        }
        if self.player.attack == crate::CAST_TICKS {
            // A chest picked up on this very tick powers the cast.
            self.player.begin_recharge(self.power_ticks > 0);
        }
        self.fight(&mut emit);
        self.resolve_danger(&mut emit);
        if self.player.hurt == crate::IMMUNITY_TICKS {
            emit(GameEvent::Hurt);
            self.scatter();
        }

        if self.player.hp == 0 {
            self.status = Status::Dead;
        } else if self.unlocked()
            && self.player.grounded
            && self.player.y == self.room.floor
            // A full-speed fall from the last shelf can land just past the door.
            && self.player.x >= self.room.exit - 15.0
        {
            if self.room_index + 1 == ROOM_COUNT {
                self.status = Status::Won;
            } else {
                self.cross_door(self.room_index + 1, self.nugs);
            }
        }
    }

    fn resolve_danger(&mut self, emit: &mut impl FnMut(GameEvent)) {
        // Resolve attacks before applying contact damage.
        for enemy in &self.enemies {
            if self.player.touches(
                enemy.x - ENEMY_HALF_WIDTH,
                enemy.y,
                ENEMY_HALF_WIDTH * 2.0,
                enemy.height(),
            ) {
                self.player.hurt_by(enemy.x);
            }
        }
        for hazard in &self.room.hazards {
            if let Some(event) = hazard.cue(self.tick, self.player.x) {
                emit(event);
            }
            if let Some(b) = hazard.frame(self.tick).contact()
                && self.player.touches(b.x, b.y, b.w, b.h)
            {
                self.player.hurt_by(b.x + b.w * 0.5);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PickupKind;

    #[test]
    fn buddy_only_wakes_on_a_nearby_cast_and_heals_on_stars() {
        let mut g = Game::enter(1, Tuning::default(), 0, false);
        let cast = Input {
            attack: true,
            ..Input::default()
        };
        g.player.x = 475.;
        g.step(cast);
        assert!(!g.buddy);
        g.player.x = g.room.spawn;
        g.step(cast); // A spell already in flight cannot wake Buddy.
        assert!(!g.buddy);
        g.respawn();
        g.step(Input::default());
        assert!(g.can_wake_buddy());
        g.step(cast);
        assert!(g.buddy);
        assert!(!g.can_wake_buddy());
        g.player.hp -= 1;
        let star = Pickup {
            kind: PickupKind::Star,
            x: g.player.x,
            y: g.player.y + 5.,
        };
        g.pickups = vec![star, star];
        let mut solo = g.clone();
        solo.buddy = false;
        solo.step(Input::default());
        assert_eq!(solo.player.hp, solo.tuning.max_hp - 1);
        g.step(Input::default());
        assert_eq!(g.player.hp, g.tuning.max_hp);
        assert_eq!(g.stars, 2);
        g.respawn();
        assert!(g.buddy);
        g.restart();
        assert!(!g.buddy);
    }

    #[test]
    fn locked_door_keeps_you_in_the_room_until_the_last_star() {
        let mut game = Game::new();
        game.stars = STARS_PER_ROOM - 1;
        game.player.x = game.room.exit;
        game.step(Input::default());
        assert_eq!(game.room_index, 0);
        game.pickups = vec![Pickup {
            kind: PickupKind::Star,
            x: game.room.exit,
            y: game.room.floor + 10.0,
        }];
        game.step(Input::default());
        assert_eq!(game.room_index, 1);
        assert_eq!(game.stars, 0);
    }

    #[test]
    fn healing_is_saved_until_needed_and_only_collected_once() {
        let mut game = Game::new();
        game.pickups = vec![Pickup {
            kind: PickupKind::Heart,
            x: game.player.x,
            y: game.player.y + 10.0,
        }];
        game.step(Input::default());
        assert_eq!(game.pickups.len(), 1);
        game.player.hp -= 2;
        game.step(Input::default());
        game.step(Input::default());
        assert!(game.pickups.is_empty());
        assert_eq!(game.player.hp, game.tuning.max_hp - 1);
    }

    #[test]
    fn a_released_spell_wins_a_contact_tie_and_holding_cast_respects_cooldown() {
        let mut g = Game::new();
        g.active = 1;
        let cast = Input {
            attack: true,
            ..Input::default()
        };
        for _ in 0..6 {
            g.step(cast);
        }
        assert!(g.projectiles.is_empty());
        g.enemies = vec![Enemy::spawn(EnemySpawn {
            kind: EnemyKind::Bunny,
            x: g.player.x + 13.,
            y: g.player.y,
            range: 10.,
        })];
        let mut facing_away = g.clone();
        facing_away.player.facing = -1.;
        facing_away.step(cast);
        assert_eq!(facing_away.player.hp, g.tuning.max_hp - 1);
        assert_eq!(facing_away.hits, 0);
        g.step(cast);
        assert_eq!(g.hits, 1);
        assert_eq!(g.player.hp, g.tuning.max_hp);
        for _ in 1..g.player.cooldown {
            g.step(cast);
        }
        assert_eq!(g.player.attack, 0);
        g.step(cast);
        assert!(g.player.attack > 0);
    }
}
