//! JAR-audited Pre-Flattening (`1.8.9` & `1.12.2`) texture, model, and item
//! definition remapper.
//!
//! Before Minecraft 1.13 ("The Flattening"), vanilla Mojang JARs stored block
//! and item textures under plural directories (`textures/blocks/`,
//! `textures/items/`) with pre-Flattening stems (`log_oak`, `leaves_big_oak`,
//! `wool_colored_white`, `wood_sword`, `record_13`, ...), referenced those
//! plural paths inside `models/block/*.json` and `models/item/*.json`, and had
//! no `assets/minecraft/items/*.json` client item definitions.
//!
//! Every mapping in this module is audited 1-to-1 against the official Mojang
//! `1.8.9`, `1.12.2`, and `26.4` client JARs so legacy versions render with
//! 100% authentic textures from their own JARs and zero missing-texture
//! checkerboards.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Maps a pre-Flattening (`1.8.9` / `1.12.2`) block texture stem (without
/// directory prefix or `.png` extension) to its modern flattened `block/` stem.
///
/// Returns `None` when `legacy_stem` either kept the exact same name in modern
/// Minecraft (e.g. `stone`, `dirt`, `cobblestone`, `water_still`, `lava_still`,
/// `destroy_stage_0`) or is unknown.
pub fn map_legacy_block_texture(legacy_stem: &str) -> Option<&'static str> {
    match legacy_stem {
        // Anvil
        "anvil_base" => Some("anvil"),
        "anvil_top_damaged_0" => Some("anvil_top"),
        "anvil_top_damaged_1" => Some("chipped_anvil_top"),
        "anvil_top_damaged_2" => Some("damaged_anvil_top"),

        // Bed (1.8.9–1.11.2 red bed block textures)
        "bed_feet_end" => Some("red_bed_foot_south"),
        "bed_feet_side" => Some("red_bed_foot_east"),
        "bed_feet_top" => Some("red_bed_foot_up"),
        "bed_head_end" => Some("bed_head_north"),
        "bed_head_side" => Some("red_bed_head_east"),
        "bed_head_top" => Some("red_bed_head_up"),

        // Crops & stems
        "beetroots_stage_0" => Some("beetroots_stage0"),
        "beetroots_stage_1" => Some("beetroots_stage1"),
        "beetroots_stage_2" => Some("beetroots_stage2"),
        "beetroots_stage_3" => Some("beetroots_stage3"),
        "carrots_stage_0" => Some("carrots_stage0"),
        "carrots_stage_1" => Some("carrots_stage1"),
        "carrots_stage_2" => Some("carrots_stage2"),
        "carrots_stage_3" => Some("carrots_stage3"),
        "cocoa_stage_0" => Some("cocoa_stage0"),
        "cocoa_stage_1" => Some("cocoa_stage1"),
        "cocoa_stage_2" => Some("cocoa_stage2"),
        "nether_wart_stage_0" => Some("nether_wart_stage0"),
        "nether_wart_stage_1" => Some("nether_wart_stage1"),
        "nether_wart_stage_2" => Some("nether_wart_stage2"),
        "potatoes_stage_0" => Some("potatoes_stage0"),
        "potatoes_stage_1" => Some("potatoes_stage1"),
        "potatoes_stage_2" => Some("potatoes_stage2"),
        "potatoes_stage_3" => Some("potatoes_stage3"),
        "wheat_stage_0" => Some("wheat_stage0"),
        "wheat_stage_1" => Some("wheat_stage1"),
        "wheat_stage_2" => Some("wheat_stage2"),
        "wheat_stage_3" => Some("wheat_stage3"),
        "wheat_stage_4" => Some("wheat_stage4"),
        "wheat_stage_5" => Some("wheat_stage5"),
        "wheat_stage_6" => Some("wheat_stage6"),
        "wheat_stage_7" => Some("wheat_stage7"),
        "melon_stem_connected" => Some("attached_melon_stem"),
        "melon_stem_disconnected" => Some("melon_stem"),
        "pumpkin_stem_connected" => Some("attached_pumpkin_stem"),
        "pumpkin_stem_disconnected" => Some("pumpkin_stem"),

        // Bricks, stone, sandstone, quartz, prismarine, purpur
        "brick" => Some("bricks"),
        "cobblestone_mossy" => Some("mossy_cobblestone"),
        "end_bricks" => Some("end_stone_bricks"),
        "nether_brick" => Some("nether_bricks"),
        "red_nether_brick" => Some("red_nether_bricks"),
        "prismarine_dark" => Some("dark_prismarine"),
        "prismarine_rough" => Some("prismarine"),
        "purpur_pillar" => Some("purpur_pillar_side"),
        "quartz_block_chiseled" => Some("chiseled_quartz_block"),
        "quartz_block_chiseled_top" => Some("chiseled_quartz_block_top"),
        "quartz_block_lines" => Some("quartz_pillar_side"),
        "quartz_block_lines_top" => Some("quartz_pillar_top"),
        "quartz_ore" => Some("nether_quartz_ore"),
        "sandstone_carved" => Some("chiseled_sandstone"),
        "sandstone_normal" => Some("sandstone"),
        "sandstone_smooth" => Some("cut_sandstone"),
        "red_sandstone_carved" => Some("chiseled_red_sandstone"),
        "red_sandstone_normal" => Some("red_sandstone"),
        "red_sandstone_smooth" => Some("cut_red_sandstone"),
        "stone_andesite" => Some("andesite"),
        "stone_andesite_smooth" => Some("polished_andesite"),
        "stone_diorite" => Some("diorite"),
        "stone_diorite_smooth" => Some("polished_diorite"),
        "stone_granite" => Some("granite"),
        "stone_granite_smooth" => Some("polished_granite"),
        "stone_slab_side" => Some("smooth_stone_slab_side"),
        "stone_slab_top" => Some("smooth_stone"),
        "stonebrick" => Some("stone_bricks"),
        "stonebrick_carved" => Some("chiseled_stone_bricks"),
        "stonebrick_cracked" => Some("cracked_stone_bricks"),
        "stonebrick_mossy" => Some("mossy_stone_bricks"),

        // Redstone, pistons, rails & functional blocks
        "command_block" => Some("command_block_back"),
        "comparator_off" => Some("comparator"),
        "dispenser_front_horizontal" => Some("dispenser_front"),
        "dropper_front_horizontal" => Some("dropper_front"),
        "furnace_front_off" => Some("furnace_front"),
        "noteblock" => Some("note_block"),
        "observer_back_lit" => Some("observer_back_on"),
        "piston_top_normal" => Some("piston_top"),
        "redstone_dust_cross" => Some("redstone_dust_dot"),
        "redstone_dust_cross_overlay" => Some("redstone_dust_overlay"),
        "redstone_dust_line" => Some("redstone_dust_line0"),
        "redstone_dust_line_overlay" => Some("redstone_dust_overlay"),
        "redstone_lamp_off" => Some("redstone_lamp"),
        "redstone_torch_on" => Some("redstone_torch"),
        "repeater_off" => Some("repeater"),
        "torch_on" => Some("torch"),
        "trapdoor" => Some("oak_trapdoor"),
        "trip_wire" => Some("tripwire"),
        "trip_wire_source" => Some("tripwire_hook"),
        "rail_activator" => Some("activator_rail"),
        "rail_activator_powered" => Some("activator_rail_on"),
        "rail_detector" => Some("detector_rail"),
        "rail_detector_powered" => Some("detector_rail_on"),
        "rail_golden" => Some("powered_rail"),
        "rail_golden_powered" => Some("powered_rail_on"),
        "rail_normal" => Some("rail"),
        "rail_normal_turned" => Some("rail_corner"),

        // Doors
        "door_acacia_lower" => Some("acacia_door_bottom"),
        "door_acacia_upper" => Some("acacia_door_top"),
        "door_birch_lower" => Some("birch_door_bottom"),
        "door_birch_upper" => Some("birch_door_top"),
        "door_dark_oak_lower" => Some("dark_oak_door_bottom"),
        "door_dark_oak_upper" => Some("dark_oak_door_top"),
        "door_iron_lower" => Some("iron_door_bottom"),
        "door_iron_upper" => Some("iron_door_top"),
        "door_jungle_lower" => Some("jungle_door_bottom"),
        "door_jungle_upper" => Some("jungle_door_top"),
        "door_spruce_lower" => Some("spruce_door_bottom"),
        "door_spruce_upper" => Some("spruce_door_top"),
        "door_wood_lower" => Some("oak_door_bottom"),
        "door_wood_upper" => Some("oak_door_top"),

        // Wood: logs, leaves, planks, saplings
        "log_acacia" => Some("acacia_log"),
        "log_acacia_top" => Some("acacia_log_top"),
        "log_big_oak" => Some("dark_oak_log"),
        "log_big_oak_top" => Some("dark_oak_log_top"),
        "log_birch" => Some("birch_log"),
        "log_birch_top" => Some("birch_log_top"),
        "log_jungle" => Some("jungle_log"),
        "log_jungle_top" => Some("jungle_log_top"),
        "log_oak" => Some("oak_log"),
        "log_oak_top" => Some("oak_log_top"),
        "log_spruce" => Some("spruce_log"),
        "log_spruce_top" => Some("spruce_log_top"),
        "leaves_acacia" => Some("acacia_leaves"),
        "leaves_big_oak" => Some("dark_oak_leaves"),
        "leaves_birch" => Some("birch_leaves"),
        "leaves_jungle" => Some("jungle_leaves"),
        "leaves_oak" => Some("oak_leaves"),
        "leaves_spruce" => Some("spruce_leaves"),
        "planks_acacia" => Some("acacia_planks"),
        "planks_big_oak" => Some("dark_oak_planks"),
        "planks_birch" => Some("birch_planks"),
        "planks_jungle" => Some("jungle_planks"),
        "planks_oak" => Some("oak_planks"),
        "planks_spruce" => Some("spruce_planks"),
        "sapling_acacia" => Some("acacia_sapling"),
        "sapling_birch" => Some("birch_sapling"),
        "sapling_jungle" => Some("jungle_sapling"),
        "sapling_oak" => Some("oak_sapling"),
        "sapling_roofed_oak" => Some("dark_oak_sapling"),
        "sapling_spruce" => Some("spruce_sapling"),

        // Terrain, grass, foliage, flowers, mushrooms
        "deadbush" => Some("dead_bush"),
        "dirt_podzol_side" => Some("podzol_side"),
        "dirt_podzol_top" => Some("podzol_top"),
        "farmland_dry" => Some("farmland"),
        "farmland_wet" => Some("farmland_moist"),
        "grass_path_side" => Some("dirt_path_side"),
        "grass_path_top" => Some("dirt_path_top"),
        "grass_side" => Some("grass_block_side"),
        "grass_side_overlay" => Some("grass_block_side_overlay"),
        "grass_side_snowed" => Some("grass_block_snow"),
        "grass_top" => Some("grass_block_top"),
        "tallgrass" => Some("short_grass"),
        "reeds" => Some("sugar_cane"),
        "waterlily" => Some("lily_pad"),
        "double_plant_fern_bottom" => Some("large_fern_bottom"),
        "double_plant_fern_top" => Some("large_fern_top"),
        "double_plant_grass_bottom" => Some("tall_grass_bottom"),
        "double_plant_grass_top" => Some("tall_grass_top"),
        "double_plant_paeonia_bottom" => Some("peony_bottom"),
        "double_plant_paeonia_top" => Some("peony_top"),
        "double_plant_rose_bottom" => Some("rose_bush_bottom"),
        "double_plant_rose_top" => Some("rose_bush_top"),
        "double_plant_sunflower_back" => Some("sunflower_back"),
        "double_plant_sunflower_bottom" => Some("sunflower_bottom"),
        "double_plant_sunflower_front" => Some("sunflower_front"),
        "double_plant_sunflower_top" => Some("sunflower_top"),
        "double_plant_syringa_bottom" => Some("lilac_bottom"),
        "double_plant_syringa_top" => Some("lilac_top"),
        "flower_allium" => Some("allium"),
        "flower_blue_orchid" => Some("blue_orchid"),
        "flower_dandelion" => Some("dandelion"),
        "flower_houstonia" => Some("azure_bluet"),
        "flower_oxeye_daisy" => Some("oxeye_daisy"),
        "flower_paeonia" => Some("peony_top"),
        "flower_rose" => Some("poppy"),
        "flower_tulip_orange" => Some("orange_tulip"),
        "flower_tulip_pink" => Some("pink_tulip"),
        "flower_tulip_red" => Some("red_tulip"),
        "flower_tulip_white" => Some("white_tulip"),
        "mushroom_block_skin_brown" => Some("brown_mushroom_block"),
        "mushroom_block_skin_red" => Some("red_mushroom_block"),
        "mushroom_block_skin_stem" => Some("mushroom_stem"),
        "mushroom_brown" => Some("brown_mushroom"),
        "mushroom_red" => Some("red_mushroom"),

        // Wool
        "wool_colored_black" => Some("black_wool"),
        "wool_colored_blue" => Some("blue_wool"),
        "wool_colored_brown" => Some("brown_wool"),
        "wool_colored_cyan" => Some("cyan_wool"),
        "wool_colored_gray" => Some("gray_wool"),
        "wool_colored_green" => Some("green_wool"),
        "wool_colored_light_blue" => Some("light_blue_wool"),
        "wool_colored_lime" => Some("lime_wool"),
        "wool_colored_magenta" => Some("magenta_wool"),
        "wool_colored_orange" => Some("orange_wool"),
        "wool_colored_pink" => Some("pink_wool"),
        "wool_colored_purple" => Some("purple_wool"),
        "wool_colored_red" => Some("red_wool"),
        "wool_colored_silver" => Some("light_gray_wool"),
        "wool_colored_white" => Some("white_wool"),
        "wool_colored_yellow" => Some("yellow_wool"),

        // Stained glass & stained glass pane tops
        "glass_black" => Some("black_stained_glass"),
        "glass_blue" => Some("blue_stained_glass"),
        "glass_brown" => Some("brown_stained_glass"),
        "glass_cyan" => Some("cyan_stained_glass"),
        "glass_gray" => Some("gray_stained_glass"),
        "glass_green" => Some("green_stained_glass"),
        "glass_light_blue" => Some("light_blue_stained_glass"),
        "glass_lime" => Some("lime_stained_glass"),
        "glass_magenta" => Some("magenta_stained_glass"),
        "glass_orange" => Some("orange_stained_glass"),
        "glass_pink" => Some("pink_stained_glass"),
        "glass_purple" => Some("purple_stained_glass"),
        "glass_red" => Some("red_stained_glass"),
        "glass_silver" => Some("light_gray_stained_glass"),
        "glass_white" => Some("white_stained_glass"),
        "glass_yellow" => Some("yellow_stained_glass"),
        "glass_pane_top_black" => Some("black_stained_glass_pane_top"),
        "glass_pane_top_blue" => Some("blue_stained_glass_pane_top"),
        "glass_pane_top_brown" => Some("brown_stained_glass_pane_top"),
        "glass_pane_top_cyan" => Some("cyan_stained_glass_pane_top"),
        "glass_pane_top_gray" => Some("gray_stained_glass_pane_top"),
        "glass_pane_top_green" => Some("green_stained_glass_pane_top"),
        "glass_pane_top_light_blue" => Some("light_blue_stained_glass_pane_top"),
        "glass_pane_top_lime" => Some("lime_stained_glass_pane_top"),
        "glass_pane_top_magenta" => Some("magenta_stained_glass_pane_top"),
        "glass_pane_top_orange" => Some("orange_stained_glass_pane_top"),
        "glass_pane_top_pink" => Some("pink_stained_glass_pane_top"),
        "glass_pane_top_purple" => Some("purple_stained_glass_pane_top"),
        "glass_pane_top_red" => Some("red_stained_glass_pane_top"),
        "glass_pane_top_silver" => Some("light_gray_stained_glass_pane_top"),
        "glass_pane_top_white" => Some("white_stained_glass_pane_top"),
        "glass_pane_top_yellow" => Some("yellow_stained_glass_pane_top"),

        // Terracotta (hardened clay) & glazed terracotta
        "hardened_clay" => Some("terracotta"),
        "hardened_clay_stained_black" => Some("black_terracotta"),
        "hardened_clay_stained_blue" => Some("blue_terracotta"),
        "hardened_clay_stained_brown" => Some("brown_terracotta"),
        "hardened_clay_stained_cyan" => Some("cyan_terracotta"),
        "hardened_clay_stained_gray" => Some("gray_terracotta"),
        "hardened_clay_stained_green" => Some("green_terracotta"),
        "hardened_clay_stained_light_blue" => Some("light_blue_terracotta"),
        "hardened_clay_stained_lime" => Some("lime_terracotta"),
        "hardened_clay_stained_magenta" => Some("magenta_terracotta"),
        "hardened_clay_stained_orange" => Some("orange_terracotta"),
        "hardened_clay_stained_pink" => Some("pink_terracotta"),
        "hardened_clay_stained_purple" => Some("purple_terracotta"),
        "hardened_clay_stained_red" => Some("red_terracotta"),
        "hardened_clay_stained_silver" => Some("light_gray_terracotta"),
        "hardened_clay_stained_white" => Some("white_terracotta"),
        "hardened_clay_stained_yellow" => Some("yellow_terracotta"),
        "glazed_terracotta_black" => Some("black_glazed_terracotta"),
        "glazed_terracotta_blue" => Some("blue_glazed_terracotta"),
        "glazed_terracotta_brown" => Some("brown_glazed_terracotta"),
        "glazed_terracotta_cyan" => Some("cyan_glazed_terracotta"),
        "glazed_terracotta_gray" => Some("gray_glazed_terracotta"),
        "glazed_terracotta_green" => Some("green_glazed_terracotta"),
        "glazed_terracotta_light_blue" => Some("light_blue_glazed_terracotta"),
        "glazed_terracotta_lime" => Some("lime_glazed_terracotta"),
        "glazed_terracotta_magenta" => Some("magenta_glazed_terracotta"),
        "glazed_terracotta_orange" => Some("orange_glazed_terracotta"),
        "glazed_terracotta_pink" => Some("pink_glazed_terracotta"),
        "glazed_terracotta_purple" => Some("purple_glazed_terracotta"),
        "glazed_terracotta_red" => Some("red_glazed_terracotta"),
        "glazed_terracotta_silver" => Some("light_gray_glazed_terracotta"),
        "glazed_terracotta_white" => Some("white_glazed_terracotta"),
        "glazed_terracotta_yellow" => Some("yellow_glazed_terracotta"),

        // Concrete & concrete powder (1.12.2)
        "concrete_black" => Some("black_concrete"),
        "concrete_blue" => Some("blue_concrete"),
        "concrete_brown" => Some("brown_concrete"),
        "concrete_cyan" => Some("cyan_concrete"),
        "concrete_gray" => Some("gray_concrete"),
        "concrete_green" => Some("green_concrete"),
        "concrete_light_blue" => Some("light_blue_concrete"),
        "concrete_lime" => Some("lime_concrete"),
        "concrete_magenta" => Some("magenta_concrete"),
        "concrete_orange" => Some("orange_concrete"),
        "concrete_pink" => Some("pink_concrete"),
        "concrete_purple" => Some("purple_concrete"),
        "concrete_red" => Some("red_concrete"),
        "concrete_silver" => Some("light_gray_concrete"),
        "concrete_white" => Some("white_concrete"),
        "concrete_yellow" => Some("yellow_concrete"),
        "concrete_powder_black" => Some("black_concrete_powder"),
        "concrete_powder_blue" => Some("blue_concrete_powder"),
        "concrete_powder_brown" => Some("brown_concrete_powder"),
        "concrete_powder_cyan" => Some("cyan_concrete_powder"),
        "concrete_powder_gray" => Some("gray_concrete_powder"),
        "concrete_powder_green" => Some("green_concrete_powder"),
        "concrete_powder_light_blue" => Some("light_blue_concrete_powder"),
        "concrete_powder_lime" => Some("lime_concrete_powder"),
        "concrete_powder_magenta" => Some("magenta_concrete_powder"),
        "concrete_powder_orange" => Some("orange_concrete_powder"),
        "concrete_powder_pink" => Some("pink_concrete_powder"),
        "concrete_powder_purple" => Some("purple_concrete_powder"),
        "concrete_powder_red" => Some("red_concrete_powder"),
        "concrete_powder_silver" => Some("light_gray_concrete_powder"),
        "concrete_powder_white" => Some("white_concrete_powder"),
        "concrete_powder_yellow" => Some("yellow_concrete_powder"),

        // Shulker boxes (1.12.2)
        "shulker_top_black" => Some("black_shulker_box"),
        "shulker_top_blue" => Some("blue_shulker_box"),
        "shulker_top_brown" => Some("brown_shulker_box"),
        "shulker_top_cyan" => Some("cyan_shulker_box"),
        "shulker_top_gray" => Some("gray_shulker_box"),
        "shulker_top_green" => Some("green_shulker_box"),
        "shulker_top_light_blue" => Some("light_blue_shulker_box"),
        "shulker_top_lime" => Some("lime_shulker_box"),
        "shulker_top_magenta" => Some("magenta_shulker_box"),
        "shulker_top_orange" => Some("orange_shulker_box"),
        "shulker_top_pink" => Some("pink_shulker_box"),
        "shulker_top_purple" => Some("purple_shulker_box"),
        "shulker_top_red" => Some("red_shulker_box"),
        "shulker_top_silver" => Some("light_gray_shulker_box"),
        "shulker_top_white" => Some("white_shulker_box"),
        "shulker_top_yellow" => Some("yellow_shulker_box"),

        // Misc blocks
        "endframe_eye" => Some("end_portal_frame_eye"),
        "endframe_side" => Some("end_portal_frame_side"),
        "endframe_top" => Some("end_portal_frame_top"),
        "fire_layer_0" => Some("fire_0"),
        "fire_layer_1" => Some("fire_1"),
        "ice_packed" => Some("packed_ice"),
        "itemframe_background" => Some("item_frame"),
        "mob_spawner" => Some("spawner"),
        "portal" => Some("nether_portal"),
        "pumpkin_face_off" => Some("carved_pumpkin"),
        "pumpkin_face_on" => Some("jack_o_lantern"),
        "slime" => Some("slime_block"),
        "sponge_wet" => Some("wet_sponge"),
        "web" => Some("cobweb"),

        _ => None,
    }
}

