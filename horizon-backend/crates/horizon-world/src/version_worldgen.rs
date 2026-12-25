//! Authentic per-version worldgen height limits, feature gating, biome allowlists,
//! and standalone synthesized `dimension_type` / `worldgen/biome` definitions for
//! Minecraft `1.8.9`, `1.12.2`, `1.16.5`, `1.20.1`, `1.21.4`, `26.3`, and `26.4`.
//!
//! Legacy versions (`1.8.9`, `1.12.2`, `1.16.5`) ship zero `dimension_type` or
//! `worldgen/biome` JSON files inside their Mojang client JARs, so this module
//! synthesizes complete standalone definitions with zero dependency on `26.3` or
//! `26.4` data files.

use horizon_version::GameVersion;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Per-version Overworld height limits and worldgen feature gates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VersionWorldgenProfile {
    /// Minimum buildable/generatable Y coordinate in the Overworld (`0` for `<= 1.16.5`, `-64` for `>= 1.20.1`).
    pub min_y: i32,
    /// Exclusive upper Y coordinate in the Overworld (`256` for `<= 1.16.5`, `320` for `>= 1.20.1`).
    pub max_y: i32,
    /// Total Overworld vertical height in blocks (`256` for `<= 1.16.5`, `384` for `>= 1.20.1`).
    pub height: u32,
    /// Overworld sea level (`63` across all supported versions).
    pub sea_level: i32,
    /// Bedrock floor Y coordinate in the Overworld (`0` for `<= 1.16.5`, `-64` for `>= 1.20.1`).
    pub bedrock_floor_y: i32,
    /// Whether deepslate layers and deepslate ore variants generate (`1.20.1+`; introduced in 1.17/1.18).
    pub generate_deepslate: bool,
    /// Whether copper ore veins generate (`1.20.1+`; introduced in 1.17).
    pub generate_copper: bool,
    /// Whether amethyst geodes generate (`1.20.1+`; introduced in 1.17).
    pub generate_amethyst_geodes: bool,
    /// Whether dripstone caves generate (`1.20.1+`; introduced in 1.17/1.18).
    pub generate_dripstone_caves: bool,
    /// Whether lush caves generate (`1.20.1+`; introduced in 1.17/1.18).
    pub generate_lush_caves: bool,
    /// Whether the Deep Dark biome and sculk features generate (`1.20.1+`; introduced in 1.19).
    pub generate_deep_dark: bool,
    /// Whether 1.16 Nether Update biomes (`crimson_forest`, `warped_forest`, `soul_sand_valley`, `basalt_deltas`) generate (`1.16.5+`).
    pub generate_nether_update_biomes: bool,
    /// Whether the Cherry Grove biome generates (`1.20.1+`; introduced in 1.20).
    pub generate_cherry_grove: bool,
    /// Whether the Pale Garden biome generates (`1.21.4+`; introduced in 1.21.4).
    pub generate_pale_garden: bool,
    /// Whether the `26.4` ("Deep Freeze") Ice Caves biome generates (`26.4` only).
    pub generate_ice_caves_26_4: bool,
}

impl VersionWorldgenProfile {
    /// Returns the authentic worldgen height limits and feature gates for `version`.
    pub const fn for_version(version: GameVersion) -> Self {
        match version {
            GameVersion::V1_8_9 | GameVersion::V1_12_2 => Self {
                min_y: 0,
                max_y: 256,
                height: 256,
                sea_level: 63,
                bedrock_floor_y: 0,
                generate_deepslate: false,
                generate_copper: false,
                generate_amethyst_geodes: false,
                generate_dripstone_caves: false,
                generate_lush_caves: false,
                generate_deep_dark: false,
                generate_nether_update_biomes: false,
                generate_cherry_grove: false,
                generate_pale_garden: false,
                generate_ice_caves_26_4: false,
            },
            GameVersion::V1_16_5 => Self {
                min_y: 0,
                max_y: 256,
                height: 256,
                sea_level: 63,
                bedrock_floor_y: 0,
                generate_deepslate: false,
                generate_copper: false,
                generate_amethyst_geodes: false,
                generate_dripstone_caves: false,
                generate_lush_caves: false,
                generate_deep_dark: false,
                generate_nether_update_biomes: true,
                generate_cherry_grove: false,
                generate_pale_garden: false,
                generate_ice_caves_26_4: false,
            },
            GameVersion::V1_20_1 => Self {
                min_y: -64,
                max_y: 320,
                height: 384,
                sea_level: 63,
                bedrock_floor_y: -64,
                generate_deepslate: true,
                generate_copper: true,
                generate_amethyst_geodes: true,
                generate_dripstone_caves: true,
                generate_lush_caves: true,
                generate_deep_dark: true,
                generate_nether_update_biomes: true,
                generate_cherry_grove: true,
                generate_pale_garden: false,
                generate_ice_caves_26_4: false,
            },
            GameVersion::V1_21_4 | GameVersion::V26_3 => Self {
                min_y: -64,
                max_y: 320,
                height: 384,
                sea_level: 63,
                bedrock_floor_y: -64,
                generate_deepslate: true,
                generate_copper: true,
                generate_amethyst_geodes: true,
                generate_dripstone_caves: true,
                generate_lush_caves: true,
                generate_deep_dark: true,
                generate_nether_update_biomes: true,
                generate_cherry_grove: true,
                generate_pale_garden: true,
                generate_ice_caves_26_4: false,
            },
            GameVersion::V26_4 | GameVersion::V26_4_1 => Self {
                min_y: -64,
                max_y: 320,
                height: 384,
                sea_level: 63,
                bedrock_floor_y: -64,
                generate_deepslate: true,
                generate_copper: true,
                generate_amethyst_geodes: true,
                generate_dripstone_caves: true,
                generate_lush_caves: true,
                generate_deep_dark: true,
                generate_nether_update_biomes: true,
                generate_cherry_grove: true,
                generate_pale_garden: true,
                generate_ice_caves_26_4: true,
            },
        }
    }

    /// Number of 16-block vertical chunk sections in the Overworld.
    pub const fn section_count(&self) -> usize {
        (self.height / 16) as usize
    }

