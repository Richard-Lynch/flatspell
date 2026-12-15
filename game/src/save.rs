//! Versioned snapshots of the simulation. Input history and presentation
//! state don't affect loading time. The installed game supplies the room.
use crate::{
    Chest, DropNug, Enemy, Game, Impact, MAGNET_TICKS, PLAYER_WIDTH, POWER_TICKS, Pickup,
    PickupKind, PlatformKind, Player, Projectile, ROOM_COUNT, Room, STARS_PER_ROOM, Status, Tuning,
};
use serde::{Deserialize, Serialize};

pub const MAX_SAVE_BYTES: usize = 64 * 1024;
const VERSION: u16 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    version: u16,
    layout: u32,
    state: State,
    checksum: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    room: usize,
    tick: u64,
    active: usize,
    status: Status,
    buddy: bool,
    player: Player,
    tuning: Tuning,
    entry_nugs: u32,
    nugs: u32,
    power_ticks: u16,
    magnet_ticks: u16,
    unlocked_at: Option<u64>,
    // Patrol index and live position/direction. Patrols stay in authored order.
    enemies: Vec<(usize, f32, f32, f32)>,
    // Only nuggets move. Keep pickup order for simultaneous collections.
    pickups: Vec<Pickup>,
    opened: Vec<Chest>,
    drops: Vec<DropNug>,
    projectiles: Vec<Projectile>,
    impacts: Vec<Impact>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    brains: Vec<crate::behaviour::Brain>,
}

// FNV-1a over typed, compact JSON catches accidental changes. Anyone can
// recompute it, so validation below runs independently on every import.
fn checksum(value: &impl Serialize) -> Result<u32, String> {
    let bytes = serde_json::to_vec(value).map_err(|err| err.to_string())?;
    Ok(bytes.into_iter().fold(0x811c9dc5u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x01000193)
    }))
}

// Only fingerprint the room being resumed. Repainting a box, changing a
// hazard or appending a level won't invalidate the save. A changed patrol,
// collidable surface or pickup layout requires migration or a fresh run.
fn layout(room: &Room) -> Result<u32, String> {
    let geometry: Vec<_> = room
        .platforms
        .iter()
        .map(|p| (p.x, p.y, p.w, p.h, p.solid, p.kind == PlatformKind::Spring))
        .collect();
    let base = checksum(&(
        room.width,
        room.floor,
        room.spawn,
        room.exit,
        room.buddy.map(|spot| (spot.x, spot.y)),
        geometry,
        &room.enemies,
        &room.pickups,
    ))?;
    // Preserve every pre-Balcony fingerprint. A different swing can move
    // the floor out from under a rider so its timing is part of the layout.
    let motions: Vec<_> = room
        .platforms
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p.kind {
            PlatformKind::Planter {
                swing,
                ticks,
                offset,
            } => Some((i, swing, ticks, offset)),
            _ => None,
        })
        .collect();
    if motions.is_empty() {
        Ok(base)
    } else {
        checksum(&(base, motions))
    }
}

impl Game {
    /// Cross-client proof. Sample current positions and full decisions, including
    /// the first tick of each tell. Replays never write to a player's save slot.
    pub fn replay_signal(&self) -> Option<String> {
        let onset = self
            .enemies
            .iter()
            .any(|e| e.mode() == crate::behaviour::Mode::Warning && e.progress() == 0.);
        if self.tick == 0 || (!self.tick.is_multiple_of(120) && !onset) {
            return None;
        }
        let actors: Vec<_> = self
            .enemies
            .iter()
            .map(|e| (e.kind, e.x, e.y, e.facing, e.brain))
            .collect();
        let digest = checksum(&actors).expect("enemy state serializes");
        Some(format!("{}-{}-{digest:08x}", self.room_index, self.tick))
    }

