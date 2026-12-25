//! Cached/dynamic no-context collision queries and explicit contextual block rules.
//! Context-sensitive families override the no-context cache explicitly.
use crate::{
    block_collision_scan::CollisionBlock,
    collision::CachedCollisionRegistry,
    collision_context::CollisionContext,
    compression::invalid,
    dynamic_support::{DynamicSupport, DynamicSupportError, DynamicSupportWorld},
    liquid_collision::{LiquidCollision, LiquidCollisionWorld},
    piston_shape::PistonBlockBindings,
    powder_snow_collision::{PowderSnowWorld, powder_snow_collision_shape},
    registry::{BlockRegistry, BlockStateId},
};
use horizon_core::geometry::{Aabb, Axis, Direction, ShapeOp, Vec3, VoxelShape};
use std::{collections::HashMap, io, sync::Arc};

#[derive(Clone, Copy, Debug)]
pub struct ShulkerCollisionState {
    pub previous_progress: f32,
    pub progress: f32,
}
impl ShulkerCollisionState {
    pub fn bounding_box(self, direction: Direction) -> Aabb {
        // Native getProgress(1) retains this interpolation, including rounding.
        let progress = 0.5f32 * (self.previous_progress + (self.progress - self.previous_progress));
        let maximum = if progress.is_nan() {
            progress
        } else {
            (-1.0f32).max(progress)
        } as f64;
        let minimum = if progress.is_nan() {
            progress
        } else {
            (-1.0f32).min(progress)
        } as f64;
        let [x, y, z] = direction.normal();
        Aabb::new(Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 1.0, 0.5))
            .expand_towards(Vec3::new(
                f64::from(x) * maximum,
                f64::from(y) * maximum,
                f64::from(z) * maximum,
            ))
            .contract(Vec3::new(
                f64::from(-x) * (1.0 + minimum),
                f64::from(-y) * (1.0 + minimum),
                f64::from(-z) * (1.0 + minimum),
            ))
            .move_by(Vec3::new(0.5, 0.0, 0.5))
    }
}

pub trait DynamicCollisionWorld: DynamicSupportWorld {
    /// One block-entity lookup. None denotes absence or another entity type.
    fn shulker_collision_state(
        &mut self,
        position: [i32; 3],
    ) -> Result<Option<ShulkerCollisionState>, Self::Error>;
}

#[derive(Debug)]
pub enum CollisionQueryError<E> {
    Data(io::Error),
    Dynamic(DynamicSupportError<E>),
    Context(E),
    Unsupported(BlockStateId),
}
impl<E: std::fmt::Display> std::fmt::Display for CollisionQueryError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Data(error) => error.fmt(f),
            Self::Dynamic(error) => error.fmt(f),
            Self::Context(error) => error.fmt(f),
            Self::Unsupported(state) => write!(f, "unsupported block collision state {}", state.0),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for CollisionQueryError<E> {}

