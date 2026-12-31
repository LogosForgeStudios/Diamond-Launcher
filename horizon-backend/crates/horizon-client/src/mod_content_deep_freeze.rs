use super::{ContentMod, J, JSON_TABLES, NBT_TABLES, Plan, Result, read_json};
use horizon_mods::content::{Block, BlockProperties, Content, EntityType, Item, Rarity, StateProperty};
use horizon_world::nbt::{self, Limits};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const DEEP_FREEZE_STAMP: &str = "deep_freeze_26_4_v3.stamp";
const TABLE_THREADS: usize = 3;

const DEEP_FREEZE_BLOCK_IDS: &[&str] = &[
    "minecraft:brittle_ice",
    "minecraft:calcite_pillar",
    "minecraft:calcite_slab",
    "minecraft:calcite_stairs",
    "minecraft:calcite_wall",
    "minecraft:polished_calcite",
    "minecraft:polished_calcite_slab",
    "minecraft:polished_calcite_stairs",
    "minecraft:polished_calcite_wall",
    "minecraft:polished_calcite_bricks",
    "minecraft:polished_calcite_brick_slab",
    "minecraft:polished_calcite_brick_stairs",
    "minecraft:polished_calcite_brick_wall",
    "minecraft:chiseled_packed_ice",
    "minecraft:packed_ice_bricks",
    "minecraft:packed_ice_brick_slab",
    "minecraft:packed_ice_brick_stairs",
    "minecraft:packed_ice_brick_wall",
    "minecraft:chiseled_soulshale",
    "minecraft:snow_bricks",
    "minecraft:snow_brick_slab",
    "minecraft:snow_brick_stairs",
    "minecraft:snow_brick_wall",
    "minecraft:ice_crystal",
    "minecraft:icicle",
];

const DEEP_FREEZE_EXTRA_ITEM_IDS: &[&str] = &[
    "minecraft:frostbite_spawn_egg",
    "minecraft:ice_ball",
    "minecraft:music_disc_flurry",
];

const DEEP_FREEZE_ENTITY_IDS: &[&str] = &["minecraft:frostbite", "minecraft:ice_ball"];

const VANILLA_TAB_ADDITIONS: &[(&str, &[&str])] = &[
    (
        "minecraft:building_blocks",
        &[
            "minecraft:calcite_stairs",
            "minecraft:calcite_slab",
            "minecraft:calcite_wall",
            "minecraft:calcite_pillar",
            "minecraft:polished_calcite",
            "minecraft:polished_calcite_stairs",
            "minecraft:polished_calcite_slab",
            "minecraft:polished_calcite_wall",
            "minecraft:polished_calcite_bricks",
            "minecraft:polished_calcite_brick_stairs",
            "minecraft:polished_calcite_brick_slab",
            "minecraft:polished_calcite_brick_wall",
            "minecraft:chiseled_soulshale",
            "minecraft:packed_ice_bricks",
            "minecraft:packed_ice_brick_stairs",
            "minecraft:packed_ice_brick_slab",
            "minecraft:packed_ice_brick_wall",
            "minecraft:chiseled_packed_ice",
            "minecraft:snow_bricks",
            "minecraft:snow_brick_stairs",
            "minecraft:snow_brick_slab",
            "minecraft:snow_brick_wall",
        ],
    ),
    (
        "minecraft:natural_blocks",
        &[
            "minecraft:brittle_ice",
            "minecraft:icicle",
            "minecraft:ice_crystal",
        ],
    ),
    ("minecraft:combat", &["minecraft:ice_ball"]),
    ("minecraft:tools_and_utilities", &["minecraft:music_disc_flurry"]),
    ("minecraft:spawn_eggs", &["minecraft:frostbite_spawn_egg"]),
];

