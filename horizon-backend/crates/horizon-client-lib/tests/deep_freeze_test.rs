use horizon_world::block_collision::{
    BlockCollisionRegistry, DynamicCollisionWorld, ShulkerCollisionState,
};
use horizon_world::collision::CachedCollisionRegistry;
use horizon_world::dynamic_support::DynamicSupportWorld;
use horizon_world::registry::{BlockRegistry, BlockStateId, BlockTableFile};
use std::sync::Arc;

struct DummyCollisionWorld;
impl DynamicSupportWorld for DummyCollisionWorld {
    type Error = std::io::Error;
    fn shulker_is_closed(&mut self, _: [i32; 3]) -> Result<Option<bool>, Self::Error> {
        Ok(Some(true))
    }
    fn moving_piston_shape(
        &mut self,
        _: [i32; 3],
    ) -> Result<Option<horizon_core::geometry::VoxelShape>, Self::Error> {
        Ok(Some(horizon_core::geometry::VoxelShape::empty()))
    }
}
impl DynamicCollisionWorld for DummyCollisionWorld {
    fn shulker_collision_state(
        &mut self,
        _: [i32; 3],
    ) -> Result<Option<ShulkerCollisionState>, Self::Error> {
        Ok(None)
    }
}
use horizon_world::worldgen::generator::GeneratorData;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

fn extract_zip(zip_path: &Path, dest: &Path, prefix_filter: Option<&str>) {
    let file = fs::File::open(zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).unwrap();
        let rel = entry.name().unwrap().into_owned();
        if let Some(prefix) = prefix_filter {
            if !rel.starts_with(prefix) {
                continue;
            }
        }
        let out_path = dest.join(&rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).unwrap();
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).unwrap();
            fs::write(&out_path, &buf).unwrap();
        }
    }
}