pub struct BlockCollisionRegistry<'r> {
    cached: Arc<CachedCollisionRegistry<'r>>,
    dynamic: HashMap<BlockStateId, DynamicSupport>,
    contextual: HashMap<BlockStateId, ContextualRule>,
    scan_flags: Vec<u8>,
    /// Piston and piston-head states for moving-piston collision; None in
    /// registries without pistons.
    pistons: Option<PistonBlockBindings<'r>>,
}
enum ContextualRule {
    Scaffolding(ScaffoldingCollision),
    Liquid(LiquidCollision),
    PowderSnow,
}
impl<'r> BlockCollisionRegistry<'r> {
    pub fn new(cached: Arc<CachedCollisionRegistry<'r>>) -> io::Result<Self> {
        let mut dynamic = HashMap::new();
        let mut contextual = HashMap::new();
        let mut scan_flags = Vec::with_capacity(cached.registry().len());
        for index in 0..cached.registry().len() {
            let id = BlockStateId(index as u32);
            let state = cached.registry().state(id).unwrap();
            let mut large = cached.cached_shape(id)?.is_none_or(|shape| {
                Axis::ALL
                    .into_iter()
                    .any(|axis| shape.min(axis) < 0.0 || shape.max(axis) > 1.0)
            });
            if let Some(rule) = ScaffoldingCollision::from_state(state)? {
                contextual.insert(id, ContextualRule::Scaffolding(rule));
            } else if let Some(rule) = LiquidCollision::from_state(state)? {
                contextual.insert(id, ContextualRule::Liquid(rule));
            } else if state.name == "minecraft:powder_snow" {
                contextual.insert(id, ContextualRule::PowderSnow);
            }
            let mut declared_collision = false;
            let mut declared_nonempty = false;
            for shape in cached.collision_variants(id) {
                declared_collision = true;
                declared_nonempty |= !shape.is_empty();
                large |= Axis::ALL
                    .into_iter()
                    .any(|axis| shape.min(axis) < 0.0 || shape.max(axis) > 1.0);
            }
            // No contextual rule and an empty cached shape: empty everywhere.
            let empty = !declared_nonempty
                && !contextual.contains_key(&id)
                && cached.cached_shape(id)?.is_some_and(VoxelShape::is_empty);
            scan_flags.push(
                u8::from(large)
                    | (u8::from(state.name == "minecraft:moving_piston") << 1)
                    | (u8::from(empty) << 2)
                    | (u8::from(contextual.contains_key(&id) || declared_collision) << 3),
            );
            if cached.cached_shape(id)?.is_none()
                && let Some(rule) =
                    DynamicSupport::from_state(cached.registry().state(id).unwrap())?
            {
                dynamic.insert(id, rule);
            }
        }
        let pistons = PistonBlockBindings::new(cached.registry()).ok();
        Ok(Self {
            cached,
            dynamic,
            contextual,
            scan_flags,
            pistons,
        })
    }
    pub fn registry(&self) -> &'r BlockRegistry {
        self.cached.registry()
    }
    /// The piston states behind `PistonMovingBlockEntity.getCollisionShape`.
    pub fn pistons(&self) -> Option<&PistonBlockBindings<'r>> {
        self.pistons.as_ref()
    }
    pub fn cached_shapes(&self) -> &CachedCollisionRegistry<'r> {
        &self.cached
    }
    /// Immutable cursor-filter metadata, prepared once for this registry.
    pub fn collision_block(&self, state: BlockStateId) -> io::Result<CollisionBlock> {
        let flags = *self
            .scan_flags
            .get(state.0 as usize)
            .ok_or_else(|| crate::compression::invalid("collision scan state outside registry"))?;
        Ok(CollisionBlock {
            state,
            large_collision_shape: flags & 1 != 0,
            moving_piston: flags & 2 != 0,
            empty_shape: flags & 4 != 0,
        })
    }
    /// Whether `state` can have a collision shape: false for states whose shape is always
    /// empty, whatever the context. States outside the registry count.
    pub fn may_collide(&self, state: BlockStateId) -> bool {
        self.scan_flags
            .get(state.0 as usize)
            .is_none_or(|flags| flags & 4 == 0)
    }
    /// Whether `state` has a contextual collision rule (scaffolding, a liquid, powder snow):
    /// its shape with an entity's context may differ from the cached one. States outside the
    /// registry count.
    pub fn has_context_rule(&self, state: BlockStateId) -> bool {
        self.scan_flags
            .get(state.0 as usize)
            .is_none_or(|flags| flags & 8 != 0)
    }
    /// Whether a scan keeps `state` in the cells around its box: a large
    /// collision shape or a moving piston. States outside the registry count.
    pub fn reaches_out(&self, state: BlockStateId) -> bool {
        self.scan_flags
            .get(state.0 as usize)
            .is_none_or(|flags| flags & 3 != 0)
    }
    pub fn collision_shape<W: DynamicCollisionWorld>(
        &self,
        world: &mut W,
        state: BlockStateId,
        position: [i32; 3],
    ) -> Result<VoxelShape, CollisionQueryError<W::Error>> {
        if let Some(shape) = self
            .cached
            .cached_shape(state)
            .map_err(CollisionQueryError::Data)?
        {
            return Ok(shape.clone());
        }
        self.dynamic
            .get(&state)
            .ok_or(CollisionQueryError::Unsupported(state))?
            .collision_shape(world, position)
            .map_err(CollisionQueryError::Dynamic)
    }

    /// Ordinary entity/position/placement contexts. The remaining pinned block
    /// families share their no-context geometry; the native registry audit checks
    /// cached states with rejecting context/world providers before using that path.
    /// Experimental minecart position exclusions are a separate context layer.
    pub fn collision_shape_with_context<W, E>(
        &self,
        world: &mut W,
        state: BlockStateId,
        position: horizon_core::position::BlockPos,
        context: &CollisionContext<'_>,
    ) -> Result<VoxelShape, CollisionQueryError<E>>
    where
        W: DynamicCollisionWorld<Error = E>
            + LiquidCollisionWorld<Error = E>
            + PowderSnowWorld<Error = E>,
    {
        // Most states have no contextual rule: their flag spares the lookup.
        let contextual = self
            .scan_flags
            .get(state.0 as usize)
            .is_none_or(|flags| flags & 8 != 0);
        if contextual
            && let Some(shape) = self
                .cached
                .context_collision_shape(state, context.entity_kind())
        {
            return Ok(shape.clone());
        }
        match contextual.then(|| self.contextual.get(&state)).flatten() {
            Some(ContextualRule::Scaffolding(rule)) => Ok(rule.shape(context, position)),
            Some(ContextualRule::Liquid(rule)) => rule
                .shape(world, position, context)
                .map_err(CollisionQueryError::Context),
            Some(ContextualRule::PowderSnow) => {
                powder_snow_collision_shape(world, position, context)
                    .map_err(CollisionQueryError::Context)
            }
            None => self.collision_shape(world, state, [position.x, position.y, position.z]),
        }
    }
}