const FALLBACK_ENGLISH_NAMES: &[(&str, &str)] = &[
    ("block.minecraft.brittle_ice", "Brittle Ice"),
    ("block.minecraft.calcite_pillar", "Calcite Pillar"),
    ("block.minecraft.calcite_slab", "Calcite Slab"),
    ("block.minecraft.calcite_stairs", "Calcite Stairs"),
    ("block.minecraft.calcite_wall", "Calcite Wall"),
    ("block.minecraft.chiseled_packed_ice", "Chiseled Packed Ice"),
    ("block.minecraft.chiseled_soulshale", "Chiseled Soulshale"),
    ("block.minecraft.ice_crystal", "Ice Crystal"),
    ("block.minecraft.icicle", "Icicle"),
    ("block.minecraft.packed_ice_bricks", "Packed Ice Bricks"),
    ("block.minecraft.packed_ice_brick_slab", "Packed Ice Brick Slab"),
    ("block.minecraft.packed_ice_brick_stairs", "Packed Ice Brick Stairs"),
    ("block.minecraft.packed_ice_brick_wall", "Packed Ice Brick Wall"),
    ("block.minecraft.polished_calcite", "Polished Calcite"),
    ("block.minecraft.polished_calcite_slab", "Polished Calcite Slab"),
    ("block.minecraft.polished_calcite_stairs", "Polished Calcite Stairs"),
    ("block.minecraft.polished_calcite_wall", "Polished Calcite Wall"),
    ("block.minecraft.polished_calcite_bricks", "Polished Calcite Bricks"),
    ("block.minecraft.polished_calcite_brick_slab", "Polished Calcite Brick Slab"),
    ("block.minecraft.polished_calcite_brick_stairs", "Polished Calcite Brick Stairs"),
    ("block.minecraft.polished_calcite_brick_wall", "Polished Calcite Brick Wall"),
    ("block.minecraft.snow_bricks", "Snow Bricks"),
    ("block.minecraft.snow_brick_slab", "Snow Brick Slab"),
    ("block.minecraft.snow_brick_stairs", "Snow Brick Stairs"),
    ("block.minecraft.snow_brick_wall", "Snow Brick Wall"),
    ("item.minecraft.frostbite_spawn_egg", "Frostbite Spawn Egg"),
    ("item.minecraft.ice_ball", "Ice Ball"),
    ("item.minecraft.music_disc_flurry", "Music Disc Flurry"),
    ("biome.minecraft.ice_caves", "Ice Caves"),
    ("entity.minecraft.frostbite", "Frostbite"),
    ("entity.minecraft.ice_ball", "Ice Ball"),
];

fn block(id: &str, template: &str, properties: BlockProperties) -> Block {
    Block {
        id: id.to_owned(),
        template: template.to_owned(),
        properties,
        item: true,
        ..Default::default()
    }
}

fn calcite_props(sounds: Option<&str>) -> BlockProperties {
    BlockProperties {
        hardness: Some(0.75),
        explosion_resistance: Some(0.75),
        requires_tool: Some(true),
        sounds: sounds.map(str::to_owned),
        ..Default::default()
    }
}

fn packed_ice_props(sounds: Option<&str>) -> BlockProperties {
    BlockProperties {
        hardness: Some(0.5),
        explosion_resistance: Some(0.5),
        friction: Some(0.98),
        requires_tool: Some(false),
        sounds: sounds.map(str::to_owned),
        ..Default::default()
    }
}

fn snow_brick_props(sounds: Option<&str>) -> BlockProperties {
    BlockProperties {
        hardness: Some(0.4),
        explosion_resistance: Some(0.4),
        requires_tool: Some(true),
        sounds: sounds.map(str::to_owned),
        ..Default::default()
    }
}

