//! Version-gated block and item registry rules derived from official Mojang client JARs
//! (`1.8.9`, `1.12.2`, `1.16.5`, `1.20.1`, `1.21.4`, `26.3`, `26.4`).
//!
//! Ensures older Minecraft versions never expose blocks, items, recipes, or creative-tab
//! entries introduced in later eras, and provides safe progressive block downgrades for
//! worldgen and chunk compatibility.

use horizon_version::GameVersion;

/// Strips an optional `"minecraft:"` namespace prefix so callers may pass either
/// `"minecraft:deepslate"` or `"deepslate"`.
#[inline]
fn normalize_id(raw: &str) -> &str {
    raw.strip_prefix("minecraft:").unwrap_or(raw)
}

/// Returns `true` if `id` is a block introduced in `26.4` (Deep Freeze).
fn is_block_v26_4(id: &str) -> bool {
    matches!(
        id,
        "brittle_ice"
            | "calcite_pillar"
            | "calcite_slab"
            | "calcite_stairs"
            | "calcite_wall"
            | "chiseled_packed_ice"
            | "chiseled_soulshale"
            | "ice_crystal"
            | "icicle"
            | "packed_ice_brick_slab"
            | "packed_ice_brick_stairs"
            | "packed_ice_brick_wall"
            | "packed_ice_bricks"
            | "packed_snow"
            | "polished_calcite"
            | "polished_calcite_brick_slab"
            | "polished_calcite_brick_stairs"
            | "polished_calcite_brick_wall"
            | "polished_calcite_bricks"
            | "polished_calcite_slab"
            | "polished_calcite_stairs"
            | "polished_calcite_wall"
            | "snow_brick_slab"
            | "snow_brick_stairs"
            | "snow_brick_wall"
            | "snow_bricks"
    )
}

/// Returns `true` if `id` is a block introduced in `26.3` (`1.21.5+` drops through `26.3`).
fn is_block_v26_3(id: &str) -> bool {
    if matches!(
        id,
        "bush"
            | "cactus_flower"
            | "copper_torch"
            | "copper_wall_torch"
            | "dried_ghast"
            | "firefly_bush"
            | "golden_dandelion"
            | "iron_chain"
            | "leaf_litter"
            | "orange_poplar_leaves"
            | "potted_golden_dandelion"
            | "potted_poplar_sapling"
            | "red_poplar_leaves"
            | "red_shrub"
            | "shelf_mushroom"
            | "short_dry_grass"
            | "straw_bed"
            | "tall_dry_grass"
            | "test_block"
            | "test_instance_block"
            | "wildflowers"
            | "yellow_poplar_leaves"
    ) {
        return true;
    }

    // Wood shelves (13 variants)
    if id.ends_with("_shelf") {
        return true;
    }

    // Concrete & wool slabs/stairs (16 colors each)
    if id.ends_with("_concrete_slab")
        || id.ends_with("_concrete_stairs")
        || id.ends_with("_wool_slab")
        || id.ends_with("_wool_stairs")
    {
        return true;
    }

    // Poplar wood family
    if id.starts_with("poplar_") || id.starts_with("stripped_poplar_") {
        return true;
    }

    // Sulfur & cinnabar stone families
    if id == "sulfur"
        || id == "chiseled_sulfur"
        || id == "potent_sulfur"
        || id.starts_with("sulfur_")
        || id.starts_with("polished_sulfur")
        || id == "cinnabar"
        || id == "chiseled_cinnabar"
        || id.starts_with("cinnabar_")
        || id.starts_with("polished_cinnabar")
    {
        return true;
    }

    // Copper Age additions (bars, chain, chest, golem statue, lantern, oxidized/waxed lightning rods)
    if id.ends_with("copper_bars")
        || id.ends_with("copper_chain")
        || id.ends_with("copper_chest")
        || id.ends_with("copper_golem_statue")
        || id.ends_with("copper_lantern")
        || (id != "lightning_rod" && id.ends_with("lightning_rod"))
    {
        return true;
    }

    false
}

/// Returns `true` if `id` is a block introduced in `1.21.4` (Tricky Trials + Pale Garden).
fn is_block_v1_21_4(id: &str) -> bool {
    if matches!(
        id,
        "chiseled_resin_bricks"
            | "chiseled_tuff"
            | "chiseled_tuff_bricks"
            | "closed_eyeblossom"
            | "crafter"
            | "creaking_heart"
            | "eyeblossom"
            | "heavy_core"
            | "open_eyeblossom"
            | "pale_hanging_moss"
            | "pale_moss_block"
            | "pale_moss_carpet"
            | "potted_closed_eyeblossom"
            | "potted_open_eyeblossom"
            | "potted_pale_oak_sapling"
            | "trial_spawner"
            | "tuff_bricks"
            | "tuff_slab"
            | "tuff_stairs"
            | "tuff_wall"
            | "vault"
    ) {
        return true;
    }

    if id.starts_with("pale_oak_")
        || id.starts_with("stripped_pale_oak_")
        || id.starts_with("resin_")
        || id.starts_with("polished_tuff")
        || id.starts_with("tuff_brick_")
    {
        return true;
    }

    // Tricky Trials copper blocks (chiseled, bulb, door, grate, trapdoor — all oxidation & waxed states)
    if id.ends_with("chiseled_copper")
        || id.ends_with("copper_bulb")
        || id.ends_with("copper_door")
        || id.ends_with("copper_grate")
        || id.ends_with("copper_trapdoor")
    {
        return true;
    }

    false
}

/// Returns `true` if `id` is a block introduced in `1.20.1`
/// (Caves & Cliffs 1.17/1.18 + The Wild Update 1.19 + Trails & Tales 1.20).
fn is_block_v1_20_1(id: &str) -> bool {
    if matches!(
        id,
        "amethyst_block"
            | "amethyst_cluster"
            | "azalea"
            | "azalea_leaves"
            | "bamboo_block"
            | "bamboo_button"
            | "bamboo_door"
            | "bamboo_fence"
            | "bamboo_fence_gate"
            | "bamboo_hanging_sign"
            | "bamboo_mosaic"
            | "bamboo_mosaic_slab"
            | "bamboo_mosaic_stairs"
            | "bamboo_planks"
            | "bamboo_pressure_plate"
            | "bamboo_sign"
            | "bamboo_slab"
            | "bamboo_stairs"
            | "bamboo_trapdoor"
            | "bamboo_wall_hanging_sign"
            | "bamboo_wall_sign"
            | "big_dripleaf"
            | "big_dripleaf_stem"
            | "budding_amethyst"
            | "calcite"
            | "calibrated_sculk_sensor"
            | "candle"
            | "candle_cake"
            | "cave_vines"
            | "cave_vines_plant"
            | "chiseled_bookshelf"
            | "copper_block"
            | "copper_ore"
            | "decorated_pot"
            | "dripstone_block"
            | "exposed_copper"
            | "flowering_azalea"
            | "flowering_azalea_leaves"
            | "frogspawn"
            | "glow_item_frame"
            | "glow_lichen"
            | "hanging_roots"
            | "large_amethyst_bud"
            | "lava_cauldron"
            | "light"
            | "lightning_rod"
            | "medium_amethyst_bud"
            | "moss_block"
            | "moss_carpet"
            | "mud"
            | "mud_bricks"
            | "muddy_mangrove_roots"
            | "ochre_froglight"
            | "oxidized_copper"
            | "packed_mud"
            | "pearlescent_froglight"
            | "piglin_head"
            | "piglin_wall_head"
            | "pink_petals"
            | "pitcher_crop"
            | "pitcher_plant"
            | "pointed_dripstone"
            | "potted_azalea_bush"
            | "potted_cherry_sapling"
            | "potted_flowering_azalea_bush"
            | "potted_mangrove_propagule"
            | "potted_torchflower"
            | "powder_snow"
            | "powder_snow_cauldron"
            | "raw_copper_block"
            | "raw_gold_block"
            | "raw_iron_block"
            | "rooted_dirt"
            | "sculk"
            | "small_amethyst_bud"
            | "small_dripleaf"
            | "smooth_basalt"
            | "sniffer_egg"
            | "spore_blossom"
            | "stripped_bamboo_block"
            | "suspicious_gravel"
            | "suspicious_sand"
            | "tinted_glass"
            | "torchflower"
            | "torchflower_crop"
            | "tuff"
            | "verdant_froglight"
            | "water_cauldron"
            | "waxed_copper_block"
            | "waxed_exposed_copper"
            | "waxed_oxidized_copper"
            | "waxed_weathered_copper"
            | "weathered_copper"
    ) {
        return true;
    }

    if id.contains("deepslate")
        || id.contains("cut_copper")
        || id.starts_with("sculk_")
        || id.starts_with("mangrove_")
        || id.starts_with("stripped_mangrove_")
        || id.starts_with("cherry_")
        || id.starts_with("stripped_cherry_")
        || id.starts_with("mud_brick_")
        || id.ends_with("_candle")
        || id.ends_with("_candle_cake")
        || id.ends_with("_hanging_sign")
    {
        return true;
    }

    false
}

/// Returns `true` if `id` is a block introduced in `1.16.5`
/// (Update Aquatic 1.13 + Village & Pillage 1.14 + Buzzy Bees 1.15 + Nether Update 1.16).
fn is_block_v1_16_5(id: &str) -> bool {
    if matches!(
        id,
        "ancient_debris"
            | "andesite_slab"
            | "andesite_stairs"
            | "andesite_wall"
            | "bamboo"
            | "bamboo_sapling"
            | "barrel"
            | "basalt"
            | "bee_nest"
            | "beehive"
            | "bell"
            | "blast_furnace"
            | "blue_ice"
            | "brick_wall"
            | "bubble_column"
            | "campfire"
            | "cartography_table"
            | "chain"
            | "chiseled_nether_bricks"
            | "composter"
            | "conduit"
            | "cornflower"
            | "cracked_nether_bricks"
            | "crying_obsidian"
            | "cut_red_sandstone"
            | "cut_red_sandstone_slab"
            | "cut_sandstone"
            | "cut_sandstone_slab"
            | "dark_prismarine_slab"
            | "dark_prismarine_stairs"
            | "diorite_slab"
            | "diorite_stairs"
            | "diorite_wall"
            | "dried_kelp_block"
            | "end_stone_brick_slab"
            | "end_stone_brick_stairs"
            | "end_stone_brick_wall"
            | "fletching_table"
            | "gilded_blackstone"
            | "granite_slab"
            | "granite_stairs"
            | "granite_wall"
            | "grindstone"
            | "honey_block"
            | "honeycomb_block"
            | "jigsaw"
            | "kelp"
            | "kelp_plant"
            | "lantern"
            | "lectern"
            | "lily_of_the_valley"
            | "lodestone"
            | "loom"
            | "mossy_cobblestone_slab"
            | "mossy_cobblestone_stairs"
            | "mossy_stone_brick_slab"
            | "mossy_stone_brick_stairs"
            | "mossy_stone_brick_wall"
            | "nether_brick_wall"
            | "nether_gold_ore"
            | "nether_sprouts"
            | "netherite_block"
            | "polished_andesite_slab"
            | "polished_andesite_stairs"
            | "polished_basalt"
            | "polished_diorite_slab"
            | "polished_diorite_stairs"
            | "polished_granite_slab"
            | "polished_granite_stairs"
            | "potted_bamboo"
            | "potted_cornflower"
            | "potted_crimson_fungus"
            | "potted_crimson_roots"
            | "potted_lily_of_the_valley"
            | "potted_warped_fungus"
            | "potted_warped_roots"
            | "potted_wither_rose"
            | "prismarine_brick_slab"
            | "prismarine_brick_stairs"
            | "prismarine_slab"
            | "prismarine_stairs"
            | "prismarine_wall"
            | "quartz_bricks"
            | "red_nether_brick_slab"
            | "red_nether_brick_stairs"
            | "red_nether_brick_wall"
            | "red_sandstone_wall"
            | "respawn_anchor"
            | "sandstone_wall"
            | "scaffolding"
            | "sea_pickle"
            | "seagrass"
            | "shroomlight"
            | "smithing_table"
            | "smoker"
            | "smooth_quartz"
            | "smooth_quartz_slab"
            | "smooth_quartz_stairs"
            | "smooth_red_sandstone_slab"
            | "smooth_red_sandstone_stairs"
            | "smooth_sandstone_slab"
            | "smooth_sandstone_stairs"
            | "smooth_stone"
            | "smooth_stone_slab"
            | "soul_campfire"
            | "soul_fire"
            | "soul_lantern"
            | "soul_soil"
            | "soul_torch"
            | "soul_wall_torch"
            | "stone_brick_wall"
            | "stone_stairs"
            | "stonecutter"
            | "sweet_berry_bush"
            | "tall_seagrass"
            | "target"
            | "turtle_egg"
            | "twisting_vines"
            | "twisting_vines_plant"
            | "weeping_vines"
            | "weeping_vines_plant"
            | "wither_rose"
    ) {
        return true;
    }

    // Non-oak wood buttons, pressure plates, trapdoors, signs, and all bark wood blocks (1.13/1.14)
    if matches!(
        id,
        "spruce_button"
            | "birch_button"
            | "jungle_button"
            | "acacia_button"
            | "dark_oak_button"
            | "spruce_pressure_plate"
            | "birch_pressure_plate"
            | "jungle_pressure_plate"
            | "acacia_pressure_plate"
            | "dark_oak_pressure_plate"
            | "spruce_trapdoor"
            | "birch_trapdoor"
            | "jungle_trapdoor"
            | "acacia_trapdoor"
            | "dark_oak_trapdoor"
            | "spruce_sign"
            | "spruce_wall_sign"
            | "birch_sign"
            | "birch_wall_sign"
            | "jungle_sign"
            | "jungle_wall_sign"
            | "acacia_sign"
            | "acacia_wall_sign"
            | "dark_oak_sign"
            | "dark_oak_wall_sign"
            | "oak_wood"
            | "spruce_wood"
            | "birch_wood"
            | "jungle_wood"
            | "acacia_wood"
            | "dark_oak_wood"
    ) {
        return true;
    }

    if id.starts_with("crimson_")
        || id.starts_with("warped_")
        || id.starts_with("stripped_")
        || id.contains("blackstone")
        || id.contains("coral")
    {
        return true;
    }

    false
}

