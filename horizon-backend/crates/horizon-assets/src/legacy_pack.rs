use serde_json::json;

pub fn is_legacy_pack_format(pack_format: u32) -> bool {
    matches!(pack_format, 1..=3)
}

fn normalize_legacy_color(color: &str) -> &str {
    match color {
        "silver" => "light_gray",
        other => other,
    }
}

fn normalize_legacy_wood(wood: &str) -> &str {
    match wood {
        "big_oak" => "dark_oak",
        other => other,
    }
}

fn split_texture_ext(file_name: &str) -> (&str, &str) {
    if let Some(stem) = file_name.strip_suffix(".png.mcmeta") {
        (stem, ".png.mcmeta")
    } else if let Some(stem) = file_name.strip_suffix(".png") {
        (stem, ".png")
    } else {
        (file_name, "")
    }
}

fn remap_block_stem(stem: &str) -> String {
    if let Some(color) = stem.strip_prefix("wool_colored_") {
        return format!("{}_wool", normalize_legacy_color(color));
    }
    if let Some(color) = stem.strip_prefix("hardened_clay_stained_") {
        return format!("{}_terracotta", normalize_legacy_color(color));
    }
    if let Some(color) = stem.strip_prefix("glass_pane_top_") {
        return format!("{}_stained_glass_pane_top", normalize_legacy_color(color));
    }
    if let Some(color) = stem.strip_prefix("glass_") {
        if color != "pane_top" {
            return format!("{}_stained_glass", normalize_legacy_color(color));
        }
    }
    if let Some(color) = stem.strip_prefix("glazed_terracotta_") {
        return format!("{}_glazed_terracotta", normalize_legacy_color(color));
    }
    if let Some(color) = stem.strip_prefix("concrete_powder_") {
        return format!("{}_concrete_powder", normalize_legacy_color(color));
    }
    if let Some(color) = stem.strip_prefix("concrete_") {
        return format!("{}_concrete", normalize_legacy_color(color));
    }
    if let Some(wood) = stem.strip_prefix("planks_") {
        return format!("{}_planks", normalize_legacy_wood(wood));
    }
    if let Some(rest) = stem.strip_prefix("log_") {
        if let Some(wood) = rest.strip_suffix("_top") {
            return format!("{}_log_top", normalize_legacy_wood(wood));
        }
        return format!("{}_log", normalize_legacy_wood(rest));
    }
    if let Some(wood) = stem.strip_prefix("leaves_") {
        return format!("{}_leaves", normalize_legacy_wood(wood));
    }
    if let Some(wood) = stem.strip_prefix("sapling_") {
        return format!("{}_sapling", normalize_legacy_wood(wood));
    }
    if let Some(rest) = stem.strip_prefix("door_") {
        if let Some(wood) = rest.strip_suffix("_lower") {
            let w = if wood == "wood" {
                "oak"
            } else {
                normalize_legacy_wood(wood)
            };
            return format!("{w}_door_bottom");
        }
        if let Some(wood) = rest.strip_suffix("_upper") {
            let w = if wood == "wood" {
                "oak"
            } else {
                normalize_legacy_wood(wood)
            };
            return format!("{w}_door_top");
        }
    }

    let mapped = match stem {
        "tallgrass" => "short_grass",
        "grass_top" => "grass_block_top",
        "grass_side" => "grass_block_side",
        "grass_side_overlay" => "grass_block_side_overlay",
        "grass_side_snowed" => "grass_block_snow",
        "fire_layer_0" => "fire_0",
        "fire_layer_1" => "fire_1",
        "water_still" => "water_still",
        "water_flow" => "water_flow",
        "lava_still" => "lava_still",
        "lava_flow" => "lava_flow",
        "hardened_clay" => "terracotta",
        "stone_granite" => "granite",
        "stone_granite_smooth" => "polished_granite",
        "stone_diorite" => "diorite",
        "stone_diorite_smooth" => "polished_diorite",
        "stone_andesite" => "andesite",
        "stone_andesite_smooth" => "polished_andesite",
        "stone_slab_top" => "smooth_stone",
        "stone_slab_side" => "smooth_stone_slab_side",
        "stonebrick" => "stone_bricks",
        "stonebrick_mossy" => "mossy_stone_bricks",
        "stonebrick_cracked" => "cracked_stone_bricks",
        "stonebrick_carved" => "chiseled_stone_bricks",
        "cobblestone_mossy" => "mossy_cobblestone",
        "brick" => "bricks",
        "nether_brick" => "nether_bricks",
        "end_bricks" => "end_stone_bricks",
        "quartz_block_chiseled" => "chiseled_quartz_block",
        "quartz_block_chiseled_top" => "chiseled_quartz_block_top",
        "quartz_block_lines" => "quartz_pillar",
        "quartz_block_lines_top" => "quartz_pillar_top",
        "sandstone_normal" => "sandstone",
        "sandstone_carved" => "chiseled_sandstone",
        "sandstone_smooth" => "cut_sandstone",
        "red_sandstone_normal" => "red_sandstone",
        "red_sandstone_carved" => "chiseled_red_sandstone",
        "red_sandstone_smooth" => "cut_red_sandstone",
        "prismarine_rough" => "prismarine",
        "prismarine_dark" => "dark_prismarine",
        "slime" => "slime_block",
        "web" => "cobweb",
        "torch_on" => "torch",
        "redstone_torch_on" => "redstone_torch",
        "redstone_lamp_off" => "redstone_lamp",
        "piston_top_normal" => "piston_top",
        "noteblock" => "note_block",
        "mob_spawner" => "spawner",
        "reeds" => "sugar_cane",
        "waterlily" => "lily_pad",
        "deadbush" => "dead_bush",
        "flower_dandelion" => "dandelion",
        "flower_rose" => "poppy",
        "flower_blue_orchid" => "blue_orchid",
        "flower_allium" => "allium",
        "flower_houstonia" => "azure_bluet",
        "flower_tulip_red" => "red_tulip",
        "flower_tulip_orange" => "orange_tulip",
        "flower_tulip_white" => "white_tulip",
        "flower_tulip_pink" => "pink_tulip",
        "flower_oxeye_daisy" => "oxeye_daisy",
        "mushroom_red" => "red_mushroom",
        "mushroom_brown" => "brown_mushroom",
        "pumpkin_face_off" => "carved_pumpkin",
        "pumpkin_face_on" => "jack_o_lantern",
        "ice_packed" => "packed_ice",
        "sponge_wet" => "wet_sponge",
        "anvil_base" => "anvil",
        "anvil_top_damaged_0" => "anvil_top",
        "anvil_top_damaged_1" => "chipped_anvil_top",
        "anvil_top_damaged_2" => "damaged_anvil_top",
        other => other,
    };
    mapped.to_owned()
}

