//! PURPOSE: `Entity`'s gravity and fluid-push rules, decided once for every kind,
//! plus Minecraft 26.4 ("Deep Freeze") entity rule registrations (`minecraft:frostbite`,
//! `minecraft:ice_ball`).
//! WHY: each kind used to check its own `NoGravity` flag and pick its own
//! number, so a kind that forgot the check ignored the flag (#6481).
//! REFS: vanilla `Entity.isNoGravity`, `getDefaultGravity`, `getGravity`,
//! `applyGravity`, `isPushedByFluid`, `getAirDrag`; issue #6509, slice #6544.
//! LOGS: none. READS-BY: the kinds' ticks in this crate and in `game/`.
//! ENDS-WHEN: kinds share one stored `Entity` state and this folds into it.
use horizon_core::geometry::{Aabb, Vec3};

/// Canonical 26.4 entity ID for the Frostbite hostile icy mob.
pub const FROSTBITE_ENTITY: &str = "minecraft:frostbite";

/// Canonical 26.4 entity ID for the thrown Ice Ball projectile.
pub const ICE_BALL_ENTITY: &str = "minecraft:ice_ball";

/// High-level entity classification for registered 26.4 entity rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityCategory {
    HostileMob,
    Projectile,
}

/// Static entity rules (category, immunity, hitbox dimensions, gravity, drag)
/// registered for 26.4 Deep Freeze entities.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegisteredEntityRules {
    pub id: &'static str,
    pub category: EntityCategory,
    pub hostile: bool,
    pub freeze_immune: bool,
    pub safe_brittle_ice_walker: bool,
    pub width: f32,
    pub height: f32,
    pub eye_height: f32,
    pub default_gravity: f64,
    pub air_drag: f32,
    pub pushed_by_fluid: bool,
    pub max_health: f32,
}

impl RegisteredEntityRules {
    /// Compute the entity's axis-aligned bounding box centered horizontally at `position`
    /// with its base at `position.y`.
    pub fn bounds_at(&self, position: Vec3) -> Aabb {
        let half_w = f64::from(self.width) * 0.5;
        let height = f64::from(self.height);
        Aabb::new(
            Vec3::new(position.x - half_w, position.y, position.z - half_w),
            Vec3::new(
                position.x + half_w,
                position.y + height,
                position.z + half_w,
            ),
        )
    }
}

/// Registered rules for `minecraft:frostbite`: hostile icy humanoid mob (zombie-sized
/// hitbox `0.6 x 1.95`), immune to freezing, safe walker on `minecraft:brittle_ice`,
/// and standard `LivingEntity` gravity (`0.08`).
pub const FROSTBITE_RULES: RegisteredEntityRules = RegisteredEntityRules {
    id: FROSTBITE_ENTITY,
    category: EntityCategory::HostileMob,
    hostile: true,
    freeze_immune: true,
    safe_brittle_ice_walker: true,
    width: 0.6,
    height: 1.95,
    eye_height: 1.74,
    default_gravity: 0.08,
    air_drag: 0.98,
    pushed_by_fluid: true,
    max_health: 20.0,
};

/// Registered rules for `minecraft:ice_ball`: throwable icy projectile (`0.25 x 0.25`
/// hitbox, `ThrowableProjectile` gravity `0.03`, `0.99` flight drag).
pub const ICE_BALL_RULES: RegisteredEntityRules = RegisteredEntityRules {
    id: ICE_BALL_ENTITY,
    category: EntityCategory::Projectile,
    hostile: false,
    freeze_immune: true,
    safe_brittle_ice_walker: false,
    width: 0.25,
    height: 0.25,
    eye_height: 0.125,
    default_gravity: 0.03,
    air_drag: 0.99,
    pushed_by_fluid: true,
    max_health: 0.0,
};

/// Look up registered 26.4 entity rules by bare or namespaced entity ID.
pub fn registered_entity_rules(entity_id: &str) -> Option<&'static RegisteredEntityRules> {
    match entity_id.strip_prefix("minecraft:").unwrap_or(entity_id) {
        "frostbite" => Some(&FROSTBITE_RULES),
        "ice_ball" => Some(&ICE_BALL_RULES),
        _ => None,
    }
}

/// Whether `entity_id` is registered here as freeze-immune (e.g. `minecraft:frostbite`).
pub fn is_registered_freeze_immune(entity_id: &str) -> bool {
    registered_entity_rules(entity_id).is_some_and(|r| r.freeze_immune)
}

/// `Entity.scale(getAirDrag())`: 0.98F, widened before it scales double motion.
pub fn scale_air_drag(velocity: Vec3) -> Vec3 {
    let drag = f64::from(0.98_f32);
    Vec3::new(velocity.x * drag, velocity.y * drag, velocity.z * drag)
}

