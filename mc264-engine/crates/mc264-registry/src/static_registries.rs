use crate::data_components::PatchedDataComponentMap;
use crate::registry::{Registry, RegistryTier};
use hashbrown::HashMap;
use mc264_assets::Mc264Jar;
use mc264_core::Identifier;
use serde_json::{json, Value};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct BlockRegistryEntry {
    pub id: Identifier,
    pub sound_set: Option<Identifier>,
    pub silk_touch_only: bool,
}

#[derive(Debug, Clone)]
pub struct ItemRegistryEntry {
    pub id: Identifier,
    pub max_stack_size: u8,
    pub components: PatchedDataComponentMap,
}

pub struct BootstrappedStaticRegistries {
    pub blocks: Registry<BlockRegistryEntry>,
    pub items: Registry<ItemRegistryEntry>,
}

impl BootstrappedStaticRegistries {
    pub fn bootstrap_from_26_4_jar(jar: &mut Mc264Jar) -> Self {
        let mut blocks = Registry::new(
            Identifier::parse("minecraft:block").unwrap(),
            RegistryTier::Static,
        );
        let mut block_names: Vec<String> = jar
            .list_json_under("assets/minecraft/blockstates/")
            .map(str::to_string)
            .collect();
        block_names.sort();
        for path in block_names {
            if let Some(stem) = path
                .strip_prefix("assets/minecraft/blockstates/")
                .and_then(|s| s.strip_suffix(".json"))
            {
                let id = Identifier::parse(&format!("minecraft:{stem}")).unwrap();
                let silk_touch_only = stem == "brittle_ice" || stem == "ice_crystal";
                let sound_path = format!("data/minecraft/block_sound_set/{stem}.json");
                let sound_set = if jar.contains(&sound_path) {
                    Some(id.clone())
                } else {
                    None
                };
                blocks.register(
                    id.clone(),
                    BlockRegistryEntry {
                        id,
                        sound_set,
                        silk_touch_only,
                    },
                );
            }
        }
        blocks.freeze();

        let mut items = Registry::new(
            Identifier::parse("minecraft:item").unwrap(),
            RegistryTier::Static,
        );
        let mut item_names: Vec<String> = jar
            .list_json_under("assets/minecraft/items/")
            .map(str::to_string)
            .collect();
        item_names.sort();
        let dispense_key = Identifier::parse("minecraft:dispense_behavior").unwrap();
        let max_stack_key = Identifier::parse("minecraft:max_stack_size").unwrap();
        for path in item_names {
            if let Some(stem) = path
                .strip_prefix("assets/minecraft/items/")
                .and_then(|s| s.strip_suffix(".json"))
            {
                let id = Identifier::parse(&format!("minecraft:{stem}")).unwrap();
                let max_stack_size = if stem.contains("music_disc_") || stem.ends_with("_sword") {
                    1
                } else if stem == "ice_ball" || stem == "snowball" {
                    16
                } else {
                    64
                };
                let mut proto: HashMap<Identifier, Value> = HashMap::new();
                proto.insert(max_stack_key.clone(), json!(max_stack_size));
                let dispense_path = format!("data/minecraft/dispense_behavior/{stem}.json");
                if jar.contains(&dispense_path) {
                    proto.insert(dispense_key.clone(), json!(format!("minecraft:{stem}")));
                }
                let components = PatchedDataComponentMap::new(Arc::new(proto));
                items.register(
                    id.clone(),
                    ItemRegistryEntry {
                        id,
                        max_stack_size,
                        components,
                    },
                );
            }
        }
        items.freeze();

        Self { blocks, items }
    }
}
