use mc264_assets::Mc264Jar;
use mc264_core::{Identifier, WORLD_VERSION};
use mc264_registry::Mc264DataPack;
use mc264_world::{
    BlockLightEngine, Chunk, ChunkStatus, CompressionType, EnvironmentAttributeResolver,
    NbtTag, RegionFile, SkyLightEngine, WorldgenPack,
};
use std::path::Path;

#[test]
fn anvil_region_round_trip_and_dual_queue_lighting() {
    let mut chunk = Chunk::new(3, -2, -64, 384);
    chunk.status = ChunkStatus::Full;
    chunk.retrogen = Some("minecraft:terrain".into());
    chunk.sections[4].set_block_state(1, 2, 3, 1, false, false);
    chunk.sections[4].set_block_state(2, 2, 3, 9, true, false);
    assert_eq!(chunk.sections[4].non_empty_block_count, 2);
    assert_eq!(chunk.sections[4].fluid_count, 1);

    let mut region = RegionFile::new();
    region
        .write_chunk(3, 30, CompressionType::Zlib, 1700000000, &chunk.to_nbt())
        .expect("write chunk");
    let bytes = region.to_bytes();
    let decoded = RegionFile::read_chunk_from_bytes(&bytes, 3, 30).expect("read chunk");
    assert_eq!(decoded.get("DataVersion"), Some(&NbtTag::Int(WORLD_VERSION as i32)));
    assert_eq!(decoded.get("Status"), Some(&NbtTag::String("minecraft:full".into())));
    assert_eq!(decoded.get("retrogen"), Some(&NbtTag::String("minecraft:terrain".into())));

    let mut block_light = BlockLightEngine::new();
    block_light.add_emitter(8, 8, 8, 14);
    block_light.propagate(|x, y, z| x == 9 && y == 8 && z == 8);
    assert_eq!(block_light.layer.get(8, 8, 8), 14);
    assert_eq!(block_light.layer.get(7, 8, 8), 13);
    assert_eq!(block_light.layer.get(9, 8, 8), 0);

    let mut sky_light = SkyLightEngine::new();
    sky_light.propagate_column(4, 4, |_, y, _| y == 10);
    assert_eq!(sky_light.layer.get(4, 15, 4), 15);
    assert_eq!(sky_light.layer.get(4, 10, 4), 0);
    assert_eq!(sky_light.layer.get(4, 5, 4), 0);
}

#[test]
fn parses_all_26_4_worldgen_schemas_and_resolves_environment_attributes() {
    let default = "/tmp/mc264_research/client_26.4.jar";
    if !Path::new(default).is_file() {
        return;
    }
    let mut jar = Mc264Jar::open(default).expect("open 26.4 jar");
    let wg = WorldgenPack::load_from_jar(&mut jar).expect("load 26.4 worldgen");
    assert_eq!(wg.noises.len(), 65);
    assert_eq!(wg.density_functions.len(), 55);
    assert_eq!(wg.material_rules.len(), 44);
    assert_eq!(wg.noise_settings.len(), 7);
    assert!(wg.noises.contains_key(&Identifier::vanilla("aquifer_barrier").unwrap()));

    let dp = Mc264DataPack::load_from_jar(&mut jar).expect("load datapack");
    let overworld = dp.dimension_types.get_by_str("minecraft:overworld").unwrap();
    let ice_caves = dp.biomes.get_by_str("minecraft:ice_caves").unwrap();
    let sched = dp.timelines.get_by_str("minecraft:villager_schedule").unwrap();

    let resolved_sky = EnvironmentAttributeResolver::resolve(
        "minecraft:visual/has_sky_occluder",
        overworld,
        &[sched],
        3500,
        Some(ice_caves),
    );
    assert_eq!(resolved_sky.and_then(|v| v.as_bool()), Some(true));

    let resolved_baby = EnvironmentAttributeResolver::resolve(
        "minecraft:gameplay/baby_villager_activity",
        overworld,
        &[sched],
        3500,
        Some(ice_caves),
    );
    assert_eq!(resolved_baby.and_then(|v| v.as_str()), Some("minecraft:play"));
}