/// Returns `true` if `id` is a block introduced in `1.12.2`
/// (Combat 1.9 + Frostburn 1.10 + Exploration 1.11 + World of Color 1.12).
fn is_block_v1_12_2(id: &str) -> bool {
    if matches!(
        id,
        "beetroots"
            | "bone_block"
            | "chain_command_block"
            | "chorus_flower"
            | "chorus_plant"
            | "dirt_path"
            | "dragon_head"
            | "dragon_wall_head"
            | "end_bricks"
            | "end_gateway"
            | "end_rod"
            | "end_stone_bricks"
            | "frosted_ice"
            | "grass_path"
            | "magma"
            | "magma_block"
            | "nether_wart_block"
            | "observer"
            | "red_nether_brick"
            | "red_nether_bricks"
            | "repeating_command_block"
            | "shulker_box"
            | "structure_block"
            | "structure_void"
    ) {
        return true;
    }

    if id.starts_with("purpur_")
        || id.ends_with("_concrete")
        || id.ends_with("_concrete_powder")
        || id.ends_with("_glazed_terracotta")
        || id.ends_with("_shulker_box")
    {
        return true;
    }

    false
}

/// Returns the minimum `GameVersion` in which `block_id` exists in vanilla Minecraft.
///
/// Accepts either bare IDs (`"deepslate"`) or namespaced IDs (`"minecraft:deepslate"`).
/// Classic baseline blocks from `1.8.9` (including 1.13-flattened renames of 1.8.9 blocks
/// such as `short_grass`, `grass_block`, `oak_planks`, `white_wool`, `terracotta`)
/// return [`GameVersion::V1_8_9`].
pub fn min_version_for_block(block_id: &str) -> GameVersion {
    let id = normalize_id(block_id);

    if is_block_v26_4(id) {
        GameVersion::V26_4
    } else if is_block_v26_3(id) {
        GameVersion::V26_3
    } else if is_block_v1_21_4(id) {
        GameVersion::V1_21_4
    } else if is_block_v1_20_1(id) {
        GameVersion::V1_20_1
    } else if is_block_v1_16_5(id) {
        GameVersion::V1_16_5
    } else if is_block_v1_12_2(id) {
        GameVersion::V1_12_2
    } else {
        GameVersion::V1_8_9
    }
}

/// Returns the minimum `GameVersion` for item-only (non-block or item-specific) IDs.
fn min_version_for_item_only(id: &str) -> GameVersion {
    // --- 26.4 Deep Freeze items ---
    if matches!(
        id,
        "cold_sulfur_cube"
            | "cold_sulfur_cube_bucket"
            | "cold_sulfur_cube_spawn_egg"
            | "frostbite"
            | "frostbite_spawn_egg"
            | "ice_ball"
            | "music_disc_flurry"
    ) {
        return GameVersion::V26_4;
    }

    // --- 26.3 / 1.21.5+ items ---
    if matches!(
        id,
        "abandoned_camp_map"
            | "blue_egg"
            | "brown_egg"
            | "buried_ancient_city_map"
            | "buried_mineshaft_map"
            | "buried_treasure_map"
            | "buried_trial_chambers_map"
            | "camel_husk_spawn_egg"
            | "copper_axe"
            | "copper_boots"
            | "copper_chestplate"
            | "copper_golem"
            | "copper_golem_spawn_egg"
            | "copper_helmet"
            | "copper_hoe"
            | "copper_horse_armor"
            | "copper_leggings"
            | "copper_nugget"
            | "copper_pickaxe"
            | "copper_shovel"
            | "copper_sword"
            | "desert_pyramid_map"
            | "desert_village_map"
            | "happy_ghast"
            | "happy_ghast_spawn_egg"
            | "jungle_pyramid_map"
            | "music_disc_bounce"
            | "music_disc_lava_chicken"
            | "music_disc_tears"
            | "nautilus_spawn_egg"
            | "netherite_horse_armor"
            | "ocean_monument_map"
            | "parched_spawn_egg"
            | "plains_village_map"
            | "poplar_boat"
            | "poplar_chest_boat"
            | "savanna_village_map"
            | "snowy_village_map"
            | "sulfur_cube_bucket"
            | "sulfur_cube_spawn_egg"
            | "swamp_hut_map"
            | "taiga_village_map"
            | "warm_ocean_ruins_map"
            | "woodland_mansion_map"
            | "zombie_nautilus_spawn_egg"
    ) || id.ends_with("_harness")
        || id.ends_with("_cushion")
        || id.ends_with("_spear")
        || id.ends_with("_nautilus_armor")
    {
        return GameVersion::V26_3;
    }

    // --- 1.21.4 items (Armored Paws + Tricky Trials + Bundles of Bravery + Pale Garden) ---
    if matches!(
        id,
        "armadillo_scute"
            | "armadillo_spawn_egg"
            | "bogged_spawn_egg"
            | "bolt_armor_trim_smithing_template"
            | "bordure_indented_banner_pattern"
            | "breeze_rod"
            | "breeze_spawn_egg"
            | "creaking_spawn_egg"
            | "field_masoned_banner_pattern"
            | "flow_armor_trim_smithing_template"
            | "flow_banner_pattern"
            | "flow_pottery_sherd"
            | "guster_banner_pattern"
            | "guster_pottery_sherd"
            | "mace"
            | "music_disc_creator"
            | "music_disc_creator_music_box"
            | "music_disc_precipice"
            | "ominous_bottle"
            | "ominous_trial_key"
            | "pale_oak_boat"
            | "pale_oak_chest_boat"
            | "resin_brick"
            | "scrape_pottery_sherd"
            | "trial_key"
            | "wind_charge"
            | "wolf_armor"
    ) || id.ends_with("_bundle")
    {
        return GameVersion::V1_21_4;
    }

    // --- 1.20.1 items (Caves & Cliffs + Wild + Trails & Tales) ---
    if matches!(
        id,
        "allay_spawn_egg"
            | "amethyst_bud"
            | "amethyst_shard"
            | "axolotl_bucket"
            | "axolotl_spawn_egg"
            | "bamboo_chest_raft"
            | "bamboo_raft"
            | "brush"
            | "bundle"
            | "camel_spawn_egg"
            | "cherry_boat"
            | "copper_ingot"
            | "disc_fragment_5"
            | "echo_shard"
            | "ender_dragon_spawn_egg"
            | "frog_spawn_egg"
            | "glow_berries"
            | "glow_ink_sac"
            | "glow_squid_spawn_egg"
            | "goat_horn"
            | "goat_spawn_egg"
            | "iron_golem_spawn_egg"
            | "mangrove_boat"
            | "music_disc_5"
            | "music_disc_otherside"
            | "music_disc_relic"
            | "netherite_upgrade_smithing_template"
            | "pitcher_pod"
            | "pottery_sherd"
            | "powder_snow_bucket"
            | "raw_copper"
            | "raw_gold"
            | "raw_iron"
            | "recovery_compass"
            | "sniffer_spawn_egg"
            | "snow_golem_spawn_egg"
            | "spyglass"
            | "tadpole_bucket"
            | "tadpole_spawn_egg"
            | "torchflower_seeds"
            | "trim"
            | "warden_spawn_egg"
            | "wither_spawn_egg"
    ) || id.ends_with("_chest_boat")
        || id.ends_with("_pottery_sherd")
        || id.ends_with("_armor_trim_smithing_template")
        || id.ends_with("_trim")
    {
        return GameVersion::V1_20_1;
    }

    // --- 1.16.5 items (Update Aquatic + Village & Pillage + Buzzy Bees + Nether Update) ---
    if matches!(
        id,
        "bee_spawn_egg"
            | "cat_spawn_egg"
            | "cod_bucket"
            | "cod_spawn_egg"
            | "creeper_banner_pattern"
            | "crossbow"
            | "debug_stick"
            | "dolphin_spawn_egg"
            | "dried_kelp"
            | "drowned_spawn_egg"
            | "flower_banner_pattern"
            | "fox_spawn_egg"
            | "globe_banner_pattern"
            | "heart_of_the_sea"
            | "hoglin_spawn_egg"
            | "honey_bottle"
            | "honeycomb"
            | "leather_horse_armor"
            | "mojang_banner_pattern"
            | "music_disc_pigstep"
            | "nautilus_shell"
            | "netherite_axe"
            | "netherite_boots"
            | "netherite_chestplate"
            | "netherite_helmet"
            | "netherite_hoe"
            | "netherite_ingot"
            | "netherite_leggings"
            | "netherite_pickaxe"
            | "netherite_scrap"
            | "netherite_shovel"
            | "netherite_sword"
            | "panda_spawn_egg"
            | "phantom_membrane"
            | "phantom_spawn_egg"
            | "piglin_banner_pattern"
            | "piglin_brute_spawn_egg"
            | "piglin_spawn_egg"
            | "pillager_spawn_egg"
            | "pufferfish_bucket"
            | "pufferfish_spawn_egg"
            | "ravager_spawn_egg"
            | "salmon_bucket"
            | "salmon_spawn_egg"
            | "scute"
            | "skull_banner_pattern"
            | "strider_spawn_egg"
            | "suspicious_stew"
            | "sweet_berries"
            | "trader_llama_spawn_egg"
            | "trident"
            | "tropical_fish_bucket"
            | "tropical_fish_spawn_egg"
            | "turtle_helmet"
            | "turtle_scute"
            | "turtle_spawn_egg"
            | "wandering_trader_spawn_egg"
            | "warped_fungus_on_a_stick"
            | "zoglin_spawn_egg"
    ) {
        return GameVersion::V1_16_5;
    }

    // --- 1.12.2 items (Combat + Frostburn + Exploration + World of Color) ---
    if matches!(
        id,
        "acacia_boat"
            | "beetroot"
            | "beetroot_seeds"
            | "beetroot_soup"
            | "birch_boat"
            | "bottle_lingering"
            | "chorus_fruit"
            | "chorus_fruit_popped"
            | "dark_oak_boat"
            | "dragon_breath"
            | "elytra"
            | "end_crystal"
            | "evoker_spawn_egg"
            | "husk_spawn_egg"
            | "iron_nugget"
            | "jungle_boat"
            | "knowledge_book"
            | "lingering_potion"
            | "llama_spawn_egg"
            | "parrot_spawn_egg"
            | "polar_bear_spawn_egg"
            | "popped_chorus_fruit"
            | "shield"
            | "shulker_shell"
            | "shulker_spawn_egg"
            | "spectral_arrow"
            | "spruce_boat"
            | "stray_spawn_egg"
            | "tipped_arrow"
            | "totem"
            | "totem_of_undying"
            | "vex_spawn_egg"
            | "vindicator_spawn_egg"
    ) {
        return GameVersion::V1_12_2;
    }

    GameVersion::V1_8_9
}

