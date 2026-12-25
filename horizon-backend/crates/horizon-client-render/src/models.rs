//! A blockstate-driven inspection gallery, separate from gameplay simulation.
pub mod catalog;
mod cube;
use crate::{Result, sprites::Sprites};
pub use catalog::StateModels;
use catalog::descriptor;
pub use cube::CubeStyle;
use horizon_core::position::BlockPos;
use horizon_world::registry::{BlockRegistry, BlockStateId};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::path::Path;

/// The standalone models native mods asked for (`native_standalone_models`).
static STANDALONE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

/// Sets the models no blockstate names that every resource load bakes
/// beside the block models ([`StateModels::standalone`]): once, at start,
/// as vanilla's `ModelEvent.RegisterStandalone` is posted once per model
/// discovery. Names are sorted and deduplicated; one without a namespace
/// (`mymod:block/shaft_half`) is dropped. False when already set.
pub fn register_standalone(mut names: Vec<String>) -> bool {
    names.retain(|n| {
        n.split_once(':')
            .is_some_and(|(ns, path)| !ns.is_empty() && !path.is_empty())
    });
    names.sort();
    names.dedup();
    STANDALONE.set(names).is_ok()
}

/// What [`register_standalone`] set; none before.
pub fn standalone() -> &'static [String] {
    STANDALONE.get().map_or(&[], Vec::as_slice)
}

/// Normalizes pre-Flattening (`1.8.9` / `1.12.2`) `"blocks/"` and `"items/"`
/// texture references inside a block or item model JSON string via
/// [`crate::legacy_flattener::rewrite_legacy_model_json`].
pub fn normalize_model_json(raw: &str) -> Cow<'_, str> {
    if raw.contains("blocks/") || raw.contains("items/") {
        Cow::Owned(crate::legacy_flattener::rewrite_legacy_model_json(raw))
    } else {
        Cow::Borrowed(raw)
    }
}

/// Parses a block or item model JSON string, normalizing any pre-Flattening
/// (`"blocks/"` or `"items/"`) texture references first.
pub fn parse_model_json(raw: &str) -> Result<horizon_assets::model::CuboidModel> {
    let normalized = normalize_model_json(raw);
    Ok(horizon_assets::model::CuboidModel::from_json(&normalized)?)
}

/// Returns `true` when `root` contains pre-Flattening plural texture
/// directories (`textures/blocks` or `textures/items`).
fn has_legacy_texture_dirs(root: &Path) -> bool {
    let nested = root.join("assets").join("minecraft");
    let mc_root = if nested.exists() { &nested } else { root };
    mc_root.join("textures").join("blocks").is_dir()
        || mc_root.join("textures").join("items").is_dir()
}

/// Normalizes an extracted pre-Flattening (`1.8.9` / `1.12.2`) asset tree on
/// disk if legacy plural texture directories are present, returning `true` when
/// files were written and parsed models should be reloaded.
fn normalize_legacy_pack_if_needed(root: &Path) -> bool {
    if !has_legacy_texture_dirs(root) {
        return false;
    }
    match crate::legacy_flattener::normalize_legacy_assets_dir(root) {
        Ok(written) if written > 0 => {
            log::info!(
                "Horizon: normalized {written} pre-Flattening legacy assets under {}",
                root.display()
            );
            true
        }
        Ok(_) => false,
        Err(e) => {
            log::warn!(
                "Horizon: failed to normalize pre-Flattening legacy assets under {}: {e}",
                root.display()
            );
            false
        }
    }
}

type Placement = (&'static str, &'static [(&'static str, &'static str)]);
const GALLERY: [Placement; 16] = [
    (
        "oak_stairs",
        &[
            ("facing", "north"),
            ("half", "top"),
            ("shape", "inner_left"),
        ],
    ),
    ("stone_slab", &[("type", "top")]),
    ("anvil", &[("facing", "east")]),
    ("torch", &[]),
    ("lantern", &[]),
    ("oak_fence", &[("north", "true"), ("east", "true")]),
    ("oak_fence_gate", &[("facing", "west"), ("open", "true")]),
    ("iron_bars", &[("north", "true"), ("south", "true")]),
    ("cobweb", &[]),
    ("grindstone", &[("face", "wall"), ("facing", "west")]),
    ("ladder", &[("facing", "west")]),
    ("amethyst_cluster", &[("facing", "east")]),
    ("stone", &[]),
    ("stone", &[]),
    ("stone", &[]),
    ("stone", &[]),
];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ModelInstance {
    pub positions: [[f32; 3]; 4],
    pub uv: [[f32; 2]; 4],
    pub layer: u32,
    pub shade: f32,
}
#[derive(Default)]
pub struct PreparedModels {
    pub catalog: StateModels,
    pub placements: Vec<(BlockPos, BlockStateId)>,
    pub states: Vec<Value>,
}
pub fn prepare(
    root: &Path,
    registry: &BlockRegistry,
    sprites: &mut Sprites,
) -> Result<PreparedModels> {
    prepare_with_models(
        root,
        registry,
        sprites,
        &crate::model_library::ParsedModels::default(),
    )
}
pub(crate) fn prepare_with_models(
    root: &Path,
    registry: &BlockRegistry,
    sprites: &mut Sprites,
    models: &crate::model_library::ParsedModels,
) -> Result<PreparedModels> {
    let refreshed_models;
    let models = if normalize_legacy_pack_if_needed(root) {
        refreshed_models = crate::model_library::ParsedModels::load(root);
        &refreshed_models
    } else {
        models
    };
    let facts: std::collections::BTreeMap<String, Value> =
        horizon_world::json_file::read(&root.join("model-states.json"))?;
    let blocks: Vec<&str> = facts
        .keys()
        .filter(|name| registry.default_state(name).is_some())
        .map(|name| name.strip_prefix("minecraft:").unwrap_or(name))
        .collect();
    let mut catalog = {
        let _step = crate::spans::startup::step("core.bake_states");
        StateModels::from_facts_with_models(root, registry, &blocks, sprites, &facts, models)?
    };
    {
        let _step = crate::spans::startup::step("core.bake_standalone");
        catalog.bake_standalone(root, sprites, models, standalone())?;
    }
    let mut placements = Vec::new();
    let mut states = Vec::new();
    for (index, (name, properties)) in GALLERY.iter().enumerate() {
        let state = registry.resolve(&descriptor(name, properties))?;
        let actual = registry
            .state(state)
            .ok_or("missing gallery registry state")?;
        let position = BlockPos::new((index % 4) as i32 * 4 - 7, 4, (index / 4) as i32 * 4 + 14);
        // A state no definition binds (a pack's partial blockstate file
        // without vanilla's below it) is left out, as the mesher skips it,
        // instead of failing the whole pack.
        let selected = match catalog.collect(state, position) {
            Ok(selected) => selected,
            Err(e) => {
                log::warn!("Horizon: gallery block {name} has no model: {e}");
                continue;
            }
        };
        states.push(json!({"block":actual.name,"properties":actual.properties,"state_id":state.0,
            "position":[position.x,position.y,position.z],
            "models":selected.iter().map(|(v,_)| json!({"model":v.model,"rotations":v.rotations,"uv_lock":v.uv_lock})).collect::<Vec<_>>()}));
        placements.push((position, state));
    }
    Ok(PreparedModels {
        catalog,
        placements,
        states,
    })
}
pub fn instance(face: &catalog::BakedFace, position: BlockPos) -> ModelInstance {
    let origin = [position.x as f32, position.y as f32, position.z as f32];
    ModelInstance {
        positions: face
            .quad
            .positions
            .map(|v| std::array::from_fn(|i| v[i] + origin[i])),
        uv: face.quad.uv,
        layer: face.layer,
        shade: cube::shade(face),
    }
}

