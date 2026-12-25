use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GameVersion {
    V1_8_9,
    V1_12_2,
    V1_16_5,
    V1_20_1,
    V1_21_4,
    V26_3,
    V26_4,
    V26_4_1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CombatModel {
    Legacy1_8,
    Cooldown1_9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MovementModel {
    Legacy1_8,
    Legacy1_12,
    Swim1_13,
    Modern1_14Plus,
}

impl MovementModel {
    pub const fn supports_swimming(self) -> bool {
        matches!(self, Self::Swim1_13 | Self::Modern1_14Plus)
    }

    pub const fn supports_crawling(self) -> bool {
        matches!(self, Self::Modern1_14Plus)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VersionProfile {
    pub version: GameVersion,
    pub protocol_id: i32,
    pub version_name: &'static str,
    pub combat_model: CombatModel,
    pub movement_model: MovementModel,
    pub has_configuration_state: bool,
    pub has_flattening: bool,
    pub has_data_components: bool,
    pub has_offhand: bool,
    pub has_sword_blocking: bool,
    pub crouch_height: f32,
    pub crouch_eye_height: f32,
    pub velocity_epsilon: f64,
    pub overworld_min_y: i32,
    pub overworld_height: i32,
    pub swing_before_attack: bool,
}

impl VersionProfile {
    pub const fn overworld_max_y(&self) -> i32 {
        self.overworld_min_y + self.overworld_height
    }

    pub const fn overworld_section_count(&self) -> usize {
        (self.overworld_height / 16) as usize
    }

    pub const fn requires_virtual_configuration(&self) -> bool {
        !self.has_configuration_state
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VersionProfileSpecs {
    pub overworld_min_y: i32,
    pub overworld_height: i32,
    pub has_offhand: bool,
    pub has_attack_cooldown: bool,
    pub has_sword_blocking: bool,
    pub has_shields: bool,
    pub has_elytra: bool,
    pub has_swimming_crawl: bool,
    pub has_deepslate_and_copper: bool,
    pub has_nether_update_biomes: bool,
    pub has_deep_freeze: bool,
    pub uses_pre_flattening_assets: bool,
    pub uses_legacy_lang_file: bool,
    pub uses_plural_data_dirs: bool,
    pub has_client_items_dir: bool,
    pub has_dry_foliage_colormap: bool,
}

impl VersionProfileSpecs {
    pub const fn overworld_max_y(self) -> i32 {
        self.overworld_min_y + self.overworld_height
    }

    pub const fn overworld_section_count(self) -> usize {
        (self.overworld_height / 16) as usize
    }
}

pub const PROFILE_1_8_9: VersionProfile = VersionProfile {
    version: GameVersion::V1_8_9,
    protocol_id: 47,
    version_name: "1.8.9",
    combat_model: CombatModel::Legacy1_8,
    movement_model: MovementModel::Legacy1_8,
    has_configuration_state: false,
    has_flattening: false,
    has_data_components: false,
    has_offhand: false,
    has_sword_blocking: true,
    crouch_height: 1.8,
    crouch_eye_height: 1.54,
    velocity_epsilon: 0.005,
    overworld_min_y: 0,
    overworld_height: 256,
    swing_before_attack: true,
};

pub const PROFILE_1_12_2: VersionProfile = VersionProfile {
    version: GameVersion::V1_12_2,
    protocol_id: 340,
    version_name: "1.12.2",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Legacy1_12,
    has_configuration_state: false,
    has_flattening: false,
    has_data_components: false,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.65,
    crouch_eye_height: 1.54,
    velocity_epsilon: 0.003,
    overworld_min_y: 0,
    overworld_height: 256,
    swing_before_attack: false,
};

pub const PROFILE_1_16_5: VersionProfile = VersionProfile {
    version: GameVersion::V1_16_5,
    protocol_id: 754,
    version_name: "1.16.5",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: false,
    has_flattening: true,
    has_data_components: false,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: 0,
    overworld_height: 256,
    swing_before_attack: false,
};

pub const PROFILE_1_20_1: VersionProfile = VersionProfile {
    version: GameVersion::V1_20_1,
    protocol_id: 763,
    version_name: "1.20.1",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: false,
    has_flattening: true,
    has_data_components: false,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: -64,
    overworld_height: 384,
    swing_before_attack: false,
};

pub const PROFILE_1_21_4: VersionProfile = VersionProfile {
    version: GameVersion::V1_21_4,
    protocol_id: 769,
    version_name: "1.21.4",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: true,
    has_flattening: true,
    has_data_components: true,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: -64,
    overworld_height: 384,
    swing_before_attack: false,
};

pub const PROFILE_26_3: VersionProfile = VersionProfile {
    version: GameVersion::V26_3,
    protocol_id: 777,
    version_name: "26.3",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: true,
    has_flattening: true,
    has_data_components: true,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: -64,
    overworld_height: 384,
    swing_before_attack: false,
};

pub const PROFILE_26_4: VersionProfile = VersionProfile {
    version: GameVersion::V26_4,
    protocol_id: 778,
    version_name: "26.4",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: true,
    has_flattening: true,
    has_data_components: true,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: -64,
    overworld_height: 384,
    swing_before_attack: false,
};

pub const PROFILE_26_4_1: VersionProfile = VersionProfile {
    version: GameVersion::V26_4_1,
    protocol_id: 779,
    version_name: "26.4.1",
    combat_model: CombatModel::Cooldown1_9,
    movement_model: MovementModel::Modern1_14Plus,
    has_configuration_state: true,
    has_flattening: true,
    has_data_components: true,
    has_offhand: true,
    has_sword_blocking: false,
    crouch_height: 1.5,
    crouch_eye_height: 1.27,
    velocity_epsilon: 0.003,
    overworld_min_y: -64,
    overworld_height: 384,
    swing_before_attack: false,
};

impl GameVersion {
    pub const ALL: [GameVersion; 8] = [
        GameVersion::V1_8_9,
        GameVersion::V1_12_2,
        GameVersion::V1_16_5,
        GameVersion::V1_20_1,
        GameVersion::V1_21_4,
        GameVersion::V26_3,
        GameVersion::V26_4,
        GameVersion::V26_4_1,
    ];

    pub const fn protocol_id(self) -> i32 {
        self.profile().protocol_id
    }

    pub const fn version_name(self) -> &'static str {
        self.profile().version_name
    }

    pub const fn profile(self) -> &'static VersionProfile {
        match self {
            GameVersion::V1_8_9 => &PROFILE_1_8_9,
            GameVersion::V1_12_2 => &PROFILE_1_12_2,
            GameVersion::V1_16_5 => &PROFILE_1_16_5,
            GameVersion::V1_20_1 => &PROFILE_1_20_1,
            GameVersion::V1_21_4 => &PROFILE_1_21_4,
            GameVersion::V26_3 => &PROFILE_26_3,
            GameVersion::V26_4 => &PROFILE_26_4,
            GameVersion::V26_4_1 => &PROFILE_26_4_1,
        }
    }

    pub const fn specs(self) -> VersionProfileSpecs {
        match self {
            GameVersion::V1_8_9 => VersionProfileSpecs {
                overworld_min_y: 0,
                overworld_height: 256,
                has_offhand: false,
                has_attack_cooldown: false,
                has_sword_blocking: true,
                has_shields: false,
                has_elytra: false,
                has_swimming_crawl: false,
                has_deepslate_and_copper: false,
                has_nether_update_biomes: false,
                has_deep_freeze: false,
                uses_pre_flattening_assets: true,
                uses_legacy_lang_file: true,
                uses_plural_data_dirs: false,
                has_client_items_dir: false,
                has_dry_foliage_colormap: false,
            },
            GameVersion::V1_12_2 => VersionProfileSpecs {
                overworld_min_y: 0,
                overworld_height: 256,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: false,
                has_deepslate_and_copper: false,
                has_nether_update_biomes: false,
                has_deep_freeze: false,
                uses_pre_flattening_assets: true,
                uses_legacy_lang_file: true,
                uses_plural_data_dirs: false,
                has_client_items_dir: false,
                has_dry_foliage_colormap: false,
            },
            GameVersion::V1_16_5 => VersionProfileSpecs {
                overworld_min_y: 0,
                overworld_height: 256,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: true,
                has_deepslate_and_copper: false,
                has_nether_update_biomes: true,
                has_deep_freeze: false,
                uses_pre_flattening_assets: false,
                uses_legacy_lang_file: false,
                uses_plural_data_dirs: true,
                has_client_items_dir: false,
                has_dry_foliage_colormap: false,
            },
            GameVersion::V1_20_1 => VersionProfileSpecs {
                overworld_min_y: -64,
                overworld_height: 384,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: true,
                has_deepslate_and_copper: true,
                has_nether_update_biomes: true,
                has_deep_freeze: false,
                uses_pre_flattening_assets: false,
                uses_legacy_lang_file: false,
                uses_plural_data_dirs: true,
                has_client_items_dir: false,
                has_dry_foliage_colormap: false,
            },
            GameVersion::V1_21_4 => VersionProfileSpecs {
                overworld_min_y: -64,
                overworld_height: 384,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: true,
                has_deepslate_and_copper: true,
                has_nether_update_biomes: true,
                has_deep_freeze: false,
                uses_pre_flattening_assets: false,
                uses_legacy_lang_file: false,
                uses_plural_data_dirs: false,
                has_client_items_dir: true,
                has_dry_foliage_colormap: false,
            },
            GameVersion::V26_3 => VersionProfileSpecs {
                overworld_min_y: -64,
                overworld_height: 384,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: true,
                has_deepslate_and_copper: true,
                has_nether_update_biomes: true,
                has_deep_freeze: false,
                uses_pre_flattening_assets: false,
                uses_legacy_lang_file: false,
                uses_plural_data_dirs: false,
                has_client_items_dir: true,
                has_dry_foliage_colormap: true,
            },
            GameVersion::V26_4 | GameVersion::V26_4_1 => VersionProfileSpecs {
                overworld_min_y: -64,
                overworld_height: 384,
                has_offhand: true,
                has_attack_cooldown: true,
                has_sword_blocking: false,
                has_shields: true,
                has_elytra: true,
                has_swimming_crawl: true,
                has_deepslate_and_copper: true,
                has_nether_update_biomes: true,
                has_deep_freeze: true,
                uses_pre_flattening_assets: false,
                uses_legacy_lang_file: false,
                uses_plural_data_dirs: false,
                has_client_items_dir: true,
                has_dry_foliage_colormap: true,
            },
        }
    }

    pub const fn from_protocol_id(protocol_id: i32) -> Option<Self> {
        match protocol_id {
            47 => Some(GameVersion::V1_8_9),
            340 => Some(GameVersion::V1_12_2),
            754 => Some(GameVersion::V1_16_5),
            763 => Some(GameVersion::V1_20_1),
            769 => Some(GameVersion::V1_21_4),
            777 => Some(GameVersion::V26_3),
            778 => Some(GameVersion::V26_4),
            779 => Some(GameVersion::V26_4_1),
            _ => None,
        }
    }

    pub fn from_version_name(name: &str) -> Option<Self> {
        let normalized = name.trim();
        let stripped = normalized
            .strip_prefix('v')
            .or_else(|| normalized.strip_prefix('V'))
            .unwrap_or(normalized);
        match stripped {
            "1.8.9" | "1_8_9" => Some(GameVersion::V1_8_9),
            "1.12.2" | "1_12_2" => Some(GameVersion::V1_12_2),
            "1.16.5" | "1_16_5" => Some(GameVersion::V1_16_5),
            "1.20.1" | "1_20_1" => Some(GameVersion::V1_20_1),
            "1.21.4" | "1_21_4" => Some(GameVersion::V1_21_4),
            "26.3" | "26_3" => Some(GameVersion::V26_3),
            "26.4" | "26_4" => Some(GameVersion::V26_4),
            "26.4.1" | "26_4_1" => Some(GameVersion::V26_4_1),
            _ => None,
        }
    }

    pub const fn resource_pack_format(self) -> (i64, i64) {
        match self {
            GameVersion::V26_4 | GameVersion::V26_4_1 => (104, 0),
            GameVersion::V26_3 => (97, 1),
            GameVersion::V1_21_4 => (46, 0),
            GameVersion::V1_20_1 => (15, 0),
            GameVersion::V1_16_5 => (6, 0),
            GameVersion::V1_12_2 => (3, 0),
            GameVersion::V1_8_9 => (1, 0),
        }
    }

    pub const fn data_pack_format(self) -> (i64, i64) {
        match self {
            GameVersion::V26_4 | GameVersion::V26_4_1 => (129, 0),
            GameVersion::V26_3 => (121, 0),
            GameVersion::V1_21_4 => (61, 0),
            GameVersion::V1_20_1 => (15, 0),
            GameVersion::V1_16_5 => (6, 0),
            GameVersion::V1_12_2 => (3, 0),
            GameVersion::V1_8_9 => (1, 0),
        }
    }

    pub const fn data_version(self) -> i32 {
        match self {
            GameVersion::V26_4 => 5140,
            GameVersion::V26_4_1 => 5141,
            GameVersion::V26_3 => 5023,
            GameVersion::V1_21_4 => 4189,
            GameVersion::V1_20_1 => 3465,
            GameVersion::V1_16_5 => 2586,
            GameVersion::V1_12_2 => 1343,
            GameVersion::V1_8_9 => 100,
        }
    }

    pub const fn is_26_4_or_newer(self) -> bool {
        matches!(self, GameVersion::V26_4 | GameVersion::V26_4_1)
    }

    pub const fn uses_explicit_login_options(self) -> bool {
        self.is_26_4_or_newer()
    }

    pub const fn intention_host_limit(self) -> usize {
        if self.is_26_4_or_newer() {
            1024
        } else {
            255
        }
    }
}

const UNINITIALIZED_PROTOCOL_ID: u32 = 0;

static ACTIVE_PROTOCOL_ID: AtomicU32 = AtomicU32::new(UNINITIALIZED_PROTOCOL_ID);

fn resolve_version_from_env_values(
    active_version: Option<&str>,
    protocol_id: Option<&str>,
) -> GameVersion {
    if let Some(raw) = active_version {
        let trimmed = raw.trim();
        if let Some(version) = GameVersion::from_version_name(trimmed) {
            return version;
        }
        if let Ok(id) = trimmed.parse::<i32>()
            && let Some(version) = GameVersion::from_protocol_id(id)
        {
            return version;
        }
    }

    if let Some(raw) = protocol_id
        && let Ok(id) = raw.trim().parse::<i32>()
        && let Some(version) = GameVersion::from_protocol_id(id)
    {
        return version;
    }

    GameVersion::V26_3
}

fn default_version_from_env() -> GameVersion {
    let active_version = std::env::var("HORIZON_ACTIVE_VERSION").ok();
    let protocol_id = std::env::var("HORIZON_PROTOCOL_ID").ok();
    resolve_version_from_env_values(active_version.as_deref(), protocol_id.as_deref())
}

pub fn active_game_version() -> GameVersion {
    let stored = ACTIVE_PROTOCOL_ID.load(Ordering::Acquire);
    if stored != UNINITIALIZED_PROTOCOL_ID {
        return GameVersion::from_protocol_id(stored as i32).unwrap_or(GameVersion::V26_3);
    }

    let initial = default_version_from_env();
    let initial_id = initial.protocol_id() as u32;
    match ACTIVE_PROTOCOL_ID.compare_exchange(
        UNINITIALIZED_PROTOCOL_ID,
        initial_id,
        Ordering::AcqRel,
        Ordering::Acquire,
    ) {
        Ok(_) => initial,
        Err(existing) => {
            GameVersion::from_protocol_id(existing as i32).unwrap_or(GameVersion::V26_3)
        }
    }
}

pub fn set_active_game_version(version: GameVersion) {
    ACTIVE_PROTOCOL_ID.store(version.protocol_id() as u32, Ordering::Release);
}

pub fn try_set_active_protocol_id(protocol_id: i32) -> Option<GameVersion> {
    let version = GameVersion::from_protocol_id(protocol_id)?;
    set_active_game_version(version);
    Some(version)
}

pub fn set_active_protocol_id(protocol_id: i32) -> GameVersion {
    let version = GameVersion::from_protocol_id(protocol_id).unwrap_or(GameVersion::V26_3);
    set_active_game_version(version);
    version
}

pub fn active_version_name() -> &'static str {
    active_game_version().version_name()
}

pub fn active_protocol_id() -> i32 {
    active_game_version().protocol_id()
}

impl fmt::Display for GameVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.version_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ACTIVE_VERSION_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn protocol_id_roundtrip_for_all_versions() {
        let expected = [
            (GameVersion::V1_8_9, 47, "1.8.9"),
            (GameVersion::V1_12_2, 340, "1.12.2"),
            (GameVersion::V1_16_5, 754, "1.16.5"),
            (GameVersion::V1_20_1, 763, "1.20.1"),
            (GameVersion::V1_21_4, 769, "1.21.4"),
            (GameVersion::V26_3, 777, "26.3"),
            (GameVersion::V26_4, 778, "26.4"),
            (GameVersion::V26_4_1, 779, "26.4.1"),
        ];
        assert_eq!(GameVersion::ALL.len(), expected.len());
        for (version, id, name) in expected {
            assert_eq!(version.protocol_id(), id);
            assert_eq!(version.version_name(), name);
            assert_eq!(version.to_string(), name);
            assert_eq!(GameVersion::from_protocol_id(id), Some(version));
            assert_eq!(GameVersion::from_version_name(name), Some(version));
            assert_eq!(version.profile().version, version);
        }
        assert_eq!(GameVersion::from_protocol_id(9999), None);
        assert_eq!(GameVersion::from_version_name("unknown"), None);
    }

    #[test]
    fn verify_v1_8_9_profile() {
        let p = GameVersion::V1_8_9.profile();
        assert_eq!(p.protocol_id, 47);
        assert_eq!(p.version_name, "1.8.9");
        assert_eq!(p.combat_model, CombatModel::Legacy1_8);
        assert_eq!(p.movement_model, MovementModel::Legacy1_8);
        assert!(!p.has_configuration_state);
        assert!(p.requires_virtual_configuration());
        assert!(!p.has_flattening);
        assert!(!p.has_data_components);
        assert!(!p.has_offhand);
        assert!(p.has_sword_blocking);
        assert!((p.crouch_height - 1.8).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.54).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.005).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, 0);
        assert_eq!(p.overworld_height, 256);
        assert_eq!(p.overworld_max_y(), 256);
        assert_eq!(p.overworld_section_count(), 16);
        assert!(p.swing_before_attack);
    }

    #[test]
    fn verify_v1_12_2_profile() {
        let p = GameVersion::V1_12_2.profile();
        assert_eq!(p.protocol_id, 340);
        assert_eq!(p.version_name, "1.12.2");
        assert_eq!(p.combat_model, CombatModel::Cooldown1_9);
        assert_eq!(p.movement_model, MovementModel::Legacy1_12);
        assert!(!p.has_configuration_state);
        assert!(!p.has_flattening);
        assert!(!p.has_data_components);
        assert!(p.has_offhand);
        assert!(!p.has_sword_blocking);
        assert!((p.crouch_height - 1.65).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.54).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.003).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, 0);
        assert_eq!(p.overworld_height, 256);
        assert!(!p.swing_before_attack);
    }

    #[test]
    fn verify_v1_16_5_profile() {
        let p = GameVersion::V1_16_5.profile();
        assert_eq!(p.protocol_id, 754);
        assert_eq!(p.version_name, "1.16.5");
        assert_eq!(p.combat_model, CombatModel::Cooldown1_9);
        assert_eq!(p.movement_model, MovementModel::Modern1_14Plus);
        assert!(!p.has_configuration_state);
        assert!(p.has_flattening);
        assert!(!p.has_data_components);
        assert!(p.has_offhand);
        assert!(!p.has_sword_blocking);
        assert!((p.crouch_height - 1.5).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.27).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.003).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, 0);
        assert_eq!(p.overworld_height, 256);
        assert!(!p.swing_before_attack);
    }

    #[test]
    fn verify_v1_20_1_profile() {
        let p = GameVersion::V1_20_1.profile();
        assert_eq!(p.protocol_id, 763);
        assert_eq!(p.version_name, "1.20.1");
        assert_eq!(p.combat_model, CombatModel::Cooldown1_9);
        assert_eq!(p.movement_model, MovementModel::Modern1_14Plus);
        assert!(!p.has_configuration_state);
        assert!(p.requires_virtual_configuration());
        assert!(p.has_flattening);
        assert!(!p.has_data_components);
        assert!(p.has_offhand);
        assert!(!p.has_sword_blocking);
        assert!((p.crouch_height - 1.5).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.27).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.003).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, -64);
        assert_eq!(p.overworld_height, 384);
        assert_eq!(p.overworld_max_y(), 320);
        assert_eq!(p.overworld_section_count(), 24);
        assert!(!p.swing_before_attack);
    }

    #[test]
    fn verify_v1_21_4_profile() {
        let p = GameVersion::V1_21_4.profile();
        assert_eq!(p.protocol_id, 769);
        assert_eq!(p.version_name, "1.21.4");
        assert_eq!(p.combat_model, CombatModel::Cooldown1_9);
        assert_eq!(p.movement_model, MovementModel::Modern1_14Plus);
        assert!(p.has_configuration_state);
        assert!(!p.requires_virtual_configuration());
        assert!(p.has_flattening);
        assert!(p.has_data_components);
        assert!(p.has_offhand);
        assert!(!p.has_sword_blocking);
        assert!((p.crouch_height - 1.5).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.27).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.003).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, -64);
        assert_eq!(p.overworld_height, 384);
        assert!(!p.swing_before_attack);
    }

    #[test]
    fn verify_v26_3_profile() {
        let p = GameVersion::V26_3.profile();
        assert_eq!(p.protocol_id, 777);
        assert_eq!(p.version_name, "26.3");
        assert_eq!(p.combat_model, CombatModel::Cooldown1_9);
        assert_eq!(p.movement_model, MovementModel::Modern1_14Plus);
        assert!(p.has_configuration_state);
        assert!(!p.requires_virtual_configuration());
        assert!(p.has_flattening);
        assert!(p.has_data_components);
        assert!(p.has_offhand);
        assert!(!p.has_sword_blocking);
        assert!((p.crouch_height - 1.5).abs() < f32::EPSILON);
        assert!((p.crouch_eye_height - 1.27).abs() < f32::EPSILON);
        assert!((p.velocity_epsilon - 0.003).abs() < f64::EPSILON);
        assert_eq!(p.overworld_min_y, -64);
        assert_eq!(p.overworld_height, 384);
        assert!(!p.swing_before_attack);
    }

    #[test]
    fn verify_v26_4_profile() {
        let p = GameVersion::V26_4.profile();
        assert_eq!(p.protocol_id, 778);
        assert_eq!(p.version_name, "26.4");
        assert!(p.has_configuration_state);
        assert!(p.has_flattening);
        assert!(p.has_data_components);
        assert_eq!(GameVersion::V26_4.data_version(), 5140);
        assert_eq!(GameVersion::V26_4_1.protocol_id(), 779);
        assert_eq!(GameVersion::V26_4_1.data_version(), 5141);
        assert_eq!(GameVersion::V26_4_1.resource_pack_format(), (104, 0));
        assert_eq!(GameVersion::V26_4_1.data_pack_format(), (129, 0));
        assert!(GameVersion::V26_4_1.uses_explicit_login_options());
        assert_eq!(GameVersion::V26_4_1.intention_host_limit(), 1024);
        assert_eq!(GameVersion::V26_4.resource_pack_format(), (104, 0));
        assert_eq!(GameVersion::V26_4.data_pack_format(), (129, 0));
        assert!(GameVersion::V26_4.uses_explicit_login_options());
        assert_eq!(GameVersion::V26_4.intention_host_limit(), 1024);
        assert!(!GameVersion::V26_3.uses_explicit_login_options());
        assert_eq!(GameVersion::V26_3.intention_host_limit(), 255);
    }

    #[test]
    fn movement_model_capabilities() {
        assert!(!MovementModel::Legacy1_8.supports_swimming());
        assert!(!MovementModel::Legacy1_8.supports_crawling());
        assert!(!MovementModel::Legacy1_12.supports_swimming());
        assert!(!MovementModel::Legacy1_12.supports_crawling());
        assert!(MovementModel::Swim1_13.supports_swimming());
        assert!(!MovementModel::Swim1_13.supports_crawling());
        assert!(MovementModel::Modern1_14Plus.supports_swimming());
        assert!(MovementModel::Modern1_14Plus.supports_crawling());
    }

    #[test]
    fn active_game_version_state_transitions() {
        let _guard = ACTIVE_VERSION_TEST_LOCK.lock().unwrap();
        ACTIVE_PROTOCOL_ID.store(UNINITIALIZED_PROTOCOL_ID, Ordering::Release);

        // Default initialization when env vars are unset (or matches env if present).
        let initial = active_game_version();
        assert_eq!(active_protocol_id(), initial.protocol_id());
        assert_eq!(active_version_name(), initial.version_name());

        for version in GameVersion::ALL {
            set_active_game_version(version);
            assert_eq!(active_game_version(), version);
            assert_eq!(active_protocol_id(), version.protocol_id());
            assert_eq!(active_version_name(), version.version_name());
        }

        for version in GameVersion::ALL {
            let resolved = set_active_protocol_id(version.protocol_id());
            assert_eq!(resolved, version);
            assert_eq!(active_game_version(), version);
            assert_eq!(active_protocol_id(), version.protocol_id());
            assert_eq!(active_version_name(), version.version_name());
        }

        // Unknown protocol ID returns None via try_set and falls back to V26_3 (ISO-013).
        assert_eq!(try_set_active_protocol_id(999_999), None);
        let fallback = set_active_protocol_id(999_999);
        assert_eq!(fallback, GameVersion::V26_3);
        assert_eq!(active_game_version(), GameVersion::V26_3);
        assert_eq!(active_protocol_id(), 777);
        assert_eq!(active_version_name(), "26.3");
    }

    #[test]
    fn env_version_resolution_precedence_and_fallbacks() {
        assert_eq!(
            resolve_version_from_env_values(None, None),
            GameVersion::V26_3
        );
        assert_eq!(
            resolve_version_from_env_values(Some("1.8.9"), None),
            GameVersion::V1_8_9
        );
        assert_eq!(
            resolve_version_from_env_values(Some(" v1.12.2 "), None),
            GameVersion::V1_12_2
        );
        assert_eq!(
            resolve_version_from_env_values(Some("V1_16_5"), None),
            GameVersion::V1_16_5
        );
        assert_eq!(
            resolve_version_from_env_values(Some("763"), None),
            GameVersion::V1_20_1
        );
        assert_eq!(
            resolve_version_from_env_values(None, Some("769")),
            GameVersion::V1_21_4
        );
        assert_eq!(
            resolve_version_from_env_values(Some("26.3"), Some("47")),
            GameVersion::V26_3
        );
        assert_eq!(
            resolve_version_from_env_values(Some("invalid"), Some("340")),
            GameVersion::V1_12_2
        );
        assert_eq!(
            resolve_version_from_env_values(Some("invalid"), Some("99999")),
            GameVersion::V26_3
        );
    }

    #[test]
    fn specs_match_all_seven_versions() {
        let s18 = GameVersion::V1_8_9.specs();
        assert_eq!(s18.overworld_min_y, 0);
        assert_eq!(s18.overworld_height, 256);
        assert_eq!(s18.overworld_max_y(), 256);
        assert_eq!(s18.overworld_section_count(), 16);
        assert!(!s18.has_offhand);
        assert!(!s18.has_attack_cooldown);
        assert!(s18.has_sword_blocking);
        assert!(!s18.has_shields);
        assert!(!s18.has_elytra);
        assert!(!s18.has_swimming_crawl);
        assert!(!s18.has_deepslate_and_copper);
        assert!(!s18.has_nether_update_biomes);
        assert!(!s18.has_deep_freeze);
        assert!(s18.uses_pre_flattening_assets);
        assert!(s18.uses_legacy_lang_file);
        assert!(!s18.uses_plural_data_dirs);
        assert!(!s18.has_client_items_dir);
        assert!(!s18.has_dry_foliage_colormap);

        let s112 = GameVersion::V1_12_2.specs();
        assert_eq!(s112.overworld_min_y, 0);
        assert_eq!(s112.overworld_height, 256);
        assert!(s112.has_offhand);
        assert!(s112.has_attack_cooldown);
        assert!(!s112.has_sword_blocking);
        assert!(s112.has_shields);
        assert!(s112.has_elytra);
        assert!(!s112.has_swimming_crawl);
        assert!(!s112.has_deepslate_and_copper);
        assert!(!s112.has_nether_update_biomes);
        assert!(!s112.has_deep_freeze);
        assert!(s112.uses_pre_flattening_assets);
        assert!(s112.uses_legacy_lang_file);
        assert!(!s112.uses_plural_data_dirs);
        assert!(!s112.has_client_items_dir);
        assert!(!s112.has_dry_foliage_colormap);

        let s116 = GameVersion::V1_16_5.specs();
        assert_eq!(s116.overworld_min_y, 0);
        assert_eq!(s116.overworld_height, 256);
        assert!(s116.has_offhand);
        assert!(s116.has_attack_cooldown);
        assert!(!s116.has_sword_blocking);
        assert!(s116.has_shields);
        assert!(s116.has_elytra);
        assert!(s116.has_swimming_crawl);
        assert!(!s116.has_deepslate_and_copper);
        assert!(s116.has_nether_update_biomes);
        assert!(!s116.has_deep_freeze);
        assert!(!s116.uses_pre_flattening_assets);
        assert!(!s116.uses_legacy_lang_file);
        assert!(s116.uses_plural_data_dirs);
        assert!(!s116.has_client_items_dir);
        assert!(!s116.has_dry_foliage_colormap);

        let s120 = GameVersion::V1_20_1.specs();
        assert_eq!(s120.overworld_min_y, -64);
        assert_eq!(s120.overworld_height, 384);
        assert_eq!(s120.overworld_max_y(), 320);
        assert_eq!(s120.overworld_section_count(), 24);
        assert!(s120.has_offhand);
        assert!(s120.has_attack_cooldown);
        assert!(!s120.has_sword_blocking);
        assert!(s120.has_shields);
        assert!(s120.has_elytra);
        assert!(s120.has_swimming_crawl);
        assert!(s120.has_deepslate_and_copper);
        assert!(s120.has_nether_update_biomes);
        assert!(!s120.has_deep_freeze);
        assert!(!s120.uses_pre_flattening_assets);
        assert!(!s120.uses_legacy_lang_file);
        assert!(s120.uses_plural_data_dirs);
        assert!(!s120.has_client_items_dir);
        assert!(!s120.has_dry_foliage_colormap);

        let s121 = GameVersion::V1_21_4.specs();
        assert_eq!(s121.overworld_min_y, -64);
        assert_eq!(s121.overworld_height, 384);
        assert!(s121.has_offhand);
        assert!(s121.has_attack_cooldown);
        assert!(!s121.has_sword_blocking);
        assert!(s121.has_shields);
        assert!(s121.has_elytra);
        assert!(s121.has_swimming_crawl);
        assert!(s121.has_deepslate_and_copper);
        assert!(s121.has_nether_update_biomes);
        assert!(!s121.has_deep_freeze);
        assert!(!s121.uses_pre_flattening_assets);
        assert!(!s121.uses_legacy_lang_file);
        assert!(!s121.uses_plural_data_dirs);
        assert!(s121.has_client_items_dir);
        assert!(!s121.has_dry_foliage_colormap);

        let s263 = GameVersion::V26_3.specs();
        assert_eq!(s263.overworld_min_y, -64);
        assert_eq!(s263.overworld_height, 384);
        assert!(s263.has_offhand);
        assert!(s263.has_attack_cooldown);
        assert!(!s263.has_sword_blocking);
        assert!(s263.has_shields);
        assert!(s263.has_elytra);
        assert!(s263.has_swimming_crawl);
        assert!(s263.has_deepslate_and_copper);
        assert!(s263.has_nether_update_biomes);
        assert!(!s263.has_deep_freeze);
        assert!(!s263.uses_pre_flattening_assets);
        assert!(!s263.uses_legacy_lang_file);
        assert!(!s263.uses_plural_data_dirs);
        assert!(s263.has_client_items_dir);
        assert!(s263.has_dry_foliage_colormap);

        let s264 = GameVersion::V26_4.specs();
        assert_eq!(s264.overworld_min_y, -64);
        assert_eq!(s264.overworld_height, 384);
        assert!(s264.has_offhand);
        assert!(s264.has_attack_cooldown);
        assert!(!s264.has_sword_blocking);
        assert!(s264.has_shields);
        assert!(s264.has_elytra);
        assert!(s264.has_swimming_crawl);
        assert!(s264.has_deepslate_and_copper);
        assert!(s264.has_nether_update_biomes);
        assert!(s264.has_deep_freeze);
        assert!(!s264.uses_pre_flattening_assets);
        assert!(!s264.uses_legacy_lang_file);
        assert!(!s264.uses_plural_data_dirs);
        assert!(s264.has_client_items_dir);
        assert!(s264.has_dry_foliage_colormap);
    }

    #[test]
    fn specs_consistent_with_version_profiles() {
        for version in GameVersion::ALL {
            let profile = version.profile();
            let specs = version.specs();
            assert_eq!(specs.overworld_min_y, profile.overworld_min_y);
            assert_eq!(specs.overworld_height, profile.overworld_height);
            assert_eq!(specs.has_offhand, profile.has_offhand);
            assert_eq!(specs.has_sword_blocking, profile.has_sword_blocking);
            assert_eq!(
                specs.has_attack_cooldown,
                matches!(profile.combat_model, CombatModel::Cooldown1_9)
            );
            assert_eq!(
                specs.has_swimming_crawl,
                profile.movement_model.supports_crawling()
            );
            assert_eq!(specs.uses_pre_flattening_assets, !profile.has_flattening);
        }
    }
}
