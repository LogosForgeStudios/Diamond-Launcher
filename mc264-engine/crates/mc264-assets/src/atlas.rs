use hashbrown::HashMap;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AtlasDefinition {
    pub sources: Vec<AtlasSource>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum AtlasSource {
    #[serde(rename = "minecraft:directory", alias = "directory")]
    Directory { source: String, prefix: String },
    #[serde(rename = "minecraft:single", alias = "single")]
    Single {
        resource: String,
        #[serde(default)]
        sprite: Option<String>,
    },
    #[serde(rename = "minecraft:paletted_permutations", alias = "paletted_permutations")]
    PalettedPermutations {
        textures: Vec<String>,
        palette_key: String,
        permutations: HashMap<String, String>,
        #[serde(default)]
        separator: Option<String>,
    },
    #[serde(rename = "minecraft:filter", alias = "filter")]
    Filter {
        pattern: serde_json::Value,
    },
    #[serde(rename = "minecraft:unstitch", alias = "unstitch")]
    Unstitch {
        resource: String,
        #[serde(default)]
        divisor_x: Option<f64>,
        #[serde(default)]
        divisor_y: Option<f64>,
        regions: Vec<serde_json::Value>,
    },
}