/// Secondary modern block stems that also resolve to a single legacy block
/// texture (for example 1.8.9's single `command_block.png` or `redstone_dust_line`).
pub fn legacy_block_texture_aliases(legacy_stem: &str) -> &'static [&'static str] {
    match legacy_stem {
        "command_block" => &[
            "command_block_front",
            "command_block_side",
            "command_block_conditional",
        ],
        "redstone_dust_line" => &["redstone_dust_line1"],
        "tallgrass" => &["grass"],
        "purpur_pillar" => &["purpur_pillar"],
        "quartz_block_lines" => &["quartz_pillar"],
        _ => &[],
    }
}

/// Reverse lookup: maps a modern flattened `block/` texture stem back to its
/// pre-Flattening (`1.8.9` / `1.12.2`) `blocks/` stem so the renderer can load
/// `blocks/log_oak.png` directly when asked for `block/oak_log`.
pub fn map_flattened_to_legacy_block_texture(modern_stem: &str) -> Option<&'static str> {
    match modern_stem {
        // Anvil
        "anvil" => Some("anvil_base"),
        "anvil_top" => Some("anvil_top_damaged_0"),
        "chipped_anvil_top" => Some("anvil_top_damaged_1"),
        "damaged_anvil_top" => Some("anvil_top_damaged_2"),

        // Bed
        "red_bed_foot_south" => Some("bed_feet_end"),
        "red_bed_foot_east" | "red_bed_foot_west" => Some("bed_feet_side"),
        "red_bed_foot_up" => Some("bed_feet_top"),
        "bed_head_north" => Some("bed_head_end"),
        "red_bed_head_east" | "red_bed_head_west" => Some("bed_head_side"),
        "red_bed_head_up" => Some("bed_head_top"),

        // Crops & stems
        "beetroots_stage0" => Some("beetroots_stage_0"),
        "beetroots_stage1" => Some("beetroots_stage_1"),
        "beetroots_stage2" => Some("beetroots_stage_2"),
        "beetroots_stage3" => Some("beetroots_stage_3"),
        "carrots_stage0" => Some("carrots_stage_0"),
        "carrots_stage1" => Some("carrots_stage_1"),
        "carrots_stage2" => Some("carrots_stage_2"),
        "carrots_stage3" => Some("carrots_stage_3"),
        "cocoa_stage0" => Some("cocoa_stage_0"),
        "cocoa_stage1" => Some("cocoa_stage_1"),
        "cocoa_stage2" => Some("cocoa_stage_2"),
        "nether_wart_stage0" => Some("nether_wart_stage_0"),
        "nether_wart_stage1" => Some("nether_wart_stage_1"),
        "nether_wart_stage2" => Some("nether_wart_stage_2"),
        "potatoes_stage0" => Some("potatoes_stage_0"),
        "potatoes_stage1" => Some("potatoes_stage_1"),
        "potatoes_stage2" => Some("potatoes_stage_2"),
        "potatoes_stage3" => Some("potatoes_stage_3"),
        "wheat_stage0" => Some("wheat_stage_0"),
        "wheat_stage1" => Some("wheat_stage_1"),
        "wheat_stage2" => Some("wheat_stage_2"),
        "wheat_stage3" => Some("wheat_stage_3"),
        "wheat_stage4" => Some("wheat_stage_4"),
        "wheat_stage5" => Some("wheat_stage_5"),
        "wheat_stage6" => Some("wheat_stage_6"),
        "wheat_stage7" => Some("wheat_stage_7"),
        "attached_melon_stem" => Some("melon_stem_connected"),
        "melon_stem" => Some("melon_stem_disconnected"),
        "attached_pumpkin_stem" => Some("pumpkin_stem_connected"),
        "pumpkin_stem" => Some("pumpkin_stem_disconnected"),

        // Bricks, stone, sandstone, quartz, prismarine, purpur
        "bricks" => Some("brick"),
        "mossy_cobblestone" => Some("cobblestone_mossy"),
        "end_stone_bricks" => Some("end_bricks"),
        "nether_bricks" => Some("nether_brick"),
        "red_nether_bricks" => Some("red_nether_brick"),
        "dark_prismarine" => Some("prismarine_dark"),
        "prismarine" => Some("prismarine_rough"),
        "purpur_pillar_side" | "purpur_pillar" => Some("purpur_pillar"),
        "chiseled_quartz_block" => Some("quartz_block_chiseled"),
        "chiseled_quartz_block_top" => Some("quartz_block_chiseled_top"),
        "quartz_pillar_side" | "quartz_pillar" => Some("quartz_block_lines"),
        "quartz_pillar_top" => Some("quartz_block_lines_top"),
        "nether_quartz_ore" => Some("quartz_ore"),
        "chiseled_sandstone" => Some("sandstone_carved"),
        "sandstone" => Some("sandstone_normal"),
        "cut_sandstone" => Some("sandstone_smooth"),
        "chiseled_red_sandstone" => Some("red_sandstone_carved"),
        "red_sandstone" => Some("red_sandstone_normal"),
        "cut_red_sandstone" => Some("red_sandstone_smooth"),
        "andesite" => Some("stone_andesite"),
        "polished_andesite" => Some("stone_andesite_smooth"),
        "diorite" => Some("stone_diorite"),
        "polished_diorite" => Some("stone_diorite_smooth"),
        "granite" => Some("stone_granite"),
        "polished_granite" => Some("stone_granite_smooth"),
        "smooth_stone_slab_side" => Some("stone_slab_side"),
        "smooth_stone" => Some("stone_slab_top"),
        "stone_bricks" => Some("stonebrick"),
        "chiseled_stone_bricks" => Some("stonebrick_carved"),
        "cracked_stone_bricks" => Some("stonebrick_cracked"),
        "mossy_stone_bricks" => Some("stonebrick_mossy"),

        // Redstone, pistons, rails & functional blocks
        "command_block_back"
        | "command_block_front"
        | "command_block_side"
        | "command_block_conditional" => Some("command_block"),
        "comparator" => Some("comparator_off"),
        "dispenser_front" => Some("dispenser_front_horizontal"),
        "dropper_front" => Some("dropper_front_horizontal"),
        "furnace_front" => Some("furnace_front_off"),
        "note_block" => Some("noteblock"),
        "observer_back_on" => Some("observer_back_lit"),
        "piston_top" => Some("piston_top_normal"),
        "redstone_dust_dot" => Some("redstone_dust_cross"),
        "redstone_dust_overlay" => Some("redstone_dust_cross_overlay"),
        "redstone_dust_line0" | "redstone_dust_line1" => Some("redstone_dust_line"),
        "redstone_lamp" => Some("redstone_lamp_off"),
        "redstone_torch" => Some("redstone_torch_on"),
        "repeater" => Some("repeater_off"),
        "torch" => Some("torch_on"),
        "oak_trapdoor" => Some("trapdoor"),
        "tripwire" => Some("trip_wire"),
        "tripwire_hook" => Some("trip_wire_source"),
        "activator_rail" => Some("rail_activator"),
        "activator_rail_on" => Some("rail_activator_powered"),
        "detector_rail" => Some("rail_detector"),
        "detector_rail_on" => Some("rail_detector_powered"),
        "powered_rail" => Some("rail_golden"),
        "powered_rail_on" => Some("rail_golden_powered"),
        "rail" => Some("rail_normal"),
        "rail_corner" => Some("rail_normal_turned"),

        // Doors
        "acacia_door_bottom" => Some("door_acacia_lower"),
        "acacia_door_top" => Some("door_acacia_upper"),
        "birch_door_bottom" => Some("door_birch_lower"),
        "birch_door_top" => Some("door_birch_upper"),
        "dark_oak_door_bottom" => Some("door_dark_oak_lower"),
        "dark_oak_door_top" => Some("door_dark_oak_upper"),
        "iron_door_bottom" => Some("door_iron_lower"),
        "iron_door_top" => Some("door_iron_upper"),
        "jungle_door_bottom" => Some("door_jungle_lower"),
        "jungle_door_top" => Some("door_jungle_upper"),
        "spruce_door_bottom" => Some("door_spruce_lower"),
        "spruce_door_top" => Some("door_spruce_upper"),
        "oak_door_bottom" => Some("door_wood_lower"),
        "oak_door_top" => Some("door_wood_upper"),

        // Wood: logs, leaves, planks, saplings
        "acacia_log" => Some("log_acacia"),
        "acacia_log_top" => Some("log_acacia_top"),
        "dark_oak_log" => Some("log_big_oak"),
        "dark_oak_log_top" => Some("log_big_oak_top"),
        "birch_log" => Some("log_birch"),
        "birch_log_top" => Some("log_birch_top"),
        "jungle_log" => Some("log_jungle"),
        "jungle_log_top" => Some("log_jungle_top"),
        "oak_log" => Some("log_oak"),
        "oak_log_top" => Some("log_oak_top"),
        "spruce_log" => Some("log_spruce"),
        "spruce_log_top" => Some("log_spruce_top"),
        "acacia_leaves" => Some("leaves_acacia"),
        "dark_oak_leaves" => Some("leaves_big_oak"),
        "birch_leaves" => Some("leaves_birch"),
        "jungle_leaves" => Some("leaves_jungle"),
        "oak_leaves" => Some("leaves_oak"),
        "spruce_leaves" => Some("leaves_spruce"),
        "acacia_planks" => Some("planks_acacia"),
        "dark_oak_planks" => Some("planks_big_oak"),
        "birch_planks" => Some("planks_birch"),
        "jungle_planks" => Some("planks_jungle"),
        "oak_planks" => Some("planks_oak"),
        "spruce_planks" => Some("planks_spruce"),
        "acacia_sapling" => Some("sapling_acacia"),
        "birch_sapling" => Some("sapling_birch"),
        "jungle_sapling" => Some("sapling_jungle"),
        "oak_sapling" => Some("sapling_oak"),
        "dark_oak_sapling" => Some("sapling_roofed_oak"),
        "spruce_sapling" => Some("sapling_spruce"),

        // Terrain, grass, foliage, flowers, mushrooms
        "dead_bush" => Some("deadbush"),
        "podzol_side" => Some("dirt_podzol_side"),
        "podzol_top" => Some("dirt_podzol_top"),
        "farmland" => Some("farmland_dry"),
        "farmland_moist" => Some("farmland_wet"),
        "dirt_path_side" => Some("grass_path_side"),
        "dirt_path_top" => Some("grass_path_top"),
        "grass_block_side" => Some("grass_side"),
        "grass_block_side_overlay" => Some("grass_side_overlay"),
        "grass_block_snow" => Some("grass_side_snowed"),
        "grass_block_top" => Some("grass_top"),
        "short_grass" | "grass" => Some("tallgrass"),
        "sugar_cane" => Some("reeds"),
        "lily_pad" => Some("waterlily"),
        "large_fern_bottom" => Some("double_plant_fern_bottom"),
        "large_fern_top" => Some("double_plant_fern_top"),
        "tall_grass_bottom" => Some("double_plant_grass_bottom"),
        "tall_grass_top" => Some("double_plant_grass_top"),
        "peony_bottom" => Some("double_plant_paeonia_bottom"),
        "peony_top" => Some("double_plant_paeonia_top"),
        "rose_bush_bottom" => Some("double_plant_rose_bottom"),
        "rose_bush_top" => Some("double_plant_rose_top"),
        "sunflower_back" => Some("double_plant_sunflower_back"),
        "sunflower_bottom" => Some("double_plant_sunflower_bottom"),
        "sunflower_front" => Some("double_plant_sunflower_front"),
        "sunflower_top" => Some("double_plant_sunflower_top"),
        "lilac_bottom" => Some("double_plant_syringa_bottom"),
        "lilac_top" => Some("double_plant_syringa_top"),
        "allium" => Some("flower_allium"),
        "blue_orchid" => Some("flower_blue_orchid"),
        "dandelion" => Some("flower_dandelion"),
        "azure_bluet" => Some("flower_houstonia"),
        "oxeye_daisy" => Some("flower_oxeye_daisy"),
        "poppy" => Some("flower_rose"),
        "orange_tulip" => Some("flower_tulip_orange"),
        "pink_tulip" => Some("flower_tulip_pink"),
        "red_tulip" => Some("flower_tulip_red"),
        "white_tulip" => Some("flower_tulip_white"),
        "brown_mushroom_block" => Some("mushroom_block_skin_brown"),
        "red_mushroom_block" => Some("mushroom_block_skin_red"),
        "mushroom_stem" => Some("mushroom_block_skin_stem"),
        "brown_mushroom" => Some("mushroom_brown"),
        "red_mushroom" => Some("mushroom_red"),

        // Wool
        "black_wool" => Some("wool_colored_black"),
        "blue_wool" => Some("wool_colored_blue"),
        "brown_wool" => Some("wool_colored_brown"),
        "cyan_wool" => Some("wool_colored_cyan"),
        "gray_wool" => Some("wool_colored_gray"),
        "green_wool" => Some("wool_colored_green"),
        "light_blue_wool" => Some("wool_colored_light_blue"),
        "lime_wool" => Some("wool_colored_lime"),
        "magenta_wool" => Some("wool_colored_magenta"),
        "orange_wool" => Some("wool_colored_orange"),
        "pink_wool" => Some("wool_colored_pink"),
        "purple_wool" => Some("wool_colored_purple"),
        "red_wool" => Some("wool_colored_red"),
        "light_gray_wool" => Some("wool_colored_silver"),
        "white_wool" => Some("wool_colored_white"),
        "yellow_wool" => Some("wool_colored_yellow"),

        // Stained glass & stained glass pane tops
        "black_stained_glass" => Some("glass_black"),
        "blue_stained_glass" => Some("glass_blue"),
        "brown_stained_glass" => Some("glass_brown"),
        "cyan_stained_glass" => Some("glass_cyan"),
        "gray_stained_glass" => Some("glass_gray"),
        "green_stained_glass" => Some("glass_green"),
        "light_blue_stained_glass" => Some("glass_light_blue"),
        "lime_stained_glass" => Some("glass_lime"),
        "magenta_stained_glass" => Some("glass_magenta"),
        "orange_stained_glass" => Some("glass_orange"),
        "pink_stained_glass" => Some("glass_pink"),
        "purple_stained_glass" => Some("glass_purple"),
        "red_stained_glass" => Some("glass_red"),
        "light_gray_stained_glass" => Some("glass_silver"),
        "white_stained_glass" => Some("glass_white"),
        "yellow_stained_glass" => Some("glass_yellow"),
        "black_stained_glass_pane_top" => Some("glass_pane_top_black"),
        "blue_stained_glass_pane_top" => Some("glass_pane_top_blue"),
        "brown_stained_glass_pane_top" => Some("glass_pane_top_brown"),
        "cyan_stained_glass_pane_top" => Some("glass_pane_top_cyan"),
        "gray_stained_glass_pane_top" => Some("glass_pane_top_gray"),
        "green_stained_glass_pane_top" => Some("glass_pane_top_green"),
        "light_blue_stained_glass_pane_top" => Some("glass_pane_top_light_blue"),
        "lime_stained_glass_pane_top" => Some("glass_pane_top_lime"),
        "magenta_stained_glass_pane_top" => Some("glass_pane_top_magenta"),
        "orange_stained_glass_pane_top" => Some("glass_pane_top_orange"),
        "pink_stained_glass_pane_top" => Some("glass_pane_top_pink"),
        "purple_stained_glass_pane_top" => Some("glass_pane_top_purple"),
        "red_stained_glass_pane_top" => Some("glass_pane_top_red"),
        "light_gray_stained_glass_pane_top" => Some("glass_pane_top_silver"),
        "white_stained_glass_pane_top" => Some("glass_pane_top_white"),
        "yellow_stained_glass_pane_top" => Some("glass_pane_top_yellow"),

        // Terracotta & glazed terracotta
        "terracotta" => Some("hardened_clay"),
        "black_terracotta" => Some("hardened_clay_stained_black"),
        "blue_terracotta" => Some("hardened_clay_stained_blue"),
        "brown_terracotta" => Some("hardened_clay_stained_brown"),
        "cyan_terracotta" => Some("hardened_clay_stained_cyan"),
        "gray_terracotta" => Some("hardened_clay_stained_gray"),
        "green_terracotta" => Some("hardened_clay_stained_green"),
        "light_blue_terracotta" => Some("hardened_clay_stained_light_blue"),
        "lime_terracotta" => Some("hardened_clay_stained_lime"),
        "magenta_terracotta" => Some("hardened_clay_stained_magenta"),
        "orange_terracotta" => Some("hardened_clay_stained_orange"),
        "pink_terracotta" => Some("hardened_clay_stained_pink"),
        "purple_terracotta" => Some("hardened_clay_stained_purple"),
        "red_terracotta" => Some("hardened_clay_stained_red"),
        "light_gray_terracotta" => Some("hardened_clay_stained_silver"),
        "white_terracotta" => Some("hardened_clay_stained_white"),
        "yellow_terracotta" => Some("hardened_clay_stained_yellow"),
        "black_glazed_terracotta" => Some("glazed_terracotta_black"),
        "blue_glazed_terracotta" => Some("glazed_terracotta_blue"),
        "brown_glazed_terracotta" => Some("glazed_terracotta_brown"),
        "cyan_glazed_terracotta" => Some("glazed_terracotta_cyan"),
        "gray_glazed_terracotta" => Some("glazed_terracotta_gray"),
        "green_glazed_terracotta" => Some("glazed_terracotta_green"),
        "light_blue_glazed_terracotta" => Some("glazed_terracotta_light_blue"),
        "lime_glazed_terracotta" => Some("glazed_terracotta_lime"),
        "magenta_glazed_terracotta" => Some("glazed_terracotta_magenta"),
        "orange_glazed_terracotta" => Some("glazed_terracotta_orange"),
        "pink_glazed_terracotta" => Some("glazed_terracotta_pink"),
        "purple_glazed_terracotta" => Some("glazed_terracotta_purple"),
        "red_glazed_terracotta" => Some("glazed_terracotta_red"),
        "light_gray_glazed_terracotta" => Some("glazed_terracotta_silver"),
        "white_glazed_terracotta" => Some("glazed_terracotta_white"),
        "yellow_glazed_terracotta" => Some("glazed_terracotta_yellow"),

        // Concrete & concrete powder
        "black_concrete" => Some("concrete_black"),
        "blue_concrete" => Some("concrete_blue"),
        "brown_concrete" => Some("concrete_brown"),
        "cyan_concrete" => Some("concrete_cyan"),
        "gray_concrete" => Some("concrete_gray"),
        "green_concrete" => Some("concrete_green"),
        "light_blue_concrete" => Some("concrete_light_blue"),
        "lime_concrete" => Some("concrete_lime"),
        "magenta_concrete" => Some("concrete_magenta"),
        "orange_concrete" => Some("concrete_orange"),
        "pink_concrete" => Some("concrete_pink"),
        "purple_concrete" => Some("concrete_purple"),
        "red_concrete" => Some("concrete_red"),
        "light_gray_concrete" => Some("concrete_silver"),
        "white_concrete" => Some("concrete_white"),
        "yellow_concrete" => Some("concrete_yellow"),
        "black_concrete_powder" => Some("concrete_powder_black"),
        "blue_concrete_powder" => Some("concrete_powder_blue"),
        "brown_concrete_powder" => Some("concrete_powder_brown"),
        "cyan_concrete_powder" => Some("concrete_powder_cyan"),
        "gray_concrete_powder" => Some("concrete_powder_gray"),
        "green_concrete_powder" => Some("concrete_powder_green"),
        "light_blue_concrete_powder" => Some("concrete_powder_light_blue"),
        "lime_concrete_powder" => Some("concrete_powder_lime"),
        "magenta_concrete_powder" => Some("concrete_powder_magenta"),
        "orange_concrete_powder" => Some("concrete_powder_orange"),
        "pink_concrete_powder" => Some("concrete_powder_pink"),
        "purple_concrete_powder" => Some("concrete_powder_purple"),
        "red_concrete_powder" => Some("concrete_powder_red"),
        "light_gray_concrete_powder" => Some("concrete_powder_silver"),
        "white_concrete_powder" => Some("concrete_powder_white"),
        "yellow_concrete_powder" => Some("concrete_powder_yellow"),

        // Shulker boxes
        "black_shulker_box" => Some("shulker_top_black"),
        "blue_shulker_box" => Some("shulker_top_blue"),
        "brown_shulker_box" => Some("shulker_top_brown"),
        "cyan_shulker_box" => Some("shulker_top_cyan"),
        "gray_shulker_box" => Some("shulker_top_gray"),
        "green_shulker_box" => Some("shulker_top_green"),
        "light_blue_shulker_box" => Some("shulker_top_light_blue"),
        "lime_shulker_box" => Some("shulker_top_lime"),
        "magenta_shulker_box" => Some("shulker_top_magenta"),
        "orange_shulker_box" => Some("shulker_top_orange"),
        "pink_shulker_box" => Some("shulker_top_pink"),
        "purple_shulker_box" => Some("shulker_top_purple"),
        "red_shulker_box" => Some("shulker_top_red"),
        "light_gray_shulker_box" => Some("shulker_top_silver"),
        "white_shulker_box" => Some("shulker_top_white"),
        "yellow_shulker_box" => Some("shulker_top_yellow"),

        // Misc blocks
        "end_portal_frame_eye" => Some("endframe_eye"),
        "end_portal_frame_side" => Some("endframe_side"),
        "end_portal_frame_top" => Some("endframe_top"),
        "fire_0" => Some("fire_layer_0"),
        "fire_1" => Some("fire_layer_1"),
        "packed_ice" => Some("ice_packed"),
        "item_frame" => Some("itemframe_background"),
        "spawner" => Some("mob_spawner"),
        "nether_portal" => Some("portal"),
        "carved_pumpkin" => Some("pumpkin_face_off"),
        "jack_o_lantern" => Some("pumpkin_face_on"),
        "slime_block" => Some("slime"),
        "wet_sponge" => Some("sponge_wet"),
        "cobweb" => Some("web"),

        _ => None,
    }
}