    /// Whether `y` lies within `[min_y, max_y)`.
    pub const fn contains_y(&self, y: i32) -> bool {
        y >= self.min_y && y < self.max_y
    }
}

/// Canonical `(bare_name, namespaced_id, min_version)` table covering every biome
/// present in Mojang's `1.8.9` through `26.4` inventories (68 total biomes).
const BIOME_VERSION_TABLE: &[(&str, &str, GameVersion)] = &[
    // Classic 1.8.9 biomes (37)
    ("badlands", "minecraft:badlands", GameVersion::V1_8_9),
    ("beach", "minecraft:beach", GameVersion::V1_8_9),
    (
        "birch_forest",
        "minecraft:birch_forest",
        GameVersion::V1_8_9,
    ),
    ("dark_forest", "minecraft:dark_forest", GameVersion::V1_8_9),
    ("deep_ocean", "minecraft:deep_ocean", GameVersion::V1_8_9),
    ("desert", "minecraft:desert", GameVersion::V1_8_9),
    (
        "eroded_badlands",
        "minecraft:eroded_badlands",
        GameVersion::V1_8_9,
    ),
    (
        "flower_forest",
        "minecraft:flower_forest",
        GameVersion::V1_8_9,
    ),
    ("forest", "minecraft:forest", GameVersion::V1_8_9),
    (
        "frozen_ocean",
        "minecraft:frozen_ocean",
        GameVersion::V1_8_9,
    ),
    (
        "frozen_river",
        "minecraft:frozen_river",
        GameVersion::V1_8_9,
    ),
    ("ice_spikes", "minecraft:ice_spikes", GameVersion::V1_8_9),
    ("jungle", "minecraft:jungle", GameVersion::V1_8_9),
    (
        "mushroom_fields",
        "minecraft:mushroom_fields",
        GameVersion::V1_8_9,
    ),
    (
        "nether_wastes",
        "minecraft:nether_wastes",
        GameVersion::V1_8_9,
    ),
    ("ocean", "minecraft:ocean", GameVersion::V1_8_9),
    (
        "old_growth_birch_forest",
        "minecraft:old_growth_birch_forest",
        GameVersion::V1_8_9,
    ),
    (
        "old_growth_pine_taiga",
        "minecraft:old_growth_pine_taiga",
        GameVersion::V1_8_9,
    ),
    (
        "old_growth_spruce_taiga",
        "minecraft:old_growth_spruce_taiga",
        GameVersion::V1_8_9,
    ),
    ("plains", "minecraft:plains", GameVersion::V1_8_9),
    ("river", "minecraft:river", GameVersion::V1_8_9),
    ("savanna", "minecraft:savanna", GameVersion::V1_8_9),
    (
        "savanna_plateau",
        "minecraft:savanna_plateau",
        GameVersion::V1_8_9,
    ),
    ("snowy_beach", "minecraft:snowy_beach", GameVersion::V1_8_9),
    (
        "snowy_plains",
        "minecraft:snowy_plains",
        GameVersion::V1_8_9,
    ),
    ("snowy_taiga", "minecraft:snowy_taiga", GameVersion::V1_8_9),
    (
        "sparse_jungle",
        "minecraft:sparse_jungle",
        GameVersion::V1_8_9,
    ),
    ("stony_shore", "minecraft:stony_shore", GameVersion::V1_8_9),
    (
        "sunflower_plains",
        "minecraft:sunflower_plains",
        GameVersion::V1_8_9,
    ),
    ("swamp", "minecraft:swamp", GameVersion::V1_8_9),
    ("taiga", "minecraft:taiga", GameVersion::V1_8_9),
    ("the_end", "minecraft:the_end", GameVersion::V1_8_9),
    (
        "windswept_forest",
        "minecraft:windswept_forest",
        GameVersion::V1_8_9,
    ),
    (
        "windswept_gravelly_hills",
        "minecraft:windswept_gravelly_hills",
        GameVersion::V1_8_9,
    ),
    (
        "windswept_hills",
        "minecraft:windswept_hills",
        GameVersion::V1_8_9,
    ),
    (
        "windswept_savanna",
        "minecraft:windswept_savanna",
        GameVersion::V1_8_9,
    ),
    (
        "wooded_badlands",
        "minecraft:wooded_badlands",
        GameVersion::V1_8_9,
    ),
    // Added in 1.9..1.12.2 (1)
    ("the_void", "minecraft:the_void", GameVersion::V1_12_2),
    // Added in 1.13..1.16.5 (15)
    (
        "bamboo_jungle",
        "minecraft:bamboo_jungle",
        GameVersion::V1_16_5,
    ),
    (
        "basalt_deltas",
        "minecraft:basalt_deltas",
        GameVersion::V1_16_5,
    ),
    ("cold_ocean", "minecraft:cold_ocean", GameVersion::V1_16_5),
    (
        "crimson_forest",
        "minecraft:crimson_forest",
        GameVersion::V1_16_5,
    ),
    (
        "deep_cold_ocean",
        "minecraft:deep_cold_ocean",
        GameVersion::V1_16_5,
    ),
    (
        "deep_frozen_ocean",
        "minecraft:deep_frozen_ocean",
        GameVersion::V1_16_5,
    ),
    (
        "deep_lukewarm_ocean",
        "minecraft:deep_lukewarm_ocean",
        GameVersion::V1_16_5,
    ),
    ("end_barrens", "minecraft:end_barrens", GameVersion::V1_16_5),
    (
        "end_highlands",
        "minecraft:end_highlands",
        GameVersion::V1_16_5,
    ),
    (
        "end_midlands",
        "minecraft:end_midlands",
        GameVersion::V1_16_5,
    ),
    (
        "lukewarm_ocean",
        "minecraft:lukewarm_ocean",
        GameVersion::V1_16_5,
    ),
    (
        "small_end_islands",
        "minecraft:small_end_islands",
        GameVersion::V1_16_5,
    ),
    (
        "soul_sand_valley",
        "minecraft:soul_sand_valley",
        GameVersion::V1_16_5,
    ),
    ("warm_ocean", "minecraft:warm_ocean", GameVersion::V1_16_5),
    (
        "warped_forest",
        "minecraft:warped_forest",
        GameVersion::V1_16_5,
    ),
    // Added in 1.17..1.20.1 (11)
    (
        "cherry_grove",
        "minecraft:cherry_grove",
        GameVersion::V1_20_1,
    ),
    ("deep_dark", "minecraft:deep_dark", GameVersion::V1_20_1),
    (
        "dripstone_caves",
        "minecraft:dripstone_caves",
        GameVersion::V1_20_1,
    ),
    (
        "frozen_peaks",
        "minecraft:frozen_peaks",
        GameVersion::V1_20_1,
    ),
    ("grove", "minecraft:grove", GameVersion::V1_20_1),
    (
        "jagged_peaks",
        "minecraft:jagged_peaks",
        GameVersion::V1_20_1,
    ),
    ("lush_caves", "minecraft:lush_caves", GameVersion::V1_20_1),
    (
        "mangrove_swamp",
        "minecraft:mangrove_swamp",
        GameVersion::V1_20_1,
    ),
    ("meadow", "minecraft:meadow", GameVersion::V1_20_1),
    (
        "snowy_slopes",
        "minecraft:snowy_slopes",
        GameVersion::V1_20_1,
    ),
    ("stony_peaks", "minecraft:stony_peaks", GameVersion::V1_20_1),
    // Added in 1.21.4 (1)
    ("pale_garden", "minecraft:pale_garden", GameVersion::V1_21_4),
    // Added in 26.3 (2)
    (
        "dappled_forest",
        "minecraft:dappled_forest",
        GameVersion::V26_3,
    ),
    ("sulfur_caves", "minecraft:sulfur_caves", GameVersion::V26_3),
    // Added in 26.4 (1)
    ("ice_caves", "minecraft:ice_caves", GameVersion::V26_4),
];