fn build_deep_freeze_content_mod() -> ContentMod {
    let mut content = Content::declared("minecraft");

    let mut icicle_state_properties = BTreeMap::new();
    icicle_state_properties.insert("attached".to_owned(), StateProperty::Boolean);
    let mut icicle_default_state = BTreeMap::new();
    icicle_default_state.insert("attached".to_owned(), "false".to_owned());

    content.blocks = vec![
        Block {
            id: "minecraft:brittle_ice".to_owned(),
            template: "minecraft:frosted_ice".to_owned(),
            properties: BlockProperties {
                hardness: Some(0.5),
                explosion_resistance: Some(0.5),
                friction: Some(0.98),
                occludes: Some(false),
                ..Default::default()
            },
            item: false,
            ..Default::default()
        },
        block(
            "minecraft:calcite_pillar",
            "minecraft:quartz_pillar",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:calcite_slab",
            "minecraft:stone_brick_slab",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:calcite_stairs",
            "minecraft:stone_brick_stairs",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:calcite_wall",
            "minecraft:stone_brick_wall",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite",
            "minecraft:calcite",
            calcite_props(None),
        ),
        block(
            "minecraft:polished_calcite_slab",
            "minecraft:stone_brick_slab",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite_stairs",
            "minecraft:stone_brick_stairs",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite_wall",
            "minecraft:stone_brick_wall",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite_bricks",
            "minecraft:calcite",
            calcite_props(None),
        ),
        block(
            "minecraft:polished_calcite_brick_slab",
            "minecraft:stone_brick_slab",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite_brick_stairs",
            "minecraft:stone_brick_stairs",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:polished_calcite_brick_wall",
            "minecraft:stone_brick_wall",
            calcite_props(Some("minecraft:calcite")),
        ),
        block(
            "minecraft:chiseled_packed_ice",
            "minecraft:packed_ice",
            packed_ice_props(None),
        ),
        block(
            "minecraft:packed_ice_bricks",
            "minecraft:packed_ice",
            packed_ice_props(None),
        ),
        block(
            "minecraft:packed_ice_brick_slab",
            "minecraft:stone_brick_slab",
            packed_ice_props(Some("minecraft:packed_ice")),
        ),
        block(
            "minecraft:packed_ice_brick_stairs",
            "minecraft:stone_brick_stairs",
            packed_ice_props(Some("minecraft:packed_ice")),
        ),
        block(
            "minecraft:packed_ice_brick_wall",
            "minecraft:stone_brick_wall",
            packed_ice_props(Some("minecraft:packed_ice")),
        ),
        block(
            "minecraft:chiseled_soulshale",
            "minecraft:chiseled_stone_bricks",
            BlockProperties {
                hardness: Some(1.5),
                explosion_resistance: Some(6.0),
                requires_tool: Some(true),
                ..Default::default()
            },
        ),
        block(
            "minecraft:snow_bricks",
            "minecraft:snow_block",
            snow_brick_props(None),
        ),
        block(
            "minecraft:snow_brick_slab",
            "minecraft:stone_brick_slab",
            snow_brick_props(Some("minecraft:snow_block")),
        ),
        block(
            "minecraft:snow_brick_stairs",
            "minecraft:stone_brick_stairs",
            snow_brick_props(Some("minecraft:snow_block")),
        ),
        block(
            "minecraft:snow_brick_wall",
            "minecraft:stone_brick_wall",
            snow_brick_props(Some("minecraft:snow_block")),
        ),
        block(
            "minecraft:ice_crystal",
            "minecraft:amethyst_cluster",
            BlockProperties {
                hardness: Some(1.5),
                explosion_resistance: Some(1.5),
                light: Some(7),
                occludes: Some(false),
                ..Default::default()
            },
        ),
        Block {
            id: "minecraft:icicle".to_owned(),
            template: "minecraft:pointed_dripstone".to_owned(),
            properties: BlockProperties {
                hardness: Some(0.5),
                explosion_resistance: Some(0.5),
                friction: Some(0.98),
                occludes: Some(false),
                sounds: Some("minecraft:packed_ice".to_owned()),
                ..Default::default()
            },
            state_properties: icicle_state_properties,
            default_state: icicle_default_state,
            item: true,
            ..Default::default()
        },
    ];

    content.items = vec![
        Item {
            id: "minecraft:brittle_ice".to_owned(),
            template: "minecraft:ice".to_owned(),
            place_block: Some("minecraft:brittle_ice".to_owned()),
            ..Default::default()
        },
        Item {
            id: "minecraft:frostbite_spawn_egg".to_owned(),
            template: "minecraft:zombie_spawn_egg".to_owned(),
            max_stack_size: Some(64),
            ..Default::default()
        },
        Item {
            id: "minecraft:ice_ball".to_owned(),
            template: "minecraft:snowball".to_owned(),
            max_stack_size: Some(16),
            ..Default::default()
        },
        Item {
            id: "minecraft:music_disc_flurry".to_owned(),
            template: "minecraft:music_disc_otherside".to_owned(),
            max_stack_size: Some(1),
            rarity: Some(Rarity::Rare),
            ..Default::default()
        },
    ];

    content.entity_types = vec![
        EntityType {
            id: "minecraft:frostbite".to_owned(),
            template: "minecraft:zombie".to_owned(),
            item: None,
            damage: 0.0,
            attributes: BTreeMap::new(),
        },
        EntityType {
            id: "minecraft:ice_ball".to_owned(),
            template: "minecraft:snowball".to_owned(),
            item: Some("minecraft:ice_ball".to_owned()),
            damage: 3.0,
            attributes: BTreeMap::new(),
        },
    ];

    ContentMod {
        id: "deep_freeze_26_4".to_owned(),
        content,
    }
}