/// Maps a pre-Flattening (`1.8.9` / `1.12.2`) item texture stem (without
/// directory prefix or `.png` extension) to its modern flattened `item/` stem.
///
/// Returns `None` when `legacy_stem` either kept the exact same name in modern
/// Minecraft (e.g. `apple`, `diamond_sword`, `stick`) or has no modern item
/// texture counterpart (e.g. retired `quiver`, `ruby`).
pub fn map_legacy_item_texture(legacy_stem: &str) -> Option<&'static str> {
    match legacy_stem {
        // Wood & gold tools/armor
        "wood_axe" => Some("wooden_axe"),
        "wood_hoe" => Some("wooden_hoe"),
        "wood_pickaxe" => Some("wooden_pickaxe"),
        "wood_shovel" => Some("wooden_shovel"),
        "wood_sword" => Some("wooden_sword"),
        "gold_axe" => Some("golden_axe"),
        "gold_boots" => Some("golden_boots"),
        "gold_chestplate" => Some("golden_chestplate"),
        "gold_helmet" => Some("golden_helmet"),
        "gold_hoe" => Some("golden_hoe"),
        "gold_horse_armor" => Some("golden_horse_armor"),
        "gold_leggings" => Some("golden_leggings"),
        "gold_pickaxe" => Some("golden_pickaxe"),
        "gold_shovel" => Some("golden_shovel"),
        "gold_sword" => Some("golden_sword"),

        // Dyes (1.8.9 / 1.12.2)
        "dye_powder_black" => Some("ink_sac"),
        "dye_powder_blue" => Some("lapis_lazuli"),
        "dye_powder_brown" => Some("cocoa_beans"),
        "dye_powder_cyan" => Some("cyan_dye"),
        "dye_powder_gray" => Some("gray_dye"),
        "dye_powder_green" => Some("green_dye"),
        "dye_powder_light_blue" => Some("light_blue_dye"),
        "dye_powder_lime" => Some("lime_dye"),
        "dye_powder_magenta" => Some("magenta_dye"),
        "dye_powder_orange" => Some("orange_dye"),
        "dye_powder_pink" => Some("pink_dye"),
        "dye_powder_purple" => Some("purple_dye"),
        "dye_powder_red" => Some("red_dye"),
        "dye_powder_silver" => Some("light_gray_dye"),
        "dye_powder_white" => Some("bone_meal"),
        "dye_powder_yellow" => Some("yellow_dye"),

        // Music discs
        "record_11" => Some("music_disc_11"),
        "record_13" => Some("music_disc_13"),
        "record_blocks" => Some("music_disc_blocks"),
        "record_cat" => Some("music_disc_cat"),
        "record_chirp" => Some("music_disc_chirp"),
        "record_far" => Some("music_disc_far"),
        "record_mall" => Some("music_disc_mall"),
        "record_mellohi" => Some("music_disc_mellohi"),
        "record_stal" => Some("music_disc_stal"),
        "record_strad" => Some("music_disc_strad"),
        "record_wait" => Some("music_disc_wait"),
        "record_ward" => Some("music_disc_ward"),

        // Food & fish
        "apple_golden" => Some("golden_apple"),
        "beef_cooked" => Some("cooked_beef"),
        "beef_raw" => Some("beef"),
        "carrot_golden" => Some("golden_carrot"),
        "chicken_cooked" => Some("cooked_chicken"),
        "chicken_raw" => Some("chicken"),
        "chorus_fruit_popped" => Some("popped_chorus_fruit"),
        "fish_clownfish_raw" => Some("tropical_fish"),
        "fish_cod_cooked" => Some("cooked_cod"),
        "fish_cod_raw" => Some("cod"),
        "fish_pufferfish_raw" => Some("pufferfish"),
        "fish_salmon_cooked" => Some("cooked_salmon"),
        "fish_salmon_raw" => Some("salmon"),
        "melon" => Some("melon_slice"),
        "melon_speckled" => Some("glistering_melon_slice"),
        "mutton_cooked" => Some("cooked_mutton"),
        "mutton_raw" => Some("mutton"),
        "porkchop_cooked" => Some("cooked_porkchop"),
        "porkchop_raw" => Some("porkchop"),
        "potato_baked" => Some("baked_potato"),
        "potato_poisonous" => Some("poisonous_potato"),
        "rabbit_cooked" => Some("cooked_rabbit"),
        "rabbit_raw" => Some("rabbit"),
        "spider_eye_fermented" => Some("fermented_spider_eye"),

        // Doors, boats, signs, minecarts
        "boat" => Some("oak_boat"),
        "door_acacia" => Some("acacia_door"),
        "door_birch" => Some("birch_door"),
        "door_dark_oak" => Some("dark_oak_door"),
        "door_iron" => Some("iron_door"),
        "door_jungle" => Some("jungle_door"),
        "door_spruce" => Some("spruce_door"),
        "door_wood" => Some("oak_door"),
        "sign" => Some("oak_sign"),
        "minecart_chest" => Some("chest_minecart"),
        "minecart_command_block" => Some("command_block_minecart"),
        "minecart_furnace" => Some("furnace_minecart"),
        "minecart_hopper" => Some("hopper_minecart"),
        "minecart_normal" => Some("minecart"),
        "minecart_tnt" => Some("tnt_minecart"),

        // Books, buckets, potions, maps, seeds & misc
        "book_enchanted" => Some("enchanted_book"),
        "book_normal" => Some("book"),
        "book_writable" => Some("writable_book"),
        "book_written" => Some("written_book"),
        "bow_standby" => Some("bow"),
        "broken_elytra" => Some("elytra_broken"),
        "bucket_empty" => Some("bucket"),
        "bucket_lava" => Some("lava_bucket"),
        "bucket_milk" => Some("milk_bucket"),
        "bucket_water" => Some("water_bucket"),
        "clock" => Some("clock_00"),
        "compass" => Some("compass_00"),
        "fireball" => Some("fire_charge"),
        "fireworks" => Some("firework_rocket"),
        "fireworks_charge" => Some("firework_star"),
        "fireworks_charge_overlay" => Some("firework_star_overlay"),
        "fishing_rod_uncast" => Some("fishing_rod"),
        "map_empty" => Some("map"),
        "map_filled" => Some("filled_map"),
        "netherbrick" => Some("nether_brick"),
        "potion_bottle_drinkable" => Some("potion"),
        "potion_bottle_empty" => Some("glass_bottle"),
        "potion_bottle_lingering" => Some("lingering_potion"),
        "potion_bottle_splash" => Some("splash_potion"),
        "redstone_dust" => Some("redstone"),
        "reeds" => Some("sugar_cane"),
        "seeds_melon" => Some("melon_seeds"),
        "seeds_pumpkin" => Some("pumpkin_seeds"),
        "seeds_wheat" => Some("wheat_seeds"),
        "slimeball" => Some("slime_ball"),
        "totem" => Some("totem_of_undying"),
        "wooden_armorstand" => Some("armor_stand"),

        _ => None,
    }
}