fn strip_minecraft_prefix(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

fn lookup_biome_entry(biome_id: &str) -> Option<(&'static str, &'static str, GameVersion)> {
    let bare = strip_minecraft_prefix(biome_id);
    BIOME_VERSION_TABLE
        .iter()
        .copied()
        .find(|(name, _, _)| *name == bare)
}

/// Returns `true` if `biome_id` (bare or `"minecraft:"`-prefixed) is part of the
/// authentic vanilla biome allowlist for `version`.
pub fn is_biome_valid_for_version(biome_id: &str, version: GameVersion) -> bool {
    lookup_biome_entry(biome_id).is_some_and(|(_, _, min_ver)| version >= min_ver)
}

/// Maps `biome_id` to a valid canonical `"minecraft:<name>"` biome ID for `version`.
///
/// If `biome_id` is already valid for `version`, its canonical namespaced ID is returned
/// unchanged. Newer biomes downgrade to the closest authentic biome present in `version`
/// (for example: `ice_caves` -> `snowy_plains` on `< 26.4`, `pale_garden` -> `dark_forest`
/// on `< 1.21.4`, `cherry_grove` -> `forest` on `< 1.20.1`, `crimson_forest` ->
/// `nether_wastes` on `< 1.16.5`). Legacy pre-flattening aliases are also normalized.
pub fn fallback_biome_for_version(biome_id: &str, version: GameVersion) -> &'static str {
    if let Some((_, canonical, min_ver)) = lookup_biome_entry(biome_id)
        && version >= min_ver
    {
        return canonical;
    }

    match strip_minecraft_prefix(biome_id) {
        // 26.4 biomes
        "ice_caves" => "minecraft:snowy_plains",
        // 26.3 biomes
        "dappled_forest" => "minecraft:forest",
        "sulfur_caves" => {
            if version >= GameVersion::V1_20_1 {
                "minecraft:dripstone_caves"
            } else {
                "minecraft:windswept_hills"
            }
        }
        // 1.21.4 biomes
        "pale_garden" => "minecraft:dark_forest",
        // 1.17..1.20.1 biomes
        "cherry_grove" => "minecraft:forest",
        "mangrove_swamp" => "minecraft:swamp",
        "deep_dark" | "dripstone_caves" | "meadow" => "minecraft:plains",
        "lush_caves" => "minecraft:jungle",
        "grove" => "minecraft:snowy_taiga",
        "snowy_slopes" | "jagged_peaks" | "frozen_peaks" => "minecraft:snowy_plains",
        "stony_peaks" => "minecraft:windswept_hills",
        // 1.13..1.16.5 biomes
        "crimson_forest" | "warped_forest" | "soul_sand_valley" | "basalt_deltas" => {
            "minecraft:nether_wastes"
        }
        "bamboo_jungle" => "minecraft:jungle",
        "warm_ocean" | "lukewarm_ocean" | "cold_ocean" => "minecraft:ocean",
        "deep_lukewarm_ocean" | "deep_cold_ocean" | "deep_frozen_ocean" => "minecraft:deep_ocean",
        "small_end_islands" | "end_midlands" | "end_highlands" | "end_barrens" => {
            "minecraft:the_end"
        }
        // 1.9..1.12.2 biomes
        "the_void" => "minecraft:plains",
        // Pre-1.13 / pre-1.18 legacy aliases
        "hell" | "nether" => "minecraft:nether_wastes",
        "sky" => "minecraft:the_end",
        "extreme_hills" | "mountains" => "minecraft:windswept_hills",
        "extreme_hills_with_trees" | "wooded_mountains" => "minecraft:windswept_forest",
        "gravelly_mountains" => "minecraft:windswept_gravelly_hills",
        "shattered_savanna" => "minecraft:windswept_savanna",
        "swampland" => "minecraft:swamp",
        "ice_plains" | "snowy_tundra" => "minecraft:snowy_plains",
        "roofed_forest" => "minecraft:dark_forest",
        "mesa" => "minecraft:badlands",
        "mesa_bryce" => "minecraft:eroded_badlands",
        "mesa_plateau_f" | "wooded_badlands_plateau" => "minecraft:wooded_badlands",
        "mushroom_island" => "minecraft:mushroom_fields",
        "jungle_edge" => "minecraft:sparse_jungle",
        "stone_beach" | "stone_shore" => "minecraft:stony_shore",
        "tall_birch_forest" => "minecraft:old_growth_birch_forest",
        "giant_tree_taiga" => "minecraft:old_growth_pine_taiga",
        "giant_spruce_taiga" => "minecraft:old_growth_spruce_taiga",
        _ => "minecraft:plains",
    }
}