/// Returns the minimum `GameVersion` in which `item_id` exists in vanilla Minecraft.
///
/// Accepts either bare IDs (`"mace"`) or namespaced IDs (`"minecraft:mace"`).
/// Block-items automatically inherit their corresponding block's minimum version.
pub fn min_version_for_item(item_id: &str) -> GameVersion {
    let id = normalize_id(item_id);
    let item_ver = min_version_for_item_only(id);
    let block_ver = min_version_for_block(id);
    if item_ver >= block_ver {
        item_ver
    } else {
        block_ver
    }
}

/// Returns `true` if `block_id` is available in `version`.
#[inline]
pub fn is_block_available_in(block_id: &str, version: GameVersion) -> bool {
    min_version_for_block(block_id) <= version
}

/// Returns `true` if `item_id` is available in `version`.
#[inline]
pub fn is_item_available_in(item_id: &str, version: GameVersion) -> bool {
    min_version_for_item(item_id) <= version
}

/// Resolves a wood-part block ID (log, planks, leaves, slab, stairs, etc.) to the
/// corresponding classic `1.8.9` oak equivalent.
fn downgrade_wood_part(id: &str) -> &'static str {
    if id.ends_with("_leaves") {
        "oak_leaves"
    } else if id.ends_with("_planks") || id.ends_with("_mosaic") {
        "oak_planks"
    } else if id.ends_with("_slab") {
        "oak_slab"
    } else if id.ends_with("_stairs") {
        "oak_stairs"
    } else if id.ends_with("_fence_gate") {
        "oak_fence_gate"
    } else if id.ends_with("_fence") {
        "oak_fence"
    } else if id.ends_with("_trapdoor") {
        "oak_trapdoor"
    } else if id.ends_with("_door") {
        "oak_door"
    } else if id.ends_with("_button") {
        "oak_button"
    } else if id.ends_with("_pressure_plate") {
        "oak_pressure_plate"
    } else if id.ends_with("_sapling") || id.ends_with("_propagule") {
        "oak_sapling"
    } else if id.ends_with("_sign") {
        "oak_sign"
    } else if id.ends_with("_shelf") {
        "bookshelf"
    } else if id.ends_with("_log")
        || id.ends_with("_wood")
        || id.ends_with("_stem")
        || id.ends_with("_hyphae")
        || id == "bamboo_block"
        || id == "stripped_bamboo_block"
    {
        "oak_log"
    } else if id.ends_with("_roots") {
        "dirt"
    } else if id.ends_with("_nylium") {
        "netherrack"
    } else if id.ends_with("_fungus") {
        "red_mushroom"
    } else {
        "oak_planks"
    }
}

/// Picks a single-step safe fallback block ID for an unavailable `id` in `version`.
fn single_step_fallback(id: &str, version: GameVersion) -> &'static str {
    // --- 26.4 Deep Freeze ---
    if matches!(
        id,
        "brittle_ice"
            | "chiseled_packed_ice"
            | "ice_crystal"
            | "icicle"
            | "packed_ice_bricks"
            | "packed_ice_brick_slab"
            | "packed_ice_brick_stairs"
            | "packed_ice_brick_wall"
    ) {
        return "packed_ice";
    }
    if matches!(
        id,
        "snow_bricks" | "snow_brick_slab" | "snow_brick_stairs" | "snow_brick_wall" | "packed_snow"
    ) {
        return "snow_block";
    }
    if id == "chiseled_soulshale" {
        return if version >= GameVersion::V1_16_5 {
            "soul_soil"
        } else {
            "soul_sand"
        };
    }
    if id.starts_with("calcite_") || id.starts_with("polished_calcite") {
        return if version >= GameVersion::V1_20_1 {
            "calcite"
        } else {
            "quartz_block"
        };
    }

    // --- 26.3 ---
    if id == "iron_chain" {
        return if version >= GameVersion::V1_16_5 {
            "chain"
        } else {
            "iron_bars"
        };
    }
    if id.ends_with("_shelf") {
        return "bookshelf";
    }
    if id.ends_with("_concrete_slab") || id.ends_with("_concrete_stairs") {
        return if version >= GameVersion::V1_12_2 {
            "white_concrete"
        } else {
            "quartz_block"
        };
    }
    if id.ends_with("_wool_slab") || id.ends_with("_wool_stairs") {
        return "white_wool";
    }
    if id.starts_with("poplar_")
        || id.starts_with("stripped_poplar_")
        || id.ends_with("_poplar_leaves")
    {
        return downgrade_wood_part(id);
    }
    if id == "sulfur_spike" {
        return "netherrack";
    }
    if id == "sulfur"
        || id == "chiseled_sulfur"
        || id == "potent_sulfur"
        || id.starts_with("sulfur_")
        || id.starts_with("polished_sulfur")
    {
        return "sandstone";
    }
    if id == "cinnabar"
        || id == "chiseled_cinnabar"
        || id.starts_with("cinnabar_")
        || id.starts_with("polished_cinnabar")
    {
        return "red_sandstone";
    }
    if id == "dried_ghast" {
        return if version >= GameVersion::V1_12_2 {
            "bone_block"
        } else {
            "quartz_block"
        };
    }
    if id == "straw_bed" {
        return "white_bed";
    }

    // --- 1.21.4 Pale Garden & Tricky Trials ---
    if id.starts_with("pale_oak_") || id.starts_with("stripped_pale_oak_") {
        return downgrade_wood_part(id);
    }
    if id == "creaking_heart" {
        return "oak_log";
    }
    if id == "pale_moss_block" {
        return if version >= GameVersion::V1_20_1 {
            "moss_block"
        } else {
            "grass_block"
        };
    }
    if id == "pale_moss_carpet" {
        return if version >= GameVersion::V1_20_1 {
            "moss_carpet"
        } else {
            "short_grass"
        };
    }
    if id == "pale_hanging_moss" {
        return "vine";
    }
    if id.starts_with("resin_") || id == "chiseled_resin_bricks" {
        return "bricks";
    }
    if id == "trial_spawner" {
        return "spawner";
    }
    if id == "vault" {
        return "chest";
    }
    if id == "crafter" {
        return "crafting_table";
    }
    if id == "heavy_core" {
        return "iron_block";
    }
    if id == "tuff" {
        return "andesite";
    }
    if id.starts_with("tuff_") || id.starts_with("polished_tuff") || id.starts_with("chiseled_tuff")
    {
        return if version >= GameVersion::V1_20_1 {
            "tuff"
        } else {
            "andesite"
        };
    }

    // --- Copper (1.20.1 / 1.21.4 / 26.3) ---
    if id == "copper_ore" || id == "deepslate_copper_ore" {
        return "iron_ore";
    }
    if id.ends_with("copper_bars") || id.ends_with("lightning_rod") {
        return "iron_bars";
    }
    if id.ends_with("copper_chain") {
        return if version >= GameVersion::V1_16_5 {
            "chain"
        } else {
            "iron_bars"
        };
    }
    if id.ends_with("copper_chest") {
        return "chest";
    }
    if id.ends_with("copper_door") {
        return "iron_door";
    }
    if id.ends_with("copper_trapdoor") {
        return "iron_trapdoor";
    }
    if id.ends_with("copper_lantern") {
        return if version >= GameVersion::V1_16_5 {
            "lantern"
        } else {
            "torch"
        };
    }
    if id == "copper_torch" || id == "copper_wall_torch" {
        return "torch";
    }
    if id.ends_with("copper_bulb") {
        return "glowstone";
    }
    if id.contains("copper") {
        return "iron_block";
    }

    // --- Deepslate (1.20.1) ---
    if id == "deepslate_coal_ore" {
        return "coal_ore";
    }
    if id == "deepslate_iron_ore" {
        return "iron_ore";
    }
    if id == "deepslate_gold_ore" {
        return "gold_ore";
    }
    if id == "deepslate_diamond_ore" {
        return "diamond_ore";
    }
    if id == "deepslate_emerald_ore" {
        return "emerald_ore";
    }
    if id == "deepslate_lapis_ore" {
        return "lapis_ore";
    }
    if id == "deepslate_redstone_ore" {
        return "redstone_ore";
    }
    if id.starts_with("cobbled_deepslate") {
        return "cobblestone";
    }
    if id.contains("deepslate_brick") || id.contains("deepslate_tile") {
        return "stone_bricks";
    }
    if id.contains("deepslate") {
        return "stone";
    }

    // --- Other 1.20.1 families ---
    if id.starts_with("mangrove_")
        || id.starts_with("stripped_mangrove_")
        || id.starts_with("cherry_")
        || id.starts_with("stripped_cherry_")
        || id.starts_with("crimson_")
        || id.starts_with("warped_")
        || id.starts_with("stripped_")
        || (id.starts_with("bamboo_") && id != "bamboo_sapling")
    {
        return downgrade_wood_part(id);
    }
    if id.ends_with("_hanging_sign") || id.ends_with("_sign") {
        return "oak_sign";
    }
    if id.ends_with("_wood") {
        return "oak_log";
    }
    if id.ends_with("_button") {
        return "oak_button";
    }
    if id.ends_with("_pressure_plate") {
        return "oak_pressure_plate";
    }
    if id.ends_with("_trapdoor") {
        return "oak_trapdoor";
    }
    if id.contains("amethyst") {
        return "purple_stained_glass";
    }
    if id == "calcite" {
        return "quartz_block";
    }
    if id == "dripstone_block" || id == "pointed_dripstone" {
        return "stone";
    }
    if id == "sculk" || id.starts_with("sculk_") || id == "calibrated_sculk_sensor" {
        return "obsidian";
    }
    if id == "mud" || id == "packed_mud" || id == "muddy_mangrove_roots" || id == "rooted_dirt" {
        return "dirt";
    }
    if id.starts_with("mud_brick") {
        return "bricks";
    }
    if id.ends_with("_froglight") || id == "shroomlight" {
        return "glowstone";
    }
    if id == "powder_snow" {
        return "snow_block";
    }
    if id == "powder_snow_cauldron" || id == "lava_cauldron" || id == "water_cauldron" {
        return "cauldron";
    }
    if id == "raw_iron_block" {
        return "iron_block";
    }
    if id == "raw_gold_block" {
        return "gold_block";
    }
    if id == "tinted_glass" {
        return "glass";
    }
    if id == "moss_block" {
        return "grass_block";
    }
    if id == "moss_carpet" {
        return "short_grass";
    }
    if id.contains("azalea") {
        return "oak_leaves";
    }
    if id == "chiseled_bookshelf" {
        return "bookshelf";
    }
    if id == "decorated_pot" {
        return "flower_pot";
    }
    if id == "suspicious_sand" {
        return "sand";
    }
    if id == "suspicious_gravel" {
        return "gravel";
    }
    if id == "candle" || id.ends_with("_candle") {
        return "torch";
    }
    if id == "candle_cake" || id.ends_with("_candle_cake") {
        return "cake";
    }
    if id == "smooth_basalt" || id == "basalt" || id == "polished_basalt" {
        return "stone";
    }

    // --- 1.16.5 families ---
    if id.contains("blackstone") {
        return "cobblestone";
    }
    if matches!(
        id,
        "ancient_debris" | "netherite_block" | "crying_obsidian" | "respawn_anchor"
    ) {
        return "obsidian";
    }
    if id == "nether_gold_ore" {
        return "netherrack";
    }
    if id == "soul_soil" {
        return "soul_sand";
    }
    if matches!(
        id,
        "soul_lantern" | "lantern" | "soul_campfire" | "campfire" | "soul_torch" | "soul_wall_torch"
    ) {
        return "torch";
    }
    if id == "soul_fire" {
        return "fire";
    }
    if id == "blue_ice" {
        return "packed_ice";
    }
    if id == "barrel" {
        return "chest";
    }
    if id == "smoker" || id == "blast_furnace" {
        return "furnace";
    }
    if matches!(
        id,
        "cartography_table"
            | "fletching_table"
            | "grindstone"
            | "lectern"
            | "loom"
            | "smithing_table"
            | "stonecutter"
            | "composter"
    ) {
        return "crafting_table";
    }
    if id == "lodestone" {
        return "chiseled_stone_bricks";
    }
    if id == "target" {
        return "hay_block";
    }
    if id == "honey_block" || id == "honeycomb_block" {
        return "slime_block";
    }
    if id == "bee_nest" || id == "beehive" {
        return "oak_planks";
    }
    if id == "chain" {
        return "iron_bars";
    }
    if id == "bell" {
        return "gold_block";
    }
    if id == "scaffolding" || id == "bamboo" || id == "bamboo_sapling" {
        return "oak_fence";
    }
    if id == "dried_kelp_block" {
        return "hay_block";
    }
    if id == "conduit" {
        return "sea_lantern";
    }
    if id == "turtle_egg" || id == "sniffer_egg" {
        return "sand";
    }
    if id.contains("coral")
        || matches!(
            id,
            "kelp" | "kelp_plant" | "seagrass" | "tall_seagrass" | "sea_pickle" | "bubble_column"
        )
    {
        return "water";
    }
    if id.starts_with("andesite_") || id.starts_with("polished_andesite_") {
        return "andesite";
    }
    if id.starts_with("diorite_") || id.starts_with("polished_diorite_") {
        return "diorite";
    }
    if id.starts_with("granite_") || id.starts_with("polished_granite_") {
        return "granite";
    }
    if id.starts_with("prismarine_") || id.starts_with("dark_prismarine_") {
        return "prismarine";
    }
    if id.starts_with("mossy_cobblestone_") {
        return "mossy_cobblestone";
    }
    if id.starts_with("mossy_stone_brick_") || id == "stone_brick_wall" {
        return "stone_bricks";
    }
    if id == "brick_wall" {
        return "bricks";
    }
    if id.starts_with("red_sandstone_") || id.starts_with("smooth_red_sandstone_") || id.starts_with("cut_red_sandstone") {
        return "red_sandstone";
    }
    if id.starts_with("sandstone_") || id.starts_with("smooth_sandstone_") || id.starts_with("cut_sandstone") {
        return "sandstone";
    }
    if id.starts_with("smooth_quartz") || id == "quartz_bricks" {
        return "quartz_block";
    }
    if id.starts_with("smooth_stone") || id == "stone_stairs" {
        return "stone";
    }
    if id.starts_with("nether_brick_")
        || id.starts_with("red_nether_brick")
        || id == "chiseled_nether_bricks"
        || id == "cracked_nether_bricks"
        || id == "nether_wart_block"
    {
        return "nether_bricks";
    }
    if id.starts_with("end_stone_brick") || id == "end_bricks" || id.starts_with("purpur_") {
        return "end_stone";
    }

    // --- 1.12.2 families ---
    if id.ends_with("_concrete")
        || id.ends_with("_concrete_powder")
        || id.ends_with("_glazed_terracotta")
    {
        return "terracotta";
    }
    if id == "shulker_box" || id.ends_with("_shulker_box") {
        return "chest";
    }
    if id == "magma_block" || id == "magma" {
        return "netherrack";
    }
    if id == "bone_block" {
        return "quartz_block";
    }
    if id == "observer" {
        return "dispenser";
    }
    if id == "end_rod" {
        return "torch";
    }
    if id == "chorus_plant" || id == "chorus_flower" {
        return "end_stone";
    }
    if id == "grass_path" || id == "dirt_path" {
        return "dirt";
    }
    if id == "frosted_ice" {
        return "ice";
    }
    if id == "beetroots" {
        return "wheat";
    }
    if id == "chain_command_block" || id == "repeating_command_block" {
        return "command_block";
    }
    if id == "dragon_head" || id == "dragon_wall_head" || id == "piglin_head" || id == "piglin_wall_head" {
        return "skeleton_skull";
    }

    // --- Foliage / flowers / plants / technical blocks ---
    if id.starts_with("potted_") {
        return "flower_pot";
    }
    if matches!(
        id,
        "bush"
            | "cactus_flower"
            | "closed_eyeblossom"
            | "cornflower"
            | "eyeblossom"
            | "firefly_bush"
            | "golden_dandelion"
            | "leaf_litter"
            | "lily_of_the_valley"
            | "open_eyeblossom"
            | "pink_petals"
            | "pitcher_crop"
            | "pitcher_plant"
            | "red_shrub"
            | "shelf_mushroom"
            | "short_dry_grass"
            | "sweet_berry_bush"
            | "tall_dry_grass"
            | "torchflower"
            | "torchflower_crop"
            | "wildflowers"
            | "wither_rose"
            | "nether_sprouts"
    ) {
        return "short_grass";
    }
    if matches!(
        id,
        "glow_lichen"
            | "hanging_roots"
            | "cave_vines"
            | "cave_vines_plant"
            | "big_dripleaf"
            | "big_dripleaf_stem"
            | "small_dripleaf"
            | "spore_blossom"
            | "frogspawn"
            | "weeping_vines"
            | "weeping_vines_plant"
            | "twisting_vines"
            | "twisting_vines_plant"
    ) {
        return "vine";
    }
    if matches!(
        id,
        "light" | "structure_void" | "end_gateway" | "glow_item_frame"
    ) {
        return "air";
    }

    "stone"
}

