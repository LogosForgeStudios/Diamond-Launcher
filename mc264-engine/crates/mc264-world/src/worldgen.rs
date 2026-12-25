use hashbrown::HashMap;
use mc264_assets::{AssetError, Mc264Jar};
use mc264_core::Identifier;
use mc264_registry::{BiomeDef, DimensionTypeDef, TimelineDef};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct NoiseDef {
    pub base_octave: i32,
    pub base_amplitude: f64,
    #[serde(default)]
    pub octave_count: Option<u32>,
    #[serde(default)]
    pub amplitude_modifiers: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MaterialRuleDef {
    #[serde(rename = "type")]
    pub kind: Identifier,
    #[serde(flatten)]
    pub payload: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NoiseSettingsDef {
    #[serde(default)]
    pub sea_level: i32,
    #[serde(default)]
    pub aquifers: Option<Value>,
    #[serde(default)]
    pub material_rule: Option<Value>,
    #[serde(default)]
    pub noise_router: Option<Value>,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

pub struct WorldgenPack {
    pub noises: HashMap<Identifier, NoiseDef>,
    pub density_functions: HashMap<Identifier, Value>,
    pub material_rules: HashMap<Identifier, MaterialRuleDef>,
    pub noise_settings: HashMap<Identifier, NoiseSettingsDef>,
}

impl WorldgenPack {
    pub fn load_from_jar(jar: &mut Mc264Jar) -> Result<Self, AssetError> {
        let mut pack = Self {
            noises: HashMap::new(),
            density_functions: HashMap::new(),
            material_rules: HashMap::new(),
            noise_settings: HashMap::new(),
        };
        load_map(jar, "data/minecraft/worldgen/noise/", &mut pack.noises)?;
        load_map(
            jar,
            "data/minecraft/worldgen/density_function/",
            &mut pack.density_functions,
        )?;
        load_map(
            jar,
            "data/minecraft/worldgen/material_rule/",
            &mut pack.material_rules,
        )?;
        load_map(
            jar,
            "data/minecraft/worldgen/noise_settings/",
            &mut pack.noise_settings,
        )?;
        Ok(pack)
    }
}

fn load_map<T: serde::de::DeserializeOwned>(
    jar: &mut Mc264Jar,
    prefix: &str,
    dst: &mut HashMap<Identifier, T>,
) -> Result<(), AssetError> {
    let paths: Vec<String> = jar.list_json_under(prefix).map(str::to_string).collect();
    for path in paths {
        let Some(rel) = path.strip_prefix(prefix).and_then(|s| s.strip_suffix(".json")) else {
            continue;
        };
        let value: T = jar.read_json(&path)?;
        if let Ok(id) = Identifier::vanilla(rel) {
            dst.insert(id, value);
        }
    }
    Ok(())
}

pub struct EnvironmentAttributeResolver;

impl EnvironmentAttributeResolver {
    pub fn resolve<'a>(
        attribute_key: &str,
        dimension: &'a DimensionTypeDef,
        timelines: &[&'a TimelineDef],
        tick: u64,
        biome: Option<&'a BiomeDef>,
    ) -> Option<&'a Value> {
        let mut value = dimension.attributes.get(attribute_key);
        for tl in timelines {
            if let Some(sampled) = tl.sample_discrete_track(attribute_key, tick) {
                value = Some(sampled);
            }
        }
        if let Some(b) = biome {
            if let Some(v) = b.attributes.get(attribute_key) {
                value = Some(v);
            }
        }
        value
    }
}
