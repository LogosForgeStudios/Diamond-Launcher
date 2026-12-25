use crate::pack::{PackFormat, PackMcmeta};
use hashbrown::HashMap;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
pub struct ParticleSpec {
    #[serde(default)]
    pub textures: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EquipmentDef {
    #[serde(default)]
    pub layers: HashMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PostEffectDef {
    #[serde(default)]
    pub targets: HashMap<String, Value>,
    #[serde(default)]
    pub passes: Vec<Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WaypointStyleDef {
    #[serde(default)]
    pub sprites: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FontDef {
    #[serde(default)]
    pub providers: Vec<Value>,
}

#[derive(Debug, Clone)]
pub struct MemoryPack {
    pub id: String,
    pub mcmeta: PackMcmeta,
    pub files: HashMap<String, Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct PackStack {
    packs: Vec<MemoryPack>,
}

impl PackStack {
    pub fn push_if_compatible(&mut self, pack: MemoryPack, target: PackFormat) -> bool {
        if pack.mcmeta.supports_format(target) {
            self.packs.push(pack);
            true
        } else {
            false
        }
    }

    pub fn resolve(&self, path: &str) -> Option<&[u8]> {
        for pack in self.packs.iter().rev() {
            if let Some(bytes) = pack.files.get(path) {
                return Some(bytes.as_slice());
            }
        }
        None
    }

    pub fn len(&self) -> usize {
        self.packs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.packs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::{AssetIndex, SoundsJson};

    #[test]
    fn pack_stack_enforces_26_4_format_and_overlays_top_pack() {
        let base_meta: PackMcmeta =
            serde_json::from_str(r#"{"pack":{"description":"base","min_format":[104,0],"max_format":[104,0]}}"#)
                .unwrap();
        let old_meta: PackMcmeta =
            serde_json::from_str(r#"{"pack":{"description":"old","pack_format":1}}"#)
                .unwrap();
        let overlay_meta: PackMcmeta =
            serde_json::from_str(r#"{"pack":{"description":"overlay","pack_format":104}}"#)
                .unwrap();

        let mut stack = PackStack::default();
        assert!(stack.push_if_compatible(
            MemoryPack {
                id: "base".into(),
                mcmeta: base_meta,
                files: HashMap::from([("assets/minecraft/lang/en_us.json".into(), b"base".to_vec())]),
            },
            PackFormat::RESOURCE_26_4,
        ));
        assert!(!stack.push_if_compatible(
            MemoryPack {
                id: "1.8.9-pack".into(),
                mcmeta: old_meta,
                files: HashMap::new(),
            },
            PackFormat::RESOURCE_26_4,
        ));
        assert!(stack.push_if_compatible(
            MemoryPack {
                id: "overlay".into(),
                mcmeta: overlay_meta,
                files: HashMap::from([("assets/minecraft/lang/en_us.json".into(), b"override".to_vec())]),
            },
            PackFormat::RESOURCE_26_4,
        ));
        assert_eq!(stack.len(), 2);
        assert_eq!(
            stack.resolve("assets/minecraft/lang/en_us.json"),
            Some(b"override".as_slice())
        );
    }

    #[test]
    fn asset_index_36_and_sounds_json_resolve_flurry_disc() {
        let idx: AssetIndex = serde_json::from_str(
            r#"{"objects":{"minecraft/sounds/records/flurry.ogg":{"hash":"abcdef1234567890","size":123456}}}"#,
        )
        .unwrap();
        let rel = idx
            .object_rel_path("minecraft/sounds/records/flurry.ogg")
            .unwrap();
        assert_eq!(rel.to_string_lossy(), "ab/abcdef1234567890");

        let sounds: SoundsJson = serde_json::from_str(
            r#"{"music_disc.flurry":{"sounds":[{"name":"records/flurry","stream":true}]}}"#,
        )
        .unwrap();
        assert!(sounds.contains_key("music_disc.flurry"));
    }
}