/// Synthesizes a complete standalone `dimension_type` JSON definition for `dimension`
/// (`"overworld"`, `"overworld_caves"`, `"the_nether"`, or `"the_end"`, with or without
/// `"minecraft:"` prefix) tailored to `version`.
///
/// - Overworld uses `min_y = 0, height = 256, logical_height = 256` on `1.8.9`–`1.16.5`
///   and `min_y = -64, height = 384, logical_height = 384` on `1.20.1+`.
/// - `minecraft:visual/has_sky_occluder` is emitted **only** on `26.4`.
/// - The output parses cleanly with `DimensionFacts::from_json` and has zero dependency
///   on external `26.3`/`26.4` data packs.
pub fn synthesize_dimension_type_json(dimension: &str, version: GameVersion) -> String {
    let profile = VersionWorldgenProfile::for_version(version);
    let include_sky_occluder = version.is_26_4_or_newer();

    let normalized = match strip_minecraft_prefix(dimension) {
        "nether" | "the_nether" => "the_nether",
        "end" | "the_end" => "the_end",
        "overworld_caves" => "overworld_caves",
        _ => "overworld",
    };

    let bed_sleep_when_dark = json!({
        "can_sleep": "when_dark",
        "can_set_spawn": "always",
        "destroy_on_use": false,
        "destroy_on_leave": false
    });
    let bed_destroy_on_use = json!({
        "can_sleep": "never",
        "can_set_spawn": "never",
        "destroy_on_use": true,
        "destroy_on_leave": false
    });
    let straw_bed_destroy_on_leave = json!({
        "can_sleep": "when_dark",
        "can_set_spawn": "never",
        "destroy_on_use": false,
        "destroy_on_leave": true
    });

    let value = match normalized {
        "the_nether" => {
            let mut attrs = Map::new();
            attrs.insert("minecraft:gameplay/water_evaporates".into(), json!(true));
            attrs.insert("minecraft:gameplay/fast_lava".into(), json!(true));
            attrs.insert(
                "minecraft:gameplay/respawn_anchor_works".into(),
                json!(version >= GameVersion::V1_16_5),
            );
            attrs.insert(
                "minecraft:gameplay/nether_portal_spawns_piglin".into(),
                json!(false),
            );
            attrs.insert("minecraft:gameplay/piglins_zombify".into(), json!(false));
            attrs.insert("minecraft:gameplay/snow_golem_melts".into(), json!(true));
            attrs.insert("minecraft:gameplay/can_start_raid".into(), json!(false));
            attrs.insert("minecraft:gameplay/sky_light_level".into(), json!(4.0));
            attrs.insert(
                "minecraft:gameplay/bed_rule".into(),
                bed_destroy_on_use.clone(),
            );
            attrs.insert(
                "minecraft:gameplay/straw_bed_rule".into(),
                bed_destroy_on_use,
            );
            if include_sky_occluder {
                attrs.insert("minecraft:visual/has_sky_occluder".into(), json!(false));
            }
            json!({
                "ambient_light": 0.1,
                "attributes": Value::Object(attrs),
                "bed_works": false,
                "cardinal_light": "nether",
                "coordinate_scale": 8.0,
                "effects": "minecraft:the_nether",
                "fixed_time": 18000,
                "has_ceiling": true,
                "has_ender_dragon_fight": false,
                "has_fixed_time": true,
                "has_raids": false,
                "has_skylight": false,
                "height": 256,
                "infiniburn": "#minecraft:infiniburn_nether",
                "logical_height": 128,
                "min_y": 0,
                "monster_spawn_block_light_limit": 15,
                "monster_spawn_light_level": 7,
                "natural": false,
                "piglin_safe": true,
                "respawn_anchor_works": version >= GameVersion::V1_16_5,
                "skybox": "none",
                "timelines": ["minecraft:villager_schedule"],
                "ultrawarm": true
            })
        }
        "the_end" => {
            let mut attrs = Map::new();
            attrs.insert("minecraft:gameplay/water_evaporates".into(), json!(false));
            attrs.insert("minecraft:gameplay/fast_lava".into(), json!(false));
            attrs.insert(
                "minecraft:gameplay/respawn_anchor_works".into(),
                json!(false),
            );
            attrs.insert(
                "minecraft:gameplay/nether_portal_spawns_piglin".into(),
                json!(false),
            );
            attrs.insert("minecraft:gameplay/piglins_zombify".into(), json!(true));
            attrs.insert("minecraft:gameplay/snow_golem_melts".into(), json!(false));
            attrs.insert("minecraft:gameplay/can_start_raid".into(), json!(true));
            attrs.insert("minecraft:gameplay/sky_light_level".into(), json!(15.0));
            attrs.insert(
                "minecraft:gameplay/bed_rule".into(),
                bed_destroy_on_use.clone(),
            );
            attrs.insert(
                "minecraft:gameplay/straw_bed_rule".into(),
                bed_destroy_on_use,
            );
            if include_sky_occluder {
                attrs.insert("minecraft:visual/has_sky_occluder".into(), json!(false));
            }
            json!({
                "ambient_light": 0.25,
                "attributes": Value::Object(attrs),
                "bed_works": false,
                "cardinal_light": "default",
                "coordinate_scale": 1.0,
                "default_clock": "minecraft:the_end",
                "effects": "minecraft:the_end",
                "fixed_time": 6000,
                "has_ceiling": false,
                "has_ender_dragon_fight": true,
                "has_fixed_time": true,
                "has_raids": true,
                "has_skylight": true,
                "height": 256,
                "infiniburn": "#minecraft:infiniburn_end",
                "logical_height": 256,
                "min_y": 0,
                "monster_spawn_block_light_limit": 0,
                "monster_spawn_light_level": 15,
                "natural": false,
                "piglin_safe": false,
                "respawn_anchor_works": false,
                "skybox": "end",
                "timelines": ["minecraft:villager_schedule"],
                "ultrawarm": false
            })
        }
        other => {
            let has_ceiling = other == "overworld_caves";
            let mut attrs = Map::new();
            attrs.insert("minecraft:gameplay/water_evaporates".into(), json!(false));
            attrs.insert("minecraft:gameplay/fast_lava".into(), json!(false));
            attrs.insert(
                "minecraft:gameplay/respawn_anchor_works".into(),
                json!(false),
            );
            attrs.insert(
                "minecraft:gameplay/nether_portal_spawns_piglin".into(),
                json!(true),
            );
            attrs.insert("minecraft:gameplay/piglins_zombify".into(), json!(true));
            attrs.insert("minecraft:gameplay/snow_golem_melts".into(), json!(false));
            attrs.insert("minecraft:gameplay/can_start_raid".into(), json!(true));
            attrs.insert("minecraft:gameplay/sky_light_level".into(), json!(15.0));
            attrs.insert("minecraft:gameplay/bed_rule".into(), bed_sleep_when_dark);
            attrs.insert(
                "minecraft:gameplay/straw_bed_rule".into(),
                straw_bed_destroy_on_leave,
            );
            if include_sky_occluder {
                attrs.insert("minecraft:visual/has_sky_occluder".into(), json!(true));
            }
            json!({
                "ambient_light": 0.0,
                "attributes": Value::Object(attrs),
                "bed_works": true,
                "cardinal_light": "default",
                "coordinate_scale": 1.0,
                "default_clock": "minecraft:overworld",
                "effects": "minecraft:overworld",
                "has_ceiling": has_ceiling,
                "has_ender_dragon_fight": false,
                "has_fixed_time": false,
                "has_raids": true,
                "has_skylight": true,
                "height": profile.height,
                "infiniburn": "#minecraft:infiniburn_overworld",
                "logical_height": profile.height,
                "min_y": profile.min_y,
                "monster_spawn_block_light_limit": 0,
                "monster_spawn_light_level": {
                    "type": "minecraft:uniform",
                    "min_inclusive": 0,
                    "max_inclusive": 7
                },
                "natural": true,
                "piglin_safe": false,
                "respawn_anchor_works": false,
                "skybox": "overworld",
                "timelines": [
                    "minecraft:villager_schedule",
                    "minecraft:day",
                    "minecraft:moon",
                    "minecraft:early_game"
                ],
                "ultrawarm": false
            })
        }
    };

    serde_json::to_string_pretty(&value).expect("dimension_type JSON serialization cannot fail")
}