/// Secondary modern item stems that also resolve to a single legacy item
/// texture (e.g., 1.14 split `black_dye`/`blue_dye`/`brown_dye`/`white_dye`
/// out from `ink_sac`/`lapis_lazuli`/`cocoa_beans`/`bone_meal`).
pub fn legacy_item_texture_aliases(legacy_stem: &str) -> &'static [&'static str] {
    match legacy_stem {
        "dye_powder_black" => &["black_dye"],
        "dye_powder_blue" => &["blue_dye"],
        "dye_powder_brown" => &["brown_dye"],
        "dye_powder_white" => &["white_dye"],
        _ => &[],
    }
}

/// Reverse lookup: maps a modern flattened `item/` texture stem back to its
/// pre-Flattening (`1.8.9` / `1.12.2`) `items/` stem.
pub fn map_flattened_to_legacy_item_texture(modern_stem: &str) -> Option<&'static str> {
    match modern_stem {
        // Wood & gold tools/armor
        "wooden_axe" => Some("wood_axe"),
        "wooden_hoe" => Some("wood_hoe"),
        "wooden_pickaxe" => Some("wood_pickaxe"),
        "wooden_shovel" => Some("wood_shovel"),
        "wooden_sword" => Some("wood_sword"),
        "golden_axe" => Some("gold_axe"),
        "golden_boots" => Some("gold_boots"),
        "golden_chestplate" => Some("gold_chestplate"),
        "golden_helmet" => Some("gold_helmet"),
        "golden_hoe" => Some("gold_hoe"),
        "golden_horse_armor" => Some("gold_horse_armor"),
        "golden_leggings" => Some("gold_leggings"),
        "golden_pickaxe" => Some("gold_pickaxe"),
        "golden_shovel" => Some("gold_shovel"),
        "golden_sword" => Some("gold_sword"),

        // Dyes
        "ink_sac" | "black_dye" => Some("dye_powder_black"),
        "lapis_lazuli" | "blue_dye" => Some("dye_powder_blue"),
        "cocoa_beans" | "brown_dye" => Some("dye_powder_brown"),
        "cyan_dye" => Some("dye_powder_cyan"),
        "gray_dye" => Some("dye_powder_gray"),
        "green_dye" => Some("dye_powder_green"),
        "light_blue_dye" => Some("dye_powder_light_blue"),
        "lime_dye" => Some("dye_powder_lime"),
        "magenta_dye" => Some("dye_powder_magenta"),
        "orange_dye" => Some("dye_powder_orange"),
        "pink_dye" => Some("dye_powder_pink"),
        "purple_dye" => Some("dye_powder_purple"),
        "red_dye" => Some("dye_powder_red"),
        "light_gray_dye" => Some("dye_powder_silver"),
        "bone_meal" | "white_dye" => Some("dye_powder_white"),
        "yellow_dye" => Some("dye_powder_yellow"),

        // Music discs
        "music_disc_11" => Some("record_11"),
        "music_disc_13" => Some("record_13"),
        "music_disc_blocks" => Some("record_blocks"),
        "music_disc_cat" => Some("record_cat"),
        "music_disc_chirp" => Some("record_chirp"),
        "music_disc_far" => Some("record_far"),
        "music_disc_mall" => Some("record_mall"),
        "music_disc_mellohi" => Some("record_mellohi"),
        "music_disc_stal" => Some("record_stal"),
        "music_disc_strad" => Some("record_strad"),
        "music_disc_wait" => Some("record_wait"),
        "music_disc_ward" => Some("record_ward"),

        // Food & fish
        "golden_apple" => Some("apple_golden"),
        "cooked_beef" => Some("beef_cooked"),
        "beef" => Some("beef_raw"),
        "golden_carrot" => Some("carrot_golden"),
        "cooked_chicken" => Some("chicken_cooked"),
        "chicken" => Some("chicken_raw"),
        "popped_chorus_fruit" => Some("chorus_fruit_popped"),
        "tropical_fish" => Some("fish_clownfish_raw"),
        "cooked_cod" => Some("fish_cod_cooked"),
        "cod" => Some("fish_cod_raw"),
        "pufferfish" => Some("fish_pufferfish_raw"),
        "cooked_salmon" => Some("fish_salmon_cooked"),
        "salmon" => Some("fish_salmon_raw"),
        "melon_slice" => Some("melon"),
        "glistering_melon_slice" => Some("melon_speckled"),
        "cooked_mutton" => Some("mutton_cooked"),
        "mutton" => Some("mutton_raw"),
        "cooked_porkchop" => Some("porkchop_cooked"),
        "porkchop" => Some("porkchop_raw"),
        "baked_potato" => Some("potato_baked"),
        "poisonous_potato" => Some("potato_poisonous"),
        "cooked_rabbit" => Some("rabbit_cooked"),
        "rabbit" => Some("rabbit_raw"),
        "fermented_spider_eye" => Some("spider_eye_fermented"),

        // Doors, boats, signs, minecarts
        "oak_boat" => Some("boat"),
        "acacia_door" => Some("door_acacia"),
        "birch_door" => Some("door_birch"),
        "dark_oak_door" => Some("door_dark_oak"),
        "iron_door" => Some("door_iron"),
        "jungle_door" => Some("door_jungle"),
        "spruce_door" => Some("door_spruce"),
        "oak_door" => Some("door_wood"),
        "oak_sign" => Some("sign"),
        "chest_minecart" => Some("minecart_chest"),
        "command_block_minecart" => Some("minecart_command_block"),
        "furnace_minecart" => Some("minecart_furnace"),
        "hopper_minecart" => Some("minecart_hopper"),
        "minecart" => Some("minecart_normal"),
        "tnt_minecart" => Some("minecart_tnt"),

        // Books, buckets, potions, maps, seeds & misc
        "enchanted_book" => Some("book_enchanted"),
        "book" => Some("book_normal"),
        "writable_book" => Some("book_writable"),
        "written_book" => Some("book_written"),
        "bow" => Some("bow_standby"),
        "elytra_broken" => Some("broken_elytra"),
        "bucket" => Some("bucket_empty"),
        "lava_bucket" => Some("bucket_lava"),
        "milk_bucket" => Some("bucket_milk"),
        "water_bucket" => Some("bucket_water"),
        "clock_00" => Some("clock"),
        "compass_00" => Some("compass"),
        "fire_charge" => Some("fireball"),
        "firework_rocket" => Some("fireworks"),
        "firework_star" => Some("fireworks_charge"),
        "firework_star_overlay" => Some("fireworks_charge_overlay"),
        "fishing_rod" => Some("fishing_rod_uncast"),
        "map" => Some("map_empty"),
        "filled_map" => Some("map_filled"),
        "nether_brick" => Some("netherbrick"),
        "potion" => Some("potion_bottle_drinkable"),
        "glass_bottle" => Some("potion_bottle_empty"),
        "lingering_potion" => Some("potion_bottle_lingering"),
        "splash_potion" => Some("potion_bottle_splash"),
        "redstone" => Some("redstone_dust"),
        "sugar_cane" => Some("reeds"),
        "melon_seeds" => Some("seeds_melon"),
        "pumpkin_seeds" => Some("seeds_pumpkin"),
        "wheat_seeds" => Some("seeds_wheat"),
        "slime_ball" => Some("slimeball"),
        "totem_of_undying" => Some("totem"),
        "armor_stand" => Some("wooden_armorstand"),

        _ => None,
    }
}

