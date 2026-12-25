use crate::ecs::Entity;
use mc264_core::{BlockPos, Identifier};
use mc264_registry::{DimensionTypeDef, TagRegistry};

pub const ICE_BALL_BASE_DAMAGE: f32 = 1.3;
pub const FROSTBITE_MELEE_RANGE: f64 = 3.0;
pub const FROSTBITE_RANGED_MIN: f64 = 5.0;
pub const FROSTBITE_RANGED_MAX: f64 = 16.0;
pub const FROSTBITE_MELEE_FREEZE_TICKS: u32 = 60;
pub const ZOMBIE_FREEZE_CONVERT_TICKS: u32 = 300;
pub const BRITTLE_ICE_MAX_AGE: u8 = 3;
pub const BRITTLE_ICE_TICK_DELAY: u32 = 24;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FrostbiteAction {
    MeleeStrike { freeze_ticks: u32 },
    ThrowIceBall { base_damage: f32 },
    ApproachTarget,
    Idle,
}

pub struct FrostbiteAi;

impl FrostbiteAi {
    pub fn decide_action(distance_to_target: f64) -> FrostbiteAction {
        if distance_to_target <= FROSTBITE_MELEE_RANGE {
            FrostbiteAction::MeleeStrike {
                freeze_ticks: FROSTBITE_MELEE_FREEZE_TICKS,
            }
        } else if (FROSTBITE_RANGED_MIN..=FROSTBITE_RANGED_MAX).contains(&distance_to_target) {
            FrostbiteAction::ThrowIceBall {
                base_damage: ICE_BALL_BASE_DAMAGE,
            }
        } else if distance_to_target <= 32.0 {
            FrostbiteAction::ApproachTarget
        } else {
            FrostbiteAction::Idle
        }
    }
}

pub fn tick_zombie_freeze_conversion(entity: &mut Entity, in_freezing_source: bool) -> bool {
    if entity.kind.path() != "zombie" {
        return false;
    }
    if in_freezing_source {
        entity.freeze_ticks = entity.freeze_ticks.saturating_add(1);
        if entity.freeze_ticks >= ZOMBIE_FREEZE_CONVERT_TICKS {
            entity.kind = Identifier::vanilla("frostbite").unwrap();
            entity.freeze_ticks = 0;
            return true;
        }
    } else {
        entity.freeze_ticks = entity.freeze_ticks.saturating_sub(2);
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrittleIceBlock {
    pub age: u8,
    pub ticks_until_crack: u32,
}

impl Default for BrittleIceBlock {
    fn default() -> Self {
        Self {
            age: 0,
            ticks_until_crack: 0,
        }
    }
}

impl BrittleIceBlock {
    pub fn step_on(&mut self, entity_kind: &Identifier, entity_tags: &TagRegistry) -> bool {
        let exempt_tag = Identifier::vanilla("does_not_break_brittle_ice").unwrap();
        if entity_tags.contains(&exempt_tag, entity_kind) {
            return false;
        }
        if self.ticks_until_crack == 0 {
            self.ticks_until_crack = BRITTLE_ICE_TICK_DELAY;
        }
        true
    }

    pub fn tick(&mut self) -> bool {
        if self.ticks_until_crack == 0 {
            return false;
        }
        self.ticks_until_crack -= 1;
        if self.ticks_until_crack == 0 {
            if self.age >= BRITTLE_ICE_MAX_AGE {
                return true;
            }
            self.age += 1;
            self.ticks_until_crack = BRITTLE_ICE_TICK_DELAY;
        }
        false
    }

    pub fn drops_self(has_silk_touch: bool) -> bool {
        has_silk_touch
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IcicleBlock {
    pub light_level: u8,
}

impl IcicleBlock {
    pub fn should_melt(&self, block_below: &Identifier, block_tags: &TagRegistry) -> bool {
        let melt_tag = Identifier::vanilla("melts_icicle_above").unwrap();
        block_tags.contains(&melt_tag, block_below) || self.light_level >= 12
    }

    pub fn falling_damage(fall_distance: f32) -> f32 {
        (fall_distance * 2.0).clamp(0.0, 40.0)
    }
}

pub struct ColdSulfurCube;

impl ColdSulfurCube {
    pub fn frosted_ice_disk_positions(center: BlockPos, radius: i32) -> Vec<BlockPos> {
        let mut out = Vec::new();
        let r_sq = radius * radius;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dz * dz <= r_sq {
                    out.push(BlockPos::new(center.x + dx, center.y - 1, center.z + dz));
                }
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrawBedOutcome {
    SleepWithoutSpawnThenDestroyOnLeave,
    ExplodeOrDestroyOnUse,
    Unsupported,
}

pub fn evaluate_straw_bed(dimension: &DimensionTypeDef) -> StrawBedOutcome {
    let Some(rule) = dimension.straw_bed_rule() else {
        return StrawBedOutcome::Unsupported;
    };
    if rule.get("destroy_on_use").and_then(|v| v.as_bool()) == Some(true) {
        return StrawBedOutcome::ExplodeOrDestroyOnUse;
    }
    if rule.get("destroy_on_leave").and_then(|v| v.as_bool()) == Some(true) {
        return StrawBedOutcome::SleepWithoutSpawnThenDestroyOnLeave;
    }
    StrawBedOutcome::Unsupported
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::EntityId;
    use mc264_core::Vec3;
    use mc264_registry::TagFile;

    #[test]
    fn frostbite_ai_and_zombie_conversion_match_26_4() {
        assert_eq!(
            FrostbiteAi::decide_action(2.5),
            FrostbiteAction::MeleeStrike { freeze_ticks: 60 }
        );
        assert_eq!(
            FrostbiteAi::decide_action(10.0),
            FrostbiteAction::ThrowIceBall { base_damage: 1.3 }
        );

        let mut zombie = Entity::new(
            EntityId(1),
            Identifier::vanilla("zombie").unwrap(),
            Vec3::ZERO,
            20.0,
        );
        for _ in 0..299 {
            assert!(!tick_zombie_freeze_conversion(&mut zombie, true));
        }
        assert!(tick_zombie_freeze_conversion(&mut zombie, true));
        assert_eq!(zombie.kind.to_string(), "minecraft:frostbite");
    }

    #[test]
    fn brittle_ice_respects_exempt_tag_and_silk_touch() {
        let mut tags = TagRegistry::default();
        let tag_file: TagFile = serde_json::from_str(
            r#"{"replace": false, "values": ["minecraft:frostbite", "minecraft:stray"]}"#,
        )
        .unwrap();
        tags.insert_tag_file(Identifier::vanilla("does_not_break_brittle_ice").unwrap(), tag_file);
        tags.resolve_all();

        let mut ice = BrittleIceBlock::default();
        assert!(!ice.step_on(&Identifier::vanilla("frostbite").unwrap(), &tags));
        assert!(ice.step_on(&Identifier::vanilla("player").unwrap(), &tags));
        assert!(!BrittleIceBlock::drops_self(false));
        assert!(BrittleIceBlock::drops_self(true));

        let disk = ColdSulfurCube::frosted_ice_disk_positions(BlockPos::new(0, 64, 0), 3);
        assert_eq!(disk.len(), 29);
    }
}