fn remap_item_stem(stem: &str) -> String {
    if let Some(color) = stem.strip_prefix("dye_powder_") {
        let mapped = match color {
            "white" => "bone_meal",
            "black" => "ink_sac",
            "blue" => "lapis_lazuli",
            "brown" => "cocoa_beans",
            other => {
                return format!("{}_dye", normalize_legacy_color(other));
            }
        };
        return mapped.to_owned();
    }

    let mapped = match stem {
        "wood_sword" => "wooden_sword",
        "wood_pickaxe" => "wooden_pickaxe",
        "wood_axe" => "wooden_axe",
        "wood_shovel" => "wooden_shovel",
        "wood_hoe" => "wooden_hoe",
        "gold_sword" => "golden_sword",
        "gold_pickaxe" => "golden_pickaxe",
        "gold_axe" => "golden_axe",
        "gold_shovel" => "golden_shovel",
        "gold_hoe" => "golden_hoe",
        "gold_helmet" => "golden_helmet",
        "gold_chestplate" => "golden_chestplate",
        "gold_leggings" => "golden_leggings",
        "gold_boots" => "golden_boots",
        "gold_horse_armor" => "golden_horse_armor",
        "apple_golden" => "golden_apple",
        "carrot_golden" => "golden_carrot",
        "melon_speckled" => "glistering_melon_slice",
        "melon" => "melon_slice",
        "beef_raw" => "beef",
        "beef_cooked" => "cooked_beef",
        "porkchop_raw" => "porkchop",
        "porkchop_cooked" => "cooked_porkchop",
        "chicken_raw" => "chicken",
        "chicken_cooked" => "cooked_chicken",
        "mutton_raw" => "mutton",
        "mutton_cooked" => "cooked_mutton",
        "rabbit_raw" => "rabbit",
        "rabbit_cooked" => "cooked_rabbit",
        "fish_cod_raw" => "cod",
        "fish_cod_cooked" => "cooked_cod",
        "fish_salmon_raw" => "salmon",
        "fish_salmon_cooked" => "cooked_salmon",
        "fish_clownfish_raw" => "tropical_fish",
        "fish_pufferfish_raw" => "pufferfish",
        "potato_baked" => "baked_potato",
        "potato_poisonous" => "poisonous_potato",
        "bow_standby" => "bow",
        "fishing_rod_uncast" => "fishing_rod",
        "bucket_empty" => "bucket",
        "bucket_water" => "water_bucket",
        "bucket_lava" => "lava_bucket",
        "bucket_milk" => "milk_bucket",
        "potion_bottle_empty" => "glass_bottle",
        "potion_bottle_drinkable" => "potion",
        "potion_bottle_splash" => "splash_potion",
        "potion_bottle_lingering" => "lingering_potion",
        "slimeball" => "slime_ball",
        "fireball" => "fire_charge",
        "reeds" => "sugar_cane",
        "redstone_dust" => "redstone",
        "seeds_wheat" => "wheat_seeds",
        "seeds_melon" => "melon_seeds",
        "seeds_pumpkin" => "pumpkin_seeds",
        "book_normal" => "book",
        "book_writable" => "writable_book",
        "book_written" => "written_book",
        "book_enchanted" => "enchanted_book",
        "minecart_normal" => "minecart",
        "minecart_chest" => "chest_minecart",
        "minecart_furnace" => "furnace_minecart",
        "minecart_tnt" => "tnt_minecart",
        "minecart_hopper" => "hopper_minecart",
        "minecart_command_block" => "command_block_minecart",
        "door_wood" => "oak_door",
        "door_iron" => "iron_door",
        "door_spruce" => "spruce_door",
        "door_birch" => "birch_door",
        "door_jungle" => "jungle_door",
        "door_acacia" => "acacia_door",
        "door_dark_oak" => "dark_oak_door",
        "bed" => "red_bed",
        "boat" => "oak_boat",
        other => other,
    };
    mapped.to_owned()
}

