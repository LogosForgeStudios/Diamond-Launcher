use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use wasmi::{Caller, Extern, Linker};
use super::dmod::DmodHostState;

#[derive(Clone, Debug)]
pub struct ParityEntitySnapshot {
    pub entity_id: i32,
    pub is_player: bool,
    pub is_local: bool,
    pub entity_type: String,
    pub name: String,
    pub uuid: [u8; 16],
    pub pos: [f64; 3],
    pub prev_pos: [f64; 3],
    pub vel: [f64; 3],
    pub rot: [f32; 2],
    pub prev_rot: [f32; 2],
    pub dimensions: [f32; 2],
    pub health: f32,
    pub max_health: f32,
    pub absorption: f32,
    pub armor: i32,
    pub flags: u32,
    pub has_nametag: bool,
    pub equipment: HashMap<i32, String>,
    pub equipment_components: HashMap<(i32, String), String>,
    pub effects_json: String,
    pub attributes: HashMap<String, f64>,
    pub sync_data: HashMap<String, String>,
    pub dimension: String,
    pub team_name: String,
    pub team_color: u32,
}

impl Default for ParityEntitySnapshot {
    fn default() -> Self {
        Self {
            entity_id: 0,
            is_player: false,
            is_local: false,
            entity_type: String::from("minecraft:player"),
            name: String::new(),
            uuid: [0u8; 16],
            pos: [0.0; 3],
            prev_pos: [0.0; 3],
            vel: [0.0; 3],
            rot: [0.0; 2],
            prev_rot: [0.0; 2],
            dimensions: [0.6, 1.8],
            health: 20.0,
            max_health: 20.0,
            absorption: 0.0,
            armor: 0,
            flags: 1 << 8,
            has_nametag: false,
            equipment: HashMap::new(),
            equipment_components: HashMap::new(),
            effects_json: String::from("[]"),
            attributes: HashMap::new(),
            sync_data: HashMap::new(),
            dimension: String::from("minecraft:overworld"),
            team_name: String::new(),
            team_color: 0xFFFF_FFFF,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ParityTitlePacket {
    pub title: String,
    pub subtitle: String,
    pub fade_in: i32,
    pub stay: i32,
    pub fade_out: i32,
}

#[derive(Clone, Debug)]
pub struct ParityHudItem {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub item_id: String,
    pub count: i32,
}

#[derive(Clone, Debug)]
pub struct ParityHudGradient {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub top_argb: u32,
    pub bottom_argb: u32,
}

#[derive(Clone, Debug)]
pub struct ParityHudTextureUv {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
    pub path: String,
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct ParityHudNineSlice {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub border: f32,
    pub path: String,
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct ParityWorldSprite {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ox_px: f32,
    pub oy_px: f32,
    pub w_px: f32,
    pub h_px: f32,
    pub scale: f32,
    pub depth_test: bool,
    pub name: String,
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct ParityWorldQuad {
    pub verts: [f32; 20],
    pub texture: String,
    pub render_layer: i32,
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct ParityKeybindV2 {
    pub id: String,
    pub name: String,
    pub category: String,
    pub default_sdl_key: i32,
    pub context_mask: u32,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ParitySettingField {
    pub id: i32,
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: String,
    pub default: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
}

#[derive(Clone, Debug)]
pub struct DmodParityState {
    pub named_event_priorities: HashMap<String, i32>,
    pub permissions: HashMap<(i32, String), bool>,
    pub entity_op_levels: HashMap<i32, i32>,
    pub crash_report_sections: Vec<(String, String)>,
    pub environment_side: i32,
    pub minecraft_version: String,
    pub launcher_version: String,
    pub gametest_blocks: HashMap<(i32, i32, i32), String>,
    pub gametest_entities: Vec<(i32, String, [f64; 3])>,
    pub gametest_status: Option<Result<(), String>>,
    pub gametest_next_entity_id: i32,

    pub local_player_id: i32,
    pub entities: HashMap<i32, ParityEntitySnapshot>,
    pub pending_dimension_teleports: Vec<(i32, String, [f64; 3], [f32; 2])>,
    pub custom_dimensions: HashMap<String, String>,
    pub scoreboard_slots: HashMap<i32, String>,
    pub scoreboard_scores: HashMap<(i32, i32), i32>,
    pub tab_players: Vec<String>,
    pub pending_titles: Vec<ParityTitlePacket>,

    pub block_states: HashMap<(i32, i32, i32), serde_json::Value>,
    pub block_content_rules: Vec<(i32, String, String)>,
    pub block_transformers: HashMap<String, Vec<String>>,
    pub poi_types: HashMap<String, String>,
    pub villager_professions: HashMap<String, String>,
    pub villager_trades: HashMap<(String, i32), Vec<String>>,
    pub block_entity_registry: HashMap<String, (String, u32)>,
    pub block_entity_kv: HashMap<(i32, i32, i32), HashMap<String, String>>,
    pub dirty_block_entities: HashMap<(i32, i32, i32), bool>,
    pub block_entity_render_data: HashMap<(i32, i32, i32), String>,
    pub block_capabilities: HashMap<String, HashSet<i32>>,
    pub pos_capabilities: HashMap<(i32, i32, i32, i32), HashSet<i32>>,
    pub item_storages: HashMap<(i32, i32, i32, i32), Vec<(String, i32)>>,
    pub fluid_storages: HashMap<(i32, i32, i32, i32), (String, i64, i64)>,
    pub energy_storages: HashMap<(i32, i32, i32, i32), (i64, i64)>,

    pub armor_materials: HashMap<String, String>,
    pub tool_tiers: HashMap<String, String>,
    pub creative_tab_relative_items: Vec<(String, String, i32, String)>,
    pub recipe_types: HashSet<String>,
    pub custom_ingredients: HashSet<String>,
    pub pending_loot_drops: Vec<String>,
    pub advancement_triggers: HashSet<String>,
    pub fired_advancement_triggers: Vec<(i32, String, String)>,
    pub enchantment_effect_components: HashMap<String, i32>,
    pub biome_added_features: Vec<(String, i32, String)>,
    pub biome_removed_features: Vec<(String, i32, String)>,
    pub biome_spawns: Vec<(String, String)>,
    pub dimension_attributes: HashMap<String, String>,
    pub dynamic_registries: HashMap<String, Vec<(String, String)>>,
    pub data_maps: HashMap<(String, String), HashMap<String, serde_json::Value>>,
    pub convention_tags: HashMap<(String, String), HashSet<String>>,
    pub resource_conditions: HashSet<String>,
    pub gamerules: HashMap<String, (i32, i32)>,

    pub hud_layers_v2: Vec<(i32, String, i32, i32)>,
    pub next_hud_layer_handle: i32,
    pub vanilla_hud_visible: HashMap<i32, bool>,
    pub hud_items: Vec<ParityHudItem>,
    pub hud_gradients: Vec<ParityHudGradient>,
    pub hud_textures_uv: Vec<ParityHudTextureUv>,
    pub hud_nine_slices: Vec<ParityHudNineSlice>,
    pub world_sprites: Vec<ParityWorldSprite>,
    pub world_quads: Vec<ParityWorldQuad>,
    pub hand_poses: HashMap<i32, [f32; 7]>,
    pub arm_poses: HashMap<i32, [f32; 7]>,
    pub item_poses: HashMap<i32, [f32; 7]>,
    pub hand_overrides: HashMap<i32, i32>,
    pub camera_view_proj: [f32; 16],
    pub block_colors: HashMap<(String, i32), u32>,
    pub item_colors: HashMap<(String, i32), u32>,
    pub fluid_renderers: HashMap<String, (String, String, u32)>,
    pub model_overrides: HashMap<String, String>,
    pub named_post_shaders: HashMap<String, (String, i32, i32)>,

    pub opened_menus: Vec<(i32, String, String)>,
    pub active_custom_screen: Option<(i32, String)>,
    pub keybinds_v2: Vec<ParityKeybindV2>,
    pub touch_buttons: Vec<(String, String, String)>,
    pub setting_toggles: HashMap<i32, (String, bool)>,
    pub setting_sliders: HashMap<i32, (String, f32, f32, f32, f32)>,
    pub setting_dropdowns: HashMap<i32, (String, String, i32)>,
    pub setting_colors: HashMap<i32, (String, u32)>,
    pub setting_texts: HashMap<i32, (String, String)>,
    pub runtime_settings: Vec<ParitySettingField>,
    pub runtime_pages: Vec<ParitySettingsPage>,
    pub game_dir: Option<PathBuf>,
    pub command_trees: Vec<(i32, String)>,
    pub command_suggestions: Vec<String>,
    pub config_channels: HashMap<String, (bool, i32)>,
    pub pending_tracking_payloads: Vec<(i32, String, Vec<u8>)>,
    pub entity_attachments: HashMap<(i32, String), (String, u32)>,
    pub chunk_attachments: HashMap<(i32, i32, String), String>,
    pub saved_data: HashMap<(i32, String), String>,
    pub active_sound_instances: HashMap<i32, String>,
    pub stopped_sound_instances: Vec<i32>,
    pub next_sound_handle: i32,
}

fn build_builtin_convention_tags() -> HashMap<(String, String), HashSet<String>> {
    let mut tags: HashMap<(String, String), HashSet<String>> = HashMap::new();
    let entries: &[(&str, &str, &[&str])] = &[
        ("minecraft:block", "c:ores", &[
            "minecraft:coal_ore", "minecraft:deepslate_coal_ore",
            "minecraft:iron_ore", "minecraft:deepslate_iron_ore",
            "minecraft:copper_ore", "minecraft:deepslate_copper_ore",
            "minecraft:gold_ore", "minecraft:deepslate_gold_ore",
            "minecraft:redstone_ore", "minecraft:deepslate_redstone_ore",
            "minecraft:emerald_ore", "minecraft:deepslate_emerald_ore",
            "minecraft:lapis_ore", "minecraft:deepslate_lapis_ore",
            "minecraft:diamond_ore", "minecraft:deepslate_diamond_ore",
            "minecraft:nether_gold_ore", "minecraft:nether_quartz_ore",
            "minecraft:ancient_debris",
        ]),
        ("minecraft:item", "c:ores", &[
            "minecraft:coal_ore", "minecraft:deepslate_coal_ore",
            "minecraft:iron_ore", "minecraft:deepslate_iron_ore",
            "minecraft:copper_ore", "minecraft:deepslate_copper_ore",
            "minecraft:gold_ore", "minecraft:deepslate_gold_ore",
            "minecraft:redstone_ore", "minecraft:deepslate_redstone_ore",
            "minecraft:emerald_ore", "minecraft:deepslate_emerald_ore",
            "minecraft:lapis_ore", "minecraft:deepslate_lapis_ore",
            "minecraft:diamond_ore", "minecraft:deepslate_diamond_ore",
            "minecraft:nether_gold_ore", "minecraft:nether_quartz_ore",
            "minecraft:ancient_debris",
        ]),
        ("minecraft:item", "c:ingots", &[
            "minecraft:iron_ingot", "minecraft:copper_ingot",
            "minecraft:gold_ingot", "minecraft:netherite_ingot",
        ]),
        ("minecraft:item", "c:raw_materials", &[
            "minecraft:raw_iron", "minecraft:raw_copper", "minecraft:raw_gold",
        ]),
        ("minecraft:item", "c:tools", &[
            "minecraft:wooden_pickaxe", "minecraft:stone_pickaxe", "minecraft:iron_pickaxe",
            "minecraft:golden_pickaxe", "minecraft:diamond_pickaxe", "minecraft:netherite_pickaxe",
            "minecraft:wooden_axe", "minecraft:stone_axe", "minecraft:iron_axe",
            "minecraft:golden_axe", "minecraft:diamond_axe", "minecraft:netherite_axe",
            "minecraft:wooden_shovel", "minecraft:stone_shovel", "minecraft:iron_shovel",
            "minecraft:golden_shovel", "minecraft:diamond_shovel", "minecraft:netherite_shovel",
            "minecraft:wooden_hoe", "minecraft:stone_hoe", "minecraft:iron_hoe",
            "minecraft:golden_hoe", "minecraft:diamond_hoe", "minecraft:netherite_hoe",
            "minecraft:wooden_sword", "minecraft:stone_sword", "minecraft:iron_sword",
            "minecraft:golden_sword", "minecraft:diamond_sword", "minecraft:netherite_sword",
            "minecraft:shears", "minecraft:flint_and_steel", "minecraft:fishing_rod",
            "minecraft:bow", "minecraft:crossbow", "minecraft:trident", "minecraft:mace",
        ]),
        ("minecraft:item", "c:foods", &[
            "minecraft:apple", "minecraft:golden_apple", "minecraft:enchanted_golden_apple",
            "minecraft:bread", "minecraft:cooked_beef", "minecraft:cooked_porkchop",
            "minecraft:cooked_chicken", "minecraft:cooked_mutton", "minecraft:cooked_rabbit",
            "minecraft:cooked_cod", "minecraft:cooked_salmon", "minecraft:baked_potato",
            "minecraft:carrot", "minecraft:golden_carrot", "minecraft:melon_slice",
            "minecraft:sweet_berries", "minecraft:glow_berries", "minecraft:pumpkin_pie",
            "minecraft:cookie", "minecraft:cake", "minecraft:honey_bottle",
        ]),
        ("minecraft:item", "c:dyes", &[
            "minecraft:white_dye", "minecraft:orange_dye", "minecraft:magenta_dye",
            "minecraft:light_blue_dye", "minecraft:yellow_dye", "minecraft:lime_dye",
            "minecraft:pink_dye", "minecraft:gray_dye", "minecraft:light_gray_dye",
            "minecraft:cyan_dye", "minecraft:purple_dye", "minecraft:blue_dye",
            "minecraft:brown_dye", "minecraft:green_dye", "minecraft:red_dye",
            "minecraft:black_dye",
        ]),
        ("minecraft:block", "c:glass_blocks", &[
            "minecraft:glass", "minecraft:tinted_glass",
            "minecraft:white_stained_glass", "minecraft:orange_stained_glass",
            "minecraft:magenta_stained_glass", "minecraft:light_blue_stained_glass",
            "minecraft:yellow_stained_glass", "minecraft:lime_stained_glass",
            "minecraft:pink_stained_glass", "minecraft:gray_stained_glass",
            "minecraft:light_gray_stained_glass", "minecraft:cyan_stained_glass",
            "minecraft:purple_stained_glass", "minecraft:blue_stained_glass",
            "minecraft:brown_stained_glass", "minecraft:green_stained_glass",
            "minecraft:red_stained_glass", "minecraft:black_stained_glass",
        ]),
        ("minecraft:item", "c:glass_blocks", &[
            "minecraft:glass", "minecraft:tinted_glass",
            "minecraft:white_stained_glass", "minecraft:orange_stained_glass",
            "minecraft:magenta_stained_glass", "minecraft:light_blue_stained_glass",
            "minecraft:yellow_stained_glass", "minecraft:lime_stained_glass",
            "minecraft:pink_stained_glass", "minecraft:gray_stained_glass",
            "minecraft:light_gray_stained_glass", "minecraft:cyan_stained_glass",
            "minecraft:purple_stained_glass", "minecraft:blue_stained_glass",
            "minecraft:brown_stained_glass", "minecraft:green_stained_glass",
            "minecraft:red_stained_glass", "minecraft:black_stained_glass",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_forest", &[
            "minecraft:forest", "minecraft:flower_forest", "minecraft:birch_forest",
            "minecraft:old_growth_birch_forest", "minecraft:dark_forest",
            "minecraft:pale_garden", "minecraft:grove",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_plains", &[
            "minecraft:plains", "minecraft:sunflower_plains", "minecraft:snowy_plains",
            "minecraft:meadow",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_desert", &[
            "minecraft:desert", "minecraft:badlands", "minecraft:eroded_badlands",
            "minecraft:wooded_badlands",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_mountain", &[
            "minecraft:windswept_hills", "minecraft:windswept_gravelly_hills",
            "minecraft:windswept_forest", "minecraft:jagged_peaks",
            "minecraft:frozen_peaks", "minecraft:stony_peaks", "minecraft:snowy_slopes",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_ocean", &[
            "minecraft:ocean", "minecraft:deep_ocean", "minecraft:warm_ocean",
            "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
            "minecraft:cold_ocean", "minecraft:deep_cold_ocean",
            "minecraft:frozen_ocean", "minecraft:deep_frozen_ocean",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_nether", &[
            "minecraft:nether_wastes", "minecraft:soul_sand_valley",
            "minecraft:crimson_forest", "minecraft:warped_forest",
            "minecraft:basalt_deltas",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_end", &[
            "minecraft:the_end", "minecraft:end_highlands", "minecraft:end_midlands",
            "minecraft:small_end_islands", "minecraft:end_barrens",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_cold", &[
            "minecraft:snowy_plains", "minecraft:ice_spikes", "minecraft:snowy_taiga",
            "minecraft:frozen_river", "minecraft:snowy_beach", "minecraft:frozen_peaks",
            "minecraft:jagged_peaks", "minecraft:snowy_slopes", "minecraft:grove",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_hot", &[
            "minecraft:desert", "minecraft:savanna", "minecraft:savanna_plateau",
            "minecraft:windswept_savanna", "minecraft:badlands", "minecraft:eroded_badlands",
            "minecraft:wooded_badlands", "minecraft:jungle", "minecraft:sparse_jungle",
            "minecraft:bamboo_jungle", "minecraft:nether_wastes", "minecraft:basalt_deltas",
        ]),
        ("minecraft:worldgen/biome", "c:biomes/is_wet", &[
            "minecraft:swamp", "minecraft:mangrove_swamp", "minecraft:jungle",
            "minecraft:sparse_jungle", "minecraft:bamboo_jungle", "minecraft:lush_caves",
        ]),
    ];
    for (reg, tag, items) in entries {
        let set: HashSet<String> = items.iter().map(|s| (*s).to_string()).collect();
        tags.insert(((*reg).to_string(), (*tag).to_string()), set);
    }
    tags
}

fn build_default_gamerules() -> HashMap<String, (i32, i32)> {
    let mut rules = HashMap::new();
    let defaults: &[(&str, i32, i32)] = &[
        ("doDaylightCycle", 0, 1),
        ("doWeatherCycle", 0, 1),
        ("keepInventory", 0, 0),
        ("mobGriefing", 0, 1),
        ("doFireTick", 0, 1),
        ("doMobSpawning", 0, 1),
        ("naturalRegeneration", 0, 1),
        ("randomTickSpeed", 1, 3),
        ("fallDamage", 0, 1),
        ("fireDamage", 0, 1),
        ("drowningDamage", 0, 1),
        ("pvp", 0, 1),
    ];
    for &(id, kind, val) in defaults {
        rules.insert(id.to_string(), (kind, val));
    }
    rules
}

impl Default for DmodParityState {
    fn default() -> Self {
        Self {
            named_event_priorities: HashMap::new(),
            permissions: HashMap::new(),
            entity_op_levels: HashMap::new(),
            crash_report_sections: Vec::new(),
            environment_side: 0,
            minecraft_version: String::from(crate::entry::active_game_version().version_name()),
            launcher_version: std::env::var("HORIZON_LAUNCHER_VERSION")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| String::from(env!("CARGO_PKG_VERSION"))),
            gametest_blocks: HashMap::new(),
            gametest_entities: Vec::new(),
            gametest_status: None,
            gametest_next_entity_id: 10_000,

            local_player_id: 0,
            entities: HashMap::new(),
            pending_dimension_teleports: Vec::new(),
            custom_dimensions: HashMap::new(),
            scoreboard_slots: HashMap::new(),
            scoreboard_scores: HashMap::new(),
            tab_players: Vec::new(),
            pending_titles: Vec::new(),

            block_states: HashMap::new(),
            block_content_rules: Vec::new(),
            block_transformers: HashMap::new(),
            poi_types: HashMap::new(),
            villager_professions: HashMap::new(),
            villager_trades: HashMap::new(),
            block_entity_registry: HashMap::new(),
            block_entity_kv: HashMap::new(),
            dirty_block_entities: HashMap::new(),
            block_entity_render_data: HashMap::new(),
            block_capabilities: HashMap::new(),
            pos_capabilities: HashMap::new(),
            item_storages: HashMap::new(),
            fluid_storages: HashMap::new(),
            energy_storages: HashMap::new(),

            armor_materials: HashMap::new(),
            tool_tiers: HashMap::new(),
            creative_tab_relative_items: Vec::new(),
            recipe_types: HashSet::new(),
            custom_ingredients: HashSet::new(),
            pending_loot_drops: Vec::new(),
            advancement_triggers: HashSet::new(),
            fired_advancement_triggers: Vec::new(),
            enchantment_effect_components: HashMap::new(),
            biome_added_features: Vec::new(),
            biome_removed_features: Vec::new(),
            biome_spawns: Vec::new(),
            dimension_attributes: HashMap::new(),
            dynamic_registries: HashMap::new(),
            data_maps: HashMap::new(),
            convention_tags: build_builtin_convention_tags(),
            resource_conditions: HashSet::new(),
            gamerules: build_default_gamerules(),

            hud_layers_v2: Vec::new(),
            next_hud_layer_handle: 1,
            vanilla_hud_visible: HashMap::new(),
            hud_items: Vec::new(),
            hud_gradients: Vec::new(),
            hud_textures_uv: Vec::new(),
            hud_nine_slices: Vec::new(),
            world_sprites: Vec::new(),
            world_quads: Vec::new(),
            hand_poses: HashMap::new(),
            arm_poses: HashMap::new(),
            item_poses: HashMap::new(),
            hand_overrides: HashMap::new(),
            camera_view_proj: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            block_colors: HashMap::new(),
            item_colors: HashMap::new(),
            fluid_renderers: HashMap::new(),
            model_overrides: HashMap::new(),
            named_post_shaders: HashMap::new(),

            opened_menus: Vec::new(),
            active_custom_screen: None,
            keybinds_v2: Vec::new(),
            touch_buttons: Vec::new(),
            setting_toggles: HashMap::new(),
            setting_sliders: HashMap::new(),
            setting_dropdowns: HashMap::new(),
            setting_colors: HashMap::new(),
            setting_texts: HashMap::new(),
            runtime_settings: Vec::new(),
            runtime_pages: Vec::new(),
            game_dir: None,
            command_trees: Vec::new(),
            command_suggestions: Vec::new(),
            config_channels: HashMap::new(),
            pending_tracking_payloads: Vec::new(),
            entity_attachments: HashMap::new(),
            chunk_attachments: HashMap::new(),
            saved_data: HashMap::new(),
            active_sound_instances: HashMap::new(),
            stopped_sound_instances: Vec::new(),
            next_sound_handle: 1,
        }
    }
}

fn read_str(caller: &mut Caller<'_, DmodHostState>, ptr: i32, len: i32) -> Option<String> {
    if ptr <= 0 || len <= 0 || len > 1_048_576 {
        return None;
    }
    let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
        return None;
    };
    let mut buf = vec![0u8; len as usize];
    mem.read(&*caller, ptr as usize, &mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn read_bytes(caller: &mut Caller<'_, DmodHostState>, ptr: i32, len: i32) -> Option<Vec<u8>> {
    if ptr <= 0 || len < 0 || len > 4_194_304 {
        return None;
    }
    if len == 0 {
        return Some(Vec::new());
    }
    let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
        return None;
    };
    let mut buf = vec![0u8; len as usize];
    mem.read(&*caller, ptr as usize, &mut buf).ok()?;
    Some(buf)
}

fn write_bytes(caller: &mut Caller<'_, DmodHostState>, ptr: i32, cap: i32, data: &[u8]) -> i32 {
    if ptr <= 0 || cap <= 0 || data.is_empty() {
        return 0;
    }
    let n = data.len().min(cap as usize);
    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
        if mem.write(caller, ptr as usize, &data[..n]).is_ok() {
            return n as i32;
        }
    }
    0
}

fn write_raw(caller: &mut Caller<'_, DmodHostState>, ptr: i32, data: &[u8]) -> bool {
    if ptr <= 0 || data.is_empty() {
        return false;
    }
    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
        return mem.write(caller, ptr as usize, data).is_ok();
    }
    false
}

fn normalize_registry(reg: &str) -> String {
    let trimmed = reg.trim();
    if trimmed.contains(':') {
        trimmed.to_string()
    } else {
        format!("minecraft:{trimmed}")
    }
}

fn normalize_tag(tag: &str) -> String {
    tag.trim().trim_start_matches('#').to_string()
}

fn resolve_entity(state: &DmodHostState, entity_id: i32) -> Option<ParityEntitySnapshot> {
    if let Some(e) = state.parity.entities.get(&entity_id) {
        return Some(e.clone());
    }
    if entity_id == state.parity.local_player_id {
        let mut e = ParityEntitySnapshot::default();
        e.entity_id = entity_id;
        e.is_player = true;
        e.is_local = true;
        e.entity_type = String::from("minecraft:player");
        e.name = String::from("Player");
        e.pos = state.player_pos;
        e.prev_pos = state.player_pos;
        e.vel = state.player_vel;
        e.rot = state.player_rot;
        e.prev_rot = state.player_rot;
        e.health = state.player_hp;
        e.max_health = state.player_max_hp;
        e.absorption = state.player_absorption;
        e.armor = state.player_armor;
        e.flags = state.player_flags as u32;
        e.dimension = match state.dimension {
            -1 => String::from("minecraft:the_nether"),
            1 => String::from("minecraft:the_end"),
            _ => String::from("minecraft:overworld"),
        };
        return Some(e);
    }
    None
}

fn tx_valid(state: &DmodHostState, tx_id: i32) -> bool {
    tx_id <= 0 || state.active_txs.contains(&tx_id)
}

pub fn sanitize_mod_id(mod_id: &str) -> String {
    let cleaned: String = mod_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        String::from("mod")
    } else {
        cleaned
    }
}

fn parse_dropdown_options(raw: &str) -> Vec<String> {
    if let Ok(vals) = serde_json::from_str::<Vec<serde_json::Value>>(raw) {
        return vals
            .into_iter()
            .filter_map(|v| match v {
                serde_json::Value::String(s) => {
                    let t = s.trim().to_string();
                    if t.is_empty() { None } else { Some(t) }
                }
                serde_json::Value::Null => None,
                other => Some(other.to_string()),
            })
            .collect();
    }
    raw.split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ParitySettingsPage {
    pub id: String,
    pub title: String,
    pub icon: String,
}

pub fn persist_runtime_schema(state: &DmodHostState) {
    if state.mod_id.is_empty()
        || (state.parity.runtime_settings.is_empty() && state.parity.runtime_pages.is_empty())
    {
        return;
    }
    let game_dir = state.parity.game_dir.clone().or_else(|| {
        state
            .config_file
            .as_ref()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
    });
    let Some(dir) = game_dir else {
        return;
    };
    let safe_id = sanitize_mod_id(&state.mod_id);
    let payload = serde_json::json!({
        "mod_id": state.mod_id,
        "fields": state.parity.runtime_settings,
        "pages": state.parity.runtime_pages,
    });
    let Ok(serialized) = serde_json::to_string_pretty(&payload) else {
        return;
    };
    let targets = [
        (dir.join("config"), format!("{safe_id}.runtime_schema.json")),
        (dir.join("diamond-mod-configs"), format!("{safe_id}.runtime_schema.json")),
        (dir.join("diamond-mod-kv"), format!("{safe_id}_runtime_schema.json")),
    ];
    for (target_dir, file_name) in targets {
        if std::fs::create_dir_all(&target_dir).is_ok() {
            let target_file = target_dir.join(&file_name);
            let tmp_file = target_dir.join(format!("{file_name}.tmp"));
            if std::fs::write(&tmp_file, &serialized).is_ok() {
                if std::fs::rename(&tmp_file, &target_file).is_err() {
                    let _ = std::fs::write(&target_file, &serialized);
                    let _ = std::fs::remove_file(&tmp_file);
                }
            }
        }
    }
}

pub fn record_runtime_settings_page(state: &mut DmodHostState, page: ParitySettingsPage) {
    if let Some(existing) = state
        .parity
        .runtime_pages
        .iter_mut()
        .find(|p| p.id == page.id)
    {
        *existing = page;
    } else {
        state.parity.runtime_pages.push(page);
    }
    persist_runtime_schema(state);
}

pub fn record_runtime_setting_field(state: &mut DmodHostState, field: ParitySettingField) {
    if let Some(existing) = state
        .parity
        .runtime_settings
        .iter_mut()
        .find(|f| (f.id == field.id && f.field_type == field.field_type) || f.key == field.key)
    {
        *existing = field;
    } else {
        state.parity.runtime_settings.push(field);
    }
    persist_runtime_schema(state);
}

pub fn sync_parity_entities_from_host(state: &mut DmodHostState) {
    if !state.in_world {
        state.parity.entities.clear();
        return;
    }
    let dim = match state.dimension {
        -1 => String::from("minecraft:the_nether"),
        1 => String::from("minecraft:the_end"),
        _ => String::from("minecraft:overworld"),
    };
    let local_id = state.parity.local_player_id;
    let player_pos = state.player_pos;
    let player_vel = state.player_vel;
    let player_rot = state.player_rot;
    let player_hp = state.player_hp;
    let player_max_hp = state.player_max_hp.max(player_hp).max(1.0);
    let player_abs = state.player_absorption;
    let player_armor = state.player_armor;
    let player_flags = (state.player_flags as u32) | (1 << 8);
    {
        let local_entry = state
            .parity
            .entities
            .entry(local_id)
            .or_insert_with(|| {
                let mut e = ParityEntitySnapshot::default();
                e.entity_id = local_id;
                e.is_player = true;
                e.is_local = true;
                e.entity_type = String::from("minecraft:player");
                e.name = String::from("Player");
                e.prev_pos = player_pos;
                e.prev_rot = player_rot;
                e
            });
        local_entry.prev_pos = local_entry.pos;
        local_entry.pos = player_pos;
        local_entry.vel = player_vel;
        local_entry.prev_rot = local_entry.rot;
        local_entry.rot = player_rot;
        local_entry.health = player_hp;
        local_entry.max_health = player_max_hp;
        local_entry.absorption = player_abs;
        local_entry.armor = player_armor;
        local_entry.flags = player_flags;
        local_entry.is_player = true;
        local_entry.is_local = true;
        local_entry.dimension = dim.clone();
    }
    if let Some((nid, npos, _dist)) = state.nearest_entity {
        if nid >= 0 && nid != local_id {
            let entry = state.parity.entities.entry(nid).or_insert_with(|| {
                let mut e = ParityEntitySnapshot::default();
                e.entity_id = nid;
                e.entity_type = String::from("minecraft:living");
                e.prev_pos = npos;
                e.pos = npos;
                e
            });
            entry.prev_pos = entry.pos;
            entry.pos = npos;
            entry.flags |= 1 << 8;
            entry.dimension = dim.clone();
        }
    }
    let tid = state.targeted_entity_id;
    if tid >= 0 && tid != local_id {
        let thp = state.targeted_entity_health;
        let tname = state.targeted_entity_name.clone();
        let entry = state.parity.entities.entry(tid).or_insert_with(|| {
            let mut e = ParityEntitySnapshot::default();
            e.entity_id = tid;
            e.entity_type = String::from("minecraft:living");
            e
        });
        entry.health = thp;
        entry.max_health = entry.max_health.max(thp).max(20.0);
        entry.flags |= 1 << 8;
        entry.dimension = dim;
        if !tname.is_empty() {
            entry.name = tname;
            entry.has_nametag = true;
        }
        if entry.pos == [0.0; 3] {
            let yaw_rad = (player_rot[0] as f64).to_radians();
            let est = [
                player_pos[0] - yaw_rad.sin() * 3.0,
                player_pos[1],
                player_pos[2] + yaw_rad.cos() * 3.0,
            ];
            entry.prev_pos = est;
            entry.pos = est;
        }
    }
}

pub fn register_parity_host_functions(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    register_doc03_core_and_diagnostics(linker, module_name)?;
    register_doc04_entities_and_multiplayer(linker, module_name)?;
    register_doc05_blocks_be_and_transfer(linker, module_name)?;
    register_doc06_items_worldgen_and_tags(linker, module_name)?;
    register_doc07_rendering_and_hud(linker, module_name)?;
    register_doc08_menus_input_net_and_audio(linker, module_name)?;
    Ok(())
}

fn register_doc03_core_and_diagnostics(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "set_event_priority",
        |mut caller: Caller<'_, DmodHostState>, event_ptr: i32, event_len: i32, priority: i32| {
            if let Some(name) = read_str(&mut caller, event_ptr, event_len) {
                let clamped = priority.clamp(-200, 200);
                caller.data_mut().parity.named_event_priorities.insert(name, clamped);
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "has_permission",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, node_ptr: i32, node_len: i32, default_level: i32| -> i32 {
            let Some(node) = read_str(&mut caller, node_ptr, node_len) else {
                return if default_level <= 0 { 1 } else { 0 };
            };
            let p = &caller.data().parity;
            if let Some(&allowed) = p.permissions.get(&(entity_id, node)) {
                return if allowed { 1 } else { 0 };
            }
            let op_level = p.entity_op_levels.get(&entity_id).copied().unwrap_or(0);
            if op_level >= default_level || default_level <= 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_crash_report_section",
        |mut caller: Caller<'_, DmodHostState>, title_ptr: i32, tl: i32, body_ptr: i32, bl: i32| {
            let title = read_str(&mut caller, title_ptr, tl).unwrap_or_default();
            let body = read_str(&mut caller, body_ptr, bl).unwrap_or_default();
            if !title.is_empty() {
                let sections = &mut caller.data_mut().parity.crash_report_sections;
                if let Some(existing) = sections.iter_mut().find(|(t, _)| *t == title) {
                    existing.1 = body;
                } else {
                    sections.push((title, body));
                }
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_environment_side",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            caller.data().parity.environment_side
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_minecraft_version",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
            let v = caller.data().parity.minecraft_version.clone();
            write_bytes(&mut caller, out_ptr, out_cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_launcher_version",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
            let v = caller.data().parity.launcher_version.clone();
            write_bytes(&mut caller, out_ptr, out_cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "gametest_set_block",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, block_ptr: i32, block_len: i32| -> i32 {
            let Some(block_id) = read_str(&mut caller, block_ptr, block_len) else {
                return 0;
            };
            caller.data_mut().parity.gametest_blocks.insert((x, y, z), block_id.clone());
            caller.data_mut().local_blocks.insert((x, y, z), block_id);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "gametest_spawn_entity",
        |mut caller: Caller<'_, DmodHostState>, type_ptr: i32, type_len: i32, x: f64, y: f64, z: f64| -> i32 {
            let Some(ty) = read_str(&mut caller, type_ptr, type_len) else {
                return -1;
            };
            let p = &mut caller.data_mut().parity;
            let id = p.gametest_next_entity_id;
            p.gametest_next_entity_id = p.gametest_next_entity_id.saturating_add(1);
            p.gametest_entities.push((id, ty.clone(), [x, y, z]));
            let mut snap = ParityEntitySnapshot::default();
            snap.entity_id = id;
            snap.entity_type = ty;
            snap.pos = [x, y, z];
            snap.prev_pos = [x, y, z];
            p.entities.insert(id, snap);
            id
        },
    )?;

    linker.func_wrap(
        module_name,
        "gametest_assert_block",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, expected_ptr: i32, expected_len: i32| -> i32 {
            let Some(expected) = read_str(&mut caller, expected_ptr, expected_len) else {
                return 0;
            };
            let actual = caller
                .data()
                .parity
                .gametest_blocks
                .get(&(x, y, z))
                .or_else(|| caller.data().local_blocks.get(&(x, y, z)))
                .cloned()
                .unwrap_or_else(|| String::from("minecraft:air"));
            if actual == expected {
                1
            } else {
                caller.data_mut().parity.gametest_status = Some(Err(format!(
                    "Expected {} at ({},{},{}) but found {}",
                    expected, x, y, z, actual
                )));
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "gametest_succeed",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().parity.gametest_status = Some(Ok(()));
        },
    )?;

    linker.func_wrap(
        module_name,
        "gametest_fail",
        |mut caller: Caller<'_, DmodHostState>, msg_ptr: i32, msg_len: i32| {
            let msg = read_str(&mut caller, msg_ptr, msg_len).unwrap_or_else(|| String::from("failed"));
            caller.data_mut().parity.gametest_status = Some(Err(msg));
        },
    )?;

    linker.func_wrap(
        module_name,
        "nbt_to_json",
        |mut caller: Caller<'_, DmodHostState>, nbt_ptr: i32, len: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(raw) = read_bytes(&mut caller, nbt_ptr, len) else {
                return 0;
            };
            let json_str = if let Ok(text) = std::str::from_utf8(&raw) {
                if serde_json::from_str::<serde_json::Value>(text).is_ok() {
                    text.to_string()
                } else {
                    serde_json::json!({ "snbt": text }).to_string()
                }
            } else {
                serde_json::json!({ "raw_bytes": raw }).to_string()
            };
            write_bytes(&mut caller, out_ptr, cap, json_str.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "json_to_nbt",
        |mut caller: Caller<'_, DmodHostState>, json_ptr: i32, len: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(text) = read_str(&mut caller, json_ptr, len) else {
                return 0;
            };
            let bytes = match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(val) => {
                    if let Some(arr) = val.get("raw_bytes").and_then(|v| v.as_array()) {
                        arr.iter().filter_map(|v| v.as_u64().map(|b| b as u8)).collect::<Vec<u8>>()
                    } else if let Some(snbt) = val.get("snbt").and_then(|v| v.as_str()) {
                        snbt.as_bytes().to_vec()
                    } else {
                        val.to_string().into_bytes()
                    }
                }
                Err(_) => text.into_bytes(),
            };
            write_bytes(&mut caller, out_ptr, cap, &bytes)
        },
    )?;

    Ok(())
}

fn register_doc04_entities_and_multiplayer(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "get_nearby_player_ids",
        |mut caller: Caller<'_, DmodHostState>, radius: f32, out_ptr: i32, max_count: i32| -> i32 {
            if out_ptr <= 0 || max_count <= 0 {
                return 0;
            }
            let r2 = (radius.max(0.0) as f64).powi(2);
            let origin = caller.data().player_pos;
            let mut ids: Vec<i32> = caller
                .data()
                .parity
                .entities
                .values()
                .filter(|e| {
                    e.is_player && {
                        let dx = e.pos[0] - origin[0];
                        let dy = e.pos[1] - origin[1];
                        let dz = e.pos[2] - origin[2];
                        dx * dx + dy * dy + dz * dz <= r2
                    }
                })
                .map(|e| e.entity_id)
                .collect();
            ids.sort_unstable();
            if ids.is_empty() && caller.data().in_world {
                ids.push(caller.data().parity.local_player_id);
            }
            let count = ids.len().min(max_count as usize);
            let mut bytes = Vec::with_capacity(count * 4);
            for &id in &ids[..count] {
                bytes.extend_from_slice(&id.to_le_bytes());
            }
            if write_raw(&mut caller, out_ptr, &bytes) {
                count as i32
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_nearby_entity_ids",
        |mut caller: Caller<'_, DmodHostState>, radius: f32, filter_mask: i32, out_ptr: i32, max_count: i32| -> i32 {
            if out_ptr <= 0 || max_count <= 0 {
                return 0;
            }
            let mask = filter_mask as u32;
            let r2 = (radius.max(0.0) as f64).powi(2);
            let origin = caller.data().player_pos;
            let mut ids: Vec<i32> = caller
                .data()
                .parity
                .entities
                .values()
                .filter(|e| {
                    let dx = e.pos[0] - origin[0];
                    let dy = e.pos[1] - origin[1];
                    let dz = e.pos[2] - origin[2];
                    let in_range = dx * dx + dy * dy + dz * dz <= r2;
                    let matches_mask = mask == 0
                        || ((mask & 1) != 0 && e.is_player)
                        || ((mask & 2) != 0 && !e.is_player)
                        || ((mask & 4) != 0 && (e.flags & (1 << 8)) != 0);
                    in_range && matches_mask
                })
                .map(|e| e.entity_id)
                .collect();
            ids.sort_unstable();
            let count = ids.len().min(max_count as usize);
            let mut bytes = Vec::with_capacity(count * 4);
            for &id in &ids[..count] {
                bytes.extend_from_slice(&id.to_le_bytes());
            }
            if write_raw(&mut caller, out_ptr, &bytes) {
                count as i32
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_entity_player",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            if resolve_entity(caller.data(), entity_id).is_some_and(|e| e.is_player) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_local_player",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            if entity_id == caller.data().parity.local_player_id
                || resolve_entity(caller.data(), entity_id).is_some_and(|e| e.is_local)
            {
                1
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_type",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32, out_cap: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, out_cap, e.entity_type.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_name",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32, out_cap: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, out_cap, e.name.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_uuid",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            if write_raw(&mut caller, out_ptr, &e.uuid) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_pos",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, partial_tick: f32, out_ptr: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let t = partial_tick.clamp(0.0, 1.0) as f64;
            let x = e.prev_pos[0] + (e.pos[0] - e.prev_pos[0]) * t;
            let y = e.prev_pos[1] + (e.pos[1] - e.prev_pos[1]) * t;
            let z = e.prev_pos[2] + (e.pos[2] - e.prev_pos[2]) * t;
            let mut bytes = [0u8; 24];
            bytes[0..8].copy_from_slice(&x.to_le_bytes());
            bytes[8..16].copy_from_slice(&y.to_le_bytes());
            bytes[16..24].copy_from_slice(&z.to_le_bytes());
            if write_raw(&mut caller, out_ptr, &bytes) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_vel",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let mut bytes = [0u8; 24];
            bytes[0..8].copy_from_slice(&e.vel[0].to_le_bytes());
            bytes[8..16].copy_from_slice(&e.vel[1].to_le_bytes());
            bytes[16..24].copy_from_slice(&e.vel[2].to_le_bytes());
            if write_raw(&mut caller, out_ptr, &bytes) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_rot",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, partial_tick: f32, out_ptr: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let t = partial_tick.clamp(0.0, 1.0);
            let yaw = e.prev_rot[0] + (e.rot[0] - e.prev_rot[0]) * t;
            let pitch = e.prev_rot[1] + (e.rot[1] - e.prev_rot[1]) * t;
            let mut bytes = [0u8; 8];
            bytes[0..4].copy_from_slice(&yaw.to_le_bytes());
            bytes[4..8].copy_from_slice(&pitch.to_le_bytes());
            if write_raw(&mut caller, out_ptr, &bytes) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_dimensions",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let mut bytes = [0u8; 8];
            bytes[0..4].copy_from_slice(&e.dimensions[0].to_le_bytes());
            bytes[4..8].copy_from_slice(&e.dimensions[1].to_le_bytes());
            if write_raw(&mut caller, out_ptr, &bytes) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_health",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> f32 {
            resolve_entity(caller.data(), entity_id).map_or(0.0, |e| e.health)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_max_health",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> f32 {
            resolve_entity(caller.data(), entity_id).map_or(0.0, |e| e.max_health)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_absorption",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> f32 {
            resolve_entity(caller.data(), entity_id).map_or(0.0, |e| e.absorption)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_armor",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            resolve_entity(caller.data(), entity_id).map_or(0, |e| e.armor)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_flags",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            resolve_entity(caller.data(), entity_id).map_or(0, |e| e.flags as i32)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_equipment",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, slot: i32, out_ptr: i32, out_cap: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let Some(item) = e.equipment.get(&slot) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, out_cap, item.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_equipment_component_json",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, slot: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(key) = read_str(&mut caller, key_ptr, kl) else {
                return 0;
            };
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let Some(val) = e.equipment_components.get(&(slot, key)) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, val.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_has_armor",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            let has_piece = (2..=5).any(|s| e.equipment.get(&s).is_some_and(|v| !v.is_empty()));
            if e.armor > 0 || has_piece { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "has_entity_nametag",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            if resolve_entity(caller.data(), entity_id).is_some_and(|e| e.has_nametag) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_effects_json",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32, out_cap: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, out_cap, e.effects_json.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_entity_attribute",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, attr_ptr: i32, al: i32, value: f64| -> i32 {
            let Some(attr) = read_str(&mut caller, attr_ptr, al) else {
                return 0;
            };
            let entry = caller
                .data_mut()
                .parity
                .entities
                .entry(entity_id)
                .or_insert_with(|| {
                    let mut s = ParityEntitySnapshot::default();
                    s.entity_id = entity_id;
                    s
                });
            entry.attributes.insert(attr, value);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_attribute",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, attr_ptr: i32, al: i32| -> f64 {
            let Some(attr) = read_str(&mut caller, attr_ptr, al) else {
                return 0.0;
            };
            resolve_entity(caller.data(), entity_id)
                .and_then(|e| e.attributes.get(&attr).copied())
                .unwrap_or(0.0)
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_sync_set",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, key_ptr: i32, kl: i32, val_ptr: i32, vl: i32| -> i32 {
            let Some(key) = read_str(&mut caller, key_ptr, kl) else {
                return 0;
            };
            let val = read_str(&mut caller, val_ptr, vl).unwrap_or_default();
            let entry = caller
                .data_mut()
                .parity
                .entities
                .entry(entity_id)
                .or_insert_with(|| {
                    let mut s = ParityEntitySnapshot::default();
                    s.entity_id = entity_id;
                    s
                });
            entry.sync_data.insert(key, val);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_sync_get",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(key) = read_str(&mut caller, key_ptr, kl) else {
                return 0;
            };
            let val = caller
                .data()
                .parity
                .entities
                .get(&entity_id)
                .and_then(|e| e.sync_data.get(&key))
                .cloned();
            let Some(v) = val else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_teleport_dimension",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, dim_ptr: i32, dl: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32| -> i32 {
            let Some(dim) = read_str(&mut caller, dim_ptr, dl) else {
                return 0;
            };
            let p = &mut caller.data_mut().parity;
            p.pending_dimension_teleports.push((entity_id, dim.clone(), [x, y, z], [yaw, pitch]));
            let entry = p.entities.entry(entity_id).or_insert_with(|| {
                let mut s = ParityEntitySnapshot::default();
                s.entity_id = entity_id;
                s
            });
            entry.dimension = dim;
            entry.prev_pos = [x, y, z];
            entry.pos = [x, y, z];
            entry.prev_rot = [yaw, pitch];
            entry.rot = [yaw, pitch];
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_custom_dimension",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, dim_json_ptr: i32, jl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let json = read_str(&mut caller, dim_json_ptr, jl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.custom_dimensions.insert(id, json);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "has_scoreboard_slot",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            if caller.data().parity.scoreboard_slots.contains_key(&slot) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_scoreboard_objective_name",
        |mut caller: Caller<'_, DmodHostState>, slot: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(name) = caller.data().parity.scoreboard_slots.get(&slot).cloned() else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, name.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_scoreboard_score",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, slot: i32, out_score: i32| -> i32 {
            let Some(&score) = caller.data().parity.scoreboard_scores.get(&(entity_id, slot)) else {
                return 0;
            };
            if write_raw(&mut caller, out_score, &score.to_le_bytes()) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_team_color",
        |caller: Caller<'_, DmodHostState>, entity_id: i32| -> i32 {
            resolve_entity(caller.data(), entity_id).map_or(-1, |e| e.team_color as i32)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_entity_team_name",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(e) = resolve_entity(caller.data(), entity_id) else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, e.team_name.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_tab_player_count",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            caller.data().parity.tab_players.len() as i32
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_tab_player_info_json",
        |mut caller: Caller<'_, DmodHostState>, index: i32, out_ptr: i32, cap: i32| -> i32 {
            if index < 0 {
                return 0;
            }
            let Some(info) = caller.data().parity.tab_players.get(index as usize).cloned() else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, info.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "show_title",
        |mut caller: Caller<'_, DmodHostState>, title_ptr: i32, tl: i32, sub_ptr: i32, sl: i32, fade_in: i32, stay: i32, fade_out: i32| {
            let title = read_str(&mut caller, title_ptr, tl).unwrap_or_default();
            let subtitle = read_str(&mut caller, sub_ptr, sl).unwrap_or_default();
            caller.data_mut().parity.pending_titles.push(ParityTitlePacket {
                title,
                subtitle,
                fade_in,
                stay,
                fade_out,
            });
        },
    )?;

    Ok(())
}

fn register_doc05_blocks_be_and_transfer(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "get_block_state_json",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, out_ptr: i32, out_cap: i32| -> i32 {
            let json_str = if let Some(val) = caller.data().parity.block_states.get(&(x, y, z)) {
                val.to_string()
            } else {
                let id = caller
                    .data()
                    .local_blocks
                    .get(&(x, y, z))
                    .cloned()
                    .unwrap_or_else(|| String::from("minecraft:air"));
                serde_json::json!({ "id": id, "properties": {} }).to_string()
            };
            write_bytes(&mut caller, out_ptr, out_cap, json_str.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_block_state_json",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, state_ptr: i32, state_len: i32| -> i32 {
            let Some(raw) = read_str(&mut caller, state_ptr, state_len) else {
                return 0;
            };
            let val: serde_json::Value = match serde_json::from_str(&raw) {
                Ok(v) => v,
                Err(_) => serde_json::json!({ "id": raw, "properties": {} }),
            };
            if let Some(id) = val.get("id").and_then(|v| v.as_str()) {
                caller.data_mut().local_blocks.insert((x, y, z), id.to_string());
            }
            caller.data_mut().parity.block_states.insert((x, y, z), val);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_block_property",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, prop_ptr: i32, pl: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(prop) = read_str(&mut caller, prop_ptr, pl) else {
                return 0;
            };
            let found = caller
                .data()
                .parity
                .block_states
                .get(&(x, y, z))
                .and_then(|v| v.get("properties"))
                .and_then(|props| props.get(&prop))
                .map(|v| match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                });
            let Some(s) = found else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, s.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_block_property",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, prop_ptr: i32, pl: i32, val_ptr: i32, vl: i32| -> i32 {
            let Some(prop) = read_str(&mut caller, prop_ptr, pl) else {
                return 0;
            };
            let val = read_str(&mut caller, val_ptr, vl).unwrap_or_default();
            let fallback_id = caller
                .data()
                .local_blocks
                .get(&(x, y, z))
                .cloned()
                .unwrap_or_else(|| String::from("minecraft:air"));
            let entry = caller
                .data_mut()
                .parity
                .block_states
                .entry((x, y, z))
                .or_insert_with(|| serde_json::json!({ "id": fallback_id, "properties": {} }));
            if !entry.get("properties").is_some_and(|v| v.is_object()) {
                entry["properties"] = serde_json::json!({});
            }
            if let Some(obj) = entry.get_mut("properties").and_then(|v| v.as_object_mut()) {
                obj.insert(prop, serde_json::Value::String(val));
                return 1;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_block_content_rule",
        |mut caller: Caller<'_, DmodHostState>, kind: i32, block_ptr: i32, bl: i32, params_json: i32, pl: i32| -> i32 {
            let Some(block_id) = read_str(&mut caller, block_ptr, bl) else {
                return 0;
            };
            let params = read_str(&mut caller, params_json, pl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.block_content_rules.push((kind, block_id, params));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "modify_block_transformer",
        |mut caller: Caller<'_, DmodHostState>, transformer_ptr: i32, tl: i32, entry_json: i32, el: i32| -> i32 {
            let Some(transformer) = read_str(&mut caller, transformer_ptr, tl) else {
                return 0;
            };
            let entry = read_str(&mut caller, entry_json, el).unwrap_or_else(|| String::from("{}"));
            caller
                .data_mut()
                .parity
                .block_transformers
                .entry(transformer)
                .or_default()
                .push(entry);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_poi_type",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, spec_json: i32, sl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let spec = read_str(&mut caller, spec_json, sl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.poi_types.insert(id, spec);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_villager_profession",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, spec_json: i32, sl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let spec = read_str(&mut caller, spec_json, sl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.villager_professions.insert(id, spec);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_villager_trade",
        |mut caller: Caller<'_, DmodHostState>, prof_ptr: i32, pl: i32, level: i32, trade_json: i32, tl: i32| -> i32 {
            let Some(prof) = read_str(&mut caller, prof_ptr, pl) else {
                return 0;
            };
            let trade = read_str(&mut caller, trade_json, tl).unwrap_or_else(|| String::from("{}"));
            caller
                .data_mut()
                .parity
                .villager_trades
                .entry((prof, level))
                .or_default()
                .push(trade);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_block_entity",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, blocks_json: i32, bl: i32, flags: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let blocks = read_str(&mut caller, blocks_json, bl).unwrap_or_else(|| String::from("[]"));
            caller.data_mut().block_entity_types.insert(id.clone(), blocks.clone());
            caller.data_mut().parity.block_entity_registry.insert(id, (blocks, flags as u32));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_exists",
        |caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32| -> i32 {
            let pos = (x, y, z);
            if caller.data().block_entities.contains_key(&pos)
                || caller.data().parity.block_entity_kv.contains_key(&pos)
            {
                1
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_get_type",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some((ty, _)) = caller.data().block_entities.get(&(x, y, z)).cloned() else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, ty.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_get_data",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, key_ptr: i32, kl: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(key) = read_str(&mut caller, key_ptr, kl) else {
                return 0;
            };
            let val = caller
                .data()
                .parity
                .block_entity_kv
                .get(&(x, y, z))
                .and_then(|m| m.get(&key))
                .cloned();
            let Some(v) = val else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_set_data",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, key_ptr: i32, kl: i32, val_ptr: i32, vl: i32| -> i32 {
            let Some(key) = read_str(&mut caller, key_ptr, kl) else {
                return 0;
            };
            let val = read_str(&mut caller, val_ptr, vl).unwrap_or_default();
            caller
                .data_mut()
                .parity
                .block_entity_kv
                .entry((x, y, z))
                .or_default()
                .insert(key, val);
            caller
                .data_mut()
                .block_entities
                .entry((x, y, z))
                .or_insert_with(|| (String::from("diamond:custom_be"), Vec::new()));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_mark_dirty",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, sync_to_clients: i32| {
            caller.data_mut().parity.dirty_block_entities.insert((x, y, z), sync_to_clients != 0);
        },
    )?;

    linker.func_wrap(
        module_name,
        "be_get_render_data",
        |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, out_ptr: i32, cap: i32| -> i32 {
            let data = if let Some(s) = caller.data().parity.block_entity_render_data.get(&(x, y, z)) {
                s.clone()
            } else if let Some(kv) = caller.data().parity.block_entity_kv.get(&(x, y, z)) {
                serde_json::to_string(kv).unwrap_or_else(|_| String::from("{}"))
            } else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, data.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_block_capability",
        |mut caller: Caller<'_, DmodHostState>, block_ptr: i32, bl: i32, cap_kind: i32| -> i32 {
            let Some(block_id) = read_str(&mut caller, block_ptr, bl) else {
                return 0;
            };
            caller
                .data_mut()
                .parity
                .block_capabilities
                .entry(block_id.clone())
                .or_default()
                .insert(cap_kind);
            caller.data_mut().capability_providers.push((cap_kind, block_id));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "has_block_capability",
        |caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, face: i32, cap_kind: i32| -> i32 {
            let p = &caller.data().parity;
            if p.pos_capabilities.get(&(x, y, z, face)).is_some_and(|s| s.contains(&cap_kind)) {
                return 1;
            }
            if let Some(block_id) = caller.data().local_blocks.get(&(x, y, z)) {
                if p.block_capabilities.get(block_id).is_some_and(|s| s.contains(&cap_kind)) {
                    return 1;
                }
            }
            match cap_kind {
                0 if p.item_storages.contains_key(&(x, y, z, face)) => 1,
                1 if p.fluid_storages.contains_key(&(x, y, z, face)) => 1,
                2 if p.energy_storages.contains_key(&(x, y, z, face)) => 1,
                _ => 0,
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_insert_item",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, item_json: i32, jl: i32, simulate: i32| -> i32 {
            if !tx_valid(caller.data(), tx_id) {
                return 0;
            }
            let Some(item_str) = read_str(&mut caller, item_json, jl) else {
                return 0;
            };
            let count = serde_json::from_str::<serde_json::Value>(&item_str)
                .ok()
                .and_then(|v| v.get("count").and_then(|c| c.as_i64()))
                .unwrap_or(1)
                .clamp(0, 64) as i32;
            if count <= 0 {
                return 0;
            }
            if simulate == 0 {
                let slots = caller.data_mut().parity.item_storages.entry((x, y, z, face)).or_default();
                if let Some(existing) = slots.iter_mut().find(|(s, _)| *s == item_str) {
                    existing.1 = existing.1.saturating_add(count);
                } else {
                    slots.push((item_str, count));
                }
            }
            count
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_extract_item",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, max_count: i32, simulate: i32, out_ptr: i32, cap: i32| -> i32 {
            if !tx_valid(caller.data(), tx_id) || max_count <= 0 {
                return 0;
            }
            let extracted = {
                let Some(slots) = caller.data_mut().parity.item_storages.get_mut(&(x, y, z, face)) else {
                    return 0;
                };
                if let Some(first) = slots.first_mut() {
                    let take = first.1.min(max_count);
                    let item = first.0.clone();
                    if simulate == 0 {
                        first.1 -= take;
                        if first.1 <= 0 {
                            slots.remove(0);
                        }
                    }
                    Some((item, take))
                } else {
                    None
                }
            };
            let Some((item, take)) = extracted else {
                return 0;
            };
            let _ = write_bytes(&mut caller, out_ptr, cap, item.as_bytes());
            take
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_insert_fluid",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, fluid_ptr: i32, fl: i32, mb: i64, simulate: i32| -> i64 {
            if !tx_valid(caller.data(), tx_id) || mb <= 0 {
                return 0;
            }
            let Some(fluid_id) = read_str(&mut caller, fluid_ptr, fl) else {
                return 0;
            };
            let tank = caller
                .data_mut()
                .parity
                .fluid_storages
                .entry((x, y, z, face))
                .or_insert_with(|| (fluid_id.clone(), 0, 16_000));
            if !tank.0.is_empty() && tank.0 != fluid_id && tank.1 > 0 {
                return 0;
            }
            let space = (tank.2 - tank.1).max(0);
            let accepted = mb.min(space);
            if simulate == 0 && accepted > 0 {
                tank.0 = fluid_id;
                tank.1 += accepted;
            }
            accepted
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_extract_fluid",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, max_mb: i64, simulate: i32, out_ptr: i32, cap: i32| -> i64 {
            if !tx_valid(caller.data(), tx_id) || max_mb <= 0 {
                return 0;
            }
            let extracted = {
                let Some(tank) = caller.data_mut().parity.fluid_storages.get_mut(&(x, y, z, face)) else {
                    return 0;
                };
                let take = tank.1.min(max_mb);
                let fid = tank.0.clone();
                if simulate == 0 {
                    tank.1 -= take;
                }
                (fid, take)
            };
            if extracted.1 > 0 {
                let _ = write_bytes(&mut caller, out_ptr, cap, extracted.0.as_bytes());
            }
            extracted.1
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_insert_energy",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, fe: i64, simulate: i32| -> i64 {
            if !tx_valid(caller.data(), tx_id) || fe <= 0 {
                return 0;
            }
            let cell = caller
                .data_mut()
                .parity
                .energy_storages
                .entry((x, y, z, face))
                .or_insert((0, 1_000_000));
            let space = (cell.1 - cell.0).max(0);
            let accepted = fe.min(space);
            if simulate == 0 {
                cell.0 += accepted;
            }
            accepted
        },
    )?;

    linker.func_wrap(
        module_name,
        "transfer_extract_energy",
        |mut caller: Caller<'_, DmodHostState>, tx_id: i32, x: i32, y: i32, z: i32, face: i32, fe: i64, simulate: i32| -> i64 {
            if !tx_valid(caller.data(), tx_id) || fe <= 0 {
                return 0;
            }
            let Some(cell) = caller.data_mut().parity.energy_storages.get_mut(&(x, y, z, face)) else {
                return 0;
            };
            let take = cell.0.min(fe);
            if simulate == 0 {
                cell.0 -= take;
            }
            take
        },
    )?;

    Ok(())
}

fn register_doc06_items_worldgen_and_tags(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "register_armor_material",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, spec_json: i32, sl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let spec = read_str(&mut caller, spec_json, sl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.armor_materials.insert(id, spec);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_tool_tier",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, spec_json: i32, sl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let spec = read_str(&mut caller, spec_json, sl).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.tool_tiers.insert(id, spec);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_item_to_creative_tab_relative",
        |mut caller: Caller<'_, DmodHostState>, tab_ptr: i32, tl: i32, anchor_item: i32, al: i32, position: i32, item_ptr: i32, il: i32| -> i32 {
            let Some(tab) = read_str(&mut caller, tab_ptr, tl) else {
                return 0;
            };
            let anchor = read_str(&mut caller, anchor_item, al).unwrap_or_default();
            let Some(item) = read_str(&mut caller, item_ptr, il) else {
                return 0;
            };
            caller
                .data_mut()
                .parity
                .creative_tab_relative_items
                .push((tab.clone(), anchor.clone(), position, item.clone()));
            let list = caller.data_mut().creative_tab_items.entry(tab).or_default();
            if let Some(idx) = list.iter().position(|x| *x == anchor) {
                let insert_at = if position <= 0 { idx } else { idx + 1 };
                list.insert(insert_at.min(list.len()), item);
            } else {
                list.push(item);
            }
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_recipe_type",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data_mut().parity.recipe_types.insert(id);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_custom_ingredient",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data_mut().parity.custom_ingredients.insert(id);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "loot_add_drop",
        |mut caller: Caller<'_, DmodHostState>, item_json_ptr: i32, jl: i32| -> i32 {
            let Some(item_json) = read_str(&mut caller, item_json_ptr, jl) else {
                return 0;
            };
            caller.data_mut().parity.pending_loot_drops.push(item_json);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_advancement_trigger",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data_mut().parity.advancement_triggers.insert(id);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "fire_advancement_trigger",
        |mut caller: Caller<'_, DmodHostState>, player_id: i32, id_ptr: i32, il: i32, payload_json: i32, pl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let payload = read_str(&mut caller, payload_json, pl).unwrap_or_else(|| String::from("{}"));
            caller
                .data_mut()
                .parity
                .fired_advancement_triggers
                .push((player_id, id, payload));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_enchantment_effect_component",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, context_set: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller
                .data_mut()
                .parity
                .enchantment_effect_components
                .insert(id, context_set);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_biome_feature",
        |mut caller: Caller<'_, DmodHostState>, selector_json: i32, sl: i32, deco_step: i32, feature_id: i32, fl: i32| -> i32 {
            let Some(selector) = read_str(&mut caller, selector_json, sl) else {
                return 0;
            };
            let Some(feature) = read_str(&mut caller, feature_id, fl) else {
                return 0;
            };
            caller
                .data_mut()
                .parity
                .biome_added_features
                .push((selector, deco_step, feature));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "remove_biome_feature",
        |mut caller: Caller<'_, DmodHostState>, selector_json: i32, sl: i32, deco_step: i32, feature_id: i32, fl: i32| -> i32 {
            let Some(selector) = read_str(&mut caller, selector_json, sl) else {
                return 0;
            };
            let Some(feature) = read_str(&mut caller, feature_id, fl) else {
                return 0;
            };
            caller
                .data_mut()
                .parity
                .biome_removed_features
                .push((selector, deco_step, feature));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_biome_spawn",
        |mut caller: Caller<'_, DmodHostState>, selector_json: i32, sl: i32, spawn_json: i32, spl: i32| -> i32 {
            let Some(selector) = read_str(&mut caller, selector_json, sl) else {
                return 0;
            };
            let Some(spawn) = read_str(&mut caller, spawn_json, spl) else {
                return 0;
            };
            caller.data_mut().parity.biome_spawns.push((selector, spawn));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "modify_dimension_attributes",
        |mut caller: Caller<'_, DmodHostState>, dim_ptr: i32, dl: i32, attrs_json: i32, al: i32| -> i32 {
            let Some(dim) = read_str(&mut caller, dim_ptr, dl) else {
                return 0;
            };
            let attrs = read_str(&mut caller, attrs_json, al).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.dimension_attributes.insert(dim, attrs);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_dynamic_registry",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, schema_json: i32, sl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let schema = read_str(&mut caller, schema_json, sl).unwrap_or_else(|| String::from("{}"));
            let reg_key = normalize_registry(&id);
            let entries = caller.data_mut().parity.dynamic_registries.entry(reg_key.clone()).or_default();
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(&schema) {
                if let Some(serde_json::Value::Object(initial)) = map.get("entries") {
                    for (k, v) in initial {
                        if let Some(slot) = entries.iter_mut().find(|(ek, _)| ek == k) {
                            slot.1 = v.to_string();
                        } else {
                            entries.push((k.clone(), v.to_string()));
                        }
                    }
                }
            }
            caller.data_mut().custom_registries.entry(reg_key).or_default();
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_registry_entry_json",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32, id_ptr: i32, il: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let reg_norm = normalize_registry(&reg);
            let found = caller
                .data()
                .parity
                .dynamic_registries
                .get(&reg_norm)
                .or_else(|| caller.data().parity.dynamic_registries.get(&reg))
                .and_then(|v| v.iter().find(|(k, _)| *k == id).map(|(_, val)| val.clone()))
                .or_else(|| {
                    caller
                        .data()
                        .custom_registries
                        .get(&reg_norm)
                        .or_else(|| caller.data().custom_registries.get(&reg))
                        .and_then(|m| m.get(&id).cloned())
                });
            let Some(val) = found else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, val.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_registry_size",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32| -> i32 {
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let reg_norm = normalize_registry(&reg);
            if let Some(v) = caller
                .data()
                .parity
                .dynamic_registries
                .get(&reg_norm)
                .or_else(|| caller.data().parity.dynamic_registries.get(&reg))
            {
                return v.len() as i32;
            }
            if let Some(m) = caller
                .data()
                .custom_registries
                .get(&reg_norm)
                .or_else(|| caller.data().custom_registries.get(&reg))
            {
                return m.len() as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_registry_id_at",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32, index: i32, out_ptr: i32, cap: i32| -> i32 {
            if index < 0 {
                return 0;
            }
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let reg_norm = normalize_registry(&reg);
            let found = caller
                .data()
                .parity
                .dynamic_registries
                .get(&reg_norm)
                .or_else(|| caller.data().parity.dynamic_registries.get(&reg))
                .and_then(|v| v.get(index as usize).map(|(k, _)| k.clone()))
                .or_else(|| {
                    caller
                        .data()
                        .custom_registries
                        .get(&reg_norm)
                        .or_else(|| caller.data().custom_registries.get(&reg))
                        .and_then(|m| {
                            let mut keys: Vec<&String> = m.keys().collect();
                            keys.sort();
                            keys.get(index as usize).map(|k| (*k).clone())
                        })
                });
            let Some(k) = found else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, k.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_data_map",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32, map_id: i32, ml: i32, json_ptr: i32, jl: i32| -> i32 {
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let Some(mid) = read_str(&mut caller, map_id, ml) else {
                return 0;
            };
            let json = read_str(&mut caller, json_ptr, jl).unwrap_or_else(|| String::from("{}"));
            let reg_norm = normalize_registry(&reg);
            let target = caller
                .data_mut()
                .parity
                .data_maps
                .entry((reg_norm, mid))
                .or_default();
            if let Ok(serde_json::Value::Object(root)) = serde_json::from_str::<serde_json::Value>(&json) {
                let values_obj = root
                    .get("values")
                    .and_then(|v| v.as_object())
                    .unwrap_or(&root);
                for (k, v) in values_obj {
                    target.insert(k.clone(), v.clone());
                }
            }
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_data_map_json",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32, map_id: i32, ml: i32, entry_id: i32, el: i32, out_ptr: i32, cap: i32| -> i32 {
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let Some(mid) = read_str(&mut caller, map_id, ml) else {
                return 0;
            };
            let Some(eid) = read_str(&mut caller, entry_id, el) else {
                return 0;
            };
            let reg_norm = normalize_registry(&reg);
            let found = caller
                .data()
                .parity
                .data_maps
                .get(&(reg_norm, mid))
                .and_then(|m| m.get(&eid))
                .map(|v| v.to_string());
            let Some(val) = found else {
                return 0;
            };
            write_bytes(&mut caller, out_ptr, cap, val.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_in_tag",
        |mut caller: Caller<'_, DmodHostState>, reg_ptr: i32, rl: i32, tag_ptr: i32, tl: i32, entry_id: i32, el: i32| -> i32 {
            let Some(reg) = read_str(&mut caller, reg_ptr, rl) else {
                return 0;
            };
            let Some(tag) = read_str(&mut caller, tag_ptr, tl) else {
                return 0;
            };
            let Some(entry) = read_str(&mut caller, entry_id, el) else {
                return 0;
            };
            let reg_norm = normalize_registry(&reg);
            let tag_norm = normalize_tag(&tag);
            if caller
                .data()
                .parity
                .convention_tags
                .get(&(reg_norm.clone(), tag_norm.clone()))
                .is_some_and(|s| s.contains(&entry))
            {
                return 1;
            }
            if let Ok(hub) = caller.data().shared_registries.lock() {
                if hub.query_tag_contains(&reg_norm, &tag_norm, &entry) || hub.query_tag_contains(&reg, &tag_norm, &entry) {
                    return 1;
                }
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_resource_condition",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data_mut().parity.resource_conditions.insert(id);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_gamerule",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, kind: i32, default_val: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data_mut().parity.gamerules.entry(id).or_insert((kind, default_val));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_gamerule_int",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            caller.data().parity.gamerules.get(&id).map_or(0, |&(_, v)| v)
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_gamerule_int",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, val: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let entry = caller.data_mut().parity.gamerules.entry(id).or_insert((1, val));
            entry.1 = val;
            1
        },
    )?;

    Ok(())
}

fn register_doc07_rendering_and_hud(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "register_hud_layer",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, anchor_layer: i32, order: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return -1;
            };
            let p = &mut caller.data_mut().parity;
            let handle = p.next_hud_layer_handle;
            p.next_hud_layer_handle = p.next_hud_layer_handle.saturating_add(1);
            p.hud_layers_v2.push((handle, id.clone(), anchor_layer, order));
            caller.data_mut().hud_layers.push((id, anchor_layer.to_string(), order));
            handle
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_vanilla_hud_visible",
        |mut caller: Caller<'_, DmodHostState>, layer_id: i32, visible: i32| {
            caller.data_mut().parity.vanilla_hud_visible.insert(layer_id, visible != 0);
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_measure_text",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32, scale: f32| -> f32 {
            let Some(text) = read_str(&mut caller, ptr, len) else {
                return 0.0;
            };
            let mut width = 0.0f32;
            let mut skip_next = false;
            for ch in text.chars() {
                if skip_next {
                    skip_next = false;
                    continue;
                }
                if ch == '§' {
                    skip_next = true;
                    continue;
                }
                let advance = match ch {
                    'i' | '!' | ':' | ';' | '|' | '.' | ',' | '\'' => 2.0,
                    'l' | '`' => 3.0,
                    'I' | '[' | ']' | 't' | ' ' => 4.0,
                    'f' | 'k' | '(' | ')' | '{' | '}' | '<' | '>' | '*' => 5.0,
                    _ => 6.0,
                };
                width += advance;
            }
            width * scale.max(0.01)
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_item",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, scale: f32, id_ptr: i32, il: i32, count: i32| {
            if let Some(item_id) = read_str(&mut caller, id_ptr, il) {
                caller.data_mut().parity.hud_items.push(ParityHudItem {
                    x,
                    y,
                    scale,
                    item_id,
                    count,
                });
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_rect_gradient",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, w: f32, h: f32, top_argb: i32, bottom_argb: i32| {
            caller.data_mut().parity.hud_gradients.push(ParityHudGradient {
                x,
                y,
                w,
                h,
                top_argb: top_argb as u32,
                bottom_argb: bottom_argb as u32,
            });
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_texture_uv",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, w: f32, h: f32, u0: f32, v0: f32, u1: f32, v1: f32, path_ptr: i32, pl: i32, argb: i32| {
            if let Some(path) = read_str(&mut caller, path_ptr, pl) {
                caller.data_mut().parity.hud_textures_uv.push(ParityHudTextureUv {
                    x,
                    y,
                    w,
                    h,
                    u0,
                    v0,
                    u1,
                    v1,
                    path,
                    argb: argb as u32,
                });
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_nine_slice",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, w: f32, h: f32, border: f32, path_ptr: i32, pl: i32, argb: i32| {
            if let Some(path) = read_str(&mut caller, path_ptr, pl) {
                caller.data_mut().parity.hud_nine_slices.push(ParityHudNineSlice {
                    x,
                    y,
                    w,
                    h,
                    border,
                    path,
                    argb: argb as u32,
                });
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "draw_world_sprite",
        |mut caller: Caller<'_, DmodHostState>, x: f64, y: f64, z: f64, ox_px: f32, oy_px: f32, w_px: f32, h_px: f32, scale: f32, depth_test: i32, name_ptr: i32, name_len: i32, argb: i32| {
            if let Some(name) = read_str(&mut caller, name_ptr, name_len) {
                caller.data_mut().parity.world_sprites.push(ParityWorldSprite {
                    x,
                    y,
                    z,
                    ox_px,
                    oy_px,
                    w_px,
                    h_px,
                    scale,
                    depth_test: depth_test != 0,
                    name,
                    argb: argb as u32,
                });
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "world_to_screen",
        |mut caller: Caller<'_, DmodHostState>, x: f64, y: f64, z: f64, out_ptr: i32| -> i32 {
            let m = caller.data().parity.camera_view_proj;
            let w_px = caller.data().window_width.max(1) as f32;
            let h_px = caller.data().window_height.max(1) as f32;
            let px = (x - caller.data().player_pos[0]) as f32;
            let py = (y - caller.data().player_pos[1]) as f32;
            let pz = (z - caller.data().player_pos[2]) as f32;
            let cx = m[0] * px + m[4] * py + m[8] * pz + m[12];
            let cy = m[1] * px + m[5] * py + m[9] * pz + m[13];
            let cz = m[2] * px + m[6] * py + m[10] * pz + m[14];
            let cw = m[3] * px + m[7] * py + m[11] * pz + m[15];
            if cw.abs() < 1e-6 || cw < 0.0 {
                return 0;
            }
            let ndc_x = cx / cw;
            let ndc_y = cy / cw;
            let ndc_z = cz / cw;
            let sx = (ndc_x * 0.5 + 0.5) * w_px;
            let sy = (0.5 - ndc_y * 0.5) * h_px;
            let mut bytes = [0u8; 12];
            bytes[0..4].copy_from_slice(&sx.to_le_bytes());
            bytes[4..8].copy_from_slice(&sy.to_le_bytes());
            bytes[8..12].copy_from_slice(&ndc_z.to_le_bytes());
            if write_raw(&mut caller, out_ptr, &bytes) && (-1.0..=1.0).contains(&ndc_x) && (-1.0..=1.0).contains(&ndc_y) {
                1
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "draw_world_quad",
        |mut caller: Caller<'_, DmodHostState>, verts_ptr: i32, tex_ptr: i32, tl: i32, render_layer: i32, argb: i32| {
            let Some(raw_verts) = read_bytes(&mut caller, verts_ptr, 80) else {
                return;
            };
            let texture = read_str(&mut caller, tex_ptr, tl).unwrap_or_default();
            let mut verts = [0.0f32; 20];
            for i in 0..20 {
                let off = i * 4;
                verts[i] = f32::from_le_bytes([
                    raw_verts[off],
                    raw_verts[off + 1],
                    raw_verts[off + 2],
                    raw_verts[off + 3],
                ]);
            }
            caller.data_mut().parity.world_quads.push(ParityWorldQuad {
                verts,
                texture,
                render_layer,
                argb: argb as u32,
            });
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_hand_pose",
        |mut caller: Caller<'_, DmodHostState>, hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32| {
            caller.data_mut().parity.hand_poses.insert(hand, [dx, dy, dz, rx, ry, rz, scale]);
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_arm_pose",
        |mut caller: Caller<'_, DmodHostState>, hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32| {
            caller.data_mut().parity.arm_poses.insert(hand, [dx, dy, dz, rx, ry, rz, scale]);
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_item_pose",
        |mut caller: Caller<'_, DmodHostState>, hand: i32, dx: f32, dy: f32, dz: f32, rx: f32, ry: f32, rz: f32, scale: f32| {
            caller.data_mut().parity.item_poses.insert(hand, [dx, dy, dz, rx, ry, rz, scale]);
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_hand_override",
        |mut caller: Caller<'_, DmodHostState>, hand: i32, flags: i32| {
            if flags == 0 {
                caller.data_mut().parity.hand_overrides.remove(&hand);
            } else {
                caller.data_mut().parity.hand_overrides.insert(hand, flags);
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "reset_hand_pose",
        |mut caller: Caller<'_, DmodHostState>, hand: i32| {
            let p = &mut caller.data_mut().parity;
            if hand < 0 {
                p.hand_poses.clear();
                p.arm_poses.clear();
                p.item_poses.clear();
                p.hand_overrides.clear();
            } else {
                p.hand_poses.remove(&hand);
                p.arm_poses.remove(&hand);
                p.item_poses.remove(&hand);
                p.hand_overrides.remove(&hand);
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_block_color",
        |mut caller: Caller<'_, DmodHostState>, block_ptr: i32, bl: i32, tint_index: i32, argb: i32| -> i32 {
            let Some(block_id) = read_str(&mut caller, block_ptr, bl) else {
                return 0;
            };
            caller.data_mut().block_color_providers.insert(block_id.clone());
            caller.data_mut().parity.block_colors.insert((block_id, tint_index), argb as u32);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_item_color",
        |mut caller: Caller<'_, DmodHostState>, item_ptr: i32, il: i32, tint_index: i32, argb: i32| -> i32 {
            let Some(item_id) = read_str(&mut caller, item_ptr, il) else {
                return 0;
            };
            caller.data_mut().item_color_providers.insert(item_id.clone());
            caller.data_mut().parity.item_colors.insert((item_id, tint_index), argb as u32);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_fluid_renderer",
        |mut caller: Caller<'_, DmodHostState>, fluid_ptr: i32, fl: i32, still_tex: i32, sl: i32, flow_tex: i32, fll: i32, tint_argb: i32| -> i32 {
            let Some(fluid_id) = read_str(&mut caller, fluid_ptr, fl) else {
                return 0;
            };
            let still = read_str(&mut caller, still_tex, sl).unwrap_or_default();
            let flow = read_str(&mut caller, flow_tex, fll).unwrap_or_default();
            caller
                .data_mut()
                .parity
                .fluid_renderers
                .insert(fluid_id, (still, flow, tint_argb as u32));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_model_override",
        |mut caller: Caller<'_, DmodHostState>, target_ptr: i32, tl: i32, model_json: i32, ml: i32| -> i32 {
            let Some(target) = read_str(&mut caller, target_ptr, tl) else {
                return 0;
            };
            let model = read_str(&mut caller, model_json, ml).unwrap_or_else(|| String::from("{}"));
            caller.data_mut().parity.model_overrides.insert(target, model);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_post_shader_named",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, wgsl_ptr: i32, wl: i32, priority: i32, flags: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let Some(wgsl) = read_str(&mut caller, wgsl_ptr, wl) else {
                return 0;
            };
            caller.data_mut().parity.named_post_shaders.insert(id, (wgsl, priority, flags));
            1
        },
    )?;

    Ok(())
}

fn register_doc08_menus_input_net_and_audio(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
) -> Result<(), wasmi::Error> {
    linker.func_wrap(
        module_name,
        "open_menu",
        |mut caller: Caller<'_, DmodHostState>, player_id: i32, menu_id: i32, ml: i32, extra_data: i32, el: i32| -> i32 {
            let Some(mid) = read_str(&mut caller, menu_id, ml) else {
                return 0;
            };
            let extra = read_str(&mut caller, extra_data, el).unwrap_or_default();
            caller.data_mut().parity.opened_menus.push((player_id, mid, extra));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "open_custom_screen",
        |mut caller: Caller<'_, DmodHostState>, screen_id: i32, title_ptr: i32, tl: i32| {
            let title = read_str(&mut caller, title_ptr, tl).unwrap_or_default();
            caller.data_mut().parity.active_custom_screen = Some((screen_id, title));
            caller.data_mut().screen_id = screen_id;
        },
    )?;

    linker.func_wrap(
        module_name,
        "close_current_screen",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().parity.active_custom_screen = None;
            caller.data_mut().active_custom_menu = None;
            caller.data_mut().screen_id = 0;
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_keybind_v2",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, name_ptr: i32, nl: i32, cat_ptr: i32, cl: i32, default_sdl_key: i32, context_mask: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let name = read_str(&mut caller, name_ptr, nl).unwrap_or_else(|| id.clone());
            let category = read_str(&mut caller, cat_ptr, cl).unwrap_or_else(|| String::from("key.categories.misc"));
            caller.data_mut().keybinds.push((id.clone(), name.clone(), category.clone(), default_sdl_key));
            caller.data_mut().parity.keybinds_v2.push(ParityKeybindV2 {
                id,
                name,
                category,
                default_sdl_key,
                context_mask: context_mask as u32,
            });
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_touch_button",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, il: i32, label_ptr: i32, ll: i32, icon_ptr: i32, icl: i32| -> i32 {
            let Some(id) = read_str(&mut caller, id_ptr, il) else {
                return 0;
            };
            let label = read_str(&mut caller, label_ptr, ll).unwrap_or_else(|| id.clone());
            let icon = read_str(&mut caller, icon_ptr, icl).unwrap_or_default();
            caller.data_mut().parity.touch_buttons.push((id, label, icon));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_setting_toggle",
        |mut caller: Caller<'_, DmodHostState>, id: i32, label: i32, ll: i32, default_on: i32| {
            let text = read_str(&mut caller, label, ll).unwrap_or_default();
            let on = default_on != 0;
            caller.data_mut().parity.setting_toggles.insert(id, (text.clone(), on));
            record_runtime_setting_field(
                caller.data_mut(),
                ParitySettingField {
                    id,
                    key: format!("setting_{id}"),
                    label: text,
                    field_type: String::from("toggle"),
                    default: if on { String::from("true") } else { String::from("false") },
                    min: None,
                    max: None,
                    step: None,
                    options: None,
                },
            );
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_setting_slider",
        |mut caller: Caller<'_, DmodHostState>, id: i32, label: i32, ll: i32, min: f32, max: f32, step: f32, default_val: f32| {
            let text = read_str(&mut caller, label, ll).unwrap_or_default();
            caller.data_mut().parity.setting_sliders.insert(id, (text.clone(), min, max, step, default_val));
            record_runtime_setting_field(
                caller.data_mut(),
                ParitySettingField {
                    id,
                    key: format!("setting_{id}"),
                    label: text,
                    field_type: String::from("slider"),
                    default: default_val.to_string(),
                    min: Some(min),
                    max: Some(max),
                    step: Some(step),
                    options: None,
                },
            );
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_setting_dropdown",
        |mut caller: Caller<'_, DmodHostState>, id: i32, label: i32, ll: i32, options_json: i32, ol: i32, default_idx: i32| {
            let text = read_str(&mut caller, label, ll).unwrap_or_default();
            let opts = read_str(&mut caller, options_json, ol).unwrap_or_else(|| String::from("[]"));
            let parsed_opts = parse_dropdown_options(&opts);
            let default_str = parsed_opts
                .get(default_idx.max(0) as usize)
                .cloned()
                .unwrap_or_else(|| default_idx.to_string());
            caller.data_mut().parity.setting_dropdowns.insert(id, (text.clone(), opts, default_idx));
            record_runtime_setting_field(
                caller.data_mut(),
                ParitySettingField {
                    id,
                    key: format!("setting_{id}"),
                    label: text,
                    field_type: String::from("dropdown"),
                    default: default_str,
                    min: None,
                    max: None,
                    step: None,
                    options: Some(parsed_opts),
                },
            );
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_setting_color",
        |mut caller: Caller<'_, DmodHostState>, id: i32, label: i32, ll: i32, default_argb: i32| {
            let text = read_str(&mut caller, label, ll).unwrap_or_default();
            let argb = default_argb as u32;
            caller.data_mut().parity.setting_colors.insert(id, (text.clone(), argb));
            record_runtime_setting_field(
                caller.data_mut(),
                ParitySettingField {
                    id,
                    key: format!("setting_{id}"),
                    label: text,
                    field_type: String::from("color"),
                    default: format!("#{:08X}", argb),
                    min: None,
                    max: None,
                    step: None,
                    options: None,
                },
            );
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_setting_text",
        |mut caller: Caller<'_, DmodHostState>, id: i32, label: i32, ll: i32, default_val: i32, dl: i32| {
            let text = read_str(&mut caller, label, ll).unwrap_or_default();
            let def = read_str(&mut caller, default_val, dl).unwrap_or_default();
            caller.data_mut().parity.setting_texts.insert(id, (text.clone(), def.clone()));
            record_runtime_setting_field(
                caller.data_mut(),
                ParitySettingField {
                    id,
                    key: format!("setting_{id}"),
                    label: text,
                    field_type: String::from("text"),
                    default: def,
                    min: None,
                    max: None,
                    step: None,
                    options: None,
                },
            );
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_command_tree",
        |mut caller: Caller<'_, DmodHostState>, side: i32, tree_json: i32, jl: i32| -> i32 {
            let Some(tree) = read_str(&mut caller, tree_json, jl) else {
                return 0;
            };
            caller.data_mut().command_schemas.push((side, tree.clone()));
            caller.data_mut().parity.command_trees.push((side, tree));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "command_add_suggestion",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
            if let Some(s) = read_str(&mut caller, ptr, len) {
                caller.data_mut().parity.command_suggestions.push(s);
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_config_channel",
        |mut caller: Caller<'_, DmodHostState>, ch_ptr: i32, cl: i32, required: i32, min_ver: i32| -> i32 {
            let Some(ch) = read_str(&mut caller, ch_ptr, cl) else {
                return 0;
            };
            caller.data_mut().payload_channels.insert(ch.clone(), min_ver);
            caller.data_mut().parity.config_channels.insert(ch, (required != 0, min_ver));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "send_payload_to_tracking",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, ch_ptr: i32, cl: i32, data: i32, dl: i32| -> i32 {
            let Some(ch) = read_str(&mut caller, ch_ptr, cl) else {
                return 0;
            };
            let Some(bytes) = read_bytes(&mut caller, data, dl) else {
                return 0;
            };
            caller.data_mut().pending_payloads.push((ch.clone(), bytes.clone()));
            caller.data_mut().parity.pending_tracking_payloads.push((entity_id, ch, bytes));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_attachment_get",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, key: i32, kl: i32, out: i32, cap: i32| -> i32 {
            let Some(k) = read_str(&mut caller, key, kl) else {
                return 0;
            };
            let val = caller
                .data()
                .parity
                .entity_attachments
                .get(&(entity_id, k))
                .map(|(v, _)| v.clone());
            let Some(v) = val else {
                return 0;
            };
            write_bytes(&mut caller, out, cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "entity_attachment_set",
        |mut caller: Caller<'_, DmodHostState>, entity_id: i32, key: i32, kl: i32, val: i32, vl: i32, flags: i32| -> i32 {
            let Some(k) = read_str(&mut caller, key, kl) else {
                return 0;
            };
            let v = read_str(&mut caller, val, vl).unwrap_or_default();
            caller
                .data_mut()
                .parity
                .entity_attachments
                .insert((entity_id, k), (v, flags as u32));
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "chunk_attachment_get",
        |mut caller: Caller<'_, DmodHostState>, cx: i32, cz: i32, key: i32, kl: i32, out: i32, cap: i32| -> i32 {
            let Some(k) = read_str(&mut caller, key, kl) else {
                return 0;
            };
            let val = caller.data().parity.chunk_attachments.get(&(cx, cz, k)).cloned();
            let Some(v) = val else {
                return 0;
            };
            write_bytes(&mut caller, out, cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "chunk_attachment_set",
        |mut caller: Caller<'_, DmodHostState>, cx: i32, cz: i32, key: i32, kl: i32, val: i32, vl: i32| -> i32 {
            let Some(k) = read_str(&mut caller, key, kl) else {
                return 0;
            };
            let v = read_str(&mut caller, val, vl).unwrap_or_default();
            caller.data_mut().parity.chunk_attachments.insert((cx, cz, k), v);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "saved_data_get",
        |mut caller: Caller<'_, DmodHostState>, scope: i32, id: i32, il: i32, out: i32, cap: i32| -> i32 {
            let Some(k) = read_str(&mut caller, id, il) else {
                return 0;
            };
            let val = caller.data().parity.saved_data.get(&(scope, k)).cloned();
            let Some(v) = val else {
                return 0;
            };
            write_bytes(&mut caller, out, cap, v.as_bytes())
        },
    )?;

    linker.func_wrap(
        module_name,
        "saved_data_set",
        |mut caller: Caller<'_, DmodHostState>, scope: i32, id: i32, il: i32, val: i32, vl: i32| -> i32 {
            let Some(k) = read_str(&mut caller, id, il) else {
                return 0;
            };
            let v = read_str(&mut caller, val, vl).unwrap_or_default();
            caller.data_mut().parity.saved_data.insert((scope, k), v);
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "play_sound_instance",
        |mut caller: Caller<'_, DmodHostState>, spec_json: i32, sl: i32| -> i32 {
            let Some(spec) = read_str(&mut caller, spec_json, sl) else {
                return -1;
            };
            let p = &mut caller.data_mut().parity;
            let handle = p.next_sound_handle;
            p.next_sound_handle = p.next_sound_handle.saturating_add(1);
            p.active_sound_instances.insert(handle, spec.clone());
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&spec) {
                if let Some(id) = val.get("sound").or_else(|| val.get("id")).and_then(|v| v.as_str()) {
                    let vol = val.get("volume").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                    let pitch = val.get("pitch").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
                    caller.data_mut().pending_sounds.push((id.to_string(), vol, pitch));
                }
            }
            handle
        },
    )?;

    linker.func_wrap(
        module_name,
        "stop_sound_instance",
        |mut caller: Caller<'_, DmodHostState>, handle: i32| {
            let p = &mut caller.data_mut().parity;
            p.active_sound_instances.remove(&handle);
            p.stopped_sound_instances.push(handle);
        },
    )?;

    Ok(())
}