/// Returns a safe vanilla block ID that is guaranteed to be available in `version`.
///
/// - If `block_id` is already available in `version` and is a known vanilla block, returns
///   its canonical un-namespaced `&'static str`.
/// - If `block_id` was introduced in a newer version than `version`, returns a visually and
///   structurally appropriate fallback block available in `version` (for example:
///   `deepslate` -> `"stone"`, `brittle_ice` -> `"packed_ice"`, `pale_oak_log` -> `"oak_log"`).
pub fn downgrade_block_for_version(block_id: &str, version: GameVersion) -> &'static str {
    let id = normalize_id(block_id);

    if is_block_available_in(id, version) {
        if let Ok(idx) = KNOWN_VANILLA_BLOCKS.binary_search(&id) {
            return KNOWN_VANILLA_BLOCKS[idx];
        }
        return if id.contains("air") { "air" } else { "stone" };
    }

    let mut candidate = single_step_fallback(id, version);
    for _ in 0..3 {
        if is_block_available_in(candidate, version) {
            return candidate;
        }
        candidate = single_step_fallback(candidate, version);
    }

    "stone"
}

/// Sorted canonical list of all vanilla blockstate IDs across Mojang client JARs
/// `1.8.9`, `1.12.2`, `1.16.5`, `1.20.1`, `1.21.4`, `26.3`, and `26.4`.
const KNOWN_VANILLA_BLOCKS: &[&str] = &[
    "acacia_button", "acacia_door", "acacia_double_slab", "acacia_fence", "acacia_fence_gate",
    "acacia_hanging_sign", "acacia_leaves", "acacia_log", "acacia_planks", "acacia_pressure_plate",
    "acacia_sapling", "acacia_shelf", "acacia_sign", "acacia_slab", "acacia_stairs",
    "acacia_trapdoor", "acacia_wall_hanging_sign", "acacia_wall_sign", "acacia_wood", "activator_rail",
    "air", "allium", "amethyst_block", "amethyst_cluster", "ancient_debris",
    "andesite", "andesite_slab", "andesite_stairs", "andesite_wall", "anvil",
    "attached_melon_stem", "attached_pumpkin_stem", "azalea", "azalea_leaves", "azure_bluet",
    "bamboo", "bamboo_block", "bamboo_button", "bamboo_door", "bamboo_fence",
    "bamboo_fence_gate", "bamboo_hanging_sign", "bamboo_mosaic", "bamboo_mosaic_slab", "bamboo_mosaic_stairs",
    "bamboo_planks", "bamboo_pressure_plate", "bamboo_sapling", "bamboo_shelf", "bamboo_sign",
    "bamboo_slab", "bamboo_stairs", "bamboo_trapdoor", "bamboo_wall_hanging_sign", "bamboo_wall_sign",
    "barrel", "barrier", "basalt", "beacon", "bed",
    "bedrock", "bee_nest", "beehive", "beetroots", "bell",
    "big_dripleaf", "big_dripleaf_stem", "birch_button", "birch_door", "birch_double_slab",
    "birch_fence", "birch_fence_gate", "birch_hanging_sign", "birch_leaves", "birch_log",
    "birch_planks", "birch_pressure_plate", "birch_sapling", "birch_shelf", "birch_sign",
    "birch_slab", "birch_stairs", "birch_trapdoor", "birch_wall_hanging_sign", "birch_wall_sign",
    "birch_wood", "black_banner", "black_bed", "black_candle", "black_candle_cake",
    "black_carpet", "black_concrete", "black_concrete_powder", "black_concrete_slab", "black_concrete_stairs",
    "black_glazed_terracotta", "black_shulker_box", "black_stained_glass", "black_stained_glass_pane", "black_stained_hardened_clay",
    "black_terracotta", "black_wall_banner", "black_wool", "black_wool_slab", "black_wool_stairs",
    "blackstone", "blackstone_slab", "blackstone_stairs", "blackstone_wall", "blast_furnace",
    "blue_banner", "blue_bed", "blue_candle", "blue_candle_cake", "blue_carpet",
    "blue_concrete", "blue_concrete_powder", "blue_concrete_slab", "blue_concrete_stairs", "blue_glazed_terracotta",
    "blue_ice", "blue_orchid", "blue_shulker_box", "blue_stained_glass", "blue_stained_glass_pane",
    "blue_stained_hardened_clay", "blue_terracotta", "blue_wall_banner", "blue_wool", "blue_wool_slab",
    "blue_wool_stairs", "bone_block", "bookshelf", "brain_coral", "brain_coral_block",
    "brain_coral_fan", "brain_coral_wall_fan", "brewing_stand", "brick_block", "brick_double_slab",
    "brick_slab", "brick_stairs", "brick_wall", "bricks", "brittle_ice",
    "brown_banner", "brown_bed", "brown_candle", "brown_candle_cake", "brown_carpet",
    "brown_concrete", "brown_concrete_powder", "brown_concrete_slab", "brown_concrete_stairs", "brown_glazed_terracotta",
    "brown_mushroom", "brown_mushroom_block", "brown_shulker_box", "brown_stained_glass", "brown_stained_glass_pane",
    "brown_stained_hardened_clay", "brown_terracotta", "brown_wall_banner", "brown_wool", "brown_wool_slab",
    "brown_wool_stairs", "bubble_column", "bubble_coral", "bubble_coral_block", "bubble_coral_fan",
    "bubble_coral_wall_fan", "budding_amethyst", "bush", "cactus", "cactus_flower",
    "cake", "calcite", "calcite_pillar", "calcite_slab", "calcite_stairs",
    "calcite_wall", "calibrated_sculk_sensor", "campfire", "candle", "candle_cake",
    "carrots", "cartography_table", "carved_pumpkin", "cauldron", "cave_air",
    "cave_vines", "cave_vines_plant", "chain", "chain_command_block", "cherry_button",
    "cherry_door", "cherry_fence", "cherry_fence_gate", "cherry_hanging_sign", "cherry_leaves",
    "cherry_log", "cherry_planks", "cherry_pressure_plate", "cherry_sapling", "cherry_shelf",
    "cherry_sign", "cherry_slab", "cherry_stairs", "cherry_trapdoor", "cherry_wall_hanging_sign",
    "cherry_wall_sign", "cherry_wood", "chest", "chipped_anvil", "chiseled_bookshelf",
    "chiseled_brick_monster_egg", "chiseled_cinnabar", "chiseled_copper", "chiseled_deepslate", "chiseled_nether_bricks",
    "chiseled_packed_ice", "chiseled_polished_blackstone", "chiseled_quartz_block", "chiseled_red_sandstone", "chiseled_resin_bricks",
    "chiseled_sandstone", "chiseled_soulshale", "chiseled_stone_bricks", "chiseled_stonebrick", "chiseled_sulfur",
    "chiseled_tuff", "chiseled_tuff_bricks", "chorus_flower", "chorus_plant", "cinnabar",
    "cinnabar_brick_slab", "cinnabar_brick_stairs", "cinnabar_brick_wall", "cinnabar_bricks", "cinnabar_slab",
    "cinnabar_stairs", "cinnabar_wall", "clay", "closed_eyeblossom", "coal_block",
    "coal_ore", "coarse_dirt", "cobbled_deepslate", "cobbled_deepslate_slab", "cobbled_deepslate_stairs",
    "cobbled_deepslate_wall", "cobblestone", "cobblestone_double_slab", "cobblestone_monster_egg", "cobblestone_slab",
    "cobblestone_stairs", "cobblestone_wall", "cobweb", "cocoa", "command_block",
    "comparator", "composter", "conduit", "copper_bars", "copper_block",
    "copper_bulb", "copper_chain", "copper_chest", "copper_door", "copper_golem_statue",
    "copper_grate", "copper_lantern", "copper_ore", "copper_torch", "copper_trapdoor",
    "copper_wall_torch", "cornflower", "cracked_brick_monster_egg", "cracked_deepslate_bricks", "cracked_deepslate_tiles",
    "cracked_nether_bricks", "cracked_polished_blackstone_bricks", "cracked_stone_bricks", "cracked_stonebrick", "crafter",
    "crafting_table", "creaking_heart", "creeper_head", "creeper_wall_head", "crimson_button",
    "crimson_door", "crimson_fence", "crimson_fence_gate", "crimson_fungus", "crimson_hanging_sign",
    "crimson_hyphae", "crimson_nylium", "crimson_planks", "crimson_pressure_plate", "crimson_roots",
    "crimson_shelf", "crimson_sign", "crimson_slab", "crimson_stairs", "crimson_stem",
    "crimson_trapdoor", "crimson_wall_hanging_sign", "crimson_wall_sign", "crying_obsidian", "cut_copper",
    "cut_copper_slab", "cut_copper_stairs", "cut_red_sandstone", "cut_red_sandstone_slab", "cut_sandstone",
    "cut_sandstone_slab", "cyan_banner", "cyan_bed", "cyan_candle", "cyan_candle_cake",
    "cyan_carpet", "cyan_concrete", "cyan_concrete_powder", "cyan_concrete_slab", "cyan_concrete_stairs",
    "cyan_glazed_terracotta", "cyan_shulker_box", "cyan_stained_glass", "cyan_stained_glass_pane", "cyan_stained_hardened_clay",
    "cyan_terracotta", "cyan_wall_banner", "cyan_wool", "cyan_wool_slab", "cyan_wool_stairs",
    "damaged_anvil", "dandelion", "dark_oak_button", "dark_oak_door", "dark_oak_double_slab",
    "dark_oak_fence", "dark_oak_fence_gate", "dark_oak_hanging_sign", "dark_oak_leaves", "dark_oak_log",
    "dark_oak_planks", "dark_oak_pressure_plate", "dark_oak_sapling", "dark_oak_shelf", "dark_oak_sign",
    "dark_oak_slab", "dark_oak_stairs", "dark_oak_trapdoor", "dark_oak_wall_hanging_sign", "dark_oak_wall_sign",
    "dark_oak_wood", "dark_prismarine", "dark_prismarine_slab", "dark_prismarine_stairs", "daylight_detector",
    "daylight_detector_inverted", "dead_brain_coral", "dead_brain_coral_block", "dead_brain_coral_fan", "dead_brain_coral_wall_fan",
    "dead_bubble_coral", "dead_bubble_coral_block", "dead_bubble_coral_fan", "dead_bubble_coral_wall_fan", "dead_bush",
    "dead_fire_coral", "dead_fire_coral_block", "dead_fire_coral_fan", "dead_fire_coral_wall_fan", "dead_horn_coral",
    "dead_horn_coral_block", "dead_horn_coral_fan", "dead_horn_coral_wall_fan", "dead_tube_coral", "dead_tube_coral_block",
    "dead_tube_coral_fan", "dead_tube_coral_wall_fan", "decorated_pot", "deepslate", "deepslate_brick_slab",
    "deepslate_brick_stairs", "deepslate_brick_wall", "deepslate_bricks", "deepslate_coal_ore", "deepslate_copper_ore",
    "deepslate_diamond_ore", "deepslate_emerald_ore", "deepslate_gold_ore", "deepslate_iron_ore", "deepslate_lapis_ore",
    "deepslate_redstone_ore", "deepslate_tile_slab", "deepslate_tile_stairs", "deepslate_tile_wall", "deepslate_tiles",
    "detector_rail", "diamond_block", "diamond_ore", "diorite", "diorite_slab",
    "diorite_stairs", "diorite_wall", "dirt", "dirt_path", "dispenser",
    "double_fern", "double_grass", "double_rose", "dragon_egg", "dragon_head",
    "dragon_wall_head", "dried_ghast", "dried_kelp_block", "dripstone_block", "dropper",
    "emerald_block", "emerald_ore", "enchanting_table", "end_bricks", "end_gateway",
    "end_portal", "end_portal_frame", "end_rod", "end_stone", "end_stone_brick_slab",
    "end_stone_brick_stairs", "end_stone_brick_wall", "end_stone_bricks", "ender_chest", "exposed_chiseled_copper",
    "exposed_copper", "exposed_copper_bars", "exposed_copper_bulb", "exposed_copper_chain", "exposed_copper_chest",
    "exposed_copper_door", "exposed_copper_golem_statue", "exposed_copper_grate", "exposed_copper_lantern", "exposed_copper_trapdoor",
    "exposed_cut_copper", "exposed_cut_copper_slab", "exposed_cut_copper_stairs", "exposed_lightning_rod", "eyeblossom",
    "farmland", "fence", "fence_gate", "fern", "fire",
    "fire_coral", "fire_coral_block", "fire_coral_fan", "fire_coral_wall_fan", "firefly_bush",
    "fletching_table", "flower_pot", "flowering_azalea", "flowering_azalea_leaves", "frogspawn",
    "frosted_ice", "furnace", "gilded_blackstone", "glass", "glass_pane",
    "glow_item_frame", "glow_lichen", "glowstone", "gold_block", "gold_ore",
    "golden_dandelion", "golden_rail", "granite", "granite_slab", "granite_stairs",
    "granite_wall", "grass", "grass_block", "grass_path", "gravel",
    "gray_banner", "gray_bed", "gray_candle", "gray_candle_cake", "gray_carpet",
    "gray_concrete", "gray_concrete_powder", "gray_concrete_slab", "gray_concrete_stairs", "gray_glazed_terracotta",
    "gray_shulker_box", "gray_stained_glass", "gray_stained_glass_pane", "gray_stained_hardened_clay", "gray_terracotta",
    "gray_wall_banner", "gray_wool", "gray_wool_slab", "gray_wool_stairs", "green_banner",
    "green_bed", "green_candle", "green_candle_cake", "green_carpet", "green_concrete",
    "green_concrete_powder", "green_concrete_slab", "green_concrete_stairs", "green_glazed_terracotta", "green_shulker_box",
    "green_stained_glass", "green_stained_glass_pane", "green_stained_hardened_clay", "green_terracotta", "green_wall_banner",
    "green_wool", "green_wool_slab", "green_wool_stairs", "grindstone", "hanging_roots",
    "hardened_clay", "hay_block", "heavy_core", "heavy_weighted_pressure_plate", "honey_block",
    "honeycomb_block", "hopper", "horn_coral", "horn_coral_block", "horn_coral_fan",
    "horn_coral_wall_fan", "houstonia", "ice", "ice_crystal", "icicle",
    "infested_chiseled_stone_bricks", "infested_cobblestone", "infested_cracked_stone_bricks", "infested_deepslate", "infested_mossy_stone_bricks",
    "infested_stone", "infested_stone_bricks", "iron_bars", "iron_block", "iron_chain",
    "iron_door", "iron_ore", "iron_trapdoor", "item_frame", "jack_o_lantern",
    "jigsaw", "jukebox", "jungle_button", "jungle_door", "jungle_double_slab",
    "jungle_fence", "jungle_fence_gate", "jungle_hanging_sign", "jungle_leaves", "jungle_log",
    "jungle_planks", "jungle_pressure_plate", "jungle_sapling", "jungle_shelf", "jungle_sign",
    "jungle_slab", "jungle_stairs", "jungle_trapdoor", "jungle_wall_hanging_sign", "jungle_wall_sign",
    "jungle_wood", "kelp", "kelp_plant", "ladder", "lantern",
    "lapis_block", "lapis_ore", "large_amethyst_bud", "large_fern", "lava",
    "lava_cauldron", "leaf_litter", "lectern", "lever", "light",
    "light_blue_banner", "light_blue_bed", "light_blue_candle", "light_blue_candle_cake", "light_blue_carpet",
    "light_blue_concrete", "light_blue_concrete_powder", "light_blue_concrete_slab", "light_blue_concrete_stairs", "light_blue_glazed_terracotta",
    "light_blue_shulker_box", "light_blue_stained_glass", "light_blue_stained_glass_pane", "light_blue_stained_hardened_clay", "light_blue_terracotta",
    "light_blue_wall_banner", "light_blue_wool", "light_blue_wool_slab", "light_blue_wool_stairs", "light_gray_banner",
    "light_gray_bed", "light_gray_candle", "light_gray_candle_cake", "light_gray_carpet", "light_gray_concrete",
    "light_gray_concrete_powder", "light_gray_concrete_slab", "light_gray_concrete_stairs", "light_gray_glazed_terracotta", "light_gray_shulker_box",
    "light_gray_stained_glass", "light_gray_stained_glass_pane", "light_gray_terracotta", "light_gray_wall_banner", "light_gray_wool",
    "light_gray_wool_slab", "light_gray_wool_stairs", "light_weighted_pressure_plate", "lightning_rod", "lilac",
    "lily_of_the_valley", "lily_pad", "lime_banner", "lime_bed", "lime_candle",
    "lime_candle_cake", "lime_carpet", "lime_concrete", "lime_concrete_powder", "lime_concrete_slab",
    "lime_concrete_stairs", "lime_glazed_terracotta", "lime_shulker_box", "lime_stained_glass", "lime_stained_glass_pane",
    "lime_stained_hardened_clay", "lime_terracotta", "lime_wall_banner", "lime_wool", "lime_wool_slab",
    "lime_wool_stairs", "lit_furnace", "lit_pumpkin", "lit_redstone_lamp", "lit_redstone_ore",
    "lodestone", "loom", "magenta_banner", "magenta_bed", "magenta_candle",
    "magenta_candle_cake", "magenta_carpet", "magenta_concrete", "magenta_concrete_powder", "magenta_concrete_slab",
    "magenta_concrete_stairs", "magenta_glazed_terracotta", "magenta_shulker_box", "magenta_stained_glass", "magenta_stained_glass_pane",
    "magenta_stained_hardened_clay", "magenta_terracotta", "magenta_wall_banner", "magenta_wool", "magenta_wool_slab",
    "magenta_wool_stairs", "magma", "magma_block", "mangrove_button", "mangrove_door",
    "mangrove_fence", "mangrove_fence_gate", "mangrove_hanging_sign", "mangrove_leaves", "mangrove_log",
    "mangrove_planks", "mangrove_pressure_plate", "mangrove_propagule", "mangrove_roots", "mangrove_shelf",
    "mangrove_sign", "mangrove_slab", "mangrove_stairs", "mangrove_trapdoor", "mangrove_wall_hanging_sign",
    "mangrove_wall_sign", "mangrove_wood", "medium_amethyst_bud", "melon", "melon_block",
    "melon_stem", "mob_spawner", "moss_block", "moss_carpet", "mossy_brick_monster_egg",
    "mossy_cobblestone", "mossy_cobblestone_slab", "mossy_cobblestone_stairs", "mossy_cobblestone_wall", "mossy_stone_brick_slab",
    "mossy_stone_brick_stairs", "mossy_stone_brick_wall", "mossy_stone_bricks", "mossy_stonebrick", "moving_piston",
    "mud", "mud_brick_slab", "mud_brick_stairs", "mud_brick_wall", "mud_bricks",
    "muddy_mangrove_roots", "mushroom_stem", "mycelium", "nether_brick", "nether_brick_double_slab",
    "nether_brick_fence", "nether_brick_slab", "nether_brick_stairs", "nether_brick_wall", "nether_bricks",
    "nether_gold_ore", "nether_portal", "nether_quartz_ore", "nether_sprouts", "nether_wart",
    "nether_wart_block", "netherite_block", "netherrack", "note_block", "noteblock",
    "oak_button", "oak_door", "oak_double_slab", "oak_fence", "oak_fence_gate",
    "oak_hanging_sign", "oak_leaves", "oak_log", "oak_planks", "oak_pressure_plate",
    "oak_sapling", "oak_shelf", "oak_sign", "oak_slab", "oak_stairs",
    "oak_trapdoor", "oak_wall_hanging_sign", "oak_wall_sign", "oak_wood", "observer",
    "obsidian", "ochre_froglight", "open_eyeblossom", "orange_banner", "orange_bed",
    "orange_candle", "orange_candle_cake", "orange_carpet", "orange_concrete", "orange_concrete_powder",
    "orange_concrete_slab", "orange_concrete_stairs", "orange_glazed_terracotta", "orange_poplar_leaves", "orange_shulker_box",
    "orange_stained_glass", "orange_stained_glass_pane", "orange_stained_hardened_clay", "orange_terracotta", "orange_tulip",
    "orange_wall_banner", "orange_wool", "orange_wool_slab", "orange_wool_stairs", "oxeye_daisy",
    "oxidized_chiseled_copper", "oxidized_copper", "oxidized_copper_bars", "oxidized_copper_bulb", "oxidized_copper_chain",
    "oxidized_copper_chest", "oxidized_copper_door", "oxidized_copper_golem_statue", "oxidized_copper_grate", "oxidized_copper_lantern",
    "oxidized_copper_trapdoor", "oxidized_cut_copper", "oxidized_cut_copper_slab", "oxidized_cut_copper_stairs", "oxidized_lightning_rod",
    "packed_ice", "packed_ice_brick_slab", "packed_ice_brick_stairs", "packed_ice_brick_wall", "packed_ice_bricks",
    "packed_mud", "packed_snow", "paeonia", "pale_hanging_moss", "pale_moss_block",
    "pale_moss_carpet", "pale_oak_button", "pale_oak_door", "pale_oak_fence", "pale_oak_fence_gate",
    "pale_oak_hanging_sign", "pale_oak_leaves", "pale_oak_log", "pale_oak_planks", "pale_oak_pressure_plate",
    "pale_oak_sapling", "pale_oak_shelf", "pale_oak_sign", "pale_oak_slab", "pale_oak_stairs",
    "pale_oak_trapdoor", "pale_oak_wall_hanging_sign", "pale_oak_wall_sign", "pale_oak_wood", "pearlescent_froglight",
    "peony", "petrified_oak_slab", "piglin_head", "piglin_wall_head", "pink_banner",
    "pink_bed", "pink_candle", "pink_candle_cake", "pink_carpet", "pink_concrete",
    "pink_concrete_powder", "pink_concrete_slab", "pink_concrete_stairs", "pink_glazed_terracotta", "pink_petals",
    "pink_shulker_box", "pink_stained_glass", "pink_stained_glass_pane", "pink_stained_hardened_clay", "pink_terracotta",
    "pink_tulip", "pink_wall_banner", "pink_wool", "pink_wool_slab", "pink_wool_stairs",
    "piston", "piston_head", "pitcher_crop", "pitcher_plant", "player_head",
    "player_wall_head", "podzol", "pointed_dripstone", "polished_andesite", "polished_andesite_slab",
    "polished_andesite_stairs", "polished_basalt", "polished_blackstone", "polished_blackstone_brick_slab", "polished_blackstone_brick_stairs",
    "polished_blackstone_brick_wall", "polished_blackstone_bricks", "polished_blackstone_button", "polished_blackstone_pressure_plate", "polished_blackstone_slab",
    "polished_blackstone_stairs", "polished_blackstone_wall", "polished_calcite", "polished_calcite_brick_slab", "polished_calcite_brick_stairs",
    "polished_calcite_brick_wall", "polished_calcite_bricks", "polished_calcite_slab", "polished_calcite_stairs", "polished_calcite_wall",
    "polished_cinnabar", "polished_cinnabar_slab", "polished_cinnabar_stairs", "polished_cinnabar_wall", "polished_deepslate",
    "polished_deepslate_slab", "polished_deepslate_stairs", "polished_deepslate_wall", "polished_diorite", "polished_diorite_slab",
    "polished_diorite_stairs", "polished_granite", "polished_granite_slab", "polished_granite_stairs", "polished_sulfur",
    "polished_sulfur_slab", "polished_sulfur_stairs", "polished_sulfur_wall", "polished_tuff", "polished_tuff_slab",
    "polished_tuff_stairs", "polished_tuff_wall", "poplar_button", "poplar_door", "poplar_fence",
    "poplar_fence_gate", "poplar_hanging_sign", "poplar_log", "poplar_planks", "poplar_pressure_plate",
    "poplar_sapling", "poplar_shelf", "poplar_sign", "poplar_slab", "poplar_stairs",
    "poplar_trapdoor", "poplar_wall_hanging_sign", "poplar_wall_sign", "poplar_wood", "poppy",
    "portal", "potatoes", "potent_sulfur", "potted_acacia_sapling", "potted_allium",
    "potted_azalea_bush", "potted_azure_bluet", "potted_bamboo", "potted_birch_sapling", "potted_blue_orchid",
    "potted_brown_mushroom", "potted_cactus", "potted_cherry_sapling", "potted_closed_eyeblossom", "potted_cornflower",
    "potted_crimson_fungus", "potted_crimson_roots", "potted_dandelion", "potted_dark_oak_sapling", "potted_dead_bush",
    "potted_fern", "potted_flowering_azalea_bush", "potted_golden_dandelion", "potted_jungle_sapling", "potted_lily_of_the_valley",
    "potted_mangrove_propagule", "potted_oak_sapling", "potted_open_eyeblossom", "potted_orange_tulip", "potted_oxeye_daisy",
    "potted_pale_oak_sapling", "potted_pink_tulip", "potted_poplar_sapling", "potted_poppy", "potted_red_mushroom",
    "potted_red_tulip", "potted_spruce_sapling", "potted_torchflower", "potted_warped_fungus", "potted_warped_roots",
    "potted_white_tulip", "potted_wither_rose", "powder_snow", "powder_snow_cauldron", "powered_comparator",
    "powered_rail", "powered_repeater", "prismarine", "prismarine_brick_slab", "prismarine_brick_stairs",
    "prismarine_bricks", "prismarine_slab", "prismarine_stairs", "prismarine_wall", "pumpkin",
    "pumpkin_stem", "purple_banner", "purple_bed", "purple_candle", "purple_candle_cake",
    "purple_carpet", "purple_concrete", "purple_concrete_powder", "purple_concrete_slab", "purple_concrete_stairs",
    "purple_glazed_terracotta", "purple_shulker_box", "purple_stained_glass", "purple_stained_glass_pane", "purple_stained_hardened_clay",
    "purple_terracotta", "purple_wall_banner", "purple_wool", "purple_wool_slab", "purple_wool_stairs",
    "purpur_block", "purpur_double_slab", "purpur_pillar", "purpur_slab", "purpur_stairs",
    "quartz_block", "quartz_bricks", "quartz_column", "quartz_double_slab", "quartz_ore",
    "quartz_pillar", "quartz_slab", "quartz_stairs", "rail", "raw_copper_block",
    "raw_gold_block", "raw_iron_block", "red_banner", "red_bed", "red_candle",
    "red_candle_cake", "red_carpet", "red_concrete", "red_concrete_powder", "red_concrete_slab",
    "red_concrete_stairs", "red_glazed_terracotta", "red_mushroom", "red_mushroom_block", "red_nether_brick",
    "red_nether_brick_slab", "red_nether_brick_stairs", "red_nether_brick_wall", "red_nether_bricks", "red_poplar_leaves",
    "red_sand", "red_sandstone", "red_sandstone_double_slab", "red_sandstone_slab", "red_sandstone_stairs",
    "red_sandstone_wall", "red_shrub", "red_shulker_box", "red_stained_glass", "red_stained_glass_pane",
    "red_stained_hardened_clay", "red_terracotta", "red_tulip", "red_wall_banner", "red_wool",
    "red_wool_slab", "red_wool_stairs", "redstone_block", "redstone_lamp", "redstone_ore",
    "redstone_torch", "redstone_wall_torch", "redstone_wire", "reeds", "reinforced_deepslate",
    "repeater", "repeating_command_block", "resin_block", "resin_brick_slab", "resin_brick_stairs",
    "resin_brick_wall", "resin_bricks", "resin_clump", "respawn_anchor", "rooted_dirt",
    "rose_bush", "sand", "sandstone", "sandstone_double_slab", "sandstone_slab",
    "sandstone_stairs", "sandstone_wall", "scaffolding", "sculk", "sculk_catalyst",
    "sculk_sensor", "sculk_shrieker", "sculk_vein", "sea_lantern", "sea_pickle",
    "seagrass", "shelf_mushroom", "short_dry_grass", "short_grass", "shroomlight",
    "shulker_box", "silver_carpet", "silver_concrete", "silver_concrete_powder", "silver_glazed_terracotta",
    "silver_stained_glass", "silver_stained_glass_pane", "silver_stained_hardened_clay", "silver_wool", "skeleton_skull",
    "skeleton_wall_skull", "slime", "slime_block", "small_amethyst_bud", "small_dripleaf",
    "smithing_table", "smoker", "smooth_andesite", "smooth_basalt", "smooth_diorite",
    "smooth_granite", "smooth_quartz", "smooth_quartz_slab", "smooth_quartz_stairs", "smooth_red_sandstone",
    "smooth_red_sandstone_slab", "smooth_red_sandstone_stairs", "smooth_sandstone", "smooth_sandstone_slab", "smooth_sandstone_stairs",
    "smooth_stone", "smooth_stone_slab", "sniffer_egg", "snow", "snow_block",
    "snow_brick_slab", "snow_brick_stairs", "snow_brick_wall", "snow_bricks", "snow_layer",
    "soul_campfire", "soul_fire", "soul_lantern", "soul_sand", "soul_soil",
    "soul_torch", "soul_wall_torch", "spawner", "sponge", "spore_blossom",
    "spruce_button", "spruce_door", "spruce_double_slab", "spruce_fence", "spruce_fence_gate",
    "spruce_hanging_sign", "spruce_leaves", "spruce_log", "spruce_planks", "spruce_pressure_plate",
    "spruce_sapling", "spruce_shelf", "spruce_sign", "spruce_slab", "spruce_stairs",
    "spruce_trapdoor", "spruce_wall_hanging_sign", "spruce_wall_sign", "spruce_wood", "sticky_piston",
    "stone", "stone_brick_double_slab", "stone_brick_monster_egg", "stone_brick_slab", "stone_brick_stairs",
    "stone_brick_wall", "stone_bricks", "stone_button", "stone_double_slab", "stone_monster_egg",
    "stone_pressure_plate", "stone_slab", "stone_stairs", "stonebrick", "stonecutter",
    "straw_bed", "stripped_acacia_log", "stripped_acacia_wood", "stripped_bamboo_block", "stripped_birch_log",
    "stripped_birch_wood", "stripped_cherry_log", "stripped_cherry_wood", "stripped_crimson_hyphae", "stripped_crimson_stem",
    "stripped_dark_oak_log", "stripped_dark_oak_wood", "stripped_jungle_log", "stripped_jungle_wood", "stripped_mangrove_log",
    "stripped_mangrove_wood", "stripped_oak_log", "stripped_oak_wood", "stripped_pale_oak_log", "stripped_pale_oak_wood",
    "stripped_poplar_log", "stripped_poplar_wood", "stripped_spruce_log", "stripped_spruce_wood", "stripped_warped_hyphae",
    "stripped_warped_stem", "structure_block", "structure_void", "sugar_cane", "sulfur",
    "sulfur_brick_slab", "sulfur_brick_stairs", "sulfur_brick_wall", "sulfur_bricks", "sulfur_slab",
    "sulfur_spike", "sulfur_stairs", "sulfur_wall", "sunflower", "suspicious_gravel",
    "suspicious_sand", "sweet_berry_bush", "syringa", "tall_dry_grass", "tall_grass",
    "tall_seagrass", "target", "terracotta", "test_block", "test_instance_block",
    "tinted_glass", "tnt", "torch", "torchflower", "torchflower_crop",
    "trapdoor", "trapped_chest", "trial_spawner", "tripwire", "tripwire_hook",
    "tube_coral", "tube_coral_block", "tube_coral_fan", "tube_coral_wall_fan", "tuff",
    "tuff_brick_slab", "tuff_brick_stairs", "tuff_brick_wall", "tuff_bricks", "tuff_slab",
    "tuff_stairs", "tuff_wall", "turtle_egg", "twisting_vines", "twisting_vines_plant",
    "unlit_redstone_torch", "unpowered_comparator", "unpowered_repeater", "vault", "verdant_froglight",
    "vine", "void_air", "wall_torch", "warped_button", "warped_door",
    "warped_fence", "warped_fence_gate", "warped_fungus", "warped_hanging_sign", "warped_hyphae",
    "warped_nylium", "warped_planks", "warped_pressure_plate", "warped_roots", "warped_shelf",
    "warped_sign", "warped_slab", "warped_stairs", "warped_stem", "warped_trapdoor",
    "warped_wall_hanging_sign", "warped_wall_sign", "warped_wart_block", "water", "water_cauldron",
    "waterlily", "waxed_chiseled_copper", "waxed_copper_bars", "waxed_copper_block", "waxed_copper_bulb",
    "waxed_copper_chain", "waxed_copper_chest", "waxed_copper_door", "waxed_copper_golem_statue", "waxed_copper_grate",
    "waxed_copper_lantern", "waxed_copper_trapdoor", "waxed_cut_copper", "waxed_cut_copper_slab", "waxed_cut_copper_stairs",
    "waxed_exposed_chiseled_copper", "waxed_exposed_copper", "waxed_exposed_copper_bars", "waxed_exposed_copper_bulb", "waxed_exposed_copper_chain",
    "waxed_exposed_copper_chest", "waxed_exposed_copper_door", "waxed_exposed_copper_golem_statue", "waxed_exposed_copper_grate", "waxed_exposed_copper_lantern",
    "waxed_exposed_copper_trapdoor", "waxed_exposed_cut_copper", "waxed_exposed_cut_copper_slab", "waxed_exposed_cut_copper_stairs", "waxed_exposed_lightning_rod",
    "waxed_lightning_rod", "waxed_oxidized_chiseled_copper", "waxed_oxidized_copper", "waxed_oxidized_copper_bars", "waxed_oxidized_copper_bulb",
    "waxed_oxidized_copper_chain", "waxed_oxidized_copper_chest", "waxed_oxidized_copper_door", "waxed_oxidized_copper_golem_statue", "waxed_oxidized_copper_grate",
    "waxed_oxidized_copper_lantern", "waxed_oxidized_copper_trapdoor", "waxed_oxidized_cut_copper", "waxed_oxidized_cut_copper_slab", "waxed_oxidized_cut_copper_stairs",
    "waxed_oxidized_lightning_rod", "waxed_weathered_chiseled_copper", "waxed_weathered_copper", "waxed_weathered_copper_bars", "waxed_weathered_copper_bulb",
    "waxed_weathered_copper_chain", "waxed_weathered_copper_chest", "waxed_weathered_copper_door", "waxed_weathered_copper_golem_statue", "waxed_weathered_copper_grate",
    "waxed_weathered_copper_lantern", "waxed_weathered_copper_trapdoor", "waxed_weathered_cut_copper", "waxed_weathered_cut_copper_slab", "waxed_weathered_cut_copper_stairs",
    "waxed_weathered_lightning_rod", "weathered_chiseled_copper", "weathered_copper", "weathered_copper_bars", "weathered_copper_bulb",
    "weathered_copper_chain", "weathered_copper_chest", "weathered_copper_door", "weathered_copper_golem_statue", "weathered_copper_grate",
    "weathered_copper_lantern", "weathered_copper_trapdoor", "weathered_cut_copper", "weathered_cut_copper_slab", "weathered_cut_copper_stairs",
    "weathered_lightning_rod", "web", "weeping_vines", "weeping_vines_plant", "wet_sponge",
    "wheat", "white_banner", "white_bed", "white_candle", "white_candle_cake",
    "white_carpet", "white_concrete", "white_concrete_powder", "white_concrete_slab", "white_concrete_stairs",
    "white_glazed_terracotta", "white_shulker_box", "white_stained_glass", "white_stained_glass_pane", "white_stained_hardened_clay",
    "white_terracotta", "white_tulip", "white_wall_banner", "white_wool", "white_wool_slab",
    "white_wool_stairs", "wildflowers", "wither_rose", "wither_skeleton_skull", "wither_skeleton_wall_skull",
    "wood_old_double_slab", "wood_old_slab", "wooden_button", "wooden_door", "wooden_pressure_plate",
    "yellow_banner", "yellow_bed", "yellow_candle", "yellow_candle_cake", "yellow_carpet",
    "yellow_concrete", "yellow_concrete_powder", "yellow_concrete_slab", "yellow_concrete_stairs", "yellow_glazed_terracotta",
    "yellow_poplar_leaves", "yellow_shulker_box", "yellow_stained_glass", "yellow_stained_glass_pane", "yellow_stained_hardened_clay",
    "yellow_terracotta", "yellow_wall_banner", "yellow_wool", "yellow_wool_slab", "yellow_wool_stairs",
    "zombie_head", "zombie_wall_head",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vanilla_blocks_is_strictly_sorted() {
        for pair in KNOWN_VANILLA_BLOCKS.windows(2) {
            assert!(
                pair[0] < pair[1],
                "KNOWN_VANILLA_BLOCKS out of order: {:?} >= {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn v26_4_deep_freeze_blocks_and_items_strictly_gated() {
        let blocks_26_4 = [
            "brittle_ice",
            "icicle",
            "ice_crystal",
            "chiseled_packed_ice",
            "chiseled_soulshale",
            "packed_ice_bricks",
            "packed_ice_brick_slab",
            "packed_ice_brick_stairs",
            "packed_ice_brick_wall",
            "calcite_pillar",
            "calcite_slab",
            "calcite_stairs",
            "calcite_wall",
            "polished_calcite",
            "polished_calcite_bricks",
            "snow_bricks",
            "snow_brick_slab",
            "snow_brick_stairs",
            "snow_brick_wall",
            "packed_snow",
        ];
        for id in blocks_26_4 {
            assert_eq!(min_version_for_block(id), GameVersion::V26_4, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V26_4), "block {id} in 26.4");
            assert!(!is_block_available_in(id, GameVersion::V26_3), "block {id} leaked to 26.3");
            assert!(!is_block_available_in(id, GameVersion::V1_8_9), "block {id} leaked to 1.8.9");
        }

        let items_26_4 = [
            "brittle_ice",
            "icicle",
            "cold_sulfur_cube",
            "frostbite",
            "frostbite_spawn_egg",
            "ice_ball",
            "music_disc_flurry",
            "packed_snow",
        ];
        for id in items_26_4 {
            assert_eq!(min_version_for_item(id), GameVersion::V26_4, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V26_4), "item {id} in 26.4");
            assert!(!is_item_available_in(id, GameVersion::V26_3), "item {id} leaked to 26.3");
        }
    }

    #[test]
    fn v26_3_additions_strictly_gated() {
        let blocks_26_3 = [
            "firefly_bush",
            "bush",
            "leaf_litter",
            "wildflowers",
            "cactus_flower",
            "short_dry_grass",
            "tall_dry_grass",
            "dried_ghast",
            "oak_shelf",
            "pale_oak_shelf",
            "white_concrete_slab",
            "red_wool_stairs",
            "poplar_log",
            "orange_poplar_leaves",
            "sulfur",
            "cinnabar_bricks",
            "copper_bars",
            "copper_chain",
            "copper_chest",
            "copper_golem_statue",
            "copper_lantern",
            "copper_torch",
            "exposed_lightning_rod",
            "iron_chain",
        ];
        for id in blocks_26_3 {
            assert_eq!(min_version_for_block(id), GameVersion::V26_3, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V26_3));
            assert!(is_block_available_in(id, GameVersion::V26_4));
            assert!(!is_block_available_in(id, GameVersion::V1_21_4));
        }

        let items_26_3 = [
            "happy_ghast",
            "happy_ghast_spawn_egg",
            "copper_golem",
            "copper_golem_spawn_egg",
            "copper_sword",
            "copper_helmet",
            "diamond_spear",
            "white_harness",
            "red_cushion",
            "music_disc_tears",
            "music_disc_lava_chicken",
            "blue_egg",
            "brown_egg",
        ];
        for id in items_26_3 {
            assert_eq!(min_version_for_item(id), GameVersion::V26_3, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V26_3));
            assert!(!is_item_available_in(id, GameVersion::V1_21_4));
        }
    }

    #[test]
    fn v1_21_4_pale_garden_and_tricky_trials_gated() {
        let blocks_1_21_4 = [
            "pale_oak_log",
            "pale_oak_planks",
            "stripped_pale_oak_log",
            "pale_moss_block",
            "pale_moss_carpet",
            "pale_hanging_moss",
            "creaking_heart",
            "open_eyeblossom",
            "closed_eyeblossom",
            "eyeblossom",
            "resin_block",
            "resin_bricks",
            "chiseled_resin_bricks",
            "heavy_core",
            "trial_spawner",
            "vault",
            "crafter",
            "copper_bulb",
            "waxed_oxidized_copper_bulb",
            "copper_grate",
            "copper_door",
            "copper_trapdoor",
            "chiseled_copper",
            "tuff_bricks",
            "polished_tuff_stairs",
        ];
        for id in blocks_1_21_4 {
            assert_eq!(min_version_for_block(id), GameVersion::V1_21_4, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V1_21_4));
            assert!(!is_block_available_in(id, GameVersion::V1_20_1));
        }

        let items_1_21_4 = [
            "mace",
            "breeze_rod",
            "wind_charge",
            "trial_key",
            "ominous_trial_key",
            "ominous_bottle",
            "wolf_armor",
            "armadillo_scute",
            "resin_brick",
            "blue_bundle",
            "pale_oak_boat",
            "music_disc_creator",
        ];
        for id in items_1_21_4 {
            assert_eq!(min_version_for_item(id), GameVersion::V1_21_4, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V1_21_4));
            assert!(!is_item_available_in(id, GameVersion::V1_20_1));
        }
    }

    #[test]
    fn v1_20_1_caves_wild_trails_gated() {
        let blocks_1_20_1 = [
            "deepslate",
            "deepslate_diamond_ore",
            "cobbled_deepslate",
            "copper_block",
            "copper_ore",
            "waxed_exposed_cut_copper_stairs",
            "amethyst_block",
            "budding_amethyst",
            "dripstone_block",
            "pointed_dripstone",
            "sculk",
            "sculk_sensor",
            "calibrated_sculk_sensor",
            "mangrove_log",
            "cherry_planks",
            "bamboo_mosaic",
            "bamboo_mosaic_stairs",
            "oak_hanging_sign",
            "sniffer_egg",
            "ochre_froglight",
            "mud",
            "mud_bricks",
            "tuff",
            "calcite",
            "powder_snow",
            "candle",
            "red_candle",
            "lightning_rod",
            "glow_lichen",
            "azalea",
            "moss_block",
            "moss_carpet",
        ];
        for id in blocks_1_20_1 {
            assert_eq!(min_version_for_block(id), GameVersion::V1_20_1, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V1_20_1));
            assert!(!is_block_available_in(id, GameVersion::V1_16_5));
        }

        let items_1_20_1 = [
            "copper_ingot",
            "raw_iron",
            "amethyst_shard",
            "spyglass",
            "brush",
            "angler_pottery_sherd",
            "ward_armor_trim_smithing_template",
            "netherite_upgrade_smithing_template",
            "echo_shard",
            "recovery_compass",
            "oak_chest_boat",
            "bamboo_raft",
            "music_disc_otherside",
        ];
        for id in items_1_20_1 {
            assert_eq!(min_version_for_item(id), GameVersion::V1_20_1, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V1_20_1));
            assert!(!is_item_available_in(id, GameVersion::V1_16_5));
        }
    }

    #[test]
    fn v1_16_5_aquatic_village_nether_gated() {
        let blocks_1_16_5 = [
            "ancient_debris",
            "netherite_block",
            "crimson_planks",
            "warped_stem",
            "blackstone",
            "polished_blackstone_bricks",
            "basalt",
            "soul_soil",
            "soul_lantern",
            "soul_campfire",
            "respawn_anchor",
            "lodestone",
            "crying_obsidian",
            "target",
            "honey_block",
            "beehive",
            "campfire",
            "lantern",
            "barrel",
            "smoker",
            "blast_furnace",
            "cartography_table",
            "fletching_table",
            "grindstone",
            "lectern",
            "loom",
            "smithing_table",
            "stonecutter",
            "bell",
            "scaffolding",
            "bamboo",
            "kelp",
            "sea_pickle",
            "conduit",
            "turtle_egg",
            "brain_coral_block",
            "stripped_oak_log",
            "blue_ice",
            "chain",
        ];
        for id in blocks_1_16_5 {
            assert_eq!(min_version_for_block(id), GameVersion::V1_16_5, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V1_16_5));
            assert!(!is_block_available_in(id, GameVersion::V1_12_2));
        }

        let items_1_16_5 = [
            "netherite_sword",
            "netherite_ingot",
            "crossbow",
            "sweet_berries",
            "trident",
            "turtle_helmet",
            "turtle_scute",
            "scute",
            "honey_bottle",
            "honeycomb",
            "phantom_membrane",
            "music_disc_pigstep",
        ];
        for id in items_1_16_5 {
            assert_eq!(min_version_for_item(id), GameVersion::V1_16_5, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V1_16_5));
            assert!(!is_item_available_in(id, GameVersion::V1_12_2));
        }
    }

    #[test]
    fn v1_12_2_combat_frostburn_exploration_color_gated() {
        let blocks_1_12_2 = [
            "shulker_box",
            "red_shulker_box",
            "white_concrete",
            "blue_concrete_powder",
            "cyan_glazed_terracotta",
            "observer",
            "end_rod",
            "chorus_plant",
            "chorus_flower",
            "purpur_block",
            "purpur_pillar",
            "magma_block",
            "nether_wart_block",
            "bone_block",
            "beetroots",
            "dirt_path",
            "grass_path",
            "end_stone_bricks",
        ];
        for id in blocks_1_12_2 {
            assert_eq!(min_version_for_block(id), GameVersion::V1_12_2, "block {id}");
            assert!(is_block_available_in(id, GameVersion::V1_12_2));
            assert!(!is_block_available_in(id, GameVersion::V1_8_9));
        }

        let items_1_12_2 = [
            "shield",
            "elytra",
            "totem_of_undying",
            "beetroot",
            "beetroot_soup",
            "lingering_potion",
            "spectral_arrow",
            "tipped_arrow",
            "end_crystal",
            "dragon_breath",
            "shulker_shell",
            "spruce_boat",
        ];
        for id in items_1_12_2 {
            assert_eq!(min_version_for_item(id), GameVersion::V1_12_2, "item {id}");
            assert!(is_item_available_in(id, GameVersion::V1_12_2));
            assert!(!is_item_available_in(id, GameVersion::V1_8_9));
        }
    }

    #[test]
    fn v1_8_9_classic_baseline_available_everywhere() {
        let classic_blocks = [
            "stone",
            "granite",
            "diorite",
            "andesite",
            "oak_log",
            "spruce_planks",
            "birch_leaves",
            "jungle_sapling",
            "acacia_stairs",
            "dark_oak_fence",
            "prismarine",
            "sea_lantern",
            "slime_block",
            "red_sandstone",
            "white_banner",
            "short_grass",
            "grass_block",
            "diamond_ore",
            "obsidian",
            "packed_ice",
        ];
        for id in classic_blocks {
            assert_eq!(min_version_for_block(id), GameVersion::V1_8_9, "block {id}");
            for v in GameVersion::ALL {
                assert!(is_block_available_in(id, v), "{id} in {v:?}");
            }
        }

        let classic_items = [
            "diamond_sword",
            "armor_stand",
            "rabbit",
            "mutton",
            "golden_apple",
            "oak_boat",
            "bow",
            "arrow",
        ];
        for id in classic_items {
            assert_eq!(min_version_for_item(id), GameVersion::V1_8_9, "item {id}");
            for v in GameVersion::ALL {
                assert!(is_item_available_in(id, v), "{id} in {v:?}");
            }
        }
    }

    #[test]
    fn namespaced_minecraft_ids_work_identically() {
        assert_eq!(min_version_for_block("minecraft:deepslate"), GameVersion::V1_20_1);
        assert_eq!(min_version_for_item("minecraft:mace"), GameVersion::V1_21_4);
        assert!(!is_block_available_in("minecraft:brittle_ice", GameVersion::V26_3));
        assert!(is_block_available_in("minecraft:brittle_ice", GameVersion::V26_4));
        assert_eq!(
            downgrade_block_for_version("minecraft:pale_oak_log", GameVersion::V1_8_9),
            "oak_log"
        );
    }

    #[test]
    fn downgrade_block_specific_mappings_and_progressive_fallbacks() {
        assert_eq!(downgrade_block_for_version("deepslate", GameVersion::V1_16_5), "stone");
        assert_eq!(downgrade_block_for_version("deepslate", GameVersion::V1_20_1), "deepslate");
        assert_eq!(downgrade_block_for_version("deepslate_diamond_ore", GameVersion::V1_16_5), "diamond_ore");
        assert_eq!(downgrade_block_for_version("brittle_ice", GameVersion::V26_3), "packed_ice");
        assert_eq!(downgrade_block_for_version("brittle_ice", GameVersion::V26_4), "brittle_ice");
        assert_eq!(downgrade_block_for_version("pale_oak_log", GameVersion::V1_20_1), "oak_log");
        assert_eq!(downgrade_block_for_version("pale_oak_log", GameVersion::V1_21_4), "pale_oak_log");
        // Progressive fallback: calcite_stairs (26.4) -> calcite (1.20.1+) -> quartz_block (<1.20.1)
        assert_eq!(downgrade_block_for_version("calcite_stairs", GameVersion::V26_3), "calcite");
        assert_eq!(downgrade_block_for_version("calcite_stairs", GameVersion::V1_20_1), "calcite");
        assert_eq!(downgrade_block_for_version("calcite_stairs", GameVersion::V1_16_5), "quartz_block");
        // Progressive fallback: tuff_bricks (1.21.4) -> tuff (1.20.1) -> andesite (<1.20.1)
        assert_eq!(downgrade_block_for_version("tuff_bricks", GameVersion::V1_20_1), "tuff");
        assert_eq!(downgrade_block_for_version("tuff_bricks", GameVersion::V1_16_5), "andesite");
        // Progressive fallback: iron_chain (26.3) -> chain (1.16.5+) -> iron_bars (<1.16.5)
        assert_eq!(downgrade_block_for_version("iron_chain", GameVersion::V1_21_4), "chain");
        assert_eq!(downgrade_block_for_version("iron_chain", GameVersion::V1_12_2), "iron_bars");
    }

    #[test]
    fn every_known_block_downgrades_to_an_available_block_for_every_version() {
        for &block in KNOWN_VANILLA_BLOCKS {
            for version in GameVersion::ALL {
                let resolved = downgrade_block_for_version(block, version);
                assert!(
                    is_block_available_in(resolved, version),
                    "downgrade({block:?}, {version:?}) returned {resolved:?}, which is NOT available in {version:?}"
                );
                if is_block_available_in(block, version) {
                    assert_eq!(
                        resolved, block,
                        "available block {block:?} in {version:?} should stay unchanged"
                    );
                }
            }
        }
    }

    #[test]
    fn monotonicity_across_all_versions() {
        for &block in KNOWN_VANILLA_BLOCKS {
            let mut seen_available = false;
            for version in GameVersion::ALL {
                let avail = is_block_available_in(block, version);
                if seen_available {
                    assert!(
                        avail,
                        "non-monotonic availability for {block:?} at {version:?}"
                    );
                }
                if avail {
                    seen_available = true;
                }
            }
            assert!(seen_available, "{block:?} must be available in 26.4");
        }
    }
}