/// Entity-context scaffold selection, independent of world queries. Construction
/// validates the descriptor so missing properties cannot silently change behavior.
#[derive(Clone, Copy, Debug)]
pub struct ScaffoldingCollision {
    supported: bool,
    bottom: bool,
}
impl ScaffoldingCollision {
    pub fn from_state(state: &crate::chunk::BlockState) -> io::Result<Option<Self>> {
        if state.name != "minecraft:scaffolding" {
            return Ok(None);
        }
        let distance = state
            .properties
            .get("distance")
            .and_then(|v| crate::registry::java_integer(v))
            .filter(|v| (0..=7).contains(v))
            .ok_or_else(|| crate::compression::invalid("invalid scaffold distance"))?;
        let bottom = match state.properties.get("bottom").map(String::as_str) {
            Some("true") => true,
            Some("false") => false,
            _ => return Err(crate::compression::invalid("invalid scaffold bottom")),
        };
        Ok(Some(Self {
            supported: distance == 0,
            bottom,
        }))
    }

    pub fn shape(
        &self,
        context: &crate::collision_context::CollisionContext<'_>,
        position: horizon_core::position::BlockPos,
    ) -> VoxelShape {
        use std::sync::OnceLock;
        if context.is_placement() {
            return VoxelShape::empty();
        }
        if context.is_above(&VoxelShape::block(), position, true) && !context.is_descending() {
            return crate::dynamic_support::scaffolding_stable_shape();
        }
        if !self.supported && self.bottom {
            static BELOW: OnceLock<VoxelShape> = OnceLock::new();
            let below = BELOW.get_or_init(|| {
                VoxelShape::block()
                    .moved(Vec3::new(0.0, -1.0, 0.0))
                    .optimized()
                    .expect("bounded scaffold below shape")
            });
            if context.is_above(below, position, true) {
                static BOTTOM: OnceLock<VoxelShape> = OnceLock::new();
                return BOTTOM
                    .get_or_init(|| {
                        VoxelShape::from_box(Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.125, 1.0)))
                            .expect("bounded scaffold bottom")
                    })
                    .clone();
            }
        }
        VoxelShape::empty()
    }
}

/// Collision geometry family for native Minecraft 26.4 ("Deep Freeze") blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCollisionKind {
    FullBlock,
    Slab,
    Stairs,
    Wall,
    Icicle,
    IceCrystal,
}

