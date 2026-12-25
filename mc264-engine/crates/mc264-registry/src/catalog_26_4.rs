use mc264_core::Identifier;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolKind {
    Pickaxe,
    Shovel,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeepFreezeBlockSpec {
    pub id: &'static str,
    pub tool: ToolKind,
    pub silk_touch_only: bool,
    pub friction: f32,
    pub light_emission: u8,
    pub propagates_skylight: bool,
}

pub const DEEP_FREEZE_NEW_BLOCKS: [DeepFreezeBlockSpec; 25] = [
    DeepFreezeBlockSpec { id: "minecraft:brittle_ice", tool: ToolKind::Pickaxe, silk_touch_only: true, friction: 0.98, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:icicle", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:ice_crystal", tool: ToolKind::Pickaxe, silk_touch_only: true, friction: 0.98, light_emission: 5, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:chiseled_soulshale", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:calcite_pillar", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:calcite_slab", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:calcite_stairs", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:calcite_wall", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_slab", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_stairs", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_wall", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_bricks", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_brick_slab", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_brick_stairs", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:polished_calcite_brick_wall", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:packed_ice_bricks", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:packed_ice_brick_slab", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:packed_ice_brick_stairs", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:packed_ice_brick_wall", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:chiseled_packed_ice", tool: ToolKind::Pickaxe, silk_touch_only: false, friction: 0.98, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:snow_bricks", tool: ToolKind::Shovel, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: false },
    DeepFreezeBlockSpec { id: "minecraft:snow_brick_slab", tool: ToolKind::Shovel, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:snow_brick_stairs", tool: ToolKind::Shovel, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
    DeepFreezeBlockSpec { id: "minecraft:snow_brick_wall", tool: ToolKind::Shovel, silk_touch_only: false, friction: 0.6, light_emission: 0, propagates_skylight: true },
];

pub const DEEP_FREEZE_STANDALONE_ITEMS: [&str; 3] = [
    "minecraft:ice_ball",
    "minecraft:music_disc_flurry",
    "minecraft:frostbite_spawn_egg",
];

#[derive(Debug, Clone, Deserialize)]
pub struct AdvancementDef {
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub display: Option<Value>,
    #[serde(default)]
    pub criteria: Value,
    #[serde(default)]
    pub rewards: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
pub struct BlockTransformerDef(pub Value);

pub fn lookup_deep_freeze_block(id: &str) -> Option<&'static DeepFreezeBlockSpec> {
    DEEP_FREEZE_NEW_BLOCKS.iter().find(|b| b.id == id)
}

pub fn all_deep_freeze_item_ids() -> Vec<Identifier> {
    let mut ids: Vec<Identifier> = DEEP_FREEZE_STANDALONE_ITEMS
        .iter()
        .map(|s| Identifier::parse(s).expect("valid standalone item id"))
        .collect();
    for b in &DEEP_FREEZE_NEW_BLOCKS {
        ids.push(Identifier::parse(b.id).expect("valid block item id"));
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_freeze_catalog_has_all_25_blocks_and_28_items() {
        assert_eq!(DEEP_FREEZE_NEW_BLOCKS.len(), 25);
        assert_eq!(all_deep_freeze_item_ids().len(), 28);
        assert_eq!(
            lookup_deep_freeze_block("minecraft:snow_bricks").unwrap().tool,
            ToolKind::Shovel
        );
        assert!(
            lookup_deep_freeze_block("minecraft:brittle_ice")
                .unwrap()
                .silk_touch_only
        );
    }
}