fn append_vanilla_creative_tabs(doc: &mut J) {
    let Some(J::Arr(tabs)) = doc.at("tabs") else {
        return;
    };
    for (tab_id, item_ids) in VANILLA_TAB_ADDITIONS {
        let Some(tab) = tabs
            .iter_mut()
            .find(|t| matches!(t.get("id"), Some(J::Str(id)) if id == tab_id))
        else {
            continue;
        };
        let Some(J::Arr(items)) = tab.get_mut("items") else {
            continue;
        };
        for item_id in *item_ids {
            let entry = format!("{{count:1,id:\"{item_id}\"}}");
            let already = items
                .iter()
                .any(|v| matches!(v, J::Str(s) if s == &entry));
            if !already {
                items.push(J::Str(entry));
            }
        }
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp_26_4");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn facts_has_brittle_ice(root: &Path) -> bool {
    fs::read(root.join("facts.json"))
        .ok()
        .is_some_and(|bytes| bytes.windows(21).any(|w| w == b"minecraft:brittle_ice"))
}

fn walk_json_files(base: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            walk_json_files(base, &path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let Ok(rel) = path.strip_prefix(base) else {
                continue;
            };
            let rel_str = rel
                .to_string_lossy()
                .replace('\\', "/");
            let Some(stem) = rel_str.strip_suffix(".json") else {
                continue;
            };
            if let Ok(text) = fs::read_to_string(&path) {
                out.push((format!("minecraft:{stem}"), text));
            }
        }
    }
}

fn read_string_map(path: &Path) -> Result<Option<BTreeMap<String, String>>> {
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    let map: BTreeMap<String, String> = serde_json::from_slice(&bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(map))
}

fn write_string_map(path: &Path, map: &BTreeMap<String, String>) -> Result<()> {
    let bytes = serde_json::to_vec(map).map_err(|e| format!("{}: {e}", path.display()))?;
    atomic_write(path, &bytes)
}

fn extract_tag_values(raw: &str) -> Vec<String> {
    let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let Some(Value::Array(vals)) = obj.get("values") else {
        return Vec::new();
    };
    vals.iter()
        .filter_map(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Object(o) => o.get("id").and_then(Value::as_str).map(str::to_owned),
            _ => None,
        })
        .collect()
}

fn merge_tag_values(existing_raw: &str, additions: &[String]) -> Option<String> {
    let Ok(mut val) = serde_json::from_str::<Value>(existing_raw) else {
        return None;
    };
    let Some(vals) = val.get_mut("values").and_then(Value::as_array_mut) else {
        return None;
    };
    let mut changed = false;
    for add in additions {
        let present = vals.iter().any(|v| {
            v.as_str() == Some(add.as_str())
                || v.get("id").and_then(Value::as_str) == Some(add.as_str())
        });
        if !present {
            vals.push(Value::String(add.clone()));
            changed = true;
        }
    }
    if !changed {
        return None;
    }
    serde_json::to_string(&val).ok()
}

fn push_unique_str(arr: &mut Vec<Value>, id: &str) {
    if !arr.iter().any(|v| v.as_str() == Some(id)) {
        arr.push(Value::String(id.to_owned()));
    }
}

fn patch_by_registry_list(
    by_registry: &mut Map<String, Value>,
    registry_key: &str,
    field: &str,
    ids: impl IntoIterator<Item = String>,
) {
    let Some(entry) = by_registry.get_mut(registry_key).and_then(Value::as_object_mut) else {
        return;
    };
    let Some(arr) = entry.get_mut(field).and_then(Value::as_array_mut) else {
        return;
    };
    for id in ids {
        push_unique_str(arr, &id);
    }
}

fn patch_overworld_biome_parameters(path: &Path) -> Result<bool> {
    if !path.is_file() {
        return Ok(false);
    }
    let bytes = fs::read(path)?;
    let mut doc: Value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let Some(biomes) = doc.get_mut("biomes").and_then(Value::as_array_mut) else {
        return Ok(false);
    };
    let already = biomes
        .iter()
        .any(|entry| entry.get("biome").and_then(Value::as_str) == Some("minecraft:ice_caves"));
    if already {
        return Ok(false);
    }
    biomes.push(json!({
        "biome": "minecraft:ice_caves",
        "parameters": {
            "continentalness": [-1.0, 1.0],
            "depth": [0.2, 0.9],
            "erosion": [-1.0, 1.0],
            "humidity": [-1.0, 1.0],
            "offset": 0.0,
            "temperature": [-1.0, -0.45],
            "weirdness": [-1.0, 1.0]
        }
    }));
    let out = serde_json::to_vec(&doc).map_err(|e| format!("{}: {e}", path.display()))?;
    atomic_write(path, &out)?;
    Ok(true)
}

