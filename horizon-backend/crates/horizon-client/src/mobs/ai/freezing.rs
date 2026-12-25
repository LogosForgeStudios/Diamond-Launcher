//! `LivingEntity.canFreeze`, the powder-snow test behind it, and Minecraft 26.4
//! ("Deep Freeze") `minecraft:freezing` mob effect integration.
use super::{Mob, MobWorld};
use horizon_core::geometry::Vec3;

/// Canonical 26.4 `minecraft:freezing` status effect ID.
pub const FREEZING_EFFECT_ID: &str = "minecraft:freezing";

/// Canonical 26.4 `minecraft:frostbite` mob entity ID.
pub const FROSTBITE_ENTITY_ID: &str = "minecraft:frostbite";

/// Vanilla `Entity.TICKS_REQUIRED_TO_FREEZE` (7 seconds at 20 TPS).
pub const TICKS_REQUIRED_TO_FREEZE: i32 = crate::motion::PlayerMotion::TICKS_REQUIRED_TO_FREEZE;

/// Freeze tick decay per tick when no longer in powder snow or under `minecraft:freezing`.
pub const FREEZE_TICK_DECAY_PER_TICK: i32 = 2;

/// Whether `entity_id` identifies the 26.4 `minecraft:frostbite` mob (bare or namespaced).
#[inline]
pub fn is_frostbite_entity(entity_id: &str) -> bool {
    entity_id == FROSTBITE_ENTITY_ID || entity_id == "frostbite"
}

/// Active amplifier (`>= 0`) of the 26.4 `minecraft:freezing` mob effect on `m`, if present.
///
/// Matches Horizon's effect duration convention (`duration > 0` or `-1` for infinite).
pub fn freezing_effect_amplifier(m: &Mob) -> Option<i32> {
    m.extra
        .effects
        .iter()
        .find(|&&(id, duration, _)| {
            (id == FREEZING_EFFECT_ID || id == "freezing") && (duration > 0 || duration == -1)
        })
        .map(|&(_, _, amp)| amp.max(0))
}

/// Whether `m` currently has an active 26.4 `minecraft:freezing` mob effect.
#[inline]
pub fn has_freezing_effect(m: &Mob) -> bool {
    freezing_effect_amplifier(m).is_some()
}