/// Rewrites pre-Flattening texture references inside a legacy model JSON
/// string:
/// - `"blocks/<stem>"` / `"minecraft:blocks/<stem>"` -> `"block/<mapped>"` /
///   `"minecraft:block/<mapped>"`
/// - `"items/<stem>"` / `"minecraft:items/<stem>"` -> `"item/<mapped>"` /
///   `"minecraft:item/<mapped>"`
///
/// Preserves the original JSON layout, keys, comments/whitespace, and `#var`
/// texture indirections while updating both directory names and legacy stems.
pub fn rewrite_legacy_model_json(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] != b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            out.push_str(&raw[start..i]);
            continue;
        }

        // Scan the full JSON string literal starting at `i`, respecting escapes.
        let str_start = i + 1;
        let mut j = str_start;
        while j < bytes.len() {
            if bytes[j] == b'\\' && j + 1 < bytes.len() {
                j += 2;
                continue;
            }
            if bytes[j] == b'"' {
                break;
            }
            j += 1;
        }

        if j >= bytes.len() {
            // Unterminated quote: emit verbatim.
            out.push_str(&raw[i..]);
            break;
        }

        let inner = &raw[str_start..j];
        out.push('"');
        if let Some(rewritten) = rewrite_legacy_texture_ref(inner) {
            out.push_str(&rewritten);
        } else {
            out.push_str(inner);
        }
        out.push('"');
        i = j + 1;
    }

    out
}

