use hashbrown::HashMap;
use mc264_assets::Mc264Jar;
use mc264_core::Identifier;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StructureLoadError {
    #[error("asset error: {0}")]
    Asset(#[from] mc264_assets::AssetError),
    #[error("json parse error in {path}: {source}")]
    Json {
        path: String,
        source: serde_json::Error,
    },
}

#[derive(Debug, Clone)]
pub struct StructureDef {
    pub id: Identifier,
    pub structure_type: String,
    pub step: Option<String>,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct StructureSetDef {
    pub id: Identifier,
    pub placement_type: String,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct TemplatePoolDef {
    pub id: Identifier,
    pub fallback: String,
    pub element_count: usize,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct ProcessorListDef {
    pub id: Identifier,
    pub processor_count: usize,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct ConfiguredFeatureDef {
    pub id: Identifier,
    pub feature_type: String,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub struct PlacedFeatureDef {
    pub id: Identifier,
    pub feature: String,
    pub placement_count: usize,
    pub raw: Value,
}

#[derive(Debug, Default)]
pub struct StructurePack {
    pub structures: HashMap<Identifier, StructureDef>,
    pub structure_sets: HashMap<Identifier, StructureSetDef>,
    pub template_pools: HashMap<Identifier, TemplatePoolDef>,
    pub processor_lists: HashMap<Identifier, ProcessorListDef>,
    pub configured_features: HashMap<Identifier, ConfiguredFeatureDef>,
    pub placed_features: HashMap<Identifier, PlacedFeatureDef>,
}

fn load_json_entries(
    jar: &mut Mc264Jar,
    prefix: &str,
) -> Result<Vec<(Identifier, Value)>, StructureLoadError> {
    let paths: Vec<String> = jar.list_json_under(prefix).map(str::to_string).collect();
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        if let Some(stem) = path
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(".json"))
        {
            let bytes = jar.read_bytes(&path)?;
            let raw: Value = serde_json::from_slice(&bytes)
                .map_err(|source| StructureLoadError::Json { path: path.clone(), source })?;
            let id = Identifier::parse(&format!("minecraft:{stem}")).unwrap();
            out.push((id, raw));
        }
    }
    Ok(out)
}

impl StructurePack {
    pub fn load_from_jar(jar: &mut Mc264Jar) -> Result<Self, StructureLoadError> {
        let mut pack = Self::default();

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/structure/")? {
            let structure_type = raw
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let step = raw.get("step").and_then(Value::as_str).map(str::to_string);
            pack.structures.insert(
                id.clone(),
                StructureDef {
                    id,
                    structure_type,
                    step,
                    raw,
                },
            );
        }

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/structure_set/")? {
            let placement_type = raw
                .get("placement")
                .and_then(|p| p.get("type"))
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            pack.structure_sets.insert(
                id.clone(),
                StructureSetDef {
                    id,
                    placement_type,
                    raw,
                },
            );
        }

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/template_pool/")? {
            let fallback = raw
                .get("fallback")
                .and_then(Value::as_str)
                .unwrap_or("minecraft:empty")
                .to_string();
            let element_count = raw
                .get("elements")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            pack.template_pools.insert(
                id.clone(),
                TemplatePoolDef {
                    id,
                    fallback,
                    element_count,
                    raw,
                },
            );
        }

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/processor_list/")? {
            let processor_count = raw
                .get("processors")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            pack.processor_lists.insert(
                id.clone(),
                ProcessorListDef {
                    id,
                    processor_count,
                    raw,
                },
            );
        }

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/feature/")? {
            let feature_type = raw
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            pack.configured_features.insert(
                id.clone(),
                ConfiguredFeatureDef {
                    id,
                    feature_type,
                    raw,
                },
            );
        }

        for (id, raw) in load_json_entries(jar, "data/minecraft/worldgen/placed_feature/")? {
            let feature = raw
                .get("feature")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string();
            let placement_count = raw
                .get("placement")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            pack.placed_features.insert(
                id.clone(),
                PlacedFeatureDef {
                    id,
                    feature,
                    placement_count,
                    raw,
                },
            );
        }

        Ok(pack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn loads_all_26_4_structures_pools_processors_and_features_from_real_jar() {
        let jar_path = Path::new("/tmp/mc264_research/client_26.4.jar");
        if !jar_path.exists() {
            return;
        }
        let mut jar = Mc264Jar::open(jar_path).unwrap();
        let pack = StructurePack::load_from_jar(&mut jar).unwrap();
        assert!(
            pack.structures.len() >= 34,
            "expected >=34 structures, got {}",
            pack.structures.len()
        );
        assert!(
            pack.structure_sets.len() >= 21,
            "expected >=21 structure_sets, got {}",
            pack.structure_sets.len()
        );
        assert!(
            pack.template_pools.len() >= 200,
            "expected >=200 template_pools, got {}",
            pack.template_pools.len()
        );
        assert!(
            pack.processor_lists.len() >= 35,
            "expected >=35 processor_lists, got {}",
            pack.processor_lists.len()
        );
        assert!(
            pack.configured_features.len() >= 250,
            "expected >=250 configured_features, got {}",
            pack.configured_features.len()
        );
        assert!(
            pack.placed_features.len() >= 290,
            "expected >=290 placed_features, got {}",
            pack.placed_features.len()
        );
    }
}