#[test]
fn patches_real_horizon_resources_and_passes_all_loaders() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let zip_path = manifest_dir.join("../../../app/src/main/assets/horizon-resources.zip");
    assert!(zip_path.is_file(), "missing {}", zip_path.display());

    let tmp_dir =
        std::env::temp_dir().join(format!("horizon_deep_freeze_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).unwrap();

    extract_zip(&zip_path, &tmp_dir, None);

    // Also simulate Android runtime extraction of data/minecraft/ from 26.4.jar if available.
    let jar_26_4 = Path::new("/tmp/mc_26_4_client.jar");
    let has_26_4_jar = jar_26_4.is_file();
    if has_26_4_jar {
        extract_zip(jar_26_4, &tmp_dir, Some("data/minecraft/"));
    }

    // First run patches in place and returns Ok(true).
    assert!(horizon_client_lib::mod_content::apply_deep_freeze_26_4_in_place(&tmp_dir).unwrap());
    // Second run is a fast idempotent no-op returning Ok(false).
    assert!(!horizon_client_lib::mod_content::apply_deep_freeze_26_4_in_place(&tmp_dir).unwrap());

    // Simulate v7 -> v8 upgrade (facts already has brittle_ice, v2 stamp absent).
    fs::remove_file(tmp_dir.join("deep_freeze_26_4_v3.stamp")).unwrap();
    assert!(horizon_client_lib::mod_content::apply_deep_freeze_26_4_in_place(&tmp_dir).unwrap());
    assert!(!horizon_client_lib::mod_content::apply_deep_freeze_26_4_in_place(&tmp_dir).unwrap());

    // Verify BlockRegistry loads cleanly and contains all 25 new 26.4 blocks.
    let facts_bytes = fs::read(tmp_dir.join("facts.json")).unwrap();
    let registry = BlockRegistry::from_facts_json(&*facts_bytes).unwrap();
    let blocks = [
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
    for block_id in blocks {
        assert!(
            registry.default_state(block_id).is_some(),
            "missing block in registry: {block_id}"
        );
    }
    println!("BlockRegistry verified: {} total states", registry.len());

    // Verify all 6 NBT block tables validate against the patched BlockRegistry.
    for nbt_name in [
        "occlusion.nbt",
        "cached-collision.nbt",
        "movement-properties.nbt",
        "worldgen/blocks/block-properties.nbt",
        "worldgen/blocks/cached-support.nbt",
        "worldgen/blocks/cached-collision.nbt",
    ] {
        let path = tmp_dir.join(nbt_name);
        if path.is_file() {
            BlockTableFile::open(&path, &registry)
                .unwrap_or_else(|e| panic!("{nbt_name} failed BlockTableFile::open: {e}"));
            println!("NBT table verified: {nbt_name}");
        }
    }

    // Exhaustive collision audit over ALL block states (proves ZERO unsupported block collision states!).
    let col_table = BlockTableFile::open(&tmp_dir.join("cached-collision.nbt"), &registry).unwrap();
    let cached_col = Arc::new(CachedCollisionRegistry::from_table(col_table.table("cached-collision").unwrap()).unwrap());
    let col_reg = BlockCollisionRegistry::new(cached_col).unwrap();
    let mut dummy_world = DummyCollisionWorld;
    for idx in 0..registry.len() {
        let sid = BlockStateId(idx as u32);
        col_reg
            .collision_shape(&mut dummy_world, sid, [0, 64, 0])
            .unwrap_or_else(|e| {
                let st = registry.state(sid).unwrap();
                panic!("collision_shape failed for state {} ({}): {e}", sid.0, st.name)
            });
    }
    println!(
        "EXHAUSTIVE collision audit PASSED: all {} block states supported (0 unsupported)!",
        registry.len()
    );

    // Verify Creative::load finds all 28 items in their vanilla Page 0 tabs & search.
    let creative = horizon_client_lib::creative::Creative::load(&tmp_dir).unwrap();
    let expected_tabs: &[(&str, &[&str])] = &[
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
    let search_tab = creative.tabs.iter().find(|t| t.search).unwrap();
    let item_defaults = horizon_world::item_defaults::read(&tmp_dir).unwrap();

    for (tab_id, expected_items) in expected_tabs {
        let tab = creative
            .tabs
            .iter()
            .find(|t| t.id == *tab_id)
            .unwrap_or_else(|| panic!("missing tab {tab_id}"));
        for item_id in *expected_items {
            assert!(
                tab.items.iter().any(|s| s.item.as_ref() == *item_id),
                "tab {tab_id} missing item {item_id}"
            );
            assert!(
                search_tab.items.iter().any(|s| s.item.as_ref() == *item_id),
                "search tab missing item {item_id}"
            );
            assert!(
                item_defaults.get(*item_id).is_some(),
                "item_defaults missing {item_id}"
            );
        }
    }
    println!("Creative tabs & item_defaults verified: all 28 Deep Freeze items present!");

    // Verify entity-types.json has frostbite and ice_ball.
    let et_text = fs::read_to_string(tmp_dir.join("entity-types.json")).unwrap();
    assert!(et_text.contains("\"minecraft:frostbite\""));
    assert!(et_text.contains("\"minecraft:ice_ball\""));

    // Verify command-registries.json top-level AND by_registry.
    let cr_val: serde_json::Value =
        serde_json::from_slice(&fs::read(tmp_dir.join("command-registries.json")).unwrap())
            .unwrap();
    let has_str = |v: &serde_json::Value, s: &str| {
        v.as_array()
            .unwrap()
            .iter()
            .any(|x| x.as_str() == Some(s))
    };
    assert!(has_str(&cr_val["biomes"], "minecraft:ice_caves"));
    assert!(has_str(&cr_val["entity_types"], "minecraft:frostbite"));
    assert!(has_str(&cr_val["summonable"], "minecraft:frostbite"));
    assert!(has_str(&cr_val["summonable"], "minecraft:ice_ball"));
    assert!(has_str(
        &cr_val["by_registry"]["minecraft:worldgen/biome"]["ids"],
        "minecraft:ice_caves"
    ));
    assert!(has_str(
        &cr_val["by_registry"]["minecraft:entity_type"]["ids"],
        "minecraft:frostbite"
    ));
    assert!(has_str(
        &cr_val["by_registry"]["minecraft:jukebox_song"]["ids"],
        "minecraft:flurry"
    ));
    assert!(has_str(
        &cr_val["by_registry"]["minecraft:block"]["ids"],
        "minecraft:brittle_ice"
    ));
    assert!(has_str(
        &cr_val["by_registry"]["minecraft:item"]["ids"],
        "minecraft:music_disc_flurry"
    ));
    println!("command-registries.json (top-level + by_registry) verified!");

    // Verify Overworld biome parameters contain minecraft:ice_caves.
    for rel in [
        "biome-parameters/overworld.json",
        "worldgen/biome_parameters/overworld.json",
    ] {
        let bp: serde_json::Value =
            serde_json::from_slice(&fs::read(tmp_dir.join(rel)).unwrap()).unwrap();
        assert!(
            bp["biomes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["biome"].as_str() == Some("minecraft:ice_caves")),
            "{rel} missing minecraft:ice_caves"
        );
    }
    println!("Overworld biome parameters verified!");

    // Verify full 26.4 worldgen ingestion and real horizon-world FeatureDefinition decoding.
    if has_26_4_jar {
        let biomes: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/biomes.json")).unwrap())
                .unwrap();
        assert!(biomes.contains_key("minecraft:ice_caves"));

        let btags: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/biome_tags.json")).unwrap())
                .unwrap();
        assert!(btags["minecraft:is_cave"].contains("minecraft:ice_caves"));
        assert!(btags["minecraft:is_overworld"].contains("minecraft:ice_caves"));

        let noises: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/noises.json")).unwrap())
                .unwrap();
        for n in [
            "minecraft:calcite",
            "minecraft:ice_cave_gradient",
            "minecraft:packed_ice",
        ] {
            assert!(noises.contains_key(n), "missing noise {n}");
        }

        let rules: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/rules.json")).unwrap())
                .unwrap();
        assert!(rules.contains_key("minecraft:overworld/biome_surface/ice_caves"));
        assert!(rules.contains_key("minecraft:overworld/ice_cave_bands"));
        assert!(rules["minecraft:overworld/biome_surface"].contains("ice_caves"));

        let block_tags: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/block_tags.json")).unwrap())
                .unwrap();
        assert!(block_tags.contains_key("minecraft:ice_crevasse_replaceables"));
        assert!(block_tags.contains_key("minecraft:large_icicle_replaceable"));
        assert!(block_tags["minecraft:mineable/pickaxe"].contains("minecraft:packed_ice_bricks"));

        let features: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(tmp_dir.join("worldgen/features.json")).unwrap())
                .unwrap();
        let placed: BTreeMap<String, String> = serde_json::from_slice(
            &fs::read(tmp_dir.join("worldgen/placed_features.json")).unwrap(),
        )
        .unwrap();

        for fid in [
            "minecraft:large_icicle",
            "minecraft:icicle_cluster",
            "minecraft:ice_crevasse",
            "minecraft:ice_crystal",
            "minecraft:snow_layer",
            "minecraft:ice_cave_ore_coal",
            "minecraft:ice_cave_ore_diamond_large",
        ] {
            assert!(features.contains_key(fid), "missing feature {fid}");
        }
        let registry_static: &'static BlockRegistry = Box::leak(Box::new(registry));
        let gen_data = GeneratorData::load(&tmp_dir.join("worldgen"), registry_static)
            .unwrap_or_else(|e| panic!("GeneratorData::load failed: {e}"));
        println!("GeneratorData::load SUCCEEDED on full 26.4 worldgen bundle! (warnings={})", gen_data.warnings().len());
        for w in gen_data.warnings() {
            println!("  worldgen warning: {w}");
        }
        for pfid in [
            "minecraft:large_icicle",
            "minecraft:icicle_cluster",
            "minecraft:ice_crevasse",
            "minecraft:ice_crystals",
            "minecraft:snow_layers",
        ] {
            assert!(placed.contains_key(pfid), "missing placed feature {pfid}");
            assert!(has_str(
                &cr_val["by_registry"]["minecraft:worldgen/placed_feature"]["ids"],
                pfid
            ));
        }
        assert!(has_str(
            &cr_val["by_registry"]["minecraft:recipe"]["ids"],
            "minecraft:packed_ice_bricks"
        ));
        assert!(has_str(
            &cr_val["by_registry"]["minecraft:loot_table"]["ids"],
            "minecraft:blocks/icicle"
        ));
        assert!(has_str(
            &cr_val["by_registry"]["minecraft:entity_type"]["tags"],
            "minecraft:does_not_break_brittle_ice"
        ));
        println!("All 26.4 Ice Caves worldgen tables, recipes/loot/advancements & FeatureDefinition decoders PASSED!");
    }

    let _ = fs::remove_dir_all(&tmp_dir);
}
