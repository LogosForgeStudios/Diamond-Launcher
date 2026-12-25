//! Immutable block-definition flags and legacy solidity calculated from cached
//! collision shapes. Replacement with an item/fluid context is separate behavior.
use crate::{
    DATA_VERSION,
    collision::CachedCollisionRegistry,
    compression::invalid,
    nbt::Tag,
    registry::{BlockRegistry, BlockStateId, BlockTable},
};
use horizon_core::geometry::{Direction, ShapeError, ShapeOp, VoxelShape};
use std::{
    collections::{BTreeMap, HashMap},
    io,
    sync::Arc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockDefinitionProperties {
    pub force_solid_on: bool,
    pub force_solid_off: bool,
    pub replaceable: bool,
    pub liquid: bool,
    pub can_occlude: bool,
}
impl BlockDefinitionProperties {
    pub fn calculate_full_occlusion_faces(self, occlusion: &VoxelShape) -> Result<u8, ShapeError> {
        let mut mask = 0;
        if self.can_occlude {
            for direction in Direction::ALL {
                if !occlusion
                    .face_shape(direction)?
                    .join_is_not_empty(&VoxelShape::block(), ShapeOp::XOR)?
                {
                    mask |= 1 << direction as u8;
                }
            }
        }
        Ok(mask)
    }
    pub fn calculate_solid_render(self, occlusion: &VoxelShape) -> Result<bool, ShapeError> {
        Ok(self.can_occlude && !occlusion.join_is_not_empty(&VoxelShape::block(), ShapeOp::XOR)?)
    }

    /// Force-on wins even if both definition flags are set. A missing cache
    /// counts as non-solid; it is distinct from a missing collision implementation.
    pub fn calculate_solid(self, cached_shape: Option<&VoxelShape>) -> bool {
        if self.force_solid_on {
            return true;
        }
        if self.force_solid_off {
            return false;
        }
        cached_shape
            .and_then(VoxelShape::bounds)
            .is_some_and(|bounds| {
                bounds.average_size() >= 0.7291666666666666 || bounds.size().y >= 1.0
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockProperty {
    Solid,
    Replaceable,
    Liquid,
    SolidRender,
}
impl BlockProperty {
    fn mask(self) -> u8 {
        match self {
            Self::Solid => 1,
            Self::Replaceable => 2,
            Self::Liquid => 4,
            Self::SolidRender => 8,
        }
    }
}
/// An immutable property selection, shared by decoded block predicates.
#[derive(Clone, Debug)]
pub struct BoundBlockProperty {
    states: Arc<[u8]>,
    mask: u8,
}
impl BoundBlockProperty {
    pub fn contains(&self, id: BlockStateId) -> bool {
        self.states
            .get(id.0 as usize)
            .is_some_and(|flags| flags & self.mask != 0)
    }
}
/// The per-state flag of the block definition's `canOcclude`, past the
/// [`BlockProperty`] bits.
const CAN_OCCLUDE: u8 = 16;

/// Immutable FULL face-occlusion results, independent of support/collision.
#[derive(Clone, Debug)]
pub struct BoundOcclusionFaces {
    states: Arc<[u8]>,
}
impl BoundOcclusionFaces {
    pub fn is_full(&self, state: BlockStateId, direction: Direction) -> io::Result<bool> {
        self.states
            .get(state.0 as usize)
            .map(|mask| mask & (1 << direction as u8) != 0)
            .ok_or_else(|| invalid("unknown occlusion state ID"))
    }
}

pub struct BlockPropertiesRegistry<'r> {
    registry: &'r BlockRegistry,
    definitions: BTreeMap<String, BlockDefinitionProperties>,
    states: Arc<[u8]>,
    occlusion_faces: BoundOcclusionFaces,
}
impl<'r> BlockPropertiesRegistry<'r> {
    pub fn from_nbt(tag: &Tag, collisions: &CachedCollisionRegistry<'r>) -> io::Result<Self> {
        Self::from_table(
            BlockTable::check(tag, collisions.registry(), "block property")?,
            collisions,
        )
    }
    pub fn from_table(
        table: BlockTable<'_, '_>,
        collisions: &CachedCollisionRegistry<'r>,
    ) -> io::Result<Self> {
        let registry = collisions.registry();
        if !std::ptr::eq(table.registry(), registry) {
            return Err(invalid(
                "block properties and collisions use other registries",
            ));
        }
        let tag = table.tag();
        if tag.get("DataVersion") != Some(&Tag::Int(DATA_VERSION)) {
            return Err(invalid("block properties DataVersion mismatch"));
        }
        let Some(Tag::Compound(blocks)) = tag.get("blocks") else {
            return Err(invalid("missing block definition properties"));
        };
        let mut definitions = BTreeMap::new();
        for (name, flags) in blocks {
            let name = name.to_string().map_err(|e| invalid(e.to_string()))?;
            let Tag::Byte(flags @ 0..=31) = flags else {
                return Err(invalid("invalid block definition flags"));
            };
            if registry.default_state(&name).is_none() {
                return Err(invalid("unknown block definition properties"));
            }
            definitions.insert(
                name,
                BlockDefinitionProperties {
                    force_solid_on: flags & 1 != 0,
                    force_solid_off: flags & 2 != 0,
                    replaceable: flags & 4 != 0,
                    liquid: flags & 8 != 0,
                    can_occlude: flags & 16 != 0,
                },
            );
        }
        let occlusion = CachedCollisionRegistry::from_table(
            table.nested("occlusion", "block occlusion shapes")?,
        )?;
        let mut result = Vec::with_capacity(registry.len());
        let mut faces = Vec::with_capacity(registry.len());
        let mut face_cache = HashMap::new();
        for id in 0..registry.len() {
            let id = BlockStateId(id as u32);
            let state = registry.state(id).unwrap();
            let properties = definitions
                .get(&state.name)
                .ok_or_else(|| invalid("missing block definition properties"))?;
            let shape = occlusion
                .cached_shape(id)?
                .ok_or_else(|| invalid("missing block occlusion shape"))?;
            let mask = if properties.can_occlude {
                let key = std::ptr::from_ref(shape);
                if let Some(mask) = face_cache.get(&key) {
                    *mask
                } else {
                    let mask = properties
                        .calculate_full_occlusion_faces(shape)
                        .map_err(|e| invalid(e.to_string()))?;
                    face_cache.insert(key, mask);
                    mask
                }
            } else {
                0
            };
            faces.push(mask);
            result.push(
                u8::from(properties.calculate_solid(collisions.cached_shape(id)?))
                    | (u8::from(properties.replaceable) << 1)
                    | (u8::from(properties.liquid) << 2)
                    | (u8::from(
                        properties
                            .calculate_solid_render(
                                occlusion
                                    .cached_shape(id)?
                                    .ok_or_else(|| invalid("missing block occlusion shape"))?,
                            )
                            .map_err(|error| invalid(error.to_string()))?,
                    ) << 3)
                    | if properties.can_occlude {
                        CAN_OCCLUDE
                    } else {
                        0
                    },
            );
        }
        Ok(Self {
            registry,
            definitions,
            states: result.into(),
            occlusion_faces: BoundOcclusionFaces {
                states: faces.into(),
            },
        })
    }
    pub fn bind_occlusion_faces(&self) -> BoundOcclusionFaces {
        self.occlusion_faces.clone()
    }
    pub fn registry(&self) -> &'r BlockRegistry {
        self.registry
    }
    pub fn definition(&self, name: &str) -> Option<BlockDefinitionProperties> {
        self.definitions.get(name).copied()
    }
    pub fn property(&self, id: BlockStateId, property: BlockProperty) -> io::Result<bool> {
        self.states
            .get(id.0 as usize)
            .map(|flags| flags & property.mask() != 0)
            .ok_or_else(|| invalid("block property state outside registry"))
    }
    pub fn bind(&self, property: BlockProperty) -> BoundBlockProperty {
        BoundBlockProperty {
            states: Arc::clone(&self.states),
            mask: property.mask(),
        }
    }
    /// The states whose block definition can occlude (BlockState.canOcclude).
    pub fn bind_can_occlude(&self) -> BoundBlockProperty {
        BoundBlockProperty {
            states: Arc::clone(&self.states),
            mask: CAN_OCCLUDE,
        }
    }
}

/// Official 25 blocks introduced in Minecraft 26.4 ("Deep Freeze").
pub const DEEP_FREEZE_26_4_BLOCKS: [&str; 25] = [
    "brittle_ice",
    "calcite_pillar",
    "calcite_slab",
    "calcite_stairs",
    "calcite_wall",
    "chiseled_packed_ice",
    "chiseled_soulshale",
    "ice_crystal",
    "icicle",
    "packed_ice_brick_slab",
    "packed_ice_brick_stairs",
    "packed_ice_brick_wall",
    "packed_ice_bricks",
    "polished_calcite",
    "polished_calcite_brick_slab",
    "polished_calcite_brick_stairs",
    "polished_calcite_brick_wall",
    "polished_calcite_bricks",
    "polished_calcite_slab",
    "polished_calcite_stairs",
    "polished_calcite_wall",
    "snow_brick_slab",
    "snow_brick_stairs",
    "snow_brick_wall",
    "snow_bricks",
];

/// Preferred mining tool for a native block definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiningTool {
    None,
    Pickaxe,
    Shovel,
}

/// Native gameplay and definition properties for Minecraft 26.4 ("Deep Freeze") blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeBlockProperties {
    pub hardness: f32,
    pub blast_resistance: f32,
    pub slipperiness: f32,
    pub light_emission: u8,
    pub preferred_tool: MiningTool,
    pub requires_correct_tool: bool,
    pub requires_silk_touch: bool,
    pub definition: BlockDefinitionProperties,
}

const SOLID_OCCLUDING_DEF: BlockDefinitionProperties = BlockDefinitionProperties {
    force_solid_on: false,
    force_solid_off: false,
    replaceable: false,
    liquid: false,
    can_occlude: true,
};

const NON_OCCLUDING_DEF: BlockDefinitionProperties = BlockDefinitionProperties {
    force_solid_on: false,
    force_solid_off: false,
    replaceable: false,
    liquid: false,
    can_occlude: false,
};

/// Look up native Minecraft 26.4 ("Deep Freeze") block properties by bare or
/// `"minecraft:"`-namespaced block identifier.
pub fn native_block_properties(name: &str) -> Option<NativeBlockProperties> {
    let bare = name.strip_prefix("minecraft:").unwrap_or(name);
    let props = match bare {
        "brittle_ice" => NativeBlockProperties {
            hardness: 0.5,
            blast_resistance: 0.5,
            slipperiness: 0.98,
            light_emission: 0,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: false,
            requires_silk_touch: true,
            definition: NON_OCCLUDING_DEF,
        },
        "chiseled_packed_ice"
        | "packed_ice_bricks"
        | "packed_ice_brick_slab"
        | "packed_ice_brick_stairs"
        | "packed_ice_brick_wall" => NativeBlockProperties {
            hardness: 0.5,
            blast_resistance: 0.5,
            slipperiness: 0.98,
            light_emission: 0,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: false,
            requires_silk_touch: false,
            definition: SOLID_OCCLUDING_DEF,
        },
        "calcite_pillar"
        | "calcite_slab"
        | "calcite_stairs"
        | "calcite_wall"
        | "polished_calcite"
        | "polished_calcite_slab"
        | "polished_calcite_stairs"
        | "polished_calcite_wall"
        | "polished_calcite_bricks"
        | "polished_calcite_brick_slab"
        | "polished_calcite_brick_stairs"
        | "polished_calcite_brick_wall" => NativeBlockProperties {
            hardness: 0.75,
            blast_resistance: 0.75,
            slipperiness: 0.6,
            light_emission: 0,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: true,
            requires_silk_touch: false,
            definition: SOLID_OCCLUDING_DEF,
        },
        "chiseled_soulshale" => NativeBlockProperties {
            hardness: 1.5,
            blast_resistance: 6.0,
            slipperiness: 0.6,
            light_emission: 0,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: true,
            requires_silk_touch: false,
            definition: SOLID_OCCLUDING_DEF,
        },
        "snow_bricks" | "snow_brick_slab" | "snow_brick_stairs" | "snow_brick_wall" => {
            NativeBlockProperties {
                hardness: 0.4,
                blast_resistance: 0.4,
                slipperiness: 0.6,
                light_emission: 0,
                preferred_tool: MiningTool::Shovel,
                requires_correct_tool: true,
                requires_silk_touch: false,
                definition: SOLID_OCCLUDING_DEF,
            }
        }
        "ice_crystal" => NativeBlockProperties {
            hardness: 1.5,
            blast_resistance: 1.5,
            slipperiness: 0.6,
            light_emission: 7,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: false,
            requires_silk_touch: false,
            definition: NON_OCCLUDING_DEF,
        },
        "icicle" => NativeBlockProperties {
            hardness: 0.5,
            blast_resistance: 0.5,
            slipperiness: 0.98,
            light_emission: 0,
            preferred_tool: MiningTool::Pickaxe,
            requires_correct_tool: false,
            requires_silk_touch: false,
            definition: NON_OCCLUDING_DEF,
        },
        _ => return None,
    };
    Some(props)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deep_freeze_26_4_all_25_blocks_have_native_properties() {
        assert_eq!(DEEP_FREEZE_26_4_BLOCKS.len(), 25);
        for bare in DEEP_FREEZE_26_4_BLOCKS {
            let namespaced = format!("minecraft:{bare}");
            let bare_props = native_block_properties(bare)
                .unwrap_or_else(|| panic!("missing native properties for {bare}"));
            let ns_props = native_block_properties(&namespaced)
                .unwrap_or_else(|| panic!("missing native properties for {namespaced}"));
            assert_eq!(bare_props, ns_props);
        }
        assert!(native_block_properties("minecraft:stone").is_none());
    }

    #[test]
    fn deep_freeze_26_4_ice_slipperiness_and_families() {
        for ice in [
            "brittle_ice",
            "chiseled_packed_ice",
            "packed_ice_bricks",
            "packed_ice_brick_slab",
            "packed_ice_brick_stairs",
            "packed_ice_brick_wall",
            "icicle",
        ] {
            let p = native_block_properties(ice).unwrap();
            assert_eq!(p.slipperiness, 0.98, "{ice} slipperiness");
            assert_eq!(p.hardness, 0.5, "{ice} hardness");
            assert_eq!(p.blast_resistance, 0.5, "{ice} blast resistance");
            assert_eq!(p.preferred_tool, MiningTool::Pickaxe);
            assert!(!p.requires_correct_tool);
        }
        assert!(native_block_properties("brittle_ice").unwrap().requires_silk_touch);
        assert!(!native_block_properties("brittle_ice").unwrap().definition.can_occlude);
        assert!(native_block_properties("packed_ice_bricks").unwrap().definition.can_occlude);

        let crystal = native_block_properties("minecraft:ice_crystal").unwrap();
        assert_eq!(crystal.light_emission, 7);
        assert_eq!(crystal.hardness, 1.5);
        assert_eq!(crystal.blast_resistance, 1.5);
        assert!(!crystal.definition.can_occlude);

        let soulshale = native_block_properties("minecraft:chiseled_soulshale").unwrap();
        assert_eq!(soulshale.hardness, 1.5);
        assert_eq!(soulshale.blast_resistance, 6.0);
        assert_eq!(soulshale.preferred_tool, MiningTool::Pickaxe);
        assert!(soulshale.requires_correct_tool);
        assert!(soulshale.definition.can_occlude);

        let calcite = native_block_properties("minecraft:calcite_pillar").unwrap();
        assert_eq!(calcite.hardness, 0.75);
        assert_eq!(calcite.blast_resistance, 0.75);
        assert_eq!(calcite.slipperiness, 0.6);
        assert_eq!(calcite.preferred_tool, MiningTool::Pickaxe);
        assert!(calcite.requires_correct_tool);

        let snow = native_block_properties("minecraft:snow_bricks").unwrap();
        assert_eq!(snow.hardness, 0.4);
        assert_eq!(snow.blast_resistance, 0.4);
        assert_eq!(snow.slipperiness, 0.6);
        assert_eq!(snow.preferred_tool, MiningTool::Shovel);
        assert!(snow.requires_correct_tool);
    }
}