/// Classify a bare or `"minecraft:"`-namespaced 26.4 block identifier into its
/// native collision geometry family.
pub fn native_collision_kind(name: &str) -> Option<NativeCollisionKind> {
    let bare = name.strip_prefix("minecraft:").unwrap_or(name);
    match bare {
        "brittle_ice"
        | "calcite_pillar"
        | "chiseled_packed_ice"
        | "chiseled_soulshale"
        | "packed_ice_bricks"
        | "polished_calcite"
        | "polished_calcite_bricks"
        | "snow_bricks" => Some(NativeCollisionKind::FullBlock),
        "calcite_slab"
        | "packed_ice_brick_slab"
        | "polished_calcite_brick_slab"
        | "polished_calcite_slab"
        | "snow_brick_slab" => Some(NativeCollisionKind::Slab),
        "calcite_stairs"
        | "packed_ice_brick_stairs"
        | "polished_calcite_brick_stairs"
        | "polished_calcite_stairs"
        | "snow_brick_stairs" => Some(NativeCollisionKind::Stairs),
        "calcite_wall"
        | "packed_ice_brick_wall"
        | "polished_calcite_brick_wall"
        | "polished_calcite_wall"
        | "snow_brick_wall" => Some(NativeCollisionKind::Wall),
        "icicle" => Some(NativeCollisionKind::Icicle),
        "ice_crystal" => Some(NativeCollisionKind::IceCrystal),
        _ => None,
    }
}

fn pixel_box(min: [f64; 3], max: [f64; 3]) -> io::Result<VoxelShape> {
    VoxelShape::from_box(Aabb::new(
        Vec3::new(min[0] / 16.0, min[1] / 16.0, min[2] / 16.0),
        Vec3::new(max[0] / 16.0, max[1] / 16.0, max[2] / 16.0),
    ))
    .map_err(|e| invalid(e.to_string()))
}

fn slab_collision_shape(slab_type: Option<&str>) -> io::Result<VoxelShape> {
    match slab_type.unwrap_or("bottom") {
        "bottom" => pixel_box([0.0, 0.0, 0.0], [16.0, 8.0, 16.0]),
        "top" => pixel_box([0.0, 8.0, 0.0], [16.0, 16.0, 16.0]),
        "double" => Ok(VoxelShape::block()),
        _ => Err(invalid("invalid slab type")),
    }
}

fn stairs_collision_shape(half: Option<&str>, facing: Option<&str>) -> io::Result<VoxelShape> {
    let (base_y, step_y) = match half.unwrap_or("bottom") {
        "bottom" => ((0.0, 8.0), (8.0, 16.0)),
        "top" => ((8.0, 16.0), (0.0, 8.0)),
        _ => return Err(invalid("invalid stairs half")),
    };
    let base = pixel_box([0.0, base_y.0, 0.0], [16.0, base_y.1, 16.0])?;
    let step = match facing.unwrap_or("north") {
        "north" => pixel_box([0.0, step_y.0, 0.0], [16.0, step_y.1, 8.0])?,
        "south" => pixel_box([0.0, step_y.0, 8.0], [16.0, step_y.1, 16.0])?,
        "west" => pixel_box([0.0, step_y.0, 0.0], [8.0, step_y.1, 16.0])?,
        "east" => pixel_box([8.0, step_y.0, 0.0], [16.0, step_y.1, 16.0])?,
        _ => return Err(invalid("invalid stairs facing")),
    };
    base.join(&step, ShapeOp::OR)
        .map_err(|e| invalid(e.to_string()))
}

fn wall_side_connected(value: Option<&str>) -> io::Result<bool> {
    match value.unwrap_or("none") {
        "none" => Ok(false),
        "low" | "tall" => Ok(true),
        _ => Err(invalid("invalid wall side connection")),
    }
}

fn wall_collision_shape(state: &crate::chunk::BlockState) -> io::Result<VoxelShape> {
    let up = match state.properties.get("up").map(String::as_str) {
        None | Some("true") => true,
        Some("false") => false,
        Some(_) => return Err(invalid("invalid wall up property")),
    };
    let north = wall_side_connected(state.properties.get("north").map(String::as_str))?;
    let south = wall_side_connected(state.properties.get("south").map(String::as_str))?;
    let west = wall_side_connected(state.properties.get("west").map(String::as_str))?;
    let east = wall_side_connected(state.properties.get("east").map(String::as_str))?;

    let mut shape = if up {
        pixel_box([4.0, 0.0, 4.0], [12.0, 24.0, 12.0])?
    } else {
        VoxelShape::empty()
    };
    for (connected, min, max) in [
        (north, [5.0, 0.0, 0.0], [11.0, 24.0, 11.0]),
        (south, [5.0, 0.0, 5.0], [11.0, 24.0, 16.0]),
        (west, [0.0, 0.0, 5.0], [11.0, 24.0, 11.0]),
        (east, [5.0, 0.0, 5.0], [16.0, 24.0, 11.0]),
    ] {
        if connected {
            let arm = pixel_box(min, max)?;
            shape = shape
                .join(&arm, ShapeOp::OR)
                .map_err(|e| invalid(e.to_string()))?;
        }
    }
    Ok(shape)
}

