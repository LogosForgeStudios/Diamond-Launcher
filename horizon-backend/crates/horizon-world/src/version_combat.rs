//! Authentic per-version Minecraft combat, sword blocking, knockback, and
//! movement physics profiles across all 7 supported Java Edition targets
//! (`1.8.9`, `1.12.2`, `1.16.5`, `1.20.1`, `1.21.4`, `26.3`, `26.4`).
//!
//! All helpers in this module are pure and deterministic so world simulation,
//! server-side hit validation, and client prediction can share one source of
//! truth without side effects.

use horizon_version::GameVersion;

/// Critical hit damage multiplier in both legacy (1.8.9) and modern (1.9+) Java Edition.
pub const CRITICAL_HIT_MULTIPLIER: f32 = 1.5;

/// Minimum attack cooldown charge required for a critical hit in 1.9+ combat.
pub const MODERN_CRITICAL_COOLDOWN_THRESHOLD: f32 = 0.9;

/// Unarmed (fist) base attack damage.
pub const UNARMED_BASE_DAMAGE: f32 = 1.0;

/// Per-version combat mechanics profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VersionCombatRules {
    /// Whether the 1.9+ attack recharge meter scales melee damage and gates criticals.
    pub attack_cooldown_enabled: bool,
    /// Whether right-clicking with a sword blocks incoming melee/projectile damage (1.8.9).
    pub sword_blocking_enabled: bool,
    /// Incoming damage multiplier while sword-blocking (`0.5` in 1.8.9, `1.0` in 1.12.2+).
    pub sword_block_damage_multiplier: f32,
    /// Whether full-charge sword swings deal area sweep damage (1.9+).
    pub sweep_attack_enabled: bool,
    /// Whether shields exist and can be raised to block attacks (1.9+).
    pub shields_enabled: bool,
    /// Whether the offhand equipment slot is available (1.9+).
    pub offhand_slot_enabled: bool,
    /// Extra horizontal knockback impulse from sprinting / W-tap sprint-reset hits.
    ///
    /// In 1.8.9, `EntityPlayer.attackTargetEntityWithCurrentItem` adds an unhalved
    /// `0.5` impulse on sprinting hits, making W-tap sprint resets notably stronger
    /// than in 1.9+ where velocity is halved before the extra knockback is applied (`0.25`).
    pub sprint_reset_knockback_bonus: f32,
    /// Whether axes use the 1.9+ high-damage weapon table (e.g. diamond axe = 9 vs 6 in 1.8.9).
    pub axe_bonus_damage_modern: bool,
    /// Whether the Mace smash-attack fall-distance bonus is active (`1.21.4+`).
    pub mace_smash_enabled: bool,
    /// Whether Minecraft 26.4 ("Deep Freeze") Frostbite combat mechanics are active.
    pub deep_freeze_frostbite_enabled: bool,
}

impl VersionCombatRules {
    /// Returns the authentic combat rules profile for the given Minecraft version.
    pub const fn for_version(version: GameVersion) -> Self {
        let is_legacy_1_8 = matches!(version, GameVersion::V1_8_9);
        let mace_smash_enabled = matches!(
            version,
            GameVersion::V1_21_4 | GameVersion::V26_3 | GameVersion::V26_4 | GameVersion::V26_4_1
        );
        let deep_freeze_frostbite_enabled = version.is_26_4_or_newer();

        Self {
            attack_cooldown_enabled: !is_legacy_1_8,
            sword_blocking_enabled: is_legacy_1_8,
            sword_block_damage_multiplier: if is_legacy_1_8 { 0.5 } else { 1.0 },
            sweep_attack_enabled: !is_legacy_1_8,
            shields_enabled: !is_legacy_1_8,
            offhand_slot_enabled: !is_legacy_1_8,
            sprint_reset_knockback_bonus: if is_legacy_1_8 { 0.5 } else { 0.25 },
            axe_bonus_damage_modern: !is_legacy_1_8,
            mace_smash_enabled,
            deep_freeze_frostbite_enabled,
        }
    }

    /// Alias for [`Self::for_version`].
    pub const fn from_version(version: GameVersion) -> Self {
        Self::for_version(version)
    }
}