/// The rules vanilla's `Entity` answers for every kind. A kind overrides one
/// only where its vanilla class does; the defaults are `Entity`'s.
pub trait EntityRules {
    /// `Entity.isNoGravity` (`NoGravity` in the save).
    fn is_no_gravity(&self) -> bool {
        false
    }
    /// `Entity.getDefaultGravity`.
    fn get_default_gravity(&self) -> f64 {
        0.0
    }
    /// `Entity.getGravity`: none with `NoGravity`, else the kind's default.
    /// `applyGravity` subtracts this from the vertical velocity.
    fn get_gravity(&self) -> f64 {
        if self.is_no_gravity() {
            0.0
        } else {
            self.get_default_gravity()
        }
    }
    /// `Entity.isPushedByFluid`.
    fn is_pushed_by_fluid(&self) -> bool {
        true
    }
}

/// Concrete `EntityRules` adapter for `minecraft:frostbite`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrostbiteRules {
    pub no_gravity: bool,
}

impl EntityRules for FrostbiteRules {
    fn is_no_gravity(&self) -> bool {
        self.no_gravity
    }
    fn get_default_gravity(&self) -> f64 {
        FROSTBITE_RULES.default_gravity
    }
    fn is_pushed_by_fluid(&self) -> bool {
        FROSTBITE_RULES.pushed_by_fluid
    }
}

/// Concrete `EntityRules` adapter for `minecraft:ice_ball`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IceBallRules {
    pub no_gravity: bool,
}

impl EntityRules for IceBallRules {
    fn is_no_gravity(&self) -> bool {
        self.no_gravity
    }
    fn get_default_gravity(&self) -> f64 {
        ICE_BALL_RULES.default_gravity
    }
    fn is_pushed_by_fluid(&self) -> bool {
        ICE_BALL_RULES.pushed_by_fluid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_ticks_of_air_drag_match_vanilla_0_98f() {
        // Issue #6814: 0.1 × 0.98F⁴ is 0.09223682318…, not 0.1 × 0.98⁴ as f64.
        let mut v = Vec3::new(0.1, 0.0, 0.0);
        for _ in 0..4 {
            v = scale_air_drag(v);
        }
        assert_eq!(v.x.to_bits(), 0x3fb7_9cd5_1b0c_538e);
        assert_eq!(v.y.to_bits(), 0);
        assert_eq!(v.z.to_bits(), 0);
    }

    #[test]
    fn frostbite_and_ice_ball_entity_rules_are_registered() {
        let frostbite = registered_entity_rules(FROSTBITE_ENTITY).unwrap();
        assert_eq!(registered_entity_rules("frostbite"), Some(frostbite));
        assert_eq!(frostbite.category, EntityCategory::HostileMob);
        assert!(frostbite.hostile);
        assert!(frostbite.freeze_immune);
        assert!(frostbite.safe_brittle_ice_walker);
        assert!(is_registered_freeze_immune("minecraft:frostbite"));
        assert!(!is_registered_freeze_immune("minecraft:zombie"));

        let fb_box = frostbite.bounds_at(Vec3::new(1.0, 64.0, 2.0));
        assert!((fb_box.min_position().x - 0.7).abs() < 1e-6);
        assert!((fb_box.max_position().x - 1.3).abs() < 1e-6);
        assert!((fb_box.min_position().y - 64.0).abs() < 1e-6);
        assert!((fb_box.max_position().y - 65.95).abs() < 1e-5);

        let fb_rules = FrostbiteRules { no_gravity: false };
        assert_eq!(fb_rules.get_gravity(), 0.08);
        assert_eq!(FrostbiteRules { no_gravity: true }.get_gravity(), 0.0);

        let ice_ball = registered_entity_rules(ICE_BALL_ENTITY).unwrap();
        assert_eq!(registered_entity_rules("ice_ball"), Some(ice_ball));
        assert_eq!(ice_ball.category, EntityCategory::Projectile);
        assert!(!ice_ball.hostile);
        assert_eq!(ice_ball.width, 0.25);
        assert_eq!(ice_ball.height, 0.25);

        let ib_box = ice_ball.bounds_at(Vec3::new(0.0, 10.0, 0.0));
        assert!((ib_box.min_position().x - (-0.125)).abs() < 1e-6);
        assert!((ib_box.max_position().x - 0.125).abs() < 1e-6);
        assert!((ib_box.max_position().y - 10.25).abs() < 1e-6);

        let ib_rules = IceBallRules { no_gravity: false };
        assert_eq!(ib_rules.get_gravity(), 0.03);
        assert_eq!(IceBallRules { no_gravity: true }.get_gravity(), 0.0);
        assert!(registered_entity_rules("minecraft:zombie").is_none());
    }
}