fn apply_deep_freeze_worldgen_and_commands(root: &Path) -> Result<()> {
    let data_mc = root.join("data/minecraft");
    let deep_freeze_blocks: BTreeSet<&str> = DEEP_FREEZE_BLOCK_IDS.iter().copied().collect();

    let mut new_feature_ids = BTreeSet::new();
    let mut new_placed_feature_ids = BTreeSet::new();
    let mut new_noise_ids = BTreeSet::new();
    let mut new_rule_ids = BTreeSet::new();
    let mut new_block_tag_ids = BTreeSet::new();
    let mut new_item_tag_ids = BTreeSet::new();
    let mut new_entity_tag_ids = BTreeSet::new();
    let mut new_recipe_ids = BTreeSet::new();
    let mut new_loot_table_ids = BTreeSet::new();
    let mut new_advancement_ids = BTreeSet::new();
    let mut new_sound_ids = BTreeSet::new();
    let mut block_tag_direct_members: BTreeMap<String, Vec<String>> = BTreeMap::new();

    if data_mc.is_dir() {
        // 1. Biome definition: minecraft:ice_caves
        let ice_caves_src = data_mc.join("worldgen/biome/ice_caves.json");
        if ice_caves_src.is_file() {
            if let Some(mut biomes_map) = read_string_map(&root.join("worldgen/biomes.json"))? {
                if let Ok(raw) = fs::read_to_string(&ice_caves_src) {
                    biomes_map.insert("minecraft:ice_caves".to_owned(), raw);
                    write_string_map(&root.join("worldgen/biomes.json"), &biomes_map)?;
                }
            }
        }

        // 2. Biome tags referencing minecraft:ice_caves
        let biome_tags_dir = data_mc.join("tags/worldgen/biome");
        if biome_tags_dir.is_dir() {
            if let Some(mut btags) = read_string_map(&root.join("worldgen/biome_tags.json"))? {
                let mut files = Vec::new();
                walk_json_files(&biome_tags_dir, &biome_tags_dir, &mut files);
                let mut changed = false;
                for (key, raw) in files {
                    let vals = extract_tag_values(&raw);
                    if !vals.iter().any(|v| v == "minecraft:ice_caves") {
                        continue;
                    }
                    if let Some(existing) = btags.get(&key) {
                        if let Some(merged) =
                            merge_tag_values(existing, &["minecraft:ice_caves".to_owned()])
                        {
                            btags.insert(key, merged);
                            changed = true;
                        }
                    } else {
                        btags.insert(key, raw);
                        changed = true;
                    }
                }
                if changed {
                    write_string_map(&root.join("worldgen/biome_tags.json"), &btags)?;
                }
            }
        }

        // 3. Noises (calcite, ice_cave_gradient, packed_ice)
        let noise_dir = data_mc.join("worldgen/noise");
        if noise_dir.is_dir() {
            if let Some(mut noises) = read_string_map(&root.join("worldgen/noises.json"))? {
                let mut files = Vec::new();
                walk_json_files(&noise_dir, &noise_dir, &mut files);
                let mut changed = false;
                for (key, raw) in files {
                    if !noises.contains_key(&key) {
                        noises.insert(key.clone(), raw);
                        new_noise_ids.insert(key);
                        changed = true;
                    }
                }
                if changed {
                    write_string_map(&root.join("worldgen/noises.json"), &noises)?;
                }
            }
        }

        // 4. Material / surface rules (ice_caves + updated overworld rules)
        let rules_dir = data_mc.join("worldgen/material_rule");
        if rules_dir.is_dir() {
            if let Some(mut rules) = read_string_map(&root.join("worldgen/rules.json"))? {
                let mut files = Vec::new();
                walk_json_files(&rules_dir, &rules_dir, &mut files);
                let mut changed = false;
                for (key, raw) in files {
                    let is_new = !rules.contains_key(&key);
                    if is_new || key.contains("ice_cave") || raw.contains("ice_caves") {
                        if is_new {
                            new_rule_ids.insert(key.clone());
                        }
                        rules.insert(key, raw);
                        changed = true;
                    }
                }
                if changed {
                    write_string_map(&root.join("worldgen/rules.json"), &rules)?;
                }
            }
        }

        // 5. Block tags (new 26.4 tags + Deep Freeze block additions to existing tags)
        let block_tags_dir = data_mc.join("tags/block");
        if block_tags_dir.is_dir() {
            let mut files = Vec::new();
            walk_json_files(&block_tags_dir, &block_tags_dir, &mut files);
            for rel_table in ["worldgen/block_tags.json", "block-tags.json"] {
                let table_path = root.join(rel_table);
                let Some(mut btags) = read_string_map(&table_path)? else {
                    continue;
                };
                let mut changed = false;
                for (key, raw) in &files {
                    let vals = extract_tag_values(raw);
                    if !btags.contains_key(key) {
                        btags.insert(key.clone(), raw.clone());
                        new_block_tag_ids.insert(key.clone());
                        let direct: Vec<String> = vals
                            .iter()
                            .filter(|v| !v.starts_with('#'))
                            .cloned()
                            .collect();
                        if !direct.is_empty() {
                            block_tag_direct_members.insert(key.clone(), direct);
                        }
                        changed = true;
                    } else {
                        let df_additions: Vec<String> = vals
                            .iter()
                            .filter(|v| deep_freeze_blocks.contains(v.as_str()))
                            .cloned()
                            .collect();
                        if !df_additions.is_empty() {
                            if let Some(existing) = btags.get(key) {
                                if let Some(merged) = merge_tag_values(existing, &df_additions) {
                                    btags.insert(key.clone(), merged);
                                    block_tag_direct_members
                                        .entry(key.clone())
                                        .or_default()
                                        .extend(df_additions);
                                    changed = true;
                                }
                            }
                        }
                    }
                }
                if changed {
                    write_string_map(&table_path, &btags)?;
                }
            }
        }

        // 6. Configured features
        let features_dir = data_mc.join("worldgen/feature");
        if features_dir.is_dir() {
            if let Some(mut feats) = read_string_map(&root.join("worldgen/features.json"))? {
                let mut files = Vec::new();
                walk_json_files(&features_dir, &features_dir, &mut files);
                let mut changed = false;
                for (key, raw) in files {
                    if !feats.contains_key(&key) {
                        feats.insert(key.clone(), raw);
                        new_feature_ids.insert(key);
                        changed = true;
                    }
                }
                if changed {
                    write_string_map(&root.join("worldgen/features.json"), &feats)?;
                }
            }
        }

        // 7. Placed features
        let placed_dir = data_mc.join("worldgen/placed_feature");
        if placed_dir.is_dir() {
            if let Some(mut placed) =
                read_string_map(&root.join("worldgen/placed_features.json"))?
            {
                let mut files = Vec::new();
                walk_json_files(&placed_dir, &placed_dir, &mut files);
                let mut changed = false;
                for (key, raw) in files {
                    if !placed.contains_key(&key) {
                        placed.insert(key.clone(), raw);
                        new_placed_feature_ids.insert(key);
                        changed = true;
                    }
                }
                if changed {
                    write_string_map(&root.join("worldgen/placed_features.json"), &placed)?;
                }
            }
        }

        // 7b. Collect all 26.4 recipes, loot tables, advancements, item tags, entity type tags
        for (sub, target) in [
            ("recipe", &mut new_recipe_ids),
            ("loot_table", &mut new_loot_table_ids),
            ("advancement", &mut new_advancement_ids),
            ("tags/item", &mut new_item_tag_ids),
            ("tags/entity_type", &mut new_entity_tag_ids),
        ] {
            let dir = data_mc.join(sub);
            if dir.is_dir() {
                let mut files = Vec::new();
                walk_json_files(&dir, &dir, &mut files);
                for (key, _) in files {
                    target.insert(key);
                }
            }
        }
    }

    // 7c. Collect any 26.4 sound events from assets/minecraft/sounds.json
    let sounds_path = root.join("assets/minecraft/sounds.json");
    if sounds_path.is_file() {
        if let Ok(bytes) = fs::read(&sounds_path) {
            if let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(&bytes) {
                for key in map.keys() {
                    if key.contains("icicle")
                        || key.contains("brittle_ice")
                        || key.contains("ice_crystal")
                        || key.contains("frostbite")
                        || key.contains("ice_ball")
                        || key.contains("flurry")
                    {
                        new_sound_ids.insert(format!("minecraft:{key}"));
                    }
                }
            }
        }
    }

    // 8. Overworld multi-noise biome parameters (used by /locate biome & worldgen)
    let _ = patch_overworld_biome_parameters(&root.join("biome-parameters/overworld.json"))?;
    let _ =
        patch_overworld_biome_parameters(&root.join("worldgen/biome_parameters/overworld.json"))?;

    // 9. Complete command-registries.json (top-level arrays + by_registry map)
    let cmd_path = root.join("command-registries.json");
    if cmd_path.is_file() {
        let bytes = fs::read(&cmd_path)?;
        let mut doc: Value = serde_json::from_slice(&bytes)
            .map_err(|e| format!("{}: {e}", cmd_path.display()))?;

        if let Some(obj) = doc.as_object_mut() {
            if let Some(arr) = obj.get_mut("biomes").and_then(Value::as_array_mut) {
                push_unique_str(arr, "minecraft:ice_caves");
            }
            for key in ["entity_types", "summonable"] {
                if let Some(arr) = obj.get_mut(key).and_then(Value::as_array_mut) {
                    for id in DEEP_FREEZE_ENTITY_IDS {
                        push_unique_str(arr, id);
                    }
                }
            }
            if let Some(arr) = obj.get_mut("blocks").and_then(Value::as_array_mut) {
                for id in DEEP_FREEZE_BLOCK_IDS {
                    push_unique_str(arr, id);
                }
            }
            if let Some(arr) = obj.get_mut("items").and_then(Value::as_array_mut) {
                for id in DEEP_FREEZE_BLOCK_IDS
                    .iter()
                    .chain(DEEP_FREEZE_EXTRA_ITEM_IDS.iter())
                {
                    push_unique_str(arr, id);
                }
            }
            if let Some(arr) = obj.get_mut("block_tags").and_then(Value::as_array_mut) {
                for id in &new_block_tag_ids {
                    push_unique_str(arr, id);
                }
            }
            if let Some(arr) = obj.get_mut("item_tags").and_then(Value::as_array_mut) {
                for id in &new_item_tag_ids {
                    push_unique_str(arr, id);
                }
            }
            if let Some(arr) = obj.get_mut("sounds").and_then(Value::as_array_mut) {
                for id in &new_sound_ids {
                    push_unique_str(arr, id);
                }
            }
            if let Some(arr) = obj.get_mut("learnable_recipes").and_then(Value::as_array_mut) {
                for id in &new_recipe_ids {
                    push_unique_str(arr, id);
                }
            }
            if let Some(members_map) = obj
                .get_mut("block_tag_members")
                .and_then(Value::as_object_mut)
            {
                for (tag_id, members) in &block_tag_direct_members {
                    let entry = members_map
                        .entry(tag_id.clone())
                        .or_insert_with(|| Value::Array(Vec::new()));
                    if let Some(arr) = entry.as_array_mut() {
                        for m in members {
                            push_unique_str(arr, m);
                        }
                    }
                }
            }

            if let Some(by_reg) = obj.get_mut("by_registry").and_then(Value::as_object_mut) {
                patch_by_registry_list(
                    by_reg,
                    "minecraft:worldgen/biome",
                    "ids",
                    ["minecraft:ice_caves".to_owned()],
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:entity_type",
                    "ids",
                    DEEP_FREEZE_ENTITY_IDS.iter().map(|s| (*s).to_owned()),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:jukebox_song",
                    "ids",
                    ["minecraft:flurry".to_owned()],
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:block",
                    "ids",
                    DEEP_FREEZE_BLOCK_IDS.iter().map(|s| (*s).to_owned()),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:block",
                    "tags",
                    new_block_tag_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:item",
                    "ids",
                    DEEP_FREEZE_BLOCK_IDS
                        .iter()
                        .chain(DEEP_FREEZE_EXTRA_ITEM_IDS.iter())
                        .map(|s| (*s).to_owned()),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:worldgen/feature",
                    "ids",
                    new_feature_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:worldgen/placed_feature",
                    "ids",
                    new_placed_feature_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:worldgen/noise",
                    "ids",
                    new_noise_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:worldgen/material_rule",
                    "ids",
                    new_rule_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:item",
                    "tags",
                    new_item_tag_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:entity_type",
                    "tags",
                    new_entity_tag_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:recipe",
                    "ids",
                    new_recipe_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:loot_table",
                    "ids",
                    new_loot_table_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:advancement",
                    "ids",
                    new_advancement_ids.iter().cloned(),
                );
                patch_by_registry_list(
                    by_reg,
                    "minecraft:sound_event",
                    "ids",
                    new_sound_ids.iter().cloned(),
                );
            }
        }

        let out = serde_json::to_vec(&doc).map_err(|e| format!("{}: {e}", cmd_path.display()))?;
        atomic_write(&cmd_path, &out)?;
    }

    Ok(())
}