fn icicle_collision_shape(
    thickness: Option<&str>,
    vertical_direction: Option<&str>,
) -> io::Result<VoxelShape> {
    let down = match vertical_direction.unwrap_or("up") {
        "up" => false,
        "down" => true,
        _ => return Err(invalid("invalid icicle vertical_direction")),
    };
    match thickness.unwrap_or("tip") {
        "tip_merge" => pixel_box([5.0, 0.0, 5.0], [11.0, 16.0, 11.0]),
        "tip" if down => pixel_box([5.0, 5.0, 5.0], [11.0, 16.0, 11.0]),
        "tip" => pixel_box([5.0, 0.0, 5.0], [11.0, 11.0, 11.0]),
        "frustum" => pixel_box([4.0, 0.0, 4.0], [12.0, 16.0, 12.0]),
        "middle" => pixel_box([3.0, 0.0, 3.0], [13.0, 16.0, 13.0]),
        "base" => pixel_box([2.0, 0.0, 2.0], [14.0, 16.0, 14.0]),
        _ => Err(invalid("invalid icicle thickness")),
    }
}

fn ice_crystal_collision_shape(facing: Option<&str>) -> io::Result<VoxelShape> {
    match facing.unwrap_or("up") {
        "up" => pixel_box([3.0, 0.0, 3.0], [13.0, 7.0, 13.0]),
        "down" => pixel_box([3.0, 9.0, 3.0], [13.0, 16.0, 13.0]),
        "north" => pixel_box([3.0, 3.0, 9.0], [13.0, 13.0, 16.0]),
        "south" => pixel_box([3.0, 3.0, 0.0], [13.0, 13.0, 7.0]),
        "west" => pixel_box([9.0, 3.0, 3.0], [16.0, 13.0, 13.0]),
        "east" => pixel_box([0.0, 3.0, 3.0], [7.0, 13.0, 13.0]),
        _ => Err(invalid("invalid ice_crystal facing")),
    }
}

/// Compute the native collision [`VoxelShape`] for a Minecraft 26.4 ("Deep Freeze")
/// block state, returning `Ok(None)` for blocks outside the 26.4 set.
pub fn native_collision_shape(state: &crate::chunk::BlockState) -> io::Result<Option<VoxelShape>> {
    let Some(kind) = native_collision_kind(&state.name) else {
        return Ok(None);
    };
    let shape = match kind {
        NativeCollisionKind::FullBlock => VoxelShape::block(),
        NativeCollisionKind::Slab => {
            slab_collision_shape(state.properties.get("type").map(String::as_str))?
        }
        NativeCollisionKind::Stairs => stairs_collision_shape(
            state.properties.get("half").map(String::as_str),
            state.properties.get("facing").map(String::as_str),
        )?,
        NativeCollisionKind::Wall => wall_collision_shape(state)?,
        NativeCollisionKind::Icicle => icicle_collision_shape(
            state.properties.get("thickness").map(String::as_str),
            state
                .properties
                .get("vertical_direction")
                .map(String::as_str),
        )?,
        NativeCollisionKind::IceCrystal => {
            ice_crystal_collision_shape(state.properties.get("facing").map(String::as_str))?
        }
    };
    Ok(Some(shape))
}

