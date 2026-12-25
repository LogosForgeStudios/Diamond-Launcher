use crate::deep_freeze::{
    BRITTLE_ICE_MAX_AGE, BRITTLE_ICE_TICK_DELAY, BrittleIceBlock, ICE_BALL_BASE_DAMAGE,
};
use crate::ecs::EntityId;
use hashbrown::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntityTypeDef {
    pub id: &'static str,
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub max_health: f32,
    pub movement_speed: f32,
    pub immune_to_freezing: bool,
    pub does_not_break_brittle_ice: bool,
    pub undead: bool,
}

pub const CORE_ENTITIES_26_4: &[EntityTypeDef] = &[
    EntityTypeDef { id: "minecraft:player", width: 0.6, height: 1.8, eye_height: 1.62, max_health: 20.0, movement_speed: 0.10, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:frostbite", width: 0.6, height: 1.95, eye_height: 1.74, max_health: 20.0, movement_speed: 0.23, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: true },
    EntityTypeDef { id: "minecraft:zombie", width: 0.6, height: 1.95, eye_height: 1.74, max_health: 20.0, movement_speed: 0.23, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: true },
    EntityTypeDef { id: "minecraft:stray", width: 0.6, height: 1.99, eye_height: 1.74, max_health: 20.0, movement_speed: 0.25, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: true },
    EntityTypeDef { id: "minecraft:skeleton", width: 0.6, height: 1.99, eye_height: 1.74, max_health: 20.0, movement_speed: 0.25, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: true },
    EntityTypeDef { id: "minecraft:snow_golem", width: 0.7, height: 1.9, eye_height: 1.7, max_health: 4.0, movement_speed: 0.20, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:polar_bear", width: 1.4, height: 1.4, eye_height: 1.15, max_health: 30.0, movement_speed: 0.25, immune_to_freezing: true, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:creeper", width: 0.6, height: 1.7, eye_height: 1.44, max_health: 20.0, movement_speed: 0.25, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:spider", width: 1.4, height: 0.9, eye_height: 0.65, max_health: 16.0, movement_speed: 0.30, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:enderman", width: 0.6, height: 2.9, eye_height: 2.55, max_health: 40.0, movement_speed: 0.30, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:villager", width: 0.6, height: 1.95, eye_height: 1.62, max_health: 20.0, movement_speed: 0.50, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:iron_golem", width: 1.4, height: 2.7, eye_height: 2.2, max_health: 100.0, movement_speed: 0.25, immune_to_freezing: true, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:wolf", width: 0.6, height: 0.85, eye_height: 0.68, max_health: 8.0, movement_speed: 0.30, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:cat", width: 0.6, height: 0.7, eye_height: 0.35, max_health: 10.0, movement_speed: 0.30, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:cow", width: 0.9, height: 1.4, eye_height: 1.3, max_health: 10.0, movement_speed: 0.20, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:pig", width: 0.9, height: 0.9, eye_height: 0.76, max_health: 10.0, movement_speed: 0.25, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:sheep", width: 0.9, height: 1.3, eye_height: 1.235, max_health: 8.0, movement_speed: 0.23, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:chicken", width: 0.4, height: 0.7, eye_height: 0.644, max_health: 4.0, movement_speed: 0.25, immune_to_freezing: false, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:sulfur_cube", width: 0.8, height: 0.8, eye_height: 0.4, max_health: 12.0, movement_speed: 0.22, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:ice_ball", width: 0.25, height: 0.25, eye_height: 0.125, max_health: 1.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:snowball", width: 0.25, height: 0.25, eye_height: 0.125, max_health: 1.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:arrow", width: 0.5, height: 0.5, eye_height: 0.13, max_health: 1.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:oak_boat", width: 1.375, height: 0.5625, eye_height: 0.5625, max_health: 40.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:minecart", width: 0.98, height: 0.7, eye_height: 0.35, max_health: 40.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: false, undead: false },
    EntityTypeDef { id: "minecraft:item", width: 0.25, height: 0.25, eye_height: 0.125, max_health: 5.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
    EntityTypeDef { id: "minecraft:experience_orb", width: 0.5, height: 0.5, eye_height: 0.25, max_health: 5.0, movement_speed: 0.0, immune_to_freezing: true, does_not_break_brittle_ice: true, undead: false },
];

pub fn lookup_entity_type(id: &str) -> Option<&'static EntityTypeDef> {
    CORE_ENTITIES_26_4.iter().find(|e| e.id == id)
}

#[derive(Debug, Clone, PartialEq)]
pub struct IceBallProjectile {
    pub owner: EntityId,
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub age_ticks: u32,
    pub alive: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IceBallHit {
    pub damage: f32,
    pub freeze_ticks: u32,
    pub burst_particles: u8,
}

impl IceBallProjectile {
    pub const GRAVITY: f64 = 0.03;
    pub const AIR_DRAG: f64 = 0.99;
    pub const HIT_FREEZE_TICKS: u32 = 60;

    pub fn spawn(owner: EntityId, pos: [f64; 3], vel: [f64; 3]) -> Self {
        Self {
            owner,
            pos,
            vel,
            age_ticks: 0,
            alive: true,
        }
    }

    pub fn step(&mut self) {
        if !self.alive {
            return;
        }
        self.pos[0] += self.vel[0];
        self.pos[1] += self.vel[1];
        self.pos[2] += self.vel[2];
        self.vel[0] *= Self::AIR_DRAG;
        self.vel[1] = self.vel[1] * Self::AIR_DRAG - Self::GRAVITY;
        self.vel[2] *= Self::AIR_DRAG;
        self.age_ticks += 1;
        if self.age_ticks > 200 {
            self.alive = false;
        }
    }

    pub fn try_hit_target(
        &mut self,
        target_id: EntityId,
        target_pos: [f64; 3],
        target_half_width: f64,
        target_height: f64,
    ) -> Option<IceBallHit> {
        if !self.alive || target_id == self.owner {
            return None;
        }
        let r = target_half_width + 0.125;
        let dx = (self.pos[0] - target_pos[0]).abs();
        let dz = (self.pos[2] - target_pos[2]).abs();
        let in_y = self.pos[1] >= target_pos[1] - 0.125
            && self.pos[1] <= target_pos[1] + target_height + 0.125;
        if dx <= r && dz <= r && in_y {
            self.alive = false;
            Some(IceBallHit {
                damage: ICE_BALL_BASE_DAMAGE,
                freeze_ticks: Self::HIT_FREEZE_TICKS,
                burst_particles: 8,
            })
        } else {
            None
        }
    }
}

#[derive(Debug, Default)]
pub struct BrittleIceTracker {
    active: HashMap<(i32, i32, i32), (BrittleIceBlock, u32)>,
}

impl BrittleIceTracker {
    pub fn on_entity_step(&mut self, pos: (i32, i32, i32), entity_type_id: &str) -> bool {
        if lookup_entity_type(entity_type_id).is_some_and(|d| d.does_not_break_brittle_ice) {
            return false;
        }
        self.active
            .entry(pos)
            .or_insert((BrittleIceBlock { age: 0, ticks_until_crack: BRITTLE_ICE_TICK_DELAY }, BRITTLE_ICE_TICK_DELAY));
        true
    }

    pub fn tick(&mut self) -> Vec<(i32, i32, i32)> {
        let mut shattered = Vec::new();
        let keys: Vec<(i32, i32, i32)> = self.active.keys().copied().collect();
        for pos in keys {
            if let Some((block, countdown)) = self.active.get_mut(&pos) {
                if *countdown > 1 {
                    *countdown -= 1;
                } else {
                    if block.age >= BRITTLE_ICE_MAX_AGE {
                        shattered.push(pos);
                        self.active.remove(&pos);
                    } else {
                        block.age += 1;
                        *countdown = BRITTLE_ICE_TICK_DELAY;
                    }
                }
            }
        }
        shattered
    }

    pub fn tracked_count(&self) -> usize {
        self.active.len()
    }
}

pub fn cold_sulfur_cube_freeze_disk(center: (i32, i32, i32), radius: f32) -> Vec<(i32, i32, i32)> {
    let r_i = radius.ceil() as i32;
    let r_sq = radius * radius;
    let mut out = Vec::new();
    for dx in -r_i..=r_i {
        for dz in -r_i..=r_i {
            if (dx * dx + dz * dz) as f32 <= r_sq {
                out.push((center.0 + dx, center.1 - 1, center.2 + dz));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ice_ball_projectile_flies_and_hits_player_for_1_3_damage_and_60_freeze_ticks() {
        let mut proj = IceBallProjectile::spawn(EntityId(1), [0.0, 65.0, 0.0], [0.5, 0.05, 0.0]);
        let mut hit = None;
        for _ in 0..10 {
            proj.step();
            if let Some(h) = proj.try_hit_target(EntityId(2), [2.5, 64.0, 0.0], 0.3, 1.8) {
                hit = Some(h);
                break;
            }
        }
        let h = hit.expect("ice_ball should hit player");
        assert!((h.damage - 1.3).abs() < 1e-6);
        assert_eq!(h.freeze_ticks, 60);
        assert!(!proj.alive);
    }

    #[test]
    fn brittle_ice_tracker_ignores_frostbite_and_shatters_after_player_steps() {
        let mut tracker = BrittleIceTracker::default();
        assert!(!tracker.on_entity_step((10, 40, 10), "minecraft:frostbite"));
        assert!(!tracker.on_entity_step((10, 40, 10), "minecraft:stray"));
        assert_eq!(tracker.tracked_count(), 0);

        assert!(tracker.on_entity_step((10, 40, 10), "minecraft:player"));
        let mut shattered = Vec::new();
        for _ in 0..(BRITTLE_ICE_TICK_DELAY * (u32::from(BRITTLE_ICE_MAX_AGE) + 1)) {
            shattered.extend(tracker.tick());
        }
        assert_eq!(shattered, vec![(10, 40, 10)]);
    }

    #[test]
    fn cold_sulfur_cube_disk_covers_radius_3() {
        let disk = cold_sulfur_cube_freeze_disk((0, 64, 0), 3.0);
        assert_eq!(disk.len(), 29);
        assert!(disk.contains(&(0, 63, 0)));
        assert!(disk.contains(&(3, 63, 0)));
        assert!(!disk.contains(&(3, 63, 3)));
    }
}