/// Classic 1.8.9 Overworld, Nether, and End biome JSON entries (37 biomes).
const LEGACY_BIOMES_1_8_9: &[(&str, &str)] = &[
    (
        "minecraft:badlands",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011,"grass_color":9470285,"foliage_color":10387789},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:beach",
        r#"{"has_precipitation":true,"temperature":0.8,"downfall":0.4,"effects":{"sky_color":7907327,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7907327,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:birch_forest",
        r#"{"has_precipitation":true,"temperature":0.6,"downfall":0.6,"effects":{"sky_color":8037887,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8037887,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:dark_forest",
        r#"{"has_precipitation":true,"temperature":0.7,"downfall":0.8,"effects":{"sky_color":7972607,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011,"grass_color_modifier":"dark_forest"},"attributes":{"minecraft:visual/sky_color":7972607,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:deep_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:desert",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:eroded_badlands",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011,"grass_color":9470285,"foliage_color":10387789},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:flower_forest",
        r#"{"has_precipitation":true,"temperature":0.7,"downfall":0.8,"effects":{"sky_color":7972607,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7972607,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:forest",
        r#"{"has_precipitation":true,"temperature":0.7,"downfall":0.8,"effects":{"sky_color":7972607,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7972607,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:frozen_ocean",
        r#"{"has_precipitation":true,"temperature":0.0,"temperature_modifier":"frozen","downfall":0.5,"effects":{"sky_color":8364543,"fog_color":12638463,"water_color":3750089,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8364543,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:frozen_river",
        r#"{"has_precipitation":true,"temperature":0.0,"downfall":0.5,"effects":{"sky_color":8364543,"fog_color":12638463,"water_color":3750089,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8364543,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:ice_spikes",
        r#"{"has_precipitation":true,"temperature":0.0,"downfall":0.5,"effects":{"sky_color":8364543,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8364543,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:jungle",
        r#"{"has_precipitation":true,"temperature":0.95,"downfall":0.9,"effects":{"sky_color":7842047,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7842047,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:mushroom_fields",
        r#"{"has_precipitation":true,"temperature":0.9,"downfall":1.0,"effects":{"sky_color":7842047,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7842047,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:nether_wastes",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":3344392,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":3344392,"minecraft:visual/fog_color":3344392,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:old_growth_birch_forest",
        r#"{"has_precipitation":true,"temperature":0.6,"downfall":0.6,"effects":{"sky_color":8037887,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8037887,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:old_growth_pine_taiga",
        r#"{"has_precipitation":true,"temperature":0.3,"downfall":0.8,"effects":{"sky_color":8168447,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8168447,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:old_growth_spruce_taiga",
        r#"{"has_precipitation":true,"temperature":0.25,"downfall":0.8,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:plains",
        r#"{"has_precipitation":true,"temperature":0.8,"downfall":0.4,"effects":{"sky_color":7907327,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7907327,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:river",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:savanna",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:savanna_plateau",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:snowy_beach",
        r#"{"has_precipitation":true,"temperature":0.05,"downfall":0.3,"effects":{"sky_color":8364543,"fog_color":12638463,"water_color":4020182,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8364543,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:snowy_plains",
        r#"{"has_precipitation":true,"temperature":0.0,"downfall":0.5,"effects":{"sky_color":8364543,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8364543,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:snowy_taiga",
        r#"{"has_precipitation":true,"temperature":-0.5,"downfall":0.4,"effects":{"sky_color":8625919,"fog_color":12638463,"water_color":4020182,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8625919,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:sparse_jungle",
        r#"{"has_precipitation":true,"temperature":0.95,"downfall":0.8,"effects":{"sky_color":7842047,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7842047,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:stony_shore",
        r#"{"has_precipitation":true,"temperature":0.2,"downfall":0.3,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:sunflower_plains",
        r#"{"has_precipitation":true,"temperature":0.8,"downfall":0.4,"effects":{"sky_color":7907327,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7907327,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:swamp",
        r#"{"has_precipitation":true,"temperature":0.8,"downfall":0.9,"effects":{"sky_color":7907327,"fog_color":12638463,"water_color":6388580,"water_fog_color":2302743,"foliage_color":6975545,"grass_color_modifier":"swamp"},"attributes":{"minecraft:visual/sky_color":7907327,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":2302743},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:taiga",
        r#"{"has_precipitation":true,"temperature":0.25,"downfall":0.8,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:the_end",
        r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":0,"fog_color":10518688,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":0,"minecraft:visual/fog_color":722956,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:windswept_forest",
        r#"{"has_precipitation":true,"temperature":0.2,"downfall":0.3,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:windswept_gravelly_hills",
        r#"{"has_precipitation":true,"temperature":0.2,"downfall":0.3,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:windswept_hills",
        r#"{"has_precipitation":true,"temperature":0.2,"downfall":0.3,"effects":{"sky_color":8233727,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8233727,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:windswept_savanna",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:wooded_badlands",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011,"grass_color":9470285,"foliage_color":10387789},"attributes":{"minecraft:visual/sky_color":7254527,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
];