/// Compute the default-state native collision [`VoxelShape`] for a bare or
/// `"minecraft:"`-namespaced 26.4 block identifier.
pub fn native_default_collision_shape(name: &str) -> io::Result<Option<VoxelShape>> {
    let state = crate::chunk::BlockState {
        name: name.to_owned(),
        properties: Default::default(),
    };
    native_collision_shape(&state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_properties::DEEP_FREEZE_26_4_BLOCKS;
    use std::collections::BTreeMap;

    fn state_with(name: &str, pairs: &[(&str, &str)]) -> crate::chunk::BlockState {
        let mut properties = BTreeMap::new();
        for (k, v) in pairs {
            properties.insert((*k).to_owned(), (*v).to_owned());
        }
        crate::chunk::BlockState {
            name: name.to_owned(),
            properties: properties.into(),
        }
    }

    #[test]
    fn deep_freeze_26_4_all_25_blocks_have_collision_shapes() {
        for bare in DEEP_FREEZE_26_4_BLOCKS {
            let namespaced = format!("minecraft:{bare}");
            let kind = native_collision_kind(bare)
                .unwrap_or_else(|| panic!("missing collision kind for {bare}"));
            assert_eq!(native_collision_kind(&namespaced), Some(kind));
            let shape = native_default_collision_shape(&namespaced)
                .unwrap()
                .unwrap_or_else(|| panic!("missing default collision shape for {bare}"));
            assert!(!shape.is_empty(), "{bare} collision shape should not be empty");
        }
        assert!(native_collision_kind("minecraft:air").is_none());
        assert!(native_default_collision_shape("minecraft:air").unwrap().is_none());
    }

    #[test]
    fn deep_freeze_26_4_slab_stairs_wall_icicle_crystal_shapes() {
        // Slab bottom / top / double
        let bottom = native_collision_shape(&state_with(
            "minecraft:calcite_slab",
            &[("type", "bottom")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(bottom.min(Axis::Y), 0.0);
        assert_eq!(bottom.max(Axis::Y), 0.5);

        let top = native_collision_shape(&state_with(
            "minecraft:snow_brick_slab",
            &[("type", "top")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(top.min(Axis::Y), 0.5);
        assert_eq!(top.max(Axis::Y), 1.0);

        let double = native_collision_shape(&state_with(
            "minecraft:packed_ice_brick_slab",
            &[("type", "double")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(double.min(Axis::Y), 0.0);
        assert_eq!(double.max(Axis::Y), 1.0);

        // Stairs occupy full height with stepped upper/lower half
        let stairs = native_collision_shape(&state_with(
            "minecraft:polished_calcite_stairs",
            &[("half", "bottom"), ("facing", "east")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(stairs.min(Axis::Y), 0.0);
        assert_eq!(stairs.max(Axis::Y), 1.0);

        // Walls extend to 1.5 blocks vertically (24/16)
        let wall = native_collision_shape(&state_with(
            "minecraft:packed_ice_brick_wall",
            &[("up", "true"), ("north", "low")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(wall.min(Axis::Y), 0.0);
        assert_eq!(wall.max(Axis::Y), 1.5);
        assert_eq!(wall.min(Axis::Z), 0.0);

        // Icicle stalactite tip vs base
        let tip_down = native_collision_shape(&state_with(
            "minecraft:icicle",
            &[("vertical_direction", "down"), ("thickness", "tip")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(tip_down.min(Axis::Y), 5.0 / 16.0);
        assert_eq!(tip_down.max(Axis::Y), 1.0);

        let base = native_collision_shape(&state_with(
            "minecraft:icicle",
            &[("vertical_direction", "up"), ("thickness", "base")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(base.min(Axis::X), 2.0 / 16.0);
        assert_eq!(base.max(Axis::X), 14.0 / 16.0);

        // Ice crystal cluster facing up vs down
        let crystal_up = native_collision_shape(&state_with(
            "minecraft:ice_crystal",
            &[("facing", "up")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(crystal_up.min(Axis::Y), 0.0);
        assert_eq!(crystal_up.max(Axis::Y), 7.0 / 16.0);

        let crystal_down = native_collision_shape(&state_with(
            "minecraft:ice_crystal",
            &[("facing", "down")],
        ))
        .unwrap()
        .unwrap();
        assert_eq!(crystal_down.min(Axis::Y), 9.0 / 16.0);
        assert_eq!(crystal_down.max(Axis::Y), 1.0);

        // Full block
        let full = native_default_collision_shape("minecraft:brittle_ice")
            .unwrap()
            .unwrap();
        assert_eq!(full.min(Axis::X), 0.0);
        assert_eq!(full.max(Axis::X), 1.0);
        assert_eq!(full.min(Axis::Y), 0.0);
        assert_eq!(full.max(Axis::Y), 1.0);
    }
}