    /// Snapshot the exact tick, including jump buffers, timers and flying spells.
    pub fn save_json(&self) -> Result<String, String> {
        self.validate_save()?;
        let mut patrols = self.room.enemies.iter().enumerate();
        let mut enemies = Vec::with_capacity(self.enemies.len());
        for e in &self.enemies {
            let (index, _) = patrols
                .find(|(_, spawn)| **spawn == e.patrol)
                .ok_or("Unknown enemy patrol")?;
            enemies.push((index, e.x, e.y, e.facing));
        }
        let state = State {
            room: self.room_index,
            tick: self.tick,
            active: self.active,
            status: self.status,
            buddy: self.buddy,
            player: self.player,
            tuning: self.tuning,
            entry_nugs: self.entry_nugs,
            nugs: self.nugs,
            power_ticks: self.power_ticks,
            magnet_ticks: self.magnet_ticks,
            unlocked_at: self.unlocked_at,
            enemies,
            pickups: self.pickups.clone(),
            opened: self.opened.clone(),
            drops: self.drops.clone(),
            projectiles: self.projectiles.clone(),
            impacts: self.impacts.clone(),
            brains: self.enemies.iter().filter_map(|e| e.brain).collect(),
        };
        let layout = layout(&self.room)?;
        let file = Save {
            version: VERSION,
            layout,
            checksum: checksum(&(VERSION, layout, &state))?,
            state,
        };
        let json = serde_json::to_string(&file).map_err(|err| err.to_string())?;
        if json.len() > MAX_SAVE_BYTES {
            return Err("Save too large".into());
        }
        Ok(json)
    }

    /// Validate an untrusted save in isolation before replacing a live game.
    pub fn from_save(json: &str) -> Result<Self, String> {
        let mut game = Self::saved_visit(json)?;
        // A completed Kitchen (through 0.1.16) or Balcony (0.1.17)
        // crosses its former final door only after the entire save validates.
        if game.status == Status::Won && game.room_index + 1 < ROOM_COUNT {
            if !matches!(game.room.name.as_str(), "Kitchen" | "Balcony") {
                return Err("Victory recorded before the final door".into());
            }
            game.cross_door(game.room_index + 1, game.nugs);
            game.validate_save()?;
        }
        Ok(game)
    }

    fn saved_visit(json: &str) -> Result<Self, String> {
        if json.len() > MAX_SAVE_BYTES {
            return Err("Save too large".into());
        }
        let file: Save = serde_json::from_str(json).map_err(|_| "Malformed save")?;
        if file.version != VERSION {
            return Err("Unsupported save version".into());
        }
        let mut s = file.state;
        if checksum(&(file.version, file.layout, &s))? != file.checksum {
            return Err("Damaged save".into());
        }
        // Verify the original payload before supplying the missing recharge length.
        s.player.restore_legacy_timer();
        if s.room >= ROOM_COUNT {
            return Err("Unknown room".into());
        }
        let room = Room::load(s.room);
        if file.layout == layout(&room)? {
            return Self::restore(room, s);
        }

        // The original routes, including generated nug trails, are still
        // present as a prefix. Never let new ground or treasure legitimize
        // an invalid old save: restore against its own layout first.
        if !matches!(room.name.as_str(), "Bedroom" | "Lounge" | "Kitchen") {
            return Err("This room has changed since the save".into());
        }
        let previous = room.without_routes();
        if file.layout != layout(&previous)? {
            return Err("This room has changed since the save".into());
        }
        let mut game = Self::restore(previous, s)?;
        let rewards = room
            .pickups
            .strip_prefix(game.room.pickups.as_slice())
            .ok_or("Incompatible pickup order")?;
        game.pickups.extend_from_slice(rewards);
        game.room = room;
        for enemy in &mut game.enemies {
            enemy.adapt_to_ledges(&game.room);
        }
        // Check the expanded state and its size before accepting the upgrade.
        game.save_json()?;
        Ok(game)
    }

    fn restore(room: Room, s: State) -> Result<Self, String> {
        let mut next = 0;
        let mut enemies = Vec::new();
        for (index, x, y, facing) in s.enemies {
            let patrol = *room.enemies.get(index).ok_or("Unknown patrol")?;
            if index < next {
                return Err("Invalid patrol order".into());
            }
            next = index + 1;
            enemies.push(Enemy {
                x,
                y,
                facing,
                ..Enemy::spawn(patrol)
            });
        }
        crate::behaviour::restore(&room, &mut enemies, s.brains)?;
        // Derive the counters so they can never disagree with live objects.
        let hits = (room.enemies.len() - enemies.len()) as u32;
        let stars = STARS_PER_ROOM
            .checked_sub(count(&s.pickups, PickupKind::Star))
            .ok_or("Invalid star count")?;
        let game = Self {
            room,
            enemies,
            hits,
            stars,
            room_index: s.room,
            tick: s.tick,
            active: s.active,
            status: s.status,
            buddy: s.buddy,
            player: s.player,
            tuning: s.tuning,
            entry_nugs: s.entry_nugs,
            nugs: s.nugs,
            power_ticks: s.power_ticks,
            magnet_ticks: s.magnet_ticks,
            unlocked_at: s.unlocked_at,
            pickups: s.pickups,
            opened: s.opened,
            drops: s.drops,
            projectiles: s.projectiles,
            impacts: s.impacts,
        };
        game.validate_save()?;
        Ok(game)
    }