/// Pure geometric check for whether `m`'s bounding box (shrunk by `1e-5`) touches powder snow.
pub(crate) fn in_powder_snow_block(m: &Mob, w: &MobWorld) -> bool {
    let b = m.bounds().deflate(Vec3::new(1e-5, 1e-5, 1e-5));
    let (min, max) = (b.min_position(), b.max_position());
    for x in min.x.floor() as i32..=max.x.floor() as i32 {
        for y in min.y.floor() as i32..=max.y.floor() as i32 {
            for z in min.z.floor() as i32..=max.z.floor() as i32 {
                if &*w.facts.get(w.world.block(x, y, z)).name == "minecraft:powder_snow" {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether `m` should accumulate freeze ticks this tick: either touching powder snow
/// or afflicted with the 26.4 `minecraft:freezing` mob effect (which accumulates
/// freeze ticks even outside powder snow).
pub(crate) fn in_powder_snow(m: &Mob, w: &MobWorld) -> bool {
    has_freezing_effect(m) || in_powder_snow_block(m, w)
}

/// Whether `m` is inherently immune to freezing by species or entity type tag
/// (including 26.4 `minecraft:frostbite`).
pub(crate) fn is_entity_freeze_immune(m: &Mob, w: &MobWorld) -> bool {
    // Skeleton.canFreeze: a skeleton never freezes, so powder snow builds no
    // frozen ticks on it and deals it no freeze damage. Only `Skeleton`
    // overrides it: the bogged, parched and wither skeleton extend
    // `AbstractSkeleton` and freeze; the stray is immune through the
    // `#freeze_immune_entity_types` tag below.
    if m.species() == super::Species::Skeleton {
        return true;
    }
    // SulfurCube.canFreeze: a cube carrying a block in its body does not freeze
    // either; without one it takes the tags below like any other mob.
    if m.species() == super::Species::SulfurCube && crate::mobs::sulfur_cube::has_body(m) {
        return true;
    }
    // 26.4 Deep Freeze: `minecraft:frostbite` and all undead mobs are immune to freezing.
    if is_frostbite_entity(&m.kind.id) {
        return true;
    }
    if horizon_version::active_protocol_id() >= 778 {
        let bare = m.kind.id.strip_prefix("minecraft:").unwrap_or(&m.kind.id);
        if matches!(
            bare,
            "zombie"
                | "drowned"
                | "husk"
                | "zombie_villager"
                | "zombified_piglin"
                | "skeleton"
                | "stray"
                | "wither_skeleton"
                | "bogged"
                | "parched"
                | "phantom"
                | "wither"
                | "skeleton_horse"
                | "zombie_horse"
                | "zoglin"
        ) {
            return true;
        }
    }
    w.data
        .entity_has("minecraft:freeze_immune_entity_types", &m.kind.id)
}

/// 26.4 Deep Freeze Powder Snow conversion target for `m`:
/// - `minecraft:skeleton` -> `minecraft:stray` (blocked by Leather Armor in 26.4+)
/// - `minecraft:zombie` / `minecraft:husk` -> `minecraft:frostbite` in 26.4+ (blocked by Leather Armor)
pub fn powder_snow_conversion_target(m: &Mob, w: &MobWorld) -> Option<&'static str> {
    if !in_powder_snow_block(m, w) {
        return None;
    }
    let is_26_4 = horizon_version::active_protocol_id() >= 778;
    if is_26_4 && wearing_freeze_immune_armor(m, w) {
        return None;
    }
    let bare = m.kind.id.strip_prefix("minecraft:").unwrap_or(&m.kind.id);
    match bare {
        "skeleton" => Some("minecraft:stray"),
        "zombie" | "husk" if is_26_4 => Some(FROSTBITE_ENTITY_ID),
        _ => None,
    }
}

/// Freeze damage per 40-tick interval: 5.0 for `#minecraft:freeze_hurts_extra_types`
/// (blaze, magma_cube, strider) and 1.0 otherwise.
pub fn freeze_damage_amount(m: &Mob, w: &MobWorld) -> f32 {
    if w.data
        .entity_has("minecraft:freeze_hurts_extra_types", &m.kind.id)
    {
        return 5.0;
    }
    let bare = m.kind.id.strip_prefix("minecraft:").unwrap_or(&m.kind.id);
    if matches!(bare, "blaze" | "magma_cube" | "strider") {
        5.0
    } else {
        1.0
    }
}

/// Whether `m` wears any item in `#minecraft:freeze_immune_wearables`.
pub(crate) fn wearing_freeze_immune_armor(m: &Mob, w: &MobWorld) -> bool {
    let immune = w
        .items
        .and_then(|i| i.item_tags.get("minecraft:freeze_immune_wearables"));
    // A wolf's armor (its body slot) is `#freeze_immune_wearables`.
    [
        &m.extra.body,
        &m.extra.head,
        &m.extra.chest,
        &m.extra.legs,
        &m.extra.feet,
    ]
    .into_iter()
    .flatten()
    .any(|item| immune.is_some_and(|t| t.contains(&**item)))
}

/// `LivingEntity.canFreeze`: not a `#freeze_immune_entity_types` mob (nor 26.4
/// `minecraft:frostbite`), and—when freezing from powder snow rather than the
/// 26.4 `minecraft:freezing` effect—no worn piece in `#freeze_immune_wearables`.
pub(crate) fn can_freeze(m: &Mob, w: &MobWorld) -> bool {
    if is_entity_freeze_immune(m, w) {
        return false;
    }
    // 26.4 Deep Freeze: being on fire or wearing Leather Armor protects from
    // Freezing damage and buildup (without removing the active effect).
    if m.fire_ticks > 0 {
        return false;
    }
    !wearing_freeze_immune_armor(m, w)
}

/// Compute the next `ticks_frozen` value for one game tick under 26.4 freezing rules.
///
/// - Entity-type freeze-immune mobs always stay at `0`.
/// - Active `minecraft:freezing` adds `1 + amplifier` ticks/tick (bypassing leather armor).
/// - Powder snow without freeze-immune wearables adds `1` tick/tick.
/// - Otherwise `ticks_frozen` decays by [`FREEZE_TICK_DECAY_PER_TICK`] (2 ticks/tick).
pub fn next_frozen_ticks(
    current_ticks: i32,
    in_snow_block: bool,
    wearing_immune_armor: bool,
    effect_amplifier: Option<i32>,
    entity_immune: bool,
) -> i32 {
    if entity_immune {
        return 0;
    }
    let mut gain = 0;
    if let Some(amp) = effect_amplifier {
        gain = gain.max(1 + amp.max(0));
    }
    if in_snow_block && !wearing_immune_armor {
        gain = gain.max(1);
    }
    if gain > 0 {
        current_ticks.saturating_add(gain).min(TICKS_REQUIRED_TO_FREEZE)
    } else {
        current_ticks.saturating_sub(FREEZE_TICK_DECAY_PER_TICK).max(0)
    }
}

/// Advance `m.ticks_frozen` by one game tick using full 26.4 `minecraft:freezing`
/// and powder-snow rules, returning the updated `ticks_frozen`.
#[allow(dead_code)]
pub(crate) fn step_freeze_ticks(m: &mut Mob, w: &MobWorld) -> i32 {
    let immune = is_entity_freeze_immune(m, w);
    let in_snow = in_powder_snow_block(m, w);
    let armor = wearing_freeze_immune_armor(m, w);
    let effect_amp = freezing_effect_amplifier(m);
    m.ticks_frozen = next_frozen_ticks(m.ticks_frozen, in_snow, armor, effect_amp, immune);
    m.ticks_frozen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frostbite_entity_id_matching() {
        assert!(is_frostbite_entity("minecraft:frostbite"));
        assert!(is_frostbite_entity("frostbite"));
        assert!(!is_frostbite_entity("minecraft:zombie"));
        assert!(!is_frostbite_entity("minecraft:stray"));
    }

    #[test]
    fn freezing_effect_accumulates_outside_powder_snow_and_respects_immunity() {
        // Normal mob outside powder snow with `minecraft:freezing` (amp 0) gains 1 tick/tick up to 140.
        let mut ticks = 0;
        for _ in 0..TICKS_REQUIRED_TO_FREEZE {
            ticks = next_frozen_ticks(ticks, false, false, Some(0), false);
        }
        assert_eq!(ticks, TICKS_REQUIRED_TO_FREEZE);
        // Capped at TICKS_REQUIRED_TO_FREEZE.
        assert_eq!(
            next_frozen_ticks(ticks, false, false, Some(0), false),
            TICKS_REQUIRED_TO_FREEZE
        );

        // Freeze-immune mob (e.g. `minecraft:frostbite`) stays at 0 even with both snow and effect.
        assert_eq!(next_frozen_ticks(50, true, false, Some(2), true), 0);
    }

    #[test]
    fn freezing_effect_amplifier_scales_gain_and_bypasses_leather_armor() {
        // Leather armor blocks powder snow when no effect is active.
        assert_eq!(next_frozen_ticks(10, true, true, None, false), 8);
        // Active `minecraft:freezing` (amp 1 -> +2 ticks/tick) accumulates even with leather armor.
        assert_eq!(next_frozen_ticks(10, false, true, Some(1), false), 12);
        assert_eq!(next_frozen_ticks(10, true, true, Some(2), false), 13);
    }

    #[test]
    fn freeze_ticks_decay_when_effect_and_snow_clear() {
        assert_eq!(next_frozen_ticks(10, false, false, None, false), 8);
        assert_eq!(next_frozen_ticks(1, false, false, None, false), 0);
        assert_eq!(next_frozen_ticks(0, false, false, None, false), 0);
    }
}
