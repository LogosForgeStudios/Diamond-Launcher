//! Legacy combat and multi-version rules on the worlds this game serves
//! (`horizon_client::legacy_combat` and `horizon_version::GameVersion`): the
//! server side of `Player.attack` with 1.8.9's damage, critical hits, no attack
//! cooldown and no sweep, plus version-profile rule resolution across all 7
//! supported Minecraft Java versions (`26.4`, `26.3`, `1.21.4`, `1.20.1`,
//! `1.16.5`, `1.12.2`, `1.8.9`).
use super::Game;
use horizon_client::legacy_combat;
use horizon_version::{CombatModel, GameVersion, MovementModel};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegacyRules {
    pub version: GameVersion,
    pub protocol_id: i32,
    pub version_name: &'static str,
    pub classic_pvp: bool,
    pub sword_blocking: bool,
    pub no_attack_cooldown: bool,
    pub no_sweep_attack: bool,
    pub legacy_physics: bool,
    pub pre_flattening_pack_remapper: bool,
    pub virtual_configuration_bridge: bool,
    pub data_components: bool,
    pub offhand_enabled: bool,
    pub swing_before_attack: bool,
    pub crouch_height: f32,
    pub crouch_eye_height: f32,
    pub velocity_epsilon: f64,
    pub overworld_min_y: i32,
    pub overworld_height: i32,
}

impl LegacyRules {
    pub const fn from_version(version: GameVersion) -> Self {
        let profile = version.profile();
        let classic_pvp = matches!(profile.combat_model, CombatModel::Legacy1_8);
        let legacy_physics = matches!(
            profile.movement_model,
            MovementModel::Legacy1_8 | MovementModel::Legacy1_12
        );
        Self {
            version,
            protocol_id: profile.protocol_id,
            version_name: profile.version_name,
            classic_pvp,
            sword_blocking: profile.has_sword_blocking,
            no_attack_cooldown: classic_pvp,
            no_sweep_attack: classic_pvp,
            legacy_physics,
            pre_flattening_pack_remapper: !profile.has_flattening,
            virtual_configuration_bridge: profile.requires_virtual_configuration(),
            data_components: profile.has_data_components,
            offhand_enabled: profile.has_offhand,
            swing_before_attack: profile.swing_before_attack,
            crouch_height: profile.crouch_height,
            crouch_eye_height: profile.crouch_eye_height,
            velocity_epsilon: profile.velocity_epsilon,
            overworld_min_y: profile.overworld_min_y,
            overworld_height: profile.overworld_height,
        }
    }

    pub const fn from_protocol_id(protocol_id: i32) -> Self {
        match GameVersion::from_protocol_id(protocol_id) {
            Some(version) => Self::from_version(version),
            None => Self::from_version(GameVersion::V26_3),
        }
    }

    pub fn from_version_id(version_id: &str) -> Option<Self> {
        crate::entry::parse_game_version_id(version_id).map(Self::from_version)
    }

    pub fn active() -> Self {
        Self::from_version(crate::entry::active_game_version())
    }

    #[allow(dead_code)]
    pub const fn is_native_horizon(self) -> bool {
        matches!(self.version, GameVersion::V26_3 | GameVersion::V26_4 | GameVersion::V26_4_1)
    }

    #[allow(dead_code)]
    pub const fn supports_swimming(self) -> bool {
        self.version.profile().movement_model.supports_swimming()
    }

    #[allow(dead_code)]
    pub const fn supports_crawling(self) -> bool {
        self.version.profile().movement_model.supports_crawling()
    }

    /// Whether this version includes Minecraft 26.4 ("Deep Freeze") gameplay
    /// content (Ice Caves, Frostbite, Freezing effect, brittle ice, icicles,
    /// and Deep Freeze block families).
    #[allow(dead_code)]
    pub const fn supports_deep_freeze(self) -> bool {
        self.version.is_26_4_or_newer()
    }