    fn validate_save(&self) -> Result<(), String> {
        let p = self.player;
        let room = &self.room;
        let half = PLAYER_WIDTH / 2.;
        if self.room_index >= ROOM_COUNT
            || self.active > 1
            || self.tick > (1 << 48)
            || !self.tuning.valid_for_save()
            || !p.valid_for_save()
            || !(half..=room.width - half).contains(&p.x)
            || !(room.floor..=4096.).contains(&p.y)
            || (p.grounded
                && p.y != room.floor
                && !room
                    .platforms_at(self.tick)
                    .any(|b| p.y == b.top() && p.x + half > b.x && p.x - half < b.x + b.w))
            || room
                .platforms
                .iter()
                .any(|b| b.solid && p.y < b.top() && p.x + half > b.x && p.x - half < b.x + b.w)
            || (p.slamming && self.active != 0)
            || (p.hp == 0) != (self.status == Status::Dead)
            || self.unlocked() != self.unlocked_at.is_some()
            || self
                .unlocked_at
                .is_some_and(|tick| tick == 0 || tick > self.tick)
            || (self.status == Status::Won
                && !(self.unlocked() && p.grounded && p.y == room.floor && p.x >= room.exit - 15.))
        {
            return Err("Invalid player or room progress".into());
        }
        if room.enemies.len().checked_sub(self.enemies.len()) != Some(self.hits as usize)
            || self.enemies.iter().any(|e| !e.valid_position(room))
        {
            return Err("Invalid enemies".into());
        }
        // Two heroes can each release twice within a projectile's 57 ticks.
        if self.projectiles.len() > 4
            || self.projectiles.iter().any(|q| !q.valid_for_save(room))
            || self.impacts.len() > 256
            || self.impacts.iter().any(|i| !i.valid_for_save(room))
        {
            return Err("Invalid spell or effect".into());
        }
        self.validate_loot()
    }

    fn validate_loot(&self) -> Result<(), String> {
        let room = &self.room;
        let mut authored = room.pickups.iter();
        let mut chests: Vec<_> = room
            .pickups
            .iter()
            .filter(|p| p.kind == PickupKind::Chest)
            .map(|p| (p.x, p.y))
            .collect();
        for item in &self.pickups {
            if !authored.any(|p| p.kind == item.kind && (p.kind == PickupKind::Nug || p == item))
                || !(0.0..=room.width).contains(&item.x)
                || !(room.floor..=4096.).contains(&item.y)
            {
                return Err("Invalid pickup".into());
            }
        }
        let unopened = self
            .pickups
            .iter()
            .filter(|p| p.kind == PickupKind::Chest)
            .map(|p| (p.x, p.y));
        for spot in unopened.chain(self.opened.iter().map(|c| (c.x, c.y))) {
            let index = chests
                .iter()
                .position(|&p| p == spot)
                .ok_or("Unknown chest")?;
            chests.swap_remove(index);
        }
        if !chests.is_empty()
            || self
                .opened
                .iter()
                .any(|c| c.opened_at == 0 || c.opened_at > self.tick)
            || self
                .opened
                .windows(2)
                .any(|pair| pair[0].opened_at > pair[1].opened_at)
            || self.power_ticks > POWER_TICKS
            || self.magnet_ticks > MAGNET_TICKS
            || (self.power_ticks > 0 && self.opened.is_empty())
            || (self.magnet_ticks > 0
                && count(&self.pickups, PickupKind::Magnet)
                    == count(&room.pickups, PickupKind::Magnet))
            || STARS_PER_ROOM.checked_sub(count(&self.pickups, PickupKind::Star))
                != Some(self.stars)
        {
            return Err("Invalid treasure or stars".into());
        }
        // Five hits can overlap before drops expire, each scattering up to 24 sprites.
        if self.drops.len() > 120 || self.drops.iter().any(|d| !d.valid_for_save(room)) {
            return Err("Invalid nugget drop".into());
        }
        let collected =
            count(&room.pickups, PickupKind::Nug) - count(&self.pickups, PickupKind::Nug);
        let loose = self.drops.iter().map(|d| u64::from(d.value)).sum::<u64>();
        if self.entry_nugs > 1_000_000
            || (self.room_index == 0 && self.entry_nugs != 0)
            || u64::from(self.nugs) + loose > u64::from(self.entry_nugs) + collected as u64
        {
            return Err("Invalid nugget count".into());
        }
        Ok(())
    }
}