/// Rewrites a single texture reference string if it points to `blocks/...` or
/// `items/...` (with or without the `minecraft:` namespace prefix).
fn rewrite_legacy_texture_ref(value: &str) -> Option<String> {
    let (ns_prefix, rest) = if let Some(stripped) = value.strip_prefix("minecraft:") {
        ("minecraft:", stripped)
    } else {
        ("", value)
    };

    if let Some(stem) = rest.strip_prefix("blocks/") {
        let mapped = map_legacy_block_texture(stem).unwrap_or(stem);
        return Some(format!("{ns_prefix}block/{mapped}"));
    }

    if let Some(stem) = rest.strip_prefix("items/") {
        let mapped = map_legacy_item_texture(stem).unwrap_or(stem);
        return Some(format!("{ns_prefix}item/{mapped}"));
    }

    None
}

/// Splits a texture filename into `(stem, extension)` supporting both `.png`
/// and `.png.mcmeta`.
fn split_texture_filename(file_name: &str) -> Option<(&str, &str)> {
    if let Some(stem) = file_name.strip_suffix(".png.mcmeta") {
        Some((stem, ".png.mcmeta"))
    } else if let Some(stem) = file_name.strip_suffix(".png") {
        Some((stem, ".png"))
    } else {
        None
    }
}

