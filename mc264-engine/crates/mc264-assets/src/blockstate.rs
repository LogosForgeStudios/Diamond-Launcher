use hashbrown::HashMap;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum VariantApply {
    Single(ModelVariant),
    Weighted(Vec<ModelVariant>),
}

impl VariantApply {
    pub fn variants(&self) -> &[ModelVariant] {
        match self {
            VariantApply::Single(v) => std::slice::from_ref(v),
            VariantApply::Weighted(list) => list.as_slice(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModelVariant {
    pub model: String,
    #[serde(default)]
    pub x: i32,
    #[serde(default)]
    pub y: i32,
    #[serde(default)]
    pub z: i32,
    #[serde(default)]
    pub uvlock: bool,
    #[serde(default = "default_weight")]
    pub weight: u32,
}

fn default_weight() -> u32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct MultipartCase {
    #[serde(default)]
    pub when: Option<Value>,
    pub apply: VariantApply,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlockStateDefinition {
    #[serde(default)]
    pub variants: Option<HashMap<String, VariantApply>>,
    #[serde(default)]
    pub multipart: Option<Vec<MultipartCase>>,
}