fn count(pickups: &[Pickup], kind: PickupKind) -> usize {
    pickups.iter().filter(|p| p.kind == kind).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Effect, Input};

    // An imported file can carry a correct checksum and still be dangerous.
    fn rejects(edit: impl FnOnce(&mut State)) {
        let mut game = Game::new();
        for _ in 0..8 {
            game.step(Input {
                attack: true,
                ..Input::default()
            });
        }
        let mut file: Save = serde_json::from_str(&game.save_json().unwrap()).unwrap();
        edit(&mut file.state);
        file.checksum = checksum(&(file.version, file.layout, &file.state)).unwrap();
        let forged = serde_json::to_string(&file).unwrap();
        assert!(Game::from_save(&forged).is_err());
    }

    #[test]
    fn reject_invalid_indices_clocks_and_unbounded_physics() {
        rejects(|s| s.room = usize::MAX);
        rejects(|s| s.active = 2);
        rejects(|s| s.tick = u64::MAX);
        rejects(|s| s.status = Status::Won);
        rejects(|s| s.player.hp = 0);
        rejects(|s| s.player.x = f32::MAX);
        rejects(|s| s.tuning.run_speed = -1.);
        rejects(|s| s.enemies[0].0 = usize::MAX);
        rejects(|s| s.enemies[1].0 = s.enemies[0].0);
        rejects(|s| s.projectiles[0].age = u16::MAX);
        rejects(|s| s.projectiles[0].trail[0].0 = -1.);
        rejects(|s| s.impacts = vec![Impact::at(Effect::Slam, 10., 36., 12.); 257]);
    }

    #[test]
    fn a_kitchen_win_must_also_be_a_valid_bathroom_entry() {
        let mut save: Save =
            serde_json::from_str(include_str!("../tests/fixtures/kitchen-0.1.16.json")).unwrap();
        save.state.entry_nugs = 1_000_000;
        save.state.nugs = 1_000_001;
        save.checksum = checksum(&(save.version, save.layout, &save.state)).unwrap();
        let json = serde_json::to_string(&save).unwrap();
        assert!(Game::saved_visit(&json).is_ok());
        assert!(Game::from_save(&json).is_err());
    }

    fn before_routes(index: usize) -> Game {
        let mut game = Game::practice(index).unwrap();
        game.room = game.room.without_routes();
        game.pickups = game.room.pickups.clone();
        game
    }

    #[test]
    fn the_three_original_layouts_gain_only_the_new_rewards_once() {
        // Captured from version-1 files before high routes were added.
        let layouts = [1_240_212_264, 1_724_743_492, 3_513_079_341];
        for (index, fingerprint) in layouts.into_iter().enumerate() {
            let mut old = before_routes(index);
            assert_eq!(layout(&old.room).unwrap(), fingerprint);
            for kind in [PickupKind::Star, PickupKind::Nug] {
                let i = old.pickups.iter().position(|p| p.kind == kind).unwrap();
                old.pickups.remove(i);
            }
            old.stars = 1;
            old.nugs = 1;
            old.step(Input::default());
            let game = Game::from_save(&old.save_json().unwrap()).unwrap();
            let added = &game.room.pickups[old.room.pickups.len()..];
            assert!(added.iter().any(|p| p.kind == PickupKind::Chest));
            old.pickups.extend_from_slice(added);
            assert_eq!(game.pickups, old.pickups);
            assert_eq!((game.stars, game.nugs, game.tick), (1, 1, old.tick));
            assert!(game.checkpoint().is_none());
            let upgraded = game.save_json().unwrap();
            assert_eq!(
                Game::from_save(&upgraded).unwrap().save_json().unwrap(),
                upgraded
            );
        }
    }

    #[test]
    fn new_platforms_cannot_support_a_forged_old_position() {
        let old = before_routes(0);
        let mut file: Save = serde_json::from_str(&old.save_json().unwrap()).unwrap();
        let high = Room::load(0).routes[0].checkpoint;
        file.state.player.x = high.x;
        file.state.player.y = high.y;
        file.checksum = checksum(&(file.version, file.layout, &file.state)).unwrap();
        assert!(Game::from_save(&serde_json::to_string(&file).unwrap()).is_err());
    }

    #[test]
    fn a_legacy_windup_finishes_with_the_original_shared_counter() {
        let mut g = before_routes(0);
        for e in &mut g.enemies {
            *e = Enemy::spawn(e.patrol);
        }
        g.step(Input {
            attack: true,
            ..Input::default()
        });
        let mut old: Save = serde_json::from_str(&g.save_json().unwrap()).unwrap();
        old.state.player.cooldown = 26;
        old.state.player.cooldown_total = 0;
        old.checksum = checksum(&(old.version, old.layout, &old.state)).unwrap();
        let json = serde_json::to_string(&old).unwrap();
        for key in ["cooldown_total", "reserve_cooldown", "swing", "brains"] {
            assert!(
                !json.contains(key),
                "Unexpected field in legacy fixture: {key}"
            );
        }
        let mut restored = Game::from_save(&json).unwrap();
        assert_eq!(
            (restored.player.cooldown, restored.player.cooldown_total),
            (26, 26)
        );
        assert_eq!(restored.player.reserve_cooldown, 0);
        assert!(restored.enemies.iter().all(|e| !e.has_brain()));
        assert!(restored.player.swing.is_none());
        for _ in crate::RELEASE_TICK..crate::CAST_TICKS {
            restored.step(Input::default());
        }
        assert_eq!(restored.projectiles.len(), 1);
        restored.step(Input {
            switch: true,
            ..Input::default()
        });
        assert_eq!(restored.player.reserve_cooldown_total, 26);
        assert!(Game::from_save(&restored.save_json().unwrap()).is_ok());
    }

    #[test]
    fn reject_invalid_recharges_and_strikes_even_with_valid_checksums() {
        use crate::{Direction, SWING_TICKS, Swing};
        rejects(|s| s.player.cooldown = u16::MAX);
        rejects(|s| s.player.cooldown_total = 0);
        rejects(|s| s.player.cooldown_total = u16::MAX);
        rejects(|s| s.player.reserve_cooldown = 5);
        rejects(|s| s.player.reserve_cooldown_total = crate::SPELL_TICKS);
        rejects(|s| s.player.attack = crate::CAST_TICKS);
        rejects(|s| s.projectiles = vec![s.projectiles[0]; 5]);
        let swing = Swing {
            direction: Direction::Forward,
            age: 0,
            facing: 1.,
        };
        rejects(|s| {
            s.player.swing = Some(Swing {
                age: SWING_TICKS,
                ..swing
            })
        });
        rejects(|s| {
            s.player.swing = Some(Swing {
                facing: 0.,
                ..swing
            })
        });
        rejects(|s| {
            s.player.swing = Some(Swing {
                direction: Direction::Down,
                ..swing
            })
        });
    }

    #[test]
    fn reject_bad_pickups_counters_and_timestamps() {
        rejects(|s| s.pickups.clear());
        rejects(|s| s.pickups.extend(s.pickups.clone()));
        rejects(|s| s.power_ticks = u16::MAX);
        rejects(|s| s.unlocked_at = Some(s.tick + 1));
        rejects(|s| s.nugs = u32::MAX);
        rejects(|s| s.entry_nugs = u32::MAX);
        rejects(|s| {
            s.opened.push(Chest {
                x: 20.,
                y: 60.,
                opened_at: u64::MAX,
            })
        });
    }

    #[test]
    fn rejects_forged_enemy_identity_positions_and_partial_state() {
        rejects(|s| s.brains[0].spawn = usize::MAX);
        rejects(|s| {
            s.brains.pop();
        });
        rejects(|s| s.brains.push(s.brains[0]));
        rejects(|s| s.enemies[0].1 = 100.);
        rejects(|s| s.enemies[0].2 += 4.);
        rejects(|s| s.enemies[1].1 += 1.);
    }

    #[test]
    fn legacy_patrol_bytes_and_motion_survive_until_the_next_visit() {
        let mut g = Game::new();
        for e in &mut g.enemies {
            *e = Enemy::spawn(e.patrol);
        }
        for _ in 0..13 {
            g.step(Input::default());
        }
        let legacy = g.save_json().unwrap();
        assert!(!legacy.contains("brains"));
        let mut old = Game::from_save(&legacy).unwrap();
        assert_eq!(legacy, old.save_json().unwrap());
        for _ in 0..136 {
            g.step(Input::default());
            old.step(Input::default());
        }
        assert_eq!(g.save_json().unwrap(), old.save_json().unwrap());
        old.respawn();
        assert!(old.enemies[0].has_brain());
    }
}
