use mc264_assets::{
    AssetError, AtlasDefinition, BlockStateDefinition, DecodedTexture, ItemDefinition, LangTable,
    Mc264Jar, ModelDefinition, TextureMcmeta,
};
use mc264_core::VersionError;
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
fn rejects_26_3_jar_strictly() {
    let p263 = "/tmp/mc264_research/client_26.3.jar";
    if !Path::new(p263).is_file() {
        return;
    }
    let err = Mc264Jar::open(p263).err().expect("26.3 JAR must be rejected");
    assert!(matches!(
        err,
        AssetError::Version(VersionError::WrongVersionId { .. })
    ));
}

#[test]
fn parses_all_official_26_4_jar_assets_with_zero_errors() {
    let Some(path) = jar_26_4_path() else {
        return;
    };
    let mut jar = Mc264Jar::open(&path).expect("valid 26.4 JAR");
    assert_eq!(jar.version().id, "26.4");
    assert_eq!(jar.version().world_version, 5136);
    assert_eq!(jar.version().protocol_version, 778);

    let atlases: Vec<String> = jar
        .list_json_under("assets/minecraft/atlases/")
        .map(str::to_string)
        .collect();
    assert_eq!(atlases.len(), 12);
    for p in &atlases {
        let _: AtlasDefinition = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let blockstates: Vec<String> = jar
        .list_json_under("assets/minecraft/blockstates/")
        .map(str::to_string)
        .collect();
    assert_eq!(blockstates.len(), 1313);
    for p in &blockstates {
        let _: BlockStateDefinition = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let models: Vec<String> = jar
        .list_json_under("assets/minecraft/models/")
        .map(str::to_string)
        .collect();
    assert_eq!(models.len(), 4267);
    for p in &models {
        let _: ModelDefinition = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let items: Vec<String> = jar
        .list_json_under("assets/minecraft/items/")
        .map(str::to_string)
        .collect();
    assert_eq!(items.len(), 1686);
    for p in &items {
        let _: ItemDefinition = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let lang_bytes = jar
        .read_bytes("assets/minecraft/lang/en_us.json")
        .expect("en_us.json");
    let lang = LangTable::from_json_bytes(&lang_bytes).expect("parse en_us.json");
    assert_eq!(lang.len(), 8805);
    assert_eq!(lang.get("biome.minecraft.ice_caves"), Some("Ice Caves"));
    assert_eq!(lang.get("entity.minecraft.frostbite"), Some("Frostbite"));

    let mcmetas: Vec<String> = jar
        .list_prefix("assets/minecraft/textures/")
        .filter(|p| p.ends_with(".mcmeta"))
        .map(str::to_string)
        .collect();
    assert_eq!(mcmetas.len(), 221);
    for p in &mcmetas {
        let _: TextureMcmeta = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let snow_bricks_png = jar
        .read_bytes("assets/minecraft/textures/block/snow_bricks.png")
        .expect("snow_bricks.png");
    let decoded = DecodedTexture::decode_png("snow_bricks.png", &snow_bricks_png).expect("decode png");
    assert_eq!(decoded.width, 16);
    assert_eq!(decoded.height, 16);
    assert_eq!(decoded.rgba8.len(), 16 * 16 * 4);
}

#[test]
fn parses_all_26_4_particles_equipment_post_effects_waypoints_and_fonts() {
    let Some(path) = jar_26_4_path() else {
        return;
    };
    let mut jar = Mc264Jar::open(&path).expect("valid 26.4 JAR");

    let particles: Vec<String> = jar
        .list_json_under("assets/minecraft/particles/")
        .map(str::to_string)
        .collect();
    assert!(particles.len() >= 110, "expected >=110 particle specs, got {}", particles.len());
    for p in &particles {
        let _: mc264_assets::ParticleSpec = jar.read_json(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    }

    let equipment: Vec<String> = jar
        .list_json_under("assets/minecraft/equipment/")
        .map(str::to_string)
        .collect();
    assert!(equipment.len() >= 40, "expected >=40 equipment defs, got {}", equipment.len());
    for e in &equipment {
        let _: mc264_assets::EquipmentDef = jar.read_json(e).unwrap_or_else(|err| panic!("{e}: {err}"));
    }

    let post_effects: Vec<String> = jar
        .list_json_under("assets/minecraft/post_effect/")
        .map(str::to_string)
        .collect();
    assert!(post_effects.len() >= 5);
    for pe in &post_effects {
        let _: mc264_assets::PostEffectDef = jar.read_json(pe).unwrap_or_else(|err| panic!("{pe}: {err}"));
    }

    let waypoints: Vec<String> = jar
        .list_json_under("assets/minecraft/waypoint_style/")
        .map(str::to_string)
        .collect();
    assert!(waypoints.len() >= 2);
    for wp in &waypoints {
        let _: mc264_assets::WaypointStyleDef = jar.read_json(wp).unwrap_or_else(|err| panic!("{wp}: {err}"));
    }

    let fonts: Vec<String> = jar
        .list_json_under("assets/minecraft/font/")
        .map(str::to_string)
        .collect();
    assert!(fonts.len() >= 7);
    for f in &fonts {
        let _: mc264_assets::FontDef = jar.read_json(f).unwrap_or_else(|err| panic!("{f}: {err}"));
    }
}