pub fn remap_legacy_asset_path(path: &str) -> Option<String> {
    if let Some(name) = path.strip_prefix("assets/minecraft/textures/blocks/") {
        let (stem, ext) = split_texture_ext(name);
        let new_stem = remap_block_stem(stem);
        return Some(format!("assets/minecraft/textures/block/{new_stem}{ext}"));
    }
    if let Some(name) = path.strip_prefix("assets/minecraft/textures/items/") {
        let (stem, ext) = split_texture_ext(name);
        let new_stem = remap_item_stem(stem);
        return Some(format!("assets/minecraft/textures/item/{new_stem}{ext}"));
    }
    None
}

pub fn synthesize_item_definition_json(item_name: &str) -> String {
    let bare = item_name.strip_prefix("minecraft:").unwrap_or(item_name);
    let model_ref = if let Some((ns, path)) = bare.split_once(':') {
        format!("{ns}:item/{path}")
    } else {
        format!("minecraft:item/{bare}")
    };
    json!({
        "model": {
            "type": "minecraft:model",
            "model": model_ref
        }
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        is_legacy_pack_format, remap_legacy_asset_path, synthesize_item_definition_json,
    };
    use crate::item_model::{ClientItem, ItemModelNode};

    #[test]
    fn legacy_pack_format_detection() {
        assert!(!is_legacy_pack_format(0));
        assert!(is_legacy_pack_format(1));
        assert!(is_legacy_pack_format(2));
        assert!(is_legacy_pack_format(3));
        assert!(!is_legacy_pack_format(4));
        assert!(!is_legacy_pack_format(46));
    }

    #[test]
    fn remaps_legacy_block_textures() {
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/wool_colored_red.png")
                .as_deref(),
            Some("assets/minecraft/textures/block/red_wool.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/wool_colored_silver.png")
                .as_deref(),
            Some("assets/minecraft/textures/block/light_gray_wool.png")
        );
        assert_eq!(
            remap_legacy_asset_path(
                "assets/minecraft/textures/blocks/hardened_clay_stained_cyan.png"
            )
            .as_deref(),
            Some("assets/minecraft/textures/block/cyan_terracotta.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/glass_lime.png").as_deref(),
            Some("assets/minecraft/textures/block/lime_stained_glass.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/tallgrass.png").as_deref(),
            Some("assets/minecraft/textures/block/short_grass.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/fire_layer_0.png").as_deref(),
            Some("assets/minecraft/textures/block/fire_0.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/fire_layer_0.png.mcmeta")
                .as_deref(),
            Some("assets/minecraft/textures/block/fire_0.png.mcmeta")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/water_still.png").as_deref(),
            Some("assets/minecraft/textures/block/water_still.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/blocks/lava_still.png").as_deref(),
            Some("assets/minecraft/textures/block/lava_still.png")
        );
    }

    #[test]
    fn remaps_legacy_item_textures_and_ignores_modern_paths() {
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/items/wood_sword.png").as_deref(),
            Some("assets/minecraft/textures/item/wooden_sword.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/items/gold_sword.png").as_deref(),
            Some("assets/minecraft/textures/item/golden_sword.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/items/apple_golden.png").as_deref(),
            Some("assets/minecraft/textures/item/golden_apple.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/items/diamond_sword.png").as_deref(),
            Some("assets/minecraft/textures/item/diamond_sword.png")
        );
        assert_eq!(
            remap_legacy_asset_path("assets/minecraft/textures/block/stone.png"),
            None
        );
        assert_eq!(remap_legacy_asset_path("pack.mcmeta"), None);
    }

    #[test]
    fn synthesizes_valid_modern_item_definition_json() {
        let json_text = synthesize_item_definition_json("diamond_sword");
        let parsed = ClientItem::from_json(&json_text).expect("valid ClientItem JSON");
        match parsed.model {
            ItemModelNode::Model(leaf) => {
                assert_eq!(leaf.model, "minecraft:item/diamond_sword");
            }
            other => panic!("expected ItemModelNode::Model, got {other:?}"),
        }

        let prefixed = synthesize_item_definition_json("minecraft:golden_apple");
        let parsed_prefixed = ClientItem::from_json(&prefixed).expect("valid ClientItem JSON");
        match parsed_prefixed.model {
            ItemModelNode::Model(leaf) => {
                assert_eq!(leaf.model, "minecraft:item/golden_apple");
            }
            other => panic!("expected ItemModelNode::Model, got {other:?}"),
        }
    }
}