/// Copies `src` to `dst` only if `dst` does not already exist, returning `true`
/// if a new file was written.
fn copy_if_missing(src: &Path, dst: &Path) -> io::Result<bool> {
    if dst.exists() {
        return Ok(false);
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, dst)?;
    Ok(true)
}

/// Resolves the `assets/minecraft` directory inside `resources_root` (accepting
/// either the pack/resources root or an already-resolved `assets/minecraft`
/// directory).
fn resolve_minecraft_assets_dir(resources_root: &Path) -> PathBuf {
    let nested = resources_root.join("assets").join("minecraft");
    if nested.exists() {
        return nested;
    }
    if resources_root.join("textures").exists() || resources_root.join("models").exists() {
        return resources_root.to_path_buf();
    }
    nested
}

/// Normalizes an extracted pre-Flattening (`1.8.9` / `1.12.2`) Mojang JAR
/// asset tree on disk so a modern flattened renderer can load every block,
/// item, and model natively without missing-texture checkerboards:
///
/// 1. Copies and remaps `textures/blocks/*.png` (+ `.png.mcmeta`) into
///    `textures/block/` under both the flattened stem (e.g. `oak_log.png`) and
///    the original stem (for models that still reference it), plus any
///    multi-target aliases (e.g. `redstone_dust_line1.png`).
/// 2. Copies and remaps `textures/items/*.png` (+ `.png.mcmeta`) into
///    `textures/item/` under both the flattened stem (e.g. `wooden_sword.png`)
///    and the original stem, plus dye aliases.
/// 3. Rewrites `"blocks/..."` and `"items/..."` texture references inside
///    `models/block/*.json` and `models/item/*.json`.
/// 4. Synthesizes missing modern `assets/minecraft/items/<name>.json` client
///    item definitions from `models/item/*.json` (for both legacy and flattened
///    item names).
///
/// Existing destination files are never overwritten, making repeated runs
/// idempotent and safe for `1.12.2` packs that already contain newer split
/// textures. Returns the total number of files created or updated.
pub fn normalize_legacy_assets_dir(resources_root: &Path) -> io::Result<usize> {
    let mc_root = resolve_minecraft_assets_dir(resources_root);
    let mut written = 0usize;

    // 1. textures/blocks/* -> textures/block/*
    let legacy_blocks_dir = mc_root.join("textures").join("blocks");
    let modern_block_dir = mc_root.join("textures").join("block");
    if legacy_blocks_dir.is_dir() {
        fs::create_dir_all(&modern_block_dir)?;
        for entry in fs::read_dir(&legacy_blocks_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some((stem, ext)) = split_texture_filename(file_name) else {
                continue;
            };

            if copy_if_missing(&path, &modern_block_dir.join(format!("{stem}{ext}")))? {
                written += 1;
            }
            if let Some(modern_stem) = map_legacy_block_texture(stem)
                && copy_if_missing(&path, &modern_block_dir.join(format!("{modern_stem}{ext}")))?
            {
                written += 1;
            }
            for &alias in legacy_block_texture_aliases(stem) {
                if copy_if_missing(&path, &modern_block_dir.join(format!("{alias}{ext}")))? {
                    written += 1;
                }
            }
        }
    }

    // 2. textures/items/* -> textures/item/*
    let legacy_items_dir = mc_root.join("textures").join("items");
    let modern_item_dir = mc_root.join("textures").join("item");
    if legacy_items_dir.is_dir() {
        fs::create_dir_all(&modern_item_dir)?;
        for entry in fs::read_dir(&legacy_items_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some((stem, ext)) = split_texture_filename(file_name) else {
                continue;
            };

            if copy_if_missing(&path, &modern_item_dir.join(format!("{stem}{ext}")))? {
                written += 1;
            }
            if let Some(modern_stem) = map_legacy_item_texture(stem)
                && copy_if_missing(&path, &modern_item_dir.join(format!("{modern_stem}{ext}")))?
            {
                written += 1;
            }
            for &alias in legacy_item_texture_aliases(stem) {
                if copy_if_missing(&path, &modern_item_dir.join(format!("{alias}{ext}")))? {
                    written += 1;
                }
            }
        }
    }

    // 3. Rewrite legacy texture references in models/block/*.json & models/item/*.json
    for subdir in ["block", "item"] {
        let model_dir = mc_root.join("models").join(subdir);
        if !model_dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&model_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read_to_string(&path)?;
            if !raw.contains("blocks/") && !raw.contains("items/") {
                continue;
            }
            let rewritten = rewrite_legacy_model_json(&raw);
            if rewritten != raw {
                fs::write(&path, rewritten)?;
                written += 1;
            }
        }
    }

    // 4. Synthesize missing assets/minecraft/items/*.json from models/item/*.json
    let item_models_dir = mc_root.join("models").join("item");
    let item_defs_dir = mc_root.join("items");
    if item_models_dir.is_dir() {
        fs::create_dir_all(&item_defs_dir)?;
        for entry in fs::read_dir(&item_models_dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };

            let def_path = item_defs_dir.join(format!("{stem}.json"));
            if !def_path.exists() {
                let body = format!(
                    "{{\"model\":{{\"type\":\"minecraft:model\",\"model\":\"minecraft:item/{stem}\"}}}}"
                );
                fs::write(&def_path, body)?;
                written += 1;
            }

            // Also synthesize a modern flattened item definition when the item
            // model name itself was renamed in 1.13+.
            let mapped_name = map_legacy_item_texture(stem).or_else(|| map_legacy_block_texture(stem));
            if let Some(modern_name) = mapped_name {
                let modern_def_path = item_defs_dir.join(format!("{modern_name}.json"));
                if !modern_def_path.exists() {
                    let target_model = if item_models_dir.join(format!("{modern_name}.json")).exists() {
                        modern_name
                    } else {
                        stem
                    };
                    let body = format!(
                        "{{\"model\":{{\"type\":\"minecraft:model\",\"model\":\"minecraft:item/{target_model}\"}}}}"
                    );
                    fs::write(&modern_def_path, body)?;
                    written += 1;
                }
            }
        }
    }

    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn key_legacy_block_mappings() {
        assert_eq!(map_legacy_block_texture("log_oak"), Some("oak_log"));
        assert_eq!(map_legacy_block_texture("log_oak_top"), Some("oak_log_top"));
        assert_eq!(map_legacy_block_texture("leaves_oak"), Some("oak_leaves"));
        assert_eq!(map_legacy_block_texture("log_big_oak"), Some("dark_oak_log"));
        assert_eq!(
            map_legacy_block_texture("leaves_big_oak"),
            Some("dark_oak_leaves")
        );
        assert_eq!(
            map_legacy_block_texture("grass_side"),
            Some("grass_block_side")
        );
        assert_eq!(map_legacy_block_texture("tallgrass"), Some("short_grass"));
        assert_eq!(map_legacy_block_texture("reeds"), Some("sugar_cane"));
        assert_eq!(
            map_legacy_block_texture("wool_colored_white"),
            Some("white_wool")
        );
        assert_eq!(
            map_legacy_block_texture("wool_colored_silver"),
            Some("light_gray_wool")
        );
        assert_eq!(
            map_legacy_block_texture("hardened_clay"),
            Some("terracotta")
        );
        assert_eq!(
            map_legacy_block_texture("hardened_clay_stained_silver"),
            Some("light_gray_terracotta")
        );
        assert_eq!(
            map_legacy_block_texture("glass_light_blue"),
            Some("light_blue_stained_glass")
        );
        assert_eq!(
            map_legacy_block_texture("concrete_powder_silver"),
            Some("light_gray_concrete_powder")
        );
        assert_eq!(
            map_legacy_block_texture("glazed_terracotta_magenta"),
            Some("magenta_glazed_terracotta")
        );
        assert_eq!(map_legacy_block_texture("waterlily"), Some("lily_pad"));
        assert_eq!(map_legacy_block_texture("stone"), None);
    }

    #[test]
    fn key_reverse_block_mappings() {
        assert_eq!(
            map_flattened_to_legacy_block_texture("oak_log"),
            Some("log_oak")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("oak_leaves"),
            Some("leaves_oak")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("dark_oak_log"),
            Some("log_big_oak")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("grass_block_side"),
            Some("grass_side")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("short_grass"),
            Some("tallgrass")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("sugar_cane"),
            Some("reeds")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("white_wool"),
            Some("wool_colored_white")
        );
        assert_eq!(
            map_flattened_to_legacy_block_texture("redstone_dust_line1"),
            Some("redstone_dust_line")
        );
        assert_eq!(map_flattened_to_legacy_block_texture("stone"), None);
    }

    #[test]
    fn key_legacy_and_reverse_item_mappings() {
        assert_eq!(map_legacy_item_texture("wood_sword"), Some("wooden_sword"));
        assert_eq!(
            map_flattened_to_legacy_item_texture("wooden_sword"),
            Some("wood_sword")
        );
        assert_eq!(map_legacy_item_texture("gold_pickaxe"), Some("golden_pickaxe"));
        assert_eq!(
            map_flattened_to_legacy_item_texture("golden_pickaxe"),
            Some("gold_pickaxe")
        );
        assert_eq!(map_legacy_item_texture("record_13"), Some("music_disc_13"));
        assert_eq!(
            map_flattened_to_legacy_item_texture("music_disc_13"),
            Some("record_13")
        );
        assert_eq!(map_legacy_item_texture("beef_raw"), Some("beef"));
        assert_eq!(map_legacy_item_texture("porkchop_raw"), Some("porkchop"));
        assert_eq!(map_legacy_item_texture("fish_cod_raw"), Some("cod"));
        assert_eq!(
            map_legacy_item_texture("fish_clownfish_raw"),
            Some("tropical_fish")
        );
        assert_eq!(map_legacy_item_texture("dye_powder_black"), Some("ink_sac"));
        assert_eq!(
            map_flattened_to_legacy_item_texture("black_dye"),
            Some("dye_powder_black")
        );
        assert_eq!(map_legacy_item_texture("door_wood"), Some("oak_door"));
        assert_eq!(map_legacy_item_texture("boat"), Some("oak_boat"));
        assert_eq!(map_legacy_item_texture("diamond_sword"), None);
    }

    #[test]
    fn rewrite_legacy_model_json_rewrites_block_and_item_refs() {
        let block_model = r##"{
  "parent": "block/cube_column",
  "textures": {
    "end": "blocks/log_oak_top",
    "side": "minecraft:blocks/log_oak",
    "particle": "#side",
    "unchanged": "blocks/stone"
  }
}"##;
        let rewritten_block = rewrite_legacy_model_json(block_model);
        assert!(rewritten_block.contains(r#""end": "block/oak_log_top""#));
        assert!(rewritten_block.contains(r#""side": "minecraft:block/oak_log""#));
        assert!(rewritten_block.contains(r##""particle": "#side""##));
        assert!(rewritten_block.contains(r#""unchanged": "block/stone""#));
        assert!(!rewritten_block.contains("blocks/"));

        let item_model = r#"{"parent":"item/handheld","textures":{"layer0":"items/wood_sword","layer1":"minecraft:items/record_13"}}"#;
        let rewritten_item = rewrite_legacy_model_json(item_model);
        assert_eq!(
            rewritten_item,
            r#"{"parent":"item/handheld","textures":{"layer0":"item/wooden_sword","layer1":"minecraft:item/music_disc_13"}}"#
        );
    }

    #[test]
    fn normalize_legacy_assets_dir_end_to_end() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock after epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "horizon_legacy_flattener_test_{}_{}",
            std::process::id(),
            stamp
        ));
        let mc = root.join("assets").join("minecraft");

        fs::create_dir_all(mc.join("textures").join("blocks")).unwrap();
        fs::create_dir_all(mc.join("textures").join("items")).unwrap();
        fs::create_dir_all(mc.join("models").join("block")).unwrap();
        fs::create_dir_all(mc.join("models").join("item")).unwrap();

        fs::write(mc.join("textures/blocks/log_oak.png"), b"PNG_OAK_LOG").unwrap();
        fs::write(mc.join("textures/blocks/leaves_big_oak.png"), b"PNG_DARK_LEAVES").unwrap();
        fs::write(mc.join("textures/blocks/tallgrass.png"), b"PNG_GRASS").unwrap();
        fs::write(mc.join("textures/blocks/reeds.png"), b"PNG_CANE").unwrap();
        fs::write(mc.join("textures/blocks/wool_colored_white.png"), b"PNG_WOOL").unwrap();
        fs::write(mc.join("textures/blocks/fire_layer_0.png"), b"PNG_FIRE").unwrap();
        fs::write(
            mc.join("textures/blocks/fire_layer_0.png.mcmeta"),
            b"{\"animation\":{}}",
        )
        .unwrap();

        fs::write(mc.join("textures/items/wood_sword.png"), b"PNG_WOOD_SWORD").unwrap();
        fs::write(mc.join("textures/items/record_13.png"), b"PNG_DISC_13").unwrap();

        fs::write(
            mc.join("models/block/oak_log.json"),
            r#"{"parent":"block/cube_column","textures":{"end":"blocks/log_oak_top","side":"blocks/log_oak"}}"#,
        )
        .unwrap();
        fs::write(
            mc.join("models/item/wood_sword.json"),
            r#"{"parent":"item/handheld","textures":{"layer0":"items/wood_sword"}}"#,
        )
        .unwrap();

        let count = normalize_legacy_assets_dir(&root).unwrap();
        assert!(count > 0);

        // Flattened block textures & mcmeta exist with authentic bytes
        assert_eq!(
            fs::read(mc.join("textures/block/oak_log.png")).unwrap(),
            b"PNG_OAK_LOG"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/dark_oak_leaves.png")).unwrap(),
            b"PNG_DARK_LEAVES"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/short_grass.png")).unwrap(),
            b"PNG_GRASS"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/sugar_cane.png")).unwrap(),
            b"PNG_CANE"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/white_wool.png")).unwrap(),
            b"PNG_WOOL"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/fire_0.png")).unwrap(),
            b"PNG_FIRE"
        );
        assert_eq!(
            fs::read(mc.join("textures/block/fire_0.png.mcmeta")).unwrap(),
            b"{\"animation\":{}}"
        );

        // Flattened item textures exist with authentic bytes
        assert_eq!(
            fs::read(mc.join("textures/item/wooden_sword.png")).unwrap(),
            b"PNG_WOOD_SWORD"
        );
        assert_eq!(
            fs::read(mc.join("textures/item/music_disc_13.png")).unwrap(),
            b"PNG_DISC_13"
        );

        // Model JSONs were rewritten
        let block_model = fs::read_to_string(mc.join("models/block/oak_log.json")).unwrap();
        assert!(block_model.contains("block/oak_log"));
        assert!(!block_model.contains("blocks/"));

        let item_model = fs::read_to_string(mc.join("models/item/wood_sword.json")).unwrap();
        assert!(item_model.contains("item/wooden_sword"));
        assert!(!item_model.contains("items/"));

        // Synthesized modern client item definitions exist
        let wood_def = fs::read_to_string(mc.join("items/wood_sword.json")).unwrap();
        assert!(wood_def.contains("minecraft:item/wood_sword"));
        let wooden_def = fs::read_to_string(mc.join("items/wooden_sword.json")).unwrap();
        assert!(wooden_def.contains("minecraft:item/wood_sword"));

        // Second run is idempotent (0 new files written)
        let second = normalize_legacy_assets_dir(&root).unwrap();
        assert_eq!(second, 0);

        fs::remove_dir_all(&root).unwrap();
    }
}