/// Additional biome JSON entries introduced between `1.9` and `1.12.2` (1 biome).
const LEGACY_BIOMES_1_12_2_ADDITIONS: &[(&str, &str)] = &[(
    "minecraft:the_void",
    r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
)];

/// Additional biome JSON entries introduced between `1.13` and `1.16.5` (15 biomes):
/// 1.13 ocean temperature variants, End outer biomes, 1.14 Bamboo Jungle, and
/// 1.16 Nether Update biomes.
const LEGACY_BIOMES_1_16_5_ADDITIONS: &[(&str, &str)] = &[
    (
        "minecraft:bamboo_jungle",
        r#"{"has_precipitation":true,"temperature":0.95,"downfall":0.9,"effects":{"sky_color":7842047,"fog_color":12638463,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":7842047,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:basalt_deltas",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":6840176,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":6840176,"minecraft:visual/fog_color":6840176,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:cold_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4020182,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:crimson_forest",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":3343107,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":3343107,"minecraft:visual/fog_color":3343107,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:deep_cold_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4020182,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:deep_frozen_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"temperature_modifier":"frozen","downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":3750089,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:deep_lukewarm_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4566514,"water_fog_color":267827},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":267827},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:end_barrens",
        r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":0,"fog_color":10518688,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":0,"minecraft:visual/fog_color":722956,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:end_highlands",
        r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":0,"fog_color":10518688,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":0,"minecraft:visual/fog_color":722956,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:end_midlands",
        r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":0,"fog_color":10518688,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":0,"minecraft:visual/fog_color":722956,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:lukewarm_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4566514,"water_fog_color":267827},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":267827},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:small_end_islands",
        r#"{"has_precipitation":false,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":0,"fog_color":10518688,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":0,"minecraft:visual/fog_color":722956,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:soul_sand_valley",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":1787717,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":1787717,"minecraft:visual/fog_color":1787717,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:warm_ocean",
        r#"{"has_precipitation":true,"temperature":0.5,"downfall":0.5,"effects":{"sky_color":8103167,"fog_color":12638463,"water_color":4445678,"water_fog_color":270131},"attributes":{"minecraft:visual/sky_color":8103167,"minecraft:visual/fog_color":12638463,"minecraft:visual/water_fog_color":270131},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
    (
        "minecraft:warped_forest",
        r#"{"has_precipitation":false,"temperature":2.0,"downfall":0.0,"effects":{"sky_color":7254527,"fog_color":1705242,"water_color":4159204,"water_fog_color":329011},"attributes":{"minecraft:visual/sky_color":1705242,"minecraft:visual/fog_color":1705242,"minecraft:visual/water_fog_color":329011},"carvers":{},"features":[],"spawners":{},"spawn_costs":{}}"#,
    ),
];