    /// Whether this version supports 26.4 jukebox playlists.
    #[allow(dead_code)]
    pub const fn supports_jukebox_playlists(self) -> bool {
        self.version.is_26_4_or_newer()
    }

    /// Whether this version supports 26.4 sky occluder rendering/mechanics.
    #[allow(dead_code)]
    pub const fn supports_sky_occluder(self) -> bool {
        self.version.is_26_4_or_newer()
    }

    /// Whether this version uses 26.4's deferred/explicit login options handshake.
    #[allow(dead_code)]
    pub const fn supports_deferred_login_options(self) -> bool {
        self.version.uses_explicit_login_options()
    }
}

impl Game<'_> {
    /// Active multi-version rule profile resolved from the selected protocol ID.
    #[allow(dead_code)]
    pub(super) fn active_legacy_rules(&self) -> LegacyRules {
        LegacyRules::active()
    }

    /// Whether the hits this game resolves follow 1.8.9: legacy rules are on (either via
    /// the PvP toggle or the active 1.8.9 protocol profile) and this game is the server
    /// (its own server thread, a LAN host, a dedicated server).
    pub(super) fn legacy_rules(&self) -> bool {
        self.remote.is_none() && (self.pvp_legacy_rules() || LegacyRules::active().classic_pvp)
    }

    /// `melee_damage` under legacy rules: (damage, attack strength, critical, enchanted).
    /// The strength is always full: 1.8.9 had no cooldown.
    pub(super) fn legacy_melee_damage(
        &mut self,
        target_kind: &str,
        living: bool,
    ) -> (f32, f32, bool, bool) {
        let strict_189 = self.active_legacy_rules().version == GameVersion::V1_8_9;
        let held = self.held().cloned();
        let weapon = held
            .as_ref()
            .and_then(|s| legacy_combat::weapon_damage(&s.item))
            .unwrap_or_else(|| {
                if strict_189 {
                    0.0
                } else {
                    self.modern_weapon_damage()
                }
            });
        let amplifier = |id| self.potions.effects.get(id).map(|e| e.amplifier);
        let attribute =
            legacy_combat::attack_damage(weapon, amplifier("strength"), amplifier("weakness"));
        let spin = if strict_189 {
            0.0
        } else {
            self.player.as_ref().map_or(0.0, |p| p.auto_spin_attack_dmg)
        };
        let mut base = if spin > 0.0 { spin } else { attribute };
        if !strict_189 {
            base += self.smash_damage_bonus(target_kind);
        }
        let enchant = match (&held, living) {
            (Some(s), true) => legacy_combat::enchant_bonus(s.enchantments(), target_kind),
            _ => 0.0,
        };
        let vanilla_crit = living && legacy_combat::critical(self.legacy_attacker());
        let (mut crit, mut multiplier) = (vanilla_crit, legacy_combat::CRIT);
        if living && (base > 0.0 || enchant > 0.0) {
            self.native_critical_hit(target_kind, vanilla_crit, &mut crit, &mut multiplier);
        }
        let amount = legacy_combat::damage(base, crit.then_some(multiplier), enchant);
        (amount, 1.0, crit, enchant > 0.0)
    }

    /// What the held item adds to the attack damage in 26.3, for weapons 1.8.9 didn't have.
    fn modern_weapon_damage(&self) -> f64 {
        use horizon_client::mobs::equip::{Slot, attribute_with};
        self.attack_item_info().map_or(0.0, |info| {
            attribute_with(
                &info.modifiers,
                "minecraft:attack_damage",
                1.0,
                Slot::MainHand,
            ) - 1.0
        })
    }

    /// The sprint and Knockback push on this game's player (a guest swapped in), added as 1.8.9 did.
    pub(super) fn legacy_extra_knockback(&mut self, strength: f64, dir: (f64, f64)) {
        if let Some(p) = self.player.as_mut() {
            let v = p.velocity;
            let [x, y, z] = legacy_combat::extra_knockback([v.x, v.y, v.z], strength, dir);
            p.velocity.x = x;
            p.velocity.y = y;
            p.velocity.z = z;
        }
    }

    fn legacy_attacker(&self) -> legacy_combat::Attacker {
        let p = self.player.as_ref();
        legacy_combat::Attacker {
            fall_distance: p.map_or(0.0, |p| p.fall_distance),
            on_ground: p.is_none_or(|p| p.ground.on_ground),
            in_water: p.is_some_and(|p| p.fluids.was_touching_water),
            blind: self.potions.effects.get("blindness").is_some(),
            riding: self.riding.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_26_4_deep_freeze_capabilities() {
        let rules = LegacyRules::from_protocol_id(778);
        assert_eq!(rules.version, GameVersion::V26_4);
        assert_eq!(rules.protocol_id, 778);
        assert_eq!(rules.version_name, "26.4");
        assert!(rules.is_native_horizon());
        assert!(rules.supports_deep_freeze());
        assert!(rules.supports_jukebox_playlists());
        assert!(rules.supports_sky_occluder());
        assert!(rules.supports_deferred_login_options());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(!rules.no_sweep_attack);
        assert!(!rules.legacy_physics);
        assert!(!rules.pre_flattening_pack_remapper);
        assert!(!rules.virtual_configuration_bridge);
        assert!(rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(!rules.swing_before_attack);
        assert!(rules.supports_swimming());
        assert!(rules.supports_crawling());
        assert_eq!(rules.overworld_min_y, -64);
        assert_eq!(rules.overworld_height, 384);
    }

    #[test]
    fn profile_26_3_native_horizon() {
        let rules = LegacyRules::from_protocol_id(777);
        assert_eq!(rules.version, GameVersion::V26_3);
        assert_eq!(rules.protocol_id, 777);
        assert_eq!(rules.version_name, "26.3");
        assert!(rules.is_native_horizon());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(!rules.no_sweep_attack);
        assert!(!rules.legacy_physics);
        assert!(!rules.pre_flattening_pack_remapper);
        assert!(!rules.virtual_configuration_bridge);
        assert!(rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(!rules.swing_before_attack);
        assert!(rules.supports_swimming());
        assert!(rules.supports_crawling());
        assert!(!rules.supports_deep_freeze());
        assert!(!rules.supports_jukebox_playlists());
        assert!(!rules.supports_sky_occluder());
        assert!(!rules.supports_deferred_login_options());
        assert_eq!(rules.overworld_min_y, -64);
        assert_eq!(rules.overworld_height, 384);
    }

    #[test]
    fn profile_1_21_4_data_components() {
        let rules = LegacyRules::from_protocol_id(769);
        assert_eq!(rules.version, GameVersion::V1_21_4);
        assert_eq!(rules.protocol_id, 769);
        assert_eq!(rules.version_name, "1.21.4");
        assert!(!rules.is_native_horizon());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(!rules.legacy_physics);
        assert!(!rules.pre_flattening_pack_remapper);
        assert!(!rules.virtual_configuration_bridge);
        assert!(rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(rules.supports_swimming());
        assert!(rules.supports_crawling());
        assert_eq!(rules.overworld_min_y, -64);
        assert_eq!(rules.overworld_height, 384);
    }

    #[test]
    fn profile_1_20_1_virtual_config_deep_overworld() {
        let rules = LegacyRules::from_protocol_id(763);
        assert_eq!(rules.version, GameVersion::V1_20_1);
        assert_eq!(rules.protocol_id, 763);
        assert_eq!(rules.version_name, "1.20.1");
        assert!(!rules.is_native_horizon());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(!rules.legacy_physics);
        assert!(!rules.pre_flattening_pack_remapper);
        assert!(rules.virtual_configuration_bridge);
        assert!(!rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(rules.supports_swimming());
        assert!(rules.supports_crawling());
        assert_eq!(rules.overworld_min_y, -64);
        assert_eq!(rules.overworld_height, 384);
    }

    #[test]
    fn profile_1_16_5_nether_update() {
        let rules = LegacyRules::from_protocol_id(754);
        assert_eq!(rules.version, GameVersion::V1_16_5);
        assert_eq!(rules.protocol_id, 754);
        assert_eq!(rules.version_name, "1.16.5");
        assert!(!rules.is_native_horizon());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(!rules.legacy_physics);
        assert!(!rules.pre_flattening_pack_remapper);
        assert!(rules.virtual_configuration_bridge);
        assert!(!rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(rules.supports_swimming());
        assert!(rules.supports_crawling());
        assert_eq!(rules.overworld_min_y, 0);
        assert_eq!(rules.overworld_height, 256);
    }

    #[test]
    fn profile_1_12_2_pre_flattening_pack_remapper() {
        let rules = LegacyRules::from_protocol_id(340);
        assert_eq!(rules.version, GameVersion::V1_12_2);
        assert_eq!(rules.protocol_id, 340);
        assert_eq!(rules.version_name, "1.12.2");
        assert!(!rules.is_native_horizon());
        assert!(!rules.classic_pvp);
        assert!(!rules.sword_blocking);
        assert!(!rules.no_attack_cooldown);
        assert!(rules.legacy_physics);
        assert!(rules.pre_flattening_pack_remapper);
        assert!(rules.virtual_configuration_bridge);
        assert!(!rules.data_components);
        assert!(rules.offhand_enabled);
        assert!(!rules.supports_swimming());
        assert!(!rules.supports_crawling());
        assert!((rules.crouch_height - 1.65).abs() < f32::EPSILON);
        assert_eq!(rules.overworld_min_y, 0);
        assert_eq!(rules.overworld_height, 256);
    }

    #[test]
    fn profile_1_8_9_classic_pvp_and_legacy_physics() {
        let rules = LegacyRules::from_protocol_id(47);
        assert_eq!(rules.version, GameVersion::V1_8_9);
        assert_eq!(rules.protocol_id, 47);
        assert_eq!(rules.version_name, "1.8.9");
        assert!(!rules.is_native_horizon());
        assert!(rules.classic_pvp);
        assert!(rules.sword_blocking);
        assert!(rules.no_attack_cooldown);
        assert!(rules.no_sweep_attack);
        assert!(rules.legacy_physics);
        assert!(rules.pre_flattening_pack_remapper);
        assert!(rules.virtual_configuration_bridge);
        assert!(!rules.data_components);
        assert!(!rules.offhand_enabled);
        assert!(rules.swing_before_attack);
        assert!(!rules.supports_swimming());
        assert!(!rules.supports_crawling());
        assert!((rules.crouch_height - 1.8).abs() < f32::EPSILON);
        assert!((rules.crouch_eye_height - 1.54).abs() < f32::EPSILON);
        assert!((rules.velocity_epsilon - 0.005).abs() < f64::EPSILON);
        assert_eq!(rules.overworld_min_y, 0);
        assert_eq!(rules.overworld_height, 256);
    }

    #[test]
    fn version_id_lookup_and_unknown_protocol_fallback() {
        let expected = [
            ("26.4", 778),
            ("26.3", 777),
            ("1.21.4", 769),
            ("1.20.1", 763),
            ("1.16.5", 754),
            ("1.12.2", 340),
            ("1.8.9", 47),
        ];
        for (id, protocol) in expected {
            let by_id = LegacyRules::from_version_id(id).expect("supported version id");
            let by_proto = LegacyRules::from_protocol_id(protocol);
            assert_eq!(by_id, by_proto);
        }
        assert_eq!(LegacyRules::from_version_id("1.7.10"), None);
        assert_eq!(
            LegacyRules::from_protocol_id(-1),
            LegacyRules::from_version(GameVersion::V26_3)
        );
    }
}
