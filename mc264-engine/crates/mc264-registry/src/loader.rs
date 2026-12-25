use crate::dynamic::{
    BiomeDef, BlockSoundSetDef, DamageTypeDef, DimensionTypeDef, DispenseBehaviorStep,
    JukeboxSongDef, LootTableDef, RecipeDef, SulfurCubeArchetypeDef, TimelineDef,
};
use crate::registry::{Registry, RegistryTier};
use crate::tags::{TagFile, TagRegistry};
use hashbrown::HashMap;
use mc264_assets::{AssetError, Mc264Jar};
use mc264_core::Identifier;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RegistryLoadError {
    #[error("asset error while loading 26.4 data pack: {0}")]
    Asset(#[from] AssetError),
}

pub struct Mc264DataPack {
    pub dimension_types: Registry<DimensionTypeDef>,
    pub biomes: Registry<BiomeDef>,
    pub timelines: Registry<TimelineDef>,
    pub jukebox_songs: Registry<JukeboxSongDef>,
    pub block_sound_sets: Registry<BlockSoundSetDef>,
    pub dispense_behaviors: Registry<Vec<DispenseBehaviorStep>>,
    pub sulfur_cube_archetypes: Registry<SulfurCubeArchetypeDef>,
    pub damage_types: Registry<DamageTypeDef>,
    pub recipes: Registry<RecipeDef>,
    pub loot_tables: Registry<LootTableDef>,
    pub tags_by_domain: HashMap<String, TagRegistry>,
}

impl Mc264DataPack {
    pub fn load_from_jar(jar: &mut Mc264Jar) -> Result<Self, RegistryLoadError> {
        let mut pack = Self {
            dimension_types: Registry::new(
                Identifier::vanilla("dimension_type").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            biomes: Registry::new(
                Identifier::vanilla("worldgen/biome").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            timelines: Registry::new(
                Identifier::vanilla("timeline").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            jukebox_songs: Registry::new(
                Identifier::vanilla("jukebox_song").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            block_sound_sets: Registry::new(
                Identifier::vanilla("block_sound_set").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            dispense_behaviors: Registry::new(
                Identifier::vanilla("dispense_behavior").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            sulfur_cube_archetypes: Registry::new(
                Identifier::vanilla("sulfur_cube_archetype").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            damage_types: Registry::new(
                Identifier::vanilla("damage_type").unwrap(),
                RegistryTier::DynamicWorld,
            ),
            recipes: Registry::new(
                Identifier::vanilla("recipe").unwrap(),
                RegistryTier::Reloadable,
            ),
            loot_tables: Registry::new(
                Identifier::vanilla("loot_table").unwrap(),
                RegistryTier::Reloadable,
            ),
            tags_by_domain: HashMap::new(),
        };

        load_directory(jar, "data/minecraft/dimension_type/", &mut pack.dimension_types)?;
        load_directory(jar, "data/minecraft/worldgen/biome/", &mut pack.biomes)?;
        load_directory(jar, "data/minecraft/timeline/", &mut pack.timelines)?;
        load_directory(jar, "data/minecraft/jukebox_song/", &mut pack.jukebox_songs)?;
        load_directory(jar, "data/minecraft/block_sound_set/", &mut pack.block_sound_sets)?;
        load_directory(jar, "data/minecraft/dispense_behavior/", &mut pack.dispense_behaviors)?;
        load_directory(
            jar,
            "data/minecraft/sulfur_cube_archetype/",
            &mut pack.sulfur_cube_archetypes,
        )?;
        load_directory(jar, "data/minecraft/damage_type/", &mut pack.damage_types)?;
        load_directory(jar, "data/minecraft/recipe/", &mut pack.recipes)?;
        load_directory(jar, "data/minecraft/loot_table/", &mut pack.loot_tables)?;

        let tag_paths: Vec<String> = jar
            .list_json_under("data/minecraft/tags/")
            .map(str::to_string)
            .collect();
        for path in tag_paths {
            let rel = path
                .strip_prefix("data/minecraft/tags/")
                .and_then(|s| s.strip_suffix(".json"));
            let Some(rel) = rel else { continue };
            let (domain, tag_path) = if let Some(rest) = rel.strip_prefix("worldgen/") {
                let Some((sub, name)) = rest.split_once('/') else {
                    continue;
                };
                (format!("worldgen/{sub}"), name)
            } else {
                let Some((dom, name)) = rel.split_once('/') else {
                    continue;
                };
                (dom.to_string(), name)
            };
            let tag_file: TagFile = jar.read_json(&path)?;
            if let Ok(id) = Identifier::vanilla(tag_path) {
                pack.tags_by_domain
                    .entry(domain)
                    .or_default()
                    .insert_tag_file(id, tag_file);
            }
        }
        for reg in pack.tags_by_domain.values_mut() {
            reg.resolve_all();
        }

        pack.dimension_types.freeze();
        pack.biomes.freeze();
        pack.timelines.freeze();
        pack.jukebox_songs.freeze();
        pack.block_sound_sets.freeze();
        pack.dispense_behaviors.freeze();
        pack.sulfur_cube_archetypes.freeze();
        pack.damage_types.freeze();
        pack.recipes.freeze();
        pack.loot_tables.freeze();

        Ok(pack)
    }
}

fn load_directory<T: serde::de::DeserializeOwned>(
    jar: &mut Mc264Jar,
    prefix: &str,
    registry: &mut Registry<T>,
) -> Result<(), RegistryLoadError> {
    let mut paths: Vec<String> = jar.list_json_under(prefix).map(str::to_string).collect();
    paths.sort();
    for path in paths {
        let Some(rel) = path.strip_prefix(prefix).and_then(|s| s.strip_suffix(".json")) else {
            continue;
        };
        let value: T = jar.read_json(&path)?;
        if let Ok(id) = Identifier::vanilla(rel) {
            registry.register(id, value);
        }
    }
    Ok(())
}
