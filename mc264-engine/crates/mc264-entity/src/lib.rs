pub mod ai_pathfinding;
pub mod combat;
pub mod deep_freeze;
pub mod ecs;
pub mod effects;
pub mod entities_26_4;

pub use ai_pathfinding::{
    GOAL_FLAG_JUMP, GOAL_FLAG_LOOK, GOAL_FLAG_MOVE, GOAL_FLAG_TARGET, GoalSelector, GoalSlot,
    PathType, find_path_astar,
};
pub use combat::{
    BASE_TICKS_REQUIRED_TO_FREEZE, CombatState, DamageKind, FREEZE_HURT_FREQUENCY,
    FREEZING_EFFECT_DAMAGE, INVULNERABLE_TICKS, is_entity_immune_to_effect,
};
pub use deep_freeze::{
    BRITTLE_ICE_MAX_AGE, BRITTLE_ICE_TICK_DELAY, BrittleIceBlock, ColdSulfurCube, FrostbiteAction,
    FrostbiteAi, ICE_BALL_BASE_DAMAGE, IcicleBlock, StrawBedOutcome, ZOMBIE_FREEZE_CONVERT_TICKS,
    evaluate_straw_bed, tick_zombie_freeze_conversion,
};
pub use ecs::{Entity, EntityId, EntityStore, VillagerBrain};
pub use effects::{MobEffectId, MobEffectInstance, apply_armor_reduction};
pub use entities_26_4::{BrittleIceTracker, CORE_ENTITIES_26_4, EntityTypeDef, IceBallHit, IceBallProjectile, cold_sulfur_cube_freeze_disk, lookup_entity_type};
