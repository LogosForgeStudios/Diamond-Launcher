use mc264_assets::Mc264Jar;
use mc264_core::Identifier;
use mc264_registry::Mc264DataPack;
use std::path::Path;

fn jar_26_4_path() -> Option<String> {
    if let Ok(p) = std::env::var("MC264_JAR") {
        if Path::new(&p).is_file() {
            return Some(p);
        }
    }
    let default = "/tmp/mc264_research/client_26.4.jar";
    Path::new(default).is_file().then(|| default.to_string())
}

#[test]
fn loads_all_26_4_dynamic_registries_tags_recipes_and_loot_tables() {
    let Some(path) = jar_26_4_path() else {
        return;
    };
    let mut jar = Mc264Jar::open(&path).expect("valid 26.4 JAR");
    let dp = Mc264DataPack::load_from_jar(&mut jar).expect("load 26.4 datapack");

    assert_eq!(dp.dimension_types.len(), 4);
    let overworld = dp.dimension_types.get_by_str("minecraft:overworld").unwrap();
    let nether = dp.dimension_types.get_by_str("minecraft:the_nether").unwrap();
    assert!(overworld.has_sky_occluder());
    assert!(!nether.has_sky_occluder());
    assert!(overworld.straw_bed_rule().is_some());

    assert_eq!(dp.biomes.len(), 68);
    let ice_caves = dp.biomes.get_by_str("minecraft:ice_caves").unwrap();
    assert!(ice_caves.natural_mob_spawns().is_some());

    assert_eq!(dp.timelines.len(), 4);
    let villager_sched = dp.timelines.get_by_str("minecraft:villager_schedule").unwrap();
    assert_eq!(
        villager_sched
            .sample_discrete_track("minecraft:gameplay/baby_villager_activity", 3500)
            .and_then(|v| v.as_str()),
        Some("minecraft:play")
    );
    assert_eq!(
        villager_sched
            .sample_discrete_track("minecraft:gameplay/villager_activity", 15000)
            .and_then(|v| v.as_str()),
        Some("minecraft:rest")
    );

    assert_eq!(dp.jukebox_songs.len(), 23);
    let flurry = dp.jukebox_songs.get_by_str("minecraft:flurry").unwrap();
    assert_eq!(flurry.comparator_output, 7);
    assert!((flurry.length_in_seconds - 154.0).abs() < 0.01);
    assert_eq!(flurry.sound_event.to_string(), "minecraft:music_disc.flurry");

    assert_eq!(dp.block_sound_sets.len(), 138);
    assert_eq!(dp.dispense_behaviors.len(), 27);
    assert!(dp.sulfur_cube_archetypes.get_by_str("minecraft:cold").is_some());
    assert_eq!(dp.damage_types.len(), 51);
    assert!(dp.damage_types.get_by_str("minecraft:freeze").is_some());

    assert_eq!(dp.recipes.len(), 2107);
    assert_eq!(dp.loot_tables.len(), 1473);

    let block_tags = dp.tags_by_domain.get("block").expect("block tags");
    assert!(block_tags.contains(
        &Identifier::vanilla("mineable/shovel").unwrap(),
        &Identifier::vanilla("snow_bricks").unwrap(),
    ));

    let entity_tags = dp.tags_by_domain.get("entity_type").expect("entity_type tags");
    assert!(entity_tags.contains(
        &Identifier::vanilla("does_not_break_brittle_ice").unwrap(),
        &Identifier::vanilla("frostbite").unwrap(),
    ));
}

#[test]
fn verifies_all_25_deep_freeze_blocks_28_items_advancements_and_transformers_in_26_4_jar() {
    let path = std::env::var("MC264_JAR")
        .unwrap_or_else(|_| "/tmp/mc264_research/client_26.4.jar".to_string());
    if !std::path::Path::new(&path).is_file() {
        return;
    }
    let mut jar = mc264_assets::Mc264Jar::open(&path).expect("open 26.4 jar");

    for block in &mc264_registry::DEEP_FREEZE_NEW_BLOCKS {
        let short = block.id.strip_prefix("minecraft:").unwrap();
        let bs = format!("assets/minecraft/blockstates/{short}.json");
        assert!(jar.contains(&bs), "missing 26.4 blockstate {bs}");
    }
    for item in mc264_registry::all_deep_freeze_item_ids() {
        let item_path = format!("assets/minecraft/items/{}.json", item.path());
        assert!(jar.contains(&item_path), "missing 26.4 item def {item_path}");
    }

    let advs: Vec<String> = jar
        .list_json_under("data/minecraft/advancement/")
        .map(str::to_string)
        .collect();
    assert!(advs.len() >= 1900, "expected >=1900 advancements, got {}", advs.len());
    for a in &advs {
        let _: mc264_registry::AdvancementDef = jar.read_json(a).unwrap_or_else(|e| panic!("{a}: {e}"));
    }
    assert!(jar.contains("data/minecraft/advancement/adventure/what_goes_around_comes_around.json"));

    let transformers: Vec<String> = jar
        .list_json_under("data/minecraft/block_transformer/")
        .map(str::to_string)
        .collect();
    assert!(!transformers.is_empty(), "expected block_transformer JSONs");
    for t in &transformers {
        let _: mc264_registry::BlockTransformerDef = jar.read_json(t).unwrap_or_else(|e| panic!("{t}: {e}"));
    }
}

#[test]
fn bootstraps_all_1313_blocks_and_1686_items_from_26_4_jar() {
    let path = std::env::var("MC264_JAR")
        .unwrap_or_else(|_| "/tmp/mc264_research/client_26.4.jar".to_string());
    if !std::path::Path::new(&path).is_file() {
        return;
    }
    let mut jar = mc264_assets::Mc264Jar::open(&path).expect("open 26.4 jar");
    let regs = mc264_registry::BootstrappedStaticRegistries::bootstrap_from_26_4_jar(&mut jar);
    assert_eq!(regs.blocks.len(), 1313);
    assert_eq!(regs.items.len(), 1686);
    let ice_ball = regs
        .items
        .get(&mc264_core::Identifier::parse("minecraft:ice_ball").unwrap())
        .expect("ice_ball item");
    assert_eq!(ice_ball.max_stack_size, 16);
    let disc = regs
        .items
        .get(&mc264_core::Identifier::parse("minecraft:music_disc_flurry").unwrap())
        .expect("music_disc_flurry item");
    assert_eq!(disc.max_stack_size, 1);
}