/// Returns standalone synthesized `(biome_id, json)` entries for legacy versions whose
/// Mojang client JARs contain zero `data/minecraft/worldgen/biome/*.json` files
/// (`1.8.9`, `1.12.2`, and `1.16.5`).
///
/// For `1.20.1+`, returns an empty `Vec` because those JARs ship native biome JSON files.
/// Returned entries are sorted lexicographically by biome ID.
pub fn synthesize_legacy_biomes_for_version(
    version: GameVersion,
) -> Vec<(&'static str, &'static str)> {
    let mut entries: Vec<(&'static str, &'static str)> = match version {
        GameVersion::V1_8_9 => LEGACY_BIOMES_1_8_9.to_vec(),
        GameVersion::V1_12_2 => {
            let mut v = Vec::with_capacity(
                LEGACY_BIOMES_1_8_9.len() + LEGACY_BIOMES_1_12_2_ADDITIONS.len(),
            );
            v.extend_from_slice(LEGACY_BIOMES_1_8_9);
            v.extend_from_slice(LEGACY_BIOMES_1_12_2_ADDITIONS);
            v
        }
        GameVersion::V1_16_5 => {
            let mut v = Vec::with_capacity(
                LEGACY_BIOMES_1_8_9.len()
                    + LEGACY_BIOMES_1_12_2_ADDITIONS.len()
                    + LEGACY_BIOMES_1_16_5_ADDITIONS.len(),
            );
            v.extend_from_slice(LEGACY_BIOMES_1_8_9);
            v.extend_from_slice(LEGACY_BIOMES_1_12_2_ADDITIONS);
            v.extend_from_slice(LEGACY_BIOMES_1_16_5_ADDITIONS);
            v
        }
        GameVersion::V1_20_1 | GameVersion::V1_21_4 | GameVersion::V26_3 | GameVersion::V26_4 | GameVersion::V26_4_1 => {
            return Vec::new();
        }
    };
    entries.sort_unstable_by_key(|(id, _)| *id);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dimension_type::DimensionFacts;

    #[test]
    fn profile_1_8_9_is_classic_256_without_modern_features() {
        let p = VersionWorldgenProfile::for_version(GameVersion::V1_8_9);
        assert_eq!(p.min_y, 0);
        assert_eq!(p.max_y, 256);
        assert_eq!(p.height, 256);
        assert_eq!(p.sea_level, 63);
        assert_eq!(p.bedrock_floor_y, 0);
        assert_eq!(p.section_count(), 16);
        assert!(p.contains_y(0));
        assert!(p.contains_y(255));
        assert!(!p.contains_y(-1));
        assert!(!p.contains_y(256));
        assert!(!p.generate_deepslate);
        assert!(!p.generate_copper);
        assert!(!p.generate_amethyst_geodes);
        assert!(!p.generate_dripstone_caves);
        assert!(!p.generate_lush_caves);
        assert!(!p.generate_deep_dark);
        assert!(!p.generate_nether_update_biomes);
        assert!(!p.generate_cherry_grove);
        assert!(!p.generate_pale_garden);
        assert!(!p.generate_ice_caves_26_4);
    }

    #[test]
    fn profile_1_16_5_is_256_with_nether_update_but_no_deepslate() {
        let p = VersionWorldgenProfile::for_version(GameVersion::V1_16_5);
        assert_eq!(p.min_y, 0);
        assert_eq!(p.max_y, 256);
        assert_eq!(p.height, 256);
        assert_eq!(p.bedrock_floor_y, 0);
        assert!(p.generate_nether_update_biomes);
        assert!(!p.generate_deepslate);
        assert!(!p.generate_copper);
        assert!(!p.generate_amethyst_geodes);
        assert!(!p.generate_dripstone_caves);
        assert!(!p.generate_lush_caves);
        assert!(!p.generate_deep_dark);
        assert!(!p.generate_cherry_grove);
        assert!(!p.generate_pale_garden);
        assert!(!p.generate_ice_caves_26_4);
    }

    #[test]
    fn profile_1_20_1_has_extended_height_deepslate_and_cherry_grove_only() {
        let p = VersionWorldgenProfile::for_version(GameVersion::V1_20_1);
        assert_eq!(p.min_y, -64);
        assert_eq!(p.max_y, 320);
        assert_eq!(p.height, 384);
        assert_eq!(p.bedrock_floor_y, -64);
        assert_eq!(p.section_count(), 24);
        assert!(p.contains_y(-64));
        assert!(p.contains_y(319));
        assert!(!p.contains_y(-65));
        assert!(!p.contains_y(320));
        assert!(p.generate_deepslate);
        assert!(p.generate_copper);
        assert!(p.generate_amethyst_geodes);
        assert!(p.generate_dripstone_caves);
        assert!(p.generate_lush_caves);
        assert!(p.generate_deep_dark);
        assert!(p.generate_nether_update_biomes);
        assert!(p.generate_cherry_grove);
        assert!(!p.generate_pale_garden);
        assert!(!p.generate_ice_caves_26_4);
    }

    #[test]
    fn profile_1_21_4_and_26_3_enable_pale_garden_without_ice_caves() {
        for v in [GameVersion::V1_21_4, GameVersion::V26_3] {
            let p = VersionWorldgenProfile::for_version(v);
            assert_eq!(p.min_y, -64);
            assert_eq!(p.max_y, 320);
            assert_eq!(p.height, 384);
            assert!(p.generate_deepslate);
            assert!(p.generate_cherry_grove);
            assert!(p.generate_pale_garden);
            assert!(!p.generate_ice_caves_26_4);
        }
    }

    #[test]
    fn profile_26_4_enables_ice_caves() {
        let p = VersionWorldgenProfile::for_version(GameVersion::V26_4);
        assert_eq!(p.min_y, -64);
        assert_eq!(p.max_y, 320);
        assert_eq!(p.height, 384);
        assert_eq!(p.bedrock_floor_y, -64);
        assert!(p.generate_deepslate);
        assert!(p.generate_copper);
        assert!(p.generate_amethyst_geodes);
        assert!(p.generate_dripstone_caves);
        assert!(p.generate_lush_caves);
        assert!(p.generate_deep_dark);
        assert!(p.generate_nether_update_biomes);
        assert!(p.generate_cherry_grove);
        assert!(p.generate_pale_garden);
        assert!(p.generate_ice_caves_26_4);
    }

    #[test]
    fn biome_allowlist_matches_mojang_jar_counts_and_gating() {
        let count_valid = |v: GameVersion| {
            BIOME_VERSION_TABLE
                .iter()
                .filter(|(_, id, _)| is_biome_valid_for_version(id, v))
                .count()
        };
        assert_eq!(count_valid(GameVersion::V1_8_9), 37);
        assert_eq!(count_valid(GameVersion::V1_12_2), 38);
        assert_eq!(count_valid(GameVersion::V1_16_5), 53);
        assert_eq!(count_valid(GameVersion::V1_20_1), 64);
        assert_eq!(count_valid(GameVersion::V1_21_4), 65);
        assert_eq!(count_valid(GameVersion::V26_3), 67);
        assert_eq!(count_valid(GameVersion::V26_4), 68);

        // Specific version gates
        assert!(!is_biome_valid_for_version(
            "minecraft:crimson_forest",
            GameVersion::V1_12_2
        ));
        assert!(is_biome_valid_for_version(
            "minecraft:crimson_forest",
            GameVersion::V1_16_5
        ));
        assert!(!is_biome_valid_for_version(
            "minecraft:cherry_grove",
            GameVersion::V1_16_5
        ));
        assert!(is_biome_valid_for_version(
            "minecraft:cherry_grove",
            GameVersion::V1_20_1
        ));
        assert!(!is_biome_valid_for_version(
            "minecraft:pale_garden",
            GameVersion::V1_20_1
        ));
        assert!(is_biome_valid_for_version(
            "minecraft:pale_garden",
            GameVersion::V1_21_4
        ));
        assert!(!is_biome_valid_for_version(
            "minecraft:sulfur_caves",
            GameVersion::V1_21_4
        ));
        assert!(is_biome_valid_for_version(
            "minecraft:sulfur_caves",
            GameVersion::V26_3
        ));
        assert!(!is_biome_valid_for_version(
            "minecraft:ice_caves",
            GameVersion::V26_3
        ));
        assert!(is_biome_valid_for_version(
            "minecraft:ice_caves",
            GameVersion::V26_4
        ));
        assert!(is_biome_valid_for_version("ice_caves", GameVersion::V26_4));
    }

    #[test]
    fn biome_fallbacks_always_produce_valid_biomes() {
        assert_eq!(
            fallback_biome_for_version("minecraft:ice_caves", GameVersion::V26_3),
            "minecraft:snowy_plains"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:ice_caves", GameVersion::V26_4),
            "minecraft:ice_caves"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:pale_garden", GameVersion::V1_20_1),
            "minecraft:dark_forest"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:cherry_grove", GameVersion::V1_16_5),
            "minecraft:forest"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:crimson_forest", GameVersion::V1_12_2),
            "minecraft:nether_wastes"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:crimson_forest", GameVersion::V1_8_9),
            "minecraft:nether_wastes"
        );
        assert_eq!(
            fallback_biome_for_version("minecraft:unknown_mod_biome", GameVersion::V1_8_9),
            "minecraft:plains"
        );

        // Exhaustive invariant: every known biome maps to a valid biome in every version.
        for v in GameVersion::ALL {
            for &(_, id, _) in BIOME_VERSION_TABLE {
                let mapped = fallback_biome_for_version(id, v);
                assert!(
                    is_biome_valid_for_version(mapped, v),
                    "fallback {mapped} for {id} must be valid in {v}"
                );
            }
        }
    }

    #[test]
    fn synthesized_dimension_types_parse_and_gate_height_and_sky_occluder() {
        let no_tags = |_: &str| Vec::new();
        for v in GameVersion::ALL {
            let profile = VersionWorldgenProfile::for_version(v);
            for dim in ["overworld", "the_nether", "the_end"] {
                let raw = synthesize_dimension_type_json(dim, v);
                let json: Value = serde_json::from_str(&raw).expect("valid dimension_type JSON");
                let facts = DimensionFacts::from_json(&format!("minecraft:{dim}"), &json, &no_tags)
                    .expect("DimensionFacts::from_json must accept synthesized JSON");

                let has_occluder_key = json["attributes"]
                    .as_object()
                    .expect("attributes object")
                    .contains_key("minecraft:visual/has_sky_occluder");
                assert_eq!(
                    has_occluder_key,
                    v.is_26_4_or_newer(),
                    "has_sky_occluder must only be emitted on 26.4 (got {v} / {dim})"
                );

                if dim == "overworld" {
                    assert_eq!(facts.height.min_y, profile.min_y);
                    assert_eq!(facts.height.height as u32, profile.height);
                    assert_eq!(facts.height.logical_height as u32, profile.height);
                    if v.is_26_4_or_newer() {
                        assert_eq!(
                            json["attributes"]["minecraft:visual/has_sky_occluder"],
                            json!(true)
                        );
                    }
                } else if dim == "the_nether" {
                    assert_eq!(facts.height.min_y, 0);
                    assert_eq!(facts.height.height, 256);
                    assert_eq!(facts.height.logical_height, 128);
                    if v.is_26_4_or_newer() {
                        assert_eq!(
                            json["attributes"]["minecraft:visual/has_sky_occluder"],
                            json!(false)
                        );
                    }
                } else {
                    assert_eq!(facts.height.min_y, 0);
                    assert_eq!(facts.height.height, 256);
                    assert_eq!(facts.height.logical_height, 256);
                }
            }
        }
    }

    #[test]
    fn legacy_biomes_are_synthesized_only_for_pre_1_20_and_all_parse() {
        for (v, expected_count) in [
            (GameVersion::V1_8_9, 37),
            (GameVersion::V1_12_2, 38),
            (GameVersion::V1_16_5, 53),
            (GameVersion::V1_20_1, 0),
            (GameVersion::V1_21_4, 0),
            (GameVersion::V26_3, 0),
            (GameVersion::V26_4, 0),
        ] {
            let biomes = synthesize_legacy_biomes_for_version(v);
            assert_eq!(biomes.len(), expected_count, "unexpected count for {v}");
            for (id, raw) in &biomes {
                assert!(
                    is_biome_valid_for_version(id, v),
                    "synthesized biome {id} must be valid for {v}"
                );
                let parsed: Value = serde_json::from_str(raw)
                    .unwrap_or_else(|e| panic!("invalid JSON for {id} in {v}: {e}"));
                assert!(parsed["temperature"].is_number(), "{id} needs temperature");
                assert!(parsed["downfall"].is_number(), "{id} needs downfall");
                assert!(parsed["effects"].is_object(), "{id} needs effects");
            }
        }

        // Verify 1.8.9 has classic Overworld/Nether/End but no Nether Update or Ice Caves
        let v1_8_9 = synthesize_legacy_biomes_for_version(GameVersion::V1_8_9);
        assert!(v1_8_9.iter().any(|(id, _)| *id == "minecraft:plains"));
        assert!(
            v1_8_9
                .iter()
                .any(|(id, _)| *id == "minecraft:nether_wastes")
        );
        assert!(v1_8_9.iter().any(|(id, _)| *id == "minecraft:the_end"));
        assert!(
            !v1_8_9
                .iter()
                .any(|(id, _)| *id == "minecraft:crimson_forest")
        );
        assert!(!v1_8_9.iter().any(|(id, _)| *id == "minecraft:ice_caves"));

        // Verify 1.16.5 includes Nether Update biomes
        let v1_16_5 = synthesize_legacy_biomes_for_version(GameVersion::V1_16_5);
        assert!(
            v1_16_5
                .iter()
                .any(|(id, _)| *id == "minecraft:crimson_forest")
        );
        assert!(
            v1_16_5
                .iter()
                .any(|(id, _)| *id == "minecraft:warped_forest")
        );
        assert!(
            v1_16_5
                .iter()
                .any(|(id, _)| *id == "minecraft:soul_sand_valley")
        );
        assert!(
            v1_16_5
                .iter()
                .any(|(id, _)| *id == "minecraft:basalt_deltas")
        );
        assert!(
            !v1_16_5
                .iter()
                .any(|(id, _)| *id == "minecraft:cherry_grove")
        );
    }
}