/// Per-version player movement and pose physics profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VersionMovementRules {
    /// Whether Elytra gliding is available (`false` in 1.8.9, `true` in 1.12.2+).
    pub elytra_enabled: bool,
    /// Whether 1.13+ sprint-swimming prone pose is active (`false` in 1.8.9–1.12.2, `true` in 1.16.5+).
    pub swimming_pose_enabled: bool,
    /// Whether 1.14+ 1-block crawling / forced-prone pose is active (`false` in 1.8.9–1.12.2, `true` in 1.16.5+).
    pub crawling_pose_enabled: bool,
    /// Eye height while sneaking (`1.54` in 1.8.9–1.12.2, `1.27` in 1.16.5+).
    pub crouch_eye_height: f32,
    /// Collision bounding-box height while sneaking (`1.8` in 1.8.9–1.12.2, `1.5` in 1.16.5+).
    pub crouch_hitbox_height: f32,
    /// Whether 1.9+ paddle-driven boat physics are used (`false` in 1.8.9, `true` in 1.12.2+).
    pub boat_physics_modern: bool,
}

impl VersionMovementRules {
    /// Returns the authentic movement physics profile for the given Minecraft version.
    pub const fn for_version(version: GameVersion) -> Self {
        let is_legacy_1_8 = matches!(version, GameVersion::V1_8_9);
        let is_pre_1_14_pose = matches!(version, GameVersion::V1_8_9 | GameVersion::V1_12_2);

        Self {
            elytra_enabled: !is_legacy_1_8,
            swimming_pose_enabled: !is_pre_1_14_pose,
            crawling_pose_enabled: !is_pre_1_14_pose,
            crouch_eye_height: if is_pre_1_14_pose { 1.54 } else { 1.27 },
            crouch_hitbox_height: if is_pre_1_14_pose { 1.8 } else { 1.5 },
            boat_physics_modern: !is_legacy_1_8,
        }
    }

    /// Alias for [`Self::for_version`].
    pub const fn from_version(version: GameVersion) -> Self {
        Self::for_version(version)
    }
}

/// Computes deterministic melee attack damage for a single hit under `rules`.
///
/// - In `1.8.9` (`!rules.attack_cooldown_enabled`):
///   - `cooldown_progress` is ignored (no recharge penalty).
///   - Critical hits always apply the `1.5x` multiplier.
///   - If `target_sword_blocking` is `true` and `rules.sword_blocking_enabled`,
///     final damage is multiplied by `rules.sword_block_damage_multiplier` (`0.5`).
/// - In `1.12.2+` (`rules.attack_cooldown_enabled`):
///   - Damage is scaled by vanilla's recharge curve `0.2 + p * p * 0.8` with `p`
///     clamped to `[0.0, 1.0]`.
///   - Critical hits apply the `1.5x` multiplier only when `p > 0.9`.
///   - Sword blocking is disabled (`sword_block_damage_multiplier == 1.0`).
pub fn compute_attack_damage(
    base_damage: f32,
    cooldown_progress: f32,
    is_critical: bool,
    target_sword_blocking: bool,
    rules: &VersionCombatRules,
) -> f32 {
    if !base_damage.is_finite() || base_damage <= 0.0 {
        return 0.0;
    }

    let progress = if cooldown_progress.is_finite() {
        cooldown_progress.clamp(0.0, 1.0)
    } else {
        0.0
    };

    let mut damage = base_damage;

    if rules.attack_cooldown_enabled {
        let charge_scale = 0.2 + progress * progress * 0.8;
        damage *= charge_scale;
        if is_critical && progress > MODERN_CRITICAL_COOLDOWN_THRESHOLD {
            damage *= CRITICAL_HIT_MULTIPLIER;
        }
    } else if is_critical {
        damage *= CRITICAL_HIT_MULTIPLIER;
    }

    if rules.sword_blocking_enabled && target_sword_blocking {
        let block_mult = if rules.sword_block_damage_multiplier.is_finite() {
            rules.sword_block_damage_multiplier.clamp(0.0, 1.0)
        } else {
            1.0
        };
        damage *= block_mult;
    }

    damage.max(0.0)
}

