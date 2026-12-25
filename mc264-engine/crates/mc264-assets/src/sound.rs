use hashbrown::HashMap;
use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
}

impl AssetIndex {
    pub fn object_rel_path(&self, logical_path: &str) -> Option<PathBuf> {
        let obj = self.objects.get(logical_path)?;
        if obj.hash.len() < 2 {
            return None;
        }
        Some(Path::new(&obj.hash[..2]).join(&obj.hash))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum SoundEntry {
    Name(String),
    Detailed {
        name: String,
        #[serde(default = "default_one")]
        volume: f32,
        #[serde(default = "default_one")]
        pitch: f32,
        #[serde(default = "default_weight")]
        weight: u32,
        #[serde(default)]
        stream: bool,
        #[serde(default = "default_attenuation")]
        attenuation_distance: u32,
        #[serde(default)]
        preload: bool,
        #[serde(rename = "type", default = "default_sound_type")]
        kind: String,
    },
}

fn default_one() -> f32 {
    1.0
}
fn default_weight() -> u32 {
    1
}
fn default_attenuation() -> u32 {
    16
}
fn default_sound_type() -> String {
    "file".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct SoundEventDef {
    #[serde(default)]
    pub replace: bool,
    #[serde(default)]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub sounds: Vec<SoundEntry>,
}

pub type SoundsJson = HashMap<String, SoundEventDef>;