/// Patches an isolated Minecraft 26.4 resource root in place so all 25 Deep Freeze blocks,
/// 28 items (25 block items + 3 standalone items), 2 entities (`frostbite`, `ice_ball`),
/// 1 biome (`ice_caves`) + full Overworld worldgen (noises, surface rules, tags, features,
/// placed features, biome parameters) and all command registries are registered.
///
/// Idempotent and fast on repeat boots via `deep_freeze_26_4_v3.stamp`.
pub fn apply_deep_freeze_26_4_in_place(root: &Path) -> Result<bool> {
    let facts_path = root.join("facts.json");
    if !facts_path.is_file() {
        return Ok(false);
    }
    let stamp_path = root.join(DEEP_FREEZE_STAMP);
    if stamp_path.is_file() && facts_has_brittle_ice(root) {
        return Ok(false);
    }

    // Migrate cached entity-types.json if a prior stamp templated minecraft:frostbite on minecraft:stray.
    let et_path = root.join("entity-types.json");
    if et_path.is_file() {
        if let Ok(mut doc) = read_json(&et_path) {
            if let Some(J::Obj(fb)) = doc.at("minecraft:frostbite") {
                let mut changed = false;
                for (k, v) in fb.iter_mut() {
                    if k == "template" && matches!(v, J::Str(s) if s == "minecraft:stray") {
                        *v = J::Str("minecraft:zombie".to_owned());
                        changed = true;
                    }
                }
                if changed {
                    if let Ok(bytes) = serde_json::to_vec(&doc) {
                        let _ = atomic_write(&et_path, &bytes);
                    }
                }
            }
        }
    }

    // Phase 1: Blocks, items, entities, creative tabs, NBT tables (skipped if already patched in v1)
    if !facts_has_brittle_ice(root) {
        let content_mod = build_deep_freeze_content_mod();
        let mods = [content_mod];
        let mut plan = Plan::new(root, &mods)?;

        for (k, v) in FALLBACK_ENGLISH_NAMES {
            plan.names.insert((*k).to_owned(), (*v).to_owned());
        }
        let lang_path = root.join("assets/minecraft/lang/en_us.json");
        if let Ok(bytes) = fs::read(&lang_path) {
            if let Ok(map) = serde_json::from_slice::<BTreeMap<String, String>>(&bytes) {
                for (k, v) in map {
                    if k == "item.minecraft.music_disc_flurry" {
                        plan.names.insert(k, format!("{v} Flurry"));
                    } else {
                        plan.names.insert(k, v);
                    }
                }
            }
        }

        let mut jobs: Vec<(&str, u64)> = JSON_TABLES
            .iter()
            .chain(&NBT_TABLES)
            .filter_map(|name| Some((*name, fs::metadata(root.join(name)).ok()?.len())))
            .collect();
        jobs.sort_by_key(|(_, size)| std::cmp::Reverse(*size));

        let next = std::sync::atomic::AtomicUsize::new(0);
        let threads = horizon_threads::worker_count().clamp(1, TABLE_THREADS);
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| -> std::result::Result<(), String> {
                        loop {
                            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some((name, _)) = jobs.get(i) else {
                                return Ok(());
                            };
                            let path = root.join(name);
                            let bytes = if *name == "entity-types.json" {
                                let raw = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
                                plan.entity_types_json(&raw)
                                    .map_err(|e| format!("{name}: {e}"))?
                            } else if JSON_TABLES.contains(name) {
                                let mut doc =
                                    read_json(&path).map_err(|e| format!("{name}: {e}"))?;
                                plan.json(name, &mut doc)
                                    .map_err(|e| format!("{name}: {e}"))?;
                                if *name == "creative-inventory.json" {
                                    append_vanilla_creative_tabs(&mut doc);
                                }
                                serde_json::to_vec(&doc).map_err(|e| format!("{name}: {e}"))?
                            } else {
                                let raw = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
                                let (mut named, _) = nbt::read_named(&raw, Limits::tables())
                                    .map_err(|e| format!("{name}: {e}"))?;
                                plan.nbt(&mut named.tag);
                                if *name == "cached-collision.nbt"
                                    || *name == "worldgen/blocks/cached-collision.nbt"
                                {
                                    plan.collision_shapes(&mut named.tag)
                                        .map_err(|e| format!("{name}: {e}"))?;
                                }
                                nbt::write_named(&named, Limits::tables())
                                    .map_err(|e| format!("{name}: {e}"))?
                            };
                            atomic_write(&path, &bytes).map_err(|e| format!("{name}: {e}"))?;
                        }
                    })
                })
                .collect();
            workers.into_iter().try_for_each(|w| {
                w.join()
                    .unwrap_or_else(|_| Err("deep_freeze_26_4 table worker panicked".into()))
            })
        })?;
    }

    // Phase 2: Biome, Overworld worldgen (from extracted 26.4 data/minecraft/), and full command registries
    apply_deep_freeze_worldgen_and_commands(root)?;

    let prepared = root.join(horizon_core::prepared_files::FILE_NAME);
    if prepared.is_file() {
        let _ = fs::remove_file(&prepared);
    }

    fs::write(&stamp_path, b"deep_freeze_26_4_v3\n")?;
    Ok(true)
}