pub fn load_visibility(
    root: &Path,
    registry: &BlockRegistry,
) -> Result<horizon_world::block_render::FaceVisibility> {
    use horizon_world::{
        block_render::{FaceVisibility, RenderDefinition, SkipRendering},
        collision::CachedCollisionRegistry,
        registry::BlockTableFile,
    };
    use std::collections::BTreeMap;
    let file = BlockTableFile::open(&root.join("occlusion.nbt"), registry)?;
    let occlusion = CachedCollisionRegistry::from_table(file.table("occlusion")?)?;
    let raw: BTreeMap<String, Value> =
        horizon_world::json_file::read(&root.join("render-definitions.json"))?;
    let definitions = raw
        .into_iter()
        .map(|(name, v)| {
            let skip = match v["rule"].as_str().ok_or("missing render rule")? {
                "never" => SkipRendering::Never,
                "same_block" => SkipRendering::SameBlock,
                "bars" => SkipRendering::Bars,
                "leaves" => SkipRendering::Leaves,
                "liquid" => SkipRendering::Liquid,
                "mangrove_roots" => SkipRendering::MangroveRoots,
                _ => return Err("unrecognized render rule"),
            };
            Ok((
                name,
                RenderDefinition {
                    skip,
                    can_occlude: v["can_occlude"].as_bool().ok_or("missing occlusion flag")?,
                    bars_tag: v["bars_tag"].as_bool().ok_or("missing bars tag")?,
                },
            ))
        })
        .collect::<std::result::Result<_, &str>>()?;
    Ok(FaceVisibility::new(&occlusion, &definitions)?)
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    #[test]
    fn standalone_names_are_namespaced_sorted_and_set_once() {
        assert!(super::standalone().is_empty());
        let names = [
            "lanef:block/b",
            "nonamespace",
            ":x",
            "lanef:",
            "lanef:block/a",
            "lanef:block/b",
        ];
        assert!(super::register_standalone(names.map(str::to_owned).into()));
        assert_eq!(super::standalone(), ["lanef:block/a", "lanef:block/b"]);
        assert!(!super::register_standalone(vec!["other:block/c".into()]));
        assert_eq!(super::standalone(), ["lanef:block/a", "lanef:block/b"]);
    }

    #[test]
    fn normalize_model_json_rewrites_legacy_refs_and_borrows_modern() {
        let modern = r#"{"parent":"block/cube_all","textures":{"all":"block/stone"}}"#;
        assert!(matches!(super::normalize_model_json(modern), Cow::Borrowed(_)));

        let legacy_block = r#"{"parent":"block/cube_column","textures":{"end":"blocks/log_oak_top","side":"minecraft:blocks/log_oak"}}"#;
        let rewritten_block = super::normalize_model_json(legacy_block);
        assert!(rewritten_block.contains(r#""end":"block/oak_log_top""#));
        assert!(rewritten_block.contains(r#""side":"minecraft:block/oak_log""#));
        assert!(!rewritten_block.contains("blocks/"));

        let legacy_item = r#"{"parent":"item/handheld","textures":{"layer0":"items/wood_sword"}}"#;
        let rewritten_item = super::normalize_model_json(legacy_item);
        assert!(rewritten_item.contains(r#""layer0":"item/wooden_sword""#));
        assert!(!rewritten_item.contains("items/"));

        let parsed = super::parse_model_json(legacy_block).expect("legacy block model parses");
        assert!(
            format!("{parsed:?}").contains("oak_log"),
            "parsed model should reference flattened oak_log texture"
        );
    }
}