/// Computes effective horizontal knockback strength incorporating sprinting and
/// W-tap / sprint-reset bonuses for the active combat rules.
pub fn compute_knockback_strength(
    base_knockback: f32,
    is_sprinting: bool,
    rules: &VersionCombatRules,
) -> f32 {
    if !base_knockback.is_finite() || base_knockback < 0.0 {
        return 0.0;
    }
    if is_sprinting {
        base_knockback + rules.sprint_reset_knockback_bonus
    } else {
        base_knockback
    }
}

/// Normalizes a tier or item identifier such as `"diamond"`, `"Diamond"`,
/// `"minecraft:diamond_sword"`, or `"wooden_axe"` into its lowercase material key.
fn normalize_tier(tier: &str) -> &str {
    let trimmed = tier.trim();
    let without_ns = trimmed.strip_prefix("minecraft:").unwrap_or(trimmed);
    let without_suffix = without_ns
        .strip_suffix("_sword")
        .or_else(|| without_ns.strip_suffix("_axe"))
        .unwrap_or(without_ns);
    without_suffix
}

/// Returns the base attack damage for a sword tier in the specified Minecraft version.
///
/// Values match vanilla Java Edition weapon damage:
/// - `wooden` / `wood`: `4.0`
/// - `golden` / `gold`: `4.0`
/// - `stone` / `copper`: `5.0`
/// - `iron`: `6.0`
/// - `diamond`: `7.0`
/// - `netherite`: `8.0`
/// - Unknown tiers fall back to [`UNARMED_BASE_DAMAGE`] (`1.0`).
pub fn sword_damage_for_tier(tier: &str, _version: GameVersion) -> f32 {
    let normalized = normalize_tier(tier);
    if normalized.eq_ignore_ascii_case("wooden") || normalized.eq_ignore_ascii_case("wood") {
        4.0
    } else if normalized.eq_ignore_ascii_case("golden") || normalized.eq_ignore_ascii_case("gold") {
        4.0
    } else if normalized.eq_ignore_ascii_case("stone") || normalized.eq_ignore_ascii_case("copper") {
        5.0
    } else if normalized.eq_ignore_ascii_case("iron") {
        6.0
    } else if normalized.eq_ignore_ascii_case("diamond") {
        7.0
    } else if normalized.eq_ignore_ascii_case("netherite") {
        8.0
    } else {
        UNARMED_BASE_DAMAGE
    }
}

