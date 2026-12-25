use hashbrown::HashMap;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum TextureSlot {
    Simple(String),
    Detailed {
        sprite: String,
        #[serde(default)]
        force_translucent: bool,
    },
}

impl TextureSlot {
    pub fn as_str(&self) -> &str {
        match self {
            TextureSlot::Simple(s) => s.as_str(),
            TextureSlot::Detailed { sprite, .. } => sprite.as_str(),
        }
    }

    pub fn force_translucent(&self) -> bool {
        match self {
            TextureSlot::Simple(_) => false,
            TextureSlot::Detailed {
                force_translucent, ..
            } => *force_translucent,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModelFace {
    #[serde(default)]
    pub uv: Option<[f32; 4]>,
    pub texture: String,
    #[serde(default)]
    pub cullface: Option<String>,
    #[serde(default)]
    pub rotation: i32,
    #[serde(default = "default_tintindex")]
    pub tintindex: i32,
}

fn default_tintindex() -> i32 {
    -1
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModelElement {
    pub from: [f32; 3],
    pub to: [f32; 3],
    #[serde(default)]
    pub rotation: Option<Value>,
    #[serde(default = "default_true")]
    pub shade: bool,
    #[serde(default)]
    pub shade_direction_override: Option<String>,
    #[serde(default)]
    pub light_emission: u8,
    #[serde(default)]
    pub faces: HashMap<String, ModelFace>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModelDefinition {
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub ambientocclusion: Option<bool>,
    #[serde(default)]
    pub gui_light: Option<String>,
    #[serde(default)]
    pub textures: HashMap<String, TextureSlot>,
    #[serde(default)]
    pub elements: Option<Vec<ModelElement>>,
    #[serde(default)]
    pub display: HashMap<String, Value>,
}

#[derive(Debug, Clone)]
pub struct ResolvedModel {
    pub ambient_occlusion: bool,
    pub gui_light: Option<String>,
    pub textures: HashMap<String, TextureSlot>,
    pub elements: Vec<ModelElement>,
}

impl ResolvedModel {
    pub fn resolve_texture<'a>(&'a self, mut key: &'a str) -> Option<&'a str> {
        for _ in 0..16 {
            if let Some(alias) = key.strip_prefix('#') {
                key = self.textures.get(alias)?.as_str();
            } else {
                return Some(key);
            }
        }
        None
    }

    pub fn from_chain(chain_child_to_root: &[&ModelDefinition]) -> Self {
        let mut textures = HashMap::new();
        let mut ambient_occlusion = true;
        let mut gui_light = None;
        let mut elements = Vec::new();

        for def in chain_child_to_root.iter().rev() {
            if let Some(ao) = def.ambientocclusion {
                ambient_occlusion = ao;
            }
            if let Some(gl) = &def.gui_light {
                gui_light = Some(gl.clone());
            }
            for (k, v) in &def.textures {
                textures.insert(k.clone(), v.clone());
            }
            if let Some(el) = &def.elements {
                elements = el.clone();
            }
        }

        Self {
            ambient_occlusion,
            gui_light,
            textures,
            elements,
        }
    }
}