/// Returns the base attack damage for an axe tier in the specified Minecraft version.
///
/// - In `1.8.9` (`!axe_bonus_damage_modern`):
///   `wooden`/`gold` = `3.0`, `stone`/`copper` = `4.0`, `iron` = `5.0`,
///   `diamond` = `6.0`, `netherite` = `7.0`.
/// - In `1.12.2+` (`axe_bonus_damage_modern`):
///   `wooden`/`gold` = `7.0`, `stone`/`copper`/`iron`/`diamond` = `9.0`,
///   `netherite` = `10.0`.
/// - Unknown tiers fall back to [`UNARMED_BASE_DAMAGE`] (`1.0`).
pub fn axe_damage_for_tier(tier: &str, version: GameVersion) -> f32 {
    let rules = VersionCombatRules::for_version(version);
    let normalized = normalize_tier(tier);

    if rules.axe_bonus_damage_modern {
        if normalized.eq_ignore_ascii_case("wooden")
            || normalized.eq_ignore_ascii_case("wood")
            || normalized.eq_ignore_ascii_case("golden")
            || normalized.eq_ignore_ascii_case("gold")
        {
            7.0
        } else if normalized.eq_ignore_ascii_case("stone")
            || normalized.eq_ignore_ascii_case("copper")
            || normalized.eq_ignore_ascii_case("iron")
            || normalized.eq_ignore_ascii_case("diamond")
        {
            9.0
        } else if normalized.eq_ignore_ascii_case("netherite") {
            10.0
        } else {
            UNARMED_BASE_DAMAGE
        }
    } else if normalized.eq_ignore_ascii_case("wooden")
        || normalized.eq_ignore_ascii_case("wood")
        || normalized.eq_ignore_ascii_case("golden")
        || normalized.eq_ignore_ascii_case("gold")
    {
        3.0
    } else if normalized.eq_ignore_ascii_case("stone") || normalized.eq_ignore_ascii_case("copper") {
        4.0
    } else if normalized.eq_ignore_ascii_case("iron") {
        5.0
    } else if normalized.eq_ignore_ascii_case("diamond") {
        6.0
    } else if normalized.eq_ignore_ascii_case("netherite") {
        7.0
    } else {
        UNARMED_BASE_DAMAGE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn combat_profile_1_8_9_classic_pvp() {
        let rules = VersionCombatRules::for_version(GameVersion::V1_8_9);
        assert!(!rules.attack_cooldown_enabled);
        assert!(rules.sword_blocking_enabled);
        assert!(approx_eq(rules.sword_block_damage_multiplier, 0.5));
        assert!(!rules.sweep_attack_enabled);
        assert!(!rules.shields_enabled);
        assert!(!rules.offhand_slot_enabled);
        assert!(approx_eq(rules.sprint_reset_knockback_bonus, 0.5));
        assert!(!rules.axe_bonus_damage_modern);
        assert!(!rules.mace_smash_enabled);
        assert!(!rules.deep_freeze_frostbite_enabled);
    }

    #[test]
    fn combat_profile_1_12_2_cooldown_era() {
        let rules = VersionCombatRules::for_version(GameVersion::V1_12_2);
        assert!(rules.attack_cooldown_enabled);
        assert!(!rules.sword_blocking_enabled);
        assert!(approx_eq(rules.sword_block_damage_multiplier, 1.0));
        assert!(rules.sweep_attack_enabled);
        assert!(rules.shields_enabled);
        assert!(rules.offhand_slot_enabled);
        assert!(approx_eq(rules.sprint_reset_knockback_bonus, 0.25));
        assert!(rules.axe_bonus_damage_modern);
        assert!(!rules.mace_smash_enabled);
        assert!(!rules.deep_freeze_frostbite_enabled);
    }

    #[test]
    fn combat_profile_1_16_5_and_1_20_1() {
        for version in [GameVersion::V1_16_5, GameVersion::V1_20_1] {
            let rules = VersionCombatRules::for_version(version);
            assert!(rules.attack_cooldown_enabled);
            assert!(!rules.sword_blocking_enabled);
            assert!(approx_eq(rules.sword_block_damage_multiplier, 1.0));
            assert!(rules.sweep_attack_enabled);
            assert!(rules.shields_enabled);
            assert!(rules.offhand_slot_enabled);
            assert!(rules.axe_bonus_damage_modern);
            assert!(!rules.mace_smash_enabled);
            assert!(!rules.deep_freeze_frostbite_enabled);
        }
    }

    #[test]
    fn combat_profile_1_21_4_and_26_3_enable_mace_smash() {
        for version in [GameVersion::V1_21_4, GameVersion::V26_3] {
            let rules = VersionCombatRules::for_version(version);
            assert!(rules.attack_cooldown_enabled);
            assert!(!rules.sword_blocking_enabled);
            assert!(rules.mace_smash_enabled);
            assert!(!rules.deep_freeze_frostbite_enabled);
        }
    }

    #[test]
    fn combat_profile_26_4_deep_freeze_exclusive() {
        let rules = VersionCombatRules::for_version(GameVersion::V26_4);
        assert!(rules.attack_cooldown_enabled);
        assert!(!rules.sword_blocking_enabled);
        assert!(approx_eq(rules.sword_block_damage_multiplier, 1.0));
        assert!(rules.sweep_attack_enabled);
        assert!(rules.shields_enabled);
        assert!(rules.offhand_slot_enabled);
        assert!(rules.axe_bonus_damage_modern);
        assert!(rules.mace_smash_enabled);
        assert!(rules.deep_freeze_frostbite_enabled);
    }

    #[test]
    fn movement_profiles_across_all_versions() {
        let m_1_8 = VersionMovementRules::for_version(GameVersion::V1_8_9);
        assert!(!m_1_8.elytra_enabled);
        assert!(!m_1_8.swimming_pose_enabled);
        assert!(!m_1_8.crawling_pose_enabled);
        assert!(approx_eq(m_1_8.crouch_eye_height, 1.54));
        assert!(approx_eq(m_1_8.crouch_hitbox_height, 1.8));
        assert!(!m_1_8.boat_physics_modern);

        let m_1_12 = VersionMovementRules::for_version(GameVersion::V1_12_2);
        assert!(m_1_12.elytra_enabled);
        assert!(!m_1_12.swimming_pose_enabled);
        assert!(!m_1_12.crawling_pose_enabled);
        assert!(approx_eq(m_1_12.crouch_eye_height, 1.54));
        assert!(approx_eq(m_1_12.crouch_hitbox_height, 1.8));
        assert!(m_1_12.boat_physics_modern);

        for version in [
            GameVersion::V1_16_5,
            GameVersion::V1_20_1,
            GameVersion::V1_21_4,
            GameVersion::V26_3,
            GameVersion::V26_4,
        ] {
            let m = VersionMovementRules::for_version(version);
            assert!(m.elytra_enabled, "{version}");
            assert!(m.swimming_pose_enabled, "{version}");
            assert!(m.crawling_pose_enabled, "{version}");
            assert!(approx_eq(m.crouch_eye_height, 1.27), "{version}");
            assert!(approx_eq(m.crouch_hitbox_height, 1.5), "{version}");
            assert!(m.boat_physics_modern, "{version}");
        }
    }

    #[test]
    fn attack_damage_1_8_9_no_cooldown_and_sword_blocking() {
        let rules = VersionCombatRules::for_version(GameVersion::V1_8_9);
        let diamond_sword = sword_damage_for_tier("diamond", GameVersion::V1_8_9);
        assert!(approx_eq(diamond_sword, 7.0));

        // Spam clicking (cooldown_progress = 0.0) deals full 7.0 damage in 1.8.9.
        assert!(approx_eq(
            compute_attack_damage(diamond_sword, 0.0, false, false, &rules),
            7.0
        ));

        // Critical hit applies 1.5x even at 0.0 cooldown progress in 1.8.9.
        assert!(approx_eq(
            compute_attack_damage(diamond_sword, 0.0, true, false, &rules),
            10.5
        ));

        // Sword blocking cuts incoming damage by 50%.
        assert!(approx_eq(
            compute_attack_damage(diamond_sword, 0.25, false, true, &rules),
            3.5
        ));
        assert!(approx_eq(
            compute_attack_damage(diamond_sword, 0.25, true, true, &rules),
            5.25
        ));
    }

    #[test]
    fn attack_damage_modern_cooldown_scaling_and_crit_gate() {
        for version in [
            GameVersion::V1_12_2,
            GameVersion::V1_16_5,
            GameVersion::V26_4,
        ] {
            let rules = VersionCombatRules::for_version(version);
            let diamond_sword = sword_damage_for_tier("diamond", version);

            // 0% cooldown => 20% damage (7.0 * 0.2 = 1.4).
            assert!(approx_eq(
                compute_attack_damage(diamond_sword, 0.0, false, false, &rules),
                1.4
            ));

            // 50% cooldown => 0.2 + 0.25 * 0.8 = 0.4 => 7.0 * 0.4 = 2.8.
            // Critical hit is suppressed because progress <= 0.9.
            assert!(approx_eq(
                compute_attack_damage(diamond_sword, 0.5, true, false, &rules),
                2.8
            ));

            // Exactly 0.9 cooldown does NOT trigger critical hit in vanilla 1.9+.
            let expected_at_0_9 = diamond_sword * (0.2 + 0.9 * 0.9 * 0.8);
            assert!(approx_eq(
                compute_attack_damage(diamond_sword, 0.9, true, false, &rules),
                expected_at_0_9
            ));

            // Full 1.0 cooldown => full damage + 1.5x critical hit.
            assert!(approx_eq(
                compute_attack_damage(diamond_sword, 1.0, true, false, &rules),
                10.5
            ));

            // Sword blocking flag has no effect in 1.12.2+.
            assert!(approx_eq(
                compute_attack_damage(diamond_sword, 1.0, false, true, &rules),
                7.0
            ));
        }
    }

    #[test]
    fn attack_damage_handles_edge_inputs_safely() {
        let rules = VersionCombatRules::for_version(GameVersion::V26_4);
        assert!(approx_eq(
            compute_attack_damage(0.0, 1.0, true, false, &rules),
            0.0
        ));
        assert!(approx_eq(
            compute_attack_damage(-5.0, 1.0, true, false, &rules),
            0.0
        ));
        assert!(approx_eq(
            compute_attack_damage(f32::NAN, 1.0, true, false, &rules),
            0.0
        ));
        // Out-of-range cooldown clamps to [0.0, 1.0].
        assert!(approx_eq(
            compute_attack_damage(10.0, 2.5, false, false, &rules),
            10.0
        ));
        assert!(approx_eq(
            compute_attack_damage(10.0, -1.0, false, false, &rules),
            2.0
        ));
    }

    #[test]
    fn sword_damage_tiers_classic_and_modern() {
        assert!(approx_eq(sword_damage_for_tier("wooden", GameVersion::V1_8_9), 4.0));
        assert!(approx_eq(sword_damage_for_tier("wood", GameVersion::V1_8_9), 4.0));
        assert!(approx_eq(sword_damage_for_tier("stone", GameVersion::V1_8_9), 5.0));
        assert!(approx_eq(sword_damage_for_tier("iron", GameVersion::V1_8_9), 6.0));
        assert!(approx_eq(sword_damage_for_tier("diamond", GameVersion::V1_8_9), 7.0));
        assert!(approx_eq(sword_damage_for_tier("gold", GameVersion::V1_8_9), 4.0));
        assert!(approx_eq(sword_damage_for_tier("golden", GameVersion::V1_8_9), 4.0));

        assert!(approx_eq(sword_damage_for_tier("diamond", GameVersion::V1_16_5), 7.0));
        assert!(approx_eq(sword_damage_for_tier("netherite", GameVersion::V1_16_5), 8.0));
        assert!(approx_eq(sword_damage_for_tier("minecraft:netherite_sword", GameVersion::V26_4), 8.0));
        assert!(approx_eq(sword_damage_for_tier("unknown", GameVersion::V26_4), 1.0));
    }

    #[test]
    fn axe_damage_tiers_classic_vs_modern() {
        // 1.8.9 classic axe values
        assert!(approx_eq(axe_damage_for_tier("wooden", GameVersion::V1_8_9), 3.0));
        assert!(approx_eq(axe_damage_for_tier("gold", GameVersion::V1_8_9), 3.0));
        assert!(approx_eq(axe_damage_for_tier("stone", GameVersion::V1_8_9), 4.0));
        assert!(approx_eq(axe_damage_for_tier("iron", GameVersion::V1_8_9), 5.0));
        assert!(approx_eq(axe_damage_for_tier("diamond", GameVersion::V1_8_9), 6.0));

        // 1.12.2+ modern axe bonus damage
        for version in [
            GameVersion::V1_12_2,
            GameVersion::V1_16_5,
            GameVersion::V1_20_1,
            GameVersion::V1_21_4,
            GameVersion::V26_3,
            GameVersion::V26_4,
        ] {
            assert!(approx_eq(axe_damage_for_tier("wooden", version), 7.0), "{version}");
            assert!(approx_eq(axe_damage_for_tier("gold", version), 7.0), "{version}");
            assert!(approx_eq(axe_damage_for_tier("stone", version), 9.0), "{version}");
            assert!(approx_eq(axe_damage_for_tier("iron", version), 9.0), "{version}");
            assert!(approx_eq(axe_damage_for_tier("diamond", version), 9.0), "{version}");
            assert!(approx_eq(axe_damage_for_tier("netherite", version), 10.0), "{version}");
        }
    }

    #[test]
    fn sprint_reset_knockback_bonus_stronger_in_1_8_9() {
        let r_1_8 = VersionCombatRules::for_version(GameVersion::V1_8_9);
        let r_26_4 = VersionCombatRules::for_version(GameVersion::V26_4);

        assert!(r_1_8.sprint_reset_knockback_bonus > r_26_4.sprint_reset_knockback_bonus);
        assert!(approx_eq(compute_knockback_strength(0.4, false, &r_1_8), 0.4));
        assert!(approx_eq(compute_knockback_strength(0.4, true, &r_1_8), 0.9));
        assert!(approx_eq(compute_knockback_strength(0.4, true, &r_26_4), 0.65));
    }
}
