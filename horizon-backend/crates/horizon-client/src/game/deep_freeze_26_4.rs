//! Minecraft 26.4 ("Deep Freeze") gameplay mechanics: block and item specs,
//! `ice_caves` biome metadata, `brittle_ice` cracking and formation, `icicle`
//! geometry/fall damage/melting, `FreezingEffect` tick accumulation, `Frostbite`
//! combat/conversion/advancement logic, and 26.4 Sulfur Cube archetypes.

/// Canonical namespace prefix used by Mojang 26.4 registry identifiers.
const MINECRAFT_NS: &str = "minecraft:";

/// Strip an optional `"minecraft:"` prefix so callers may pass either bare or
/// namespaced identifiers.
#[inline]
pub fn strip_minecraft_ns(id: &str) -> &str {
    id.strip_prefix(MINECRAFT_NS).unwrap_or(id)
}

// ============================================================================
// 1. Block, Item, and Biome Specification Tables (25 blocks, 28 items, 1 biome)
// ============================================================================

/// High-level material family for a 26.4 Deep Freeze block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockCategory {
    Ice,
    Calcite,
    Soulshale,
    Snow,
    Crystal,
    Icicle,
}

/// Mining tool required or preferred for a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    None,
    Pickaxe,
    Shovel,
}

/// Static gameplay specification for a Minecraft 26.4 block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockSpec {
    pub id: &'static str,
    pub namespaced_id: &'static str,
    pub category: BlockCategory,
    pub preferred_tool: ToolKind,
    pub requires_correct_tool: bool,
    pub requires_silk_touch: bool,
    pub hardness: f32,
    pub blast_resistance: f32,
    pub friction: f32,
    pub light_level: u8,
    pub transparent: bool,
}

macro_rules! block_spec {
    (
        $id:literal,
        $cat:expr,
        $tool:expr,
        $req_tool:expr,
        $silk:expr,
        $hard:expr,
        $blast:expr,
        $fric:expr,
        $light:expr,
        $trans:expr
    ) => {
        BlockSpec {
            id: $id,
            namespaced_id: concat!("minecraft:", $id),
            category: $cat,
            preferred_tool: $tool,
            requires_correct_tool: $req_tool,
            requires_silk_touch: $silk,
            hardness: $hard,
            blast_resistance: $blast,
            friction: $fric,
            light_level: $light,
            transparent: $trans,
        }
    };
}

/// Exact 25 blocks added in Mojang 26.4 ("Deep Freeze").
pub const DEEP_FREEZE_BLOCKS: [BlockSpec; 25] = [
    block_spec!("brittle_ice", BlockCategory::Ice, ToolKind::Pickaxe, false, true, 0.5, 0.5, 0.98, 0, true),
    block_spec!("calcite_pillar", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("calcite_slab", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("calcite_stairs", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("calcite_wall", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("chiseled_packed_ice", BlockCategory::Ice, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, false),
    block_spec!("chiseled_soulshale", BlockCategory::Soulshale, ToolKind::Pickaxe, true, false, 1.5, 6.0, 0.6, 0, false),
    block_spec!("ice_crystal", BlockCategory::Crystal, ToolKind::Pickaxe, false, false, 1.5, 1.5, 0.6, 7, true),
    block_spec!("icicle", BlockCategory::Icicle, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, true),
    block_spec!("packed_ice_brick_slab", BlockCategory::Ice, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, false),
    block_spec!("packed_ice_brick_stairs", BlockCategory::Ice, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, false),
    block_spec!("packed_ice_brick_wall", BlockCategory::Ice, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, false),
    block_spec!("packed_ice_bricks", BlockCategory::Ice, ToolKind::Pickaxe, false, false, 0.5, 0.5, 0.98, 0, false),
    block_spec!("polished_calcite", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_brick_slab", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_brick_stairs", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_brick_wall", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_bricks", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_slab", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_stairs", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("polished_calcite_wall", BlockCategory::Calcite, ToolKind::Pickaxe, true, false, 0.75, 0.75, 0.6, 0, false),
    block_spec!("snow_brick_slab", BlockCategory::Snow, ToolKind::Shovel, true, false, 0.4, 0.4, 0.6, 0, false),
    block_spec!("snow_brick_stairs", BlockCategory::Snow, ToolKind::Shovel, true, false, 0.4, 0.4, 0.6, 0, false),
    block_spec!("snow_brick_wall", BlockCategory::Snow, ToolKind::Shovel, true, false, 0.4, 0.4, 0.6, 0, false),
    block_spec!("snow_bricks", BlockCategory::Snow, ToolKind::Shovel, true, false, 0.4, 0.4, 0.6, 0, false),
];

/// Look up a 26.4 block spec by bare or namespaced ID.
pub fn block_spec(id: &str) -> Option<&'static BlockSpec> {
    let bare = strip_minecraft_ns(id);
    DEEP_FREEZE_BLOCKS.iter().find(|b| b.id == bare)
}

/// Resolve the item dropped when breaking a 26.4 block with `tool` and
/// `silk_touch`.
pub fn resolve_block_drop(
    spec: &BlockSpec,
    tool: ToolKind,
    silk_touch: bool,
) -> Option<&'static str> {
    if spec.requires_silk_touch && !silk_touch {
        return None;
    }
    if spec.requires_correct_tool && tool != spec.preferred_tool {
        return None;
    }
    Some(spec.namespaced_id)
}

/// Classification of a 26.4 Deep Freeze item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Block(&'static str),
    SpawnEgg(&'static str),
    Projectile,
    MusicDisc,
}

/// Vanilla item rarity tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemRarity {
    Common,
    Uncommon,
    Rare,
}

/// Static gameplay specification for a Minecraft 26.4 item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemSpec {
    pub id: &'static str,
    pub namespaced_id: &'static str,
    pub kind: ItemKind,
    pub max_stack_size: u8,
    pub rarity: ItemRarity,
}

macro_rules! block_item_spec {
    ($id:literal) => {
        ItemSpec {
            id: $id,
            namespaced_id: concat!("minecraft:", $id),
            kind: ItemKind::Block(concat!("minecraft:", $id)),
            max_stack_size: 64,
            rarity: ItemRarity::Common,
        }
    };
}

/// Exact 28 items added in Mojang 26.4 ("Deep Freeze"): the 25 block items plus
/// `frostbite_spawn_egg`, `ice_ball`, and `music_disc_flurry`.
pub const DEEP_FREEZE_ITEMS: [ItemSpec; 28] = [
    block_item_spec!("brittle_ice"),
    block_item_spec!("calcite_pillar"),
    block_item_spec!("calcite_slab"),
    block_item_spec!("calcite_stairs"),
    block_item_spec!("calcite_wall"),
    block_item_spec!("chiseled_packed_ice"),
    block_item_spec!("chiseled_soulshale"),
    block_item_spec!("ice_crystal"),
    block_item_spec!("icicle"),
    block_item_spec!("packed_ice_brick_slab"),
    block_item_spec!("packed_ice_brick_stairs"),
    block_item_spec!("packed_ice_brick_wall"),
    block_item_spec!("packed_ice_bricks"),
    block_item_spec!("polished_calcite"),
    block_item_spec!("polished_calcite_brick_slab"),
    block_item_spec!("polished_calcite_brick_stairs"),
    block_item_spec!("polished_calcite_brick_wall"),
    block_item_spec!("polished_calcite_bricks"),
    block_item_spec!("polished_calcite_slab"),
    block_item_spec!("polished_calcite_stairs"),
    block_item_spec!("polished_calcite_wall"),
    block_item_spec!("snow_brick_slab"),
    block_item_spec!("snow_brick_stairs"),
    block_item_spec!("snow_brick_wall"),
    block_item_spec!("snow_bricks"),
    ItemSpec {
        id: "frostbite_spawn_egg",
        namespaced_id: "minecraft:frostbite_spawn_egg",
        kind: ItemKind::SpawnEgg("minecraft:frostbite"),
        max_stack_size: 64,
        rarity: ItemRarity::Common,
    },
    ItemSpec {
        id: "ice_ball",
        namespaced_id: "minecraft:ice_ball",
        kind: ItemKind::Projectile,
        max_stack_size: 16,
        rarity: ItemRarity::Common,
    },
    ItemSpec {
        id: "music_disc_flurry",
        namespaced_id: "minecraft:music_disc_flurry",
        kind: ItemKind::MusicDisc,
        max_stack_size: 1,
        rarity: ItemRarity::Rare,
    },
];

/// Look up a 26.4 item spec by bare or namespaced ID.
pub fn item_spec(id: &str) -> Option<&'static ItemSpec> {
    let bare = strip_minecraft_ns(id);
    DEEP_FREEZE_ITEMS.iter().find(|i| i.id == bare)
}

/// Static specification for the new 26.4 biome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiomeSpec {
    pub id: &'static str,
    pub namespaced_id: &'static str,
    pub temperature: f32,
    pub downfall: f32,
    pub has_precipitation: bool,
    pub subterranean: bool,
    pub signature_mobs: &'static [&'static str],
    pub signature_blocks: &'static [&'static str],
}

/// Exact 1 new biome added in Mojang 26.4 ("Deep Freeze"): `minecraft:ice_caves`.
pub const ICE_CAVES_BIOME: BiomeSpec = BiomeSpec {
    id: "ice_caves",
    namespaced_id: "minecraft:ice_caves",
    temperature: -0.5,
    downfall: 0.4,
    has_precipitation: true,
    subterranean: true,
    signature_mobs: &["minecraft:frostbite", "minecraft:stray"],
    signature_blocks: &[
        "minecraft:brittle_ice",
        "minecraft:icicle",
        "minecraft:ice_crystal",
        "minecraft:packed_ice",
        "minecraft:blue_ice",
        "minecraft:powder_snow",
    ],
};

// ============================================================================
// 2. Icicle Geometry, Falling Damage, and Light-Source Melting
// ============================================================================

/// Vertical growth orientation of an `icicle` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IcicleDirection {
    /// Stalactite hanging downward from a ceiling.
    Down,
    /// Stalagmite standing upward from a floor.
    Up,
}

/// Thickness segment of an `icicle` column (mirrors vanilla dripstone segments).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IcicleThickness {
    TipMerge,
    Tip,
    Frustum,
    Middle,
    Base,
}

/// Maximum block light level a hanging icicle tolerates before breaking off
/// and falling (26.4 Deep Freeze: light level 5 or higher breaks off hanging icicles).
pub const ICICLE_MELT_LIGHT_THRESHOLD: u8 = 4;

/// Maximum natural downward growth length of a 26.4 icicle stalactite.
pub const ICICLE_MAX_NATURAL_LENGTH: u8 = 5;

/// Maximum damage a falling icicle stalactite can deal (matches pointed dripstone).
pub const ICICLE_MAX_FALL_DAMAGE: f32 = 40.0;

/// Compute the thickness state of an icicle segment from its distance to the
/// tip, whether its tip meets an opposing icicle tip, and whether it is
/// directly attached to a supporting solid block.
pub fn compute_icicle_thickness(
    distance_from_tip: u8,
    touches_opposite_tip: bool,
    attached_to_support: bool,
) -> IcicleThickness {
    match distance_from_tip {
        0 if touches_opposite_tip => IcicleThickness::TipMerge,
        0 => IcicleThickness::Tip,
        1 => IcicleThickness::Frustum,
        _ if attached_to_support => IcicleThickness::Base,
        _ => IcicleThickness::Middle,
    }
}

/// Compute damage dealt by a falling icicle stalactite after falling
/// `fall_distance` blocks (2 damage per block beyond 2 blocks, capped at 40).
pub fn icicle_stalactite_fall_damage(fall_distance: f32) -> f32 {
    if fall_distance <= 2.0 {
        return 0.0;
    }
    ((fall_distance - 2.0) * 2.0).min(ICICLE_MAX_FALL_DAMAGE)
}

/// Compute fall damage dealt to an entity landing on an upward icicle
/// stalagmite (`(fall_distance + 2.0) * 2.0`, matching vanilla stalagmite impact).
pub fn icicle_stalagmite_landing_damage(fall_distance: f32) -> f32 {
    if fall_distance <= 0.0 {
        return 0.0;
    }
    (fall_distance + 2.0) * 2.0
}

/// Outcome of a random/light melt check on an icicle block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IcicleMeltOutcome {
    Intact,
    MeltedToWaterDrip,
    Evaporated,
}

/// Whether a hanging icicle breaks off at `block_light` (26.4: light level 5 or higher).
#[inline]
pub fn icicle_should_melt(block_light: u8) -> bool {
    block_light > ICICLE_MELT_LIGHT_THRESHOLD
}

/// Whether a downward-pointing icicle can naturally grow another segment
/// (26.4: up to 5 blocks long, without nearby light >= 5, and outside the Nether).
#[inline]
pub fn can_icicle_grow_downward(
    current_length: u8,
    block_light: u8,
    ultrawarm_dimension: bool,
) -> bool {
    current_length < ICICLE_MAX_NATURAL_LENGTH
        && !icicle_should_melt(block_light)
        && !ultrawarm_dimension
}

/// Evaluate an icicle light/Nether break check (26.4: breaks off at light >= 5 or in Nether).
pub fn evaluate_icicle_melt(block_light: u8, ultrawarm_dimension: bool) -> IcicleMeltOutcome {
    if ultrawarm_dimension {
        return IcicleMeltOutcome::Evaporated;
    }
    if !icicle_should_melt(block_light) {
        return IcicleMeltOutcome::Intact;
    }
    IcicleMeltOutcome::MeltedToWaterDrip
}

// ============================================================================
// 3. Brittle Ice Cracking Progression, Safe-Walk Immunity, and Formation
// ============================================================================

/// Maximum crack stage before `brittle_ice` shatters (`0..=3`, stage 4 shatters).
pub const BRITTLE_ICE_MAX_CRACK_STAGE: u8 = 3;

/// Ticks of weight required per crack stage progression (0.5s at 20 TPS).
pub const BRITTLE_ICE_TICKS_PER_STAGE: u32 = 10;

/// Entities that can walk on `brittle_ice` without cracking or breaking it.
pub const BRITTLE_ICE_SAFE_WALKERS: &[&str] = &["frostbite", "stray"];

/// Check whether `entity_id` is immune to cracking `brittle_ice` when walking.
pub fn is_brittle_ice_safe_walker(entity_id: &str) -> bool {
    let bare = strip_minecraft_ns(entity_id);
    BRITTLE_ICE_SAFE_WALKERS.contains(&bare)
}

/// Runtime crack state of a single `brittle_ice` block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BrittleIceState {
    pub crack_stage: u8,
    pub weight_ticks: u32,
    pub shattered: bool,
}

/// Result of advancing or stepping on a `brittle_ice` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrittleIceOutcome {
    Unchanged,
    Cracked { stage: u8 },
    Shattered,
}

impl BrittleIceState {
    /// Create a fresh intact `brittle_ice` state.
    pub const fn new() -> Self {
        Self {
            crack_stage: 0,
            weight_ticks: 0,
            shattered: false,
        }
    }

    /// Immediately advance the crack stage by 1, shattering past stage 3.
    pub fn advance_crack(&mut self) -> BrittleIceOutcome {
        if self.shattered {
            return BrittleIceOutcome::Shattered;
        }
        if self.crack_stage >= BRITTLE_ICE_MAX_CRACK_STAGE {
            self.shattered = true;
            BrittleIceOutcome::Shattered
        } else {
            self.crack_stage += 1;
            BrittleIceOutcome::Cracked {
                stage: self.crack_stage,
            }
        }
    }

    /// Simulate `ticks` of `entity_id` standing on this `brittle_ice` block.
    /// `frostbite` and `stray` are completely immune and leave the block intact.
    pub fn step_entity(&mut self, entity_id: &str, ticks: u32) -> BrittleIceOutcome {
        if self.shattered {
            return BrittleIceOutcome::Shattered;
        }
        if ticks == 0 || is_brittle_ice_safe_walker(entity_id) {
            return BrittleIceOutcome::Unchanged;
        }
        self.weight_ticks = self.weight_ticks.saturating_add(ticks);
        let mut last = BrittleIceOutcome::Unchanged;
        while self.weight_ticks >= BRITTLE_ICE_TICKS_PER_STAGE && !self.shattered {
            self.weight_ticks -= BRITTLE_ICE_TICKS_PER_STAGE;
            last = self.advance_crack();
        }
        last
    }
}

/// Whether `block_id` (water) forms `minecraft:brittle_ice` because at least
/// one 6-connected neighbor in `adjacent_blocks` is `minecraft:blue_ice`.
pub fn can_form_brittle_ice_from_water(block_id: &str, adjacent_blocks: &[&str]) -> bool {
    if strip_minecraft_ns(block_id) != "water" {
        return false;
    }
    adjacent_blocks
        .iter()
        .any(|neighbor| strip_minecraft_ns(neighbor) == "blue_ice")
}

// ============================================================================
// 4. FreezingEffect Tick Model (Powder Snow Parity + #immune_to_freezing)
// ============================================================================

/// Vanilla `Entity.TICKS_REQUIRED_TO_FREEZE` (7 seconds at 20 TPS).
pub const TICKS_REQUIRED_TO_FREEZE: u32 = 140;

/// Interval between freeze damage ticks once fully frozen (2 seconds at 20 TPS).
pub const FREEZE_DAMAGE_INTERVAL_TICKS: u32 = 40;

/// Standard freeze damage per interval.
pub const FREEZE_DAMAGE_STANDARD: f32 = 1.0;

/// Extra freeze damage per interval for heat-native mobs (`#freeze_hurts_extra_types`).
pub const FREEZE_DAMAGE_EXTRA: f32 = 5.0;

/// Freeze tick decay per tick when no longer in powder snow or under `FreezingEffect`.
pub const FREEZE_TICK_DECAY_PER_TICK: u32 = 2;

/// Entity types in `#minecraft:immune_to_freezing` (vanilla freeze-immune mobs + 26.4 undead & `frostbite`).
pub const IMMUNE_TO_FREEZING_ENTITIES: &[&str] = &[
    "bogged",
    "drowned",
    "frostbite",
    "husk",
    "parched",
    "phantom",
    "polar_bear",
    "skeleton",
    "skeleton_horse",
    "snow_golem",
    "stray",
    "wither",
    "wither_skeleton",
    "zoglin",
    "zombie",
    "zombie_horse",
    "zombie_villager",
    "zombified_piglin",
];

/// Entity types taking extra freeze damage (`#minecraft:freeze_hurts_extra_types`).
pub const FREEZE_HURTS_EXTRA_ENTITIES: &[&str] = &["blaze", "magma_cube", "strider"];

/// Check `#minecraft:immune_to_freezing` tag membership.
pub fn is_immune_to_freezing(entity_id: &str) -> bool {
    let bare = strip_minecraft_ns(entity_id);
    IMMUNE_TO_FREEZING_ENTITIES.contains(&bare)
}

/// Check `#minecraft:freeze_hurts_extra_types` tag membership.
pub fn freeze_hurts_extra(entity_id: &str) -> bool {
    let bare = strip_minecraft_ns(entity_id);
    FREEZE_HURTS_EXTRA_ENTITIES.contains(&bare)
}

/// Source that applies the 26.4 `Freezing` status effect or freeze buildup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreezingSource {
    FrostbiteMelee,
    IceBallHit,
    PotionOfFreezing,
    SplashPotionOfFreezing,
    LingeringPotionOfFreezing,
    ArrowOfFreezing,
}

impl FreezingSource {
    /// Default effect duration in ticks (at 20 TPS) for this source.
    pub const fn default_duration_ticks(self) -> u32 {
        match self {
            Self::FrostbiteMelee => 140,           // 7 s
            Self::IceBallHit => 100,               // 5 s
            Self::PotionOfFreezing => 3600,        // 180 s (3 min)
            Self::SplashPotionOfFreezing => 3600,  // 180 s (scaled by distance in world)
            Self::LingeringPotionOfFreezing => 900, // 45 s (1/4 cloud duration)
            Self::ArrowOfFreezing => 450,          // 22.5 s (1/8 potion duration)
        }
    }
}

/// Active `minecraft:freezing` status effect instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreezingEffect {
    pub duration_ticks: u32,
    pub amplifier: u8,
    pub source: FreezingSource,
}

/// Per-entity freezing accumulation and effect tracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FreezingState {
    pub ticks_frozen: u32,
    pub damage_timer: u32,
    pub effect: Option<FreezingEffect>,
}

/// Per-tick output of [`FreezingState::tick`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreezingTickResult {
    pub ticks_frozen: u32,
    pub freeze_percent: f32,
    pub damage: f32,
    pub effect_active: bool,
    pub movement_speed_multiplier: f32,
}

impl FreezingState {
    pub const fn new() -> Self {
        Self {
            ticks_frozen: 0,
            damage_timer: 0,
            effect: None,
        }
    }

    /// Apply a `FreezingEffect` from one of the 26.4 sources.
    /// Returns `false` if the entity is in `#immune_to_freezing`.
    pub fn apply_source(
        &mut self,
        entity_id: &str,
        source: FreezingSource,
        amplifier: u8,
    ) -> bool {
        self.apply_effect_with_duration(
            entity_id,
            source,
            source.default_duration_ticks(),
            amplifier,
        )
    }

    /// Apply a `FreezingEffect` with an explicit duration in ticks.
    pub fn apply_effect_with_duration(
        &mut self,
        entity_id: &str,
        source: FreezingSource,
        duration_ticks: u32,
        amplifier: u8,
    ) -> bool {
        if is_immune_to_freezing(entity_id) || duration_ticks == 0 {
            return false;
        }
        let incoming = FreezingEffect {
            duration_ticks,
            amplifier,
            source,
        };
        match self.effect {
            Some(existing)
                if existing.amplifier > incoming.amplifier
                    || (existing.amplifier == incoming.amplifier
                        && existing.duration_ticks >= incoming.duration_ticks) => {}
            _ => {
                self.effect = Some(incoming);
            }
        }
        true
    }

    /// Advance freezing state by one game tick (20 TPS).
    ///
    /// Matches vanilla Powder Snow accumulation:
    /// - Immune entities stay at 0 freeze ticks and take 0 damage.
    /// - Active `FreezingEffect` accumulates `1 + amplifier` ticks per tick up to
    ///   [`TICKS_REQUIRED_TO_FREEZE`] (identical to Powder Snow at amplifier 0).
    /// - Standing in Powder Snow (without leather armor) accumulates 1 tick/tick.
    /// - Otherwise `ticks_frozen` decays by 2 per tick.
    /// - Once `ticks_frozen >= TICKS_REQUIRED_TO_FREEZE`, deals freeze damage
    ///   every [`FREEZE_DAMAGE_INTERVAL_TICKS`] ticks.
    pub fn tick(
        &mut self,
        entity_id: &str,
        in_powder_snow: bool,
        wearing_leather_armor: bool,
    ) -> FreezingTickResult {
        if is_immune_to_freezing(entity_id) {
            self.ticks_frozen = 0;
            self.damage_timer = 0;
            self.effect = None;
            return FreezingTickResult {
                ticks_frozen: 0,
                freeze_percent: 0.0,
                damage: 0.0,
                effect_active: false,
                movement_speed_multiplier: 1.0,
            };
        }

        let mut gain: u32 = 0;
        let effect_active = if let Some(mut eff) = self.effect {
            gain = gain.max(1 + u32::from(eff.amplifier));
            eff.duration_ticks = eff.duration_ticks.saturating_sub(1);
            self.effect = (eff.duration_ticks > 0).then_some(eff);
            true
        } else {
            false
        };

        if in_powder_snow && !wearing_leather_armor {
            gain = gain.max(1);
        }

        if gain > 0 {
            self.ticks_frozen = (self.ticks_frozen + gain).min(TICKS_REQUIRED_TO_FREEZE);
        } else {
            self.ticks_frozen = self.ticks_frozen.saturating_sub(FREEZE_TICK_DECAY_PER_TICK);
        }

        let fully_frozen = self.ticks_frozen >= TICKS_REQUIRED_TO_FREEZE;
        let damage = if fully_frozen {
            self.damage_timer += 1;
            if self.damage_timer >= FREEZE_DAMAGE_INTERVAL_TICKS {
                self.damage_timer = 0;
                if freeze_hurts_extra(entity_id) {
                    FREEZE_DAMAGE_EXTRA
                } else {
                    FREEZE_DAMAGE_STANDARD
                }
            } else {
                0.0
            }
        } else {
            self.damage_timer = 0;
            0.0
        };

        let freeze_percent = (self.ticks_frozen as f32 / TICKS_REQUIRED_TO_FREEZE as f32).clamp(0.0, 1.0);
        // Vanilla powder snow frost slowness scales up to -0.05 movement speed (~50% at full freeze).
        let movement_speed_multiplier = 1.0 - 0.5 * freeze_percent;

        FreezingTickResult {
            ticks_frozen: self.ticks_frozen,
            freeze_percent,
            damage,
            effect_active,
            movement_speed_multiplier,
        }
    }
}

// ============================================================================
// 5. Frostbite Mob Controller, Ice Ball Damage, Conversion, and Advancement
// ============================================================================

/// Canonical entity ID of the 26.4 Frostbite mob.
pub const FROSTBITE_ENTITY_ID: &str = "minecraft:frostbite";

/// Canonical advancement ID for defeating a Frostbite with an Ice Ball.
pub const ADVANCEMENT_WHAT_GOES_AROUND: &str = "minecraft:adventure/what_goes_around_comes_around";

pub const FROSTBITE_MAX_HEALTH: f32 = 20.0;
pub const FROSTBITE_MELEE_DAMAGE: f32 = 3.0;
pub const FROSTBITE_MELEE_RANGE: f32 = 2.5;
pub const FROSTBITE_RANGED_MAX_RANGE: f32 = 16.0;
pub const FROSTBITE_MELEE_COOLDOWN_TICKS: u32 = 20;
pub const FROSTBITE_RANGED_COOLDOWN_TICKS: u32 = 40;
pub const FROSTBITE_DEFAULT_THROW_SPEED: f32 = 1.6;

/// Base damage of a thrown `ice_ball` before velocity scaling.
pub const ICE_BALL_BASE_DAMAGE: f32 = 1.0;
/// Additional damage per block/tick of `ice_ball` speed.
pub const ICE_BALL_SPEED_DAMAGE_MULTIPLIER: f32 = 2.5;
/// Hard ceiling for speed-scaled `ice_ball` damage.
pub const ICE_BALL_MAX_DAMAGE: f32 = 12.0;

/// Compute deterministic speed-scaled damage for an `ice_ball` impact.
/// Faster throws deal strictly more damage up to [`ICE_BALL_MAX_DAMAGE`].
pub fn ice_ball_damage_for_speed(speed_blocks_per_tick: f32) -> f32 {
    if !speed_blocks_per_tick.is_finite() || speed_blocks_per_tick <= 0.0 {
        return ICE_BALL_BASE_DAMAGE;
    }
    (ICE_BALL_BASE_DAMAGE + speed_blocks_per_tick * ICE_BALL_SPEED_DAMAGE_MULTIPLIER)
        .min(ICE_BALL_MAX_DAMAGE)
}

/// Active combat mode chosen by [`FrostbiteController`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrostbiteCombatMode {
    Idle,
    Melee,
    RangedIceBall,
}

/// Action emitted by [`FrostbiteController::tick_combat`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FrostbiteAction {
    None,
    MeleeStrike {
        damage: f32,
        freezing_source: FreezingSource,
    },
    ThrowIceBall {
        speed: f32,
        damage: f32,
        freezing_source: FreezingSource,
    },
}

/// Deterministic combat state machine for the 26.4 Frostbite mob.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrostbiteController {
    pub health: f32,
    pub mode: FrostbiteCombatMode,
    pub attack_cooldown_ticks: u32,
}

impl Default for FrostbiteController {
    fn default() -> Self {
        Self::new()
    }
}

impl FrostbiteController {
    pub const fn new() -> Self {
        Self {
            health: FROSTBITE_MAX_HEALTH,
            mode: FrostbiteCombatMode::Idle,
            attack_cooldown_ticks: 0,
        }
    }

    #[inline]
    pub fn alive(&self) -> bool {
        self.health > 0.0
    }

    /// Select melee vs ranged `ice_ball` throw mode from distance and line of sight.
    pub fn select_mode(distance_to_target: f32, has_line_of_sight: bool) -> FrostbiteCombatMode {
        if !has_line_of_sight || !distance_to_target.is_finite() || distance_to_target < 0.0 {
            return FrostbiteCombatMode::Idle;
        }
        if distance_to_target <= FROSTBITE_MELEE_RANGE {
            FrostbiteCombatMode::Melee
        } else if distance_to_target <= FROSTBITE_RANGED_MAX_RANGE {
            FrostbiteCombatMode::RangedIceBall
        } else {
            FrostbiteCombatMode::Idle
        }
    }

    /// Tick the Frostbite combat controller by 1 game tick.
    pub fn tick_combat(
        &mut self,
        distance_to_target: f32,
        has_line_of_sight: bool,
    ) -> FrostbiteAction {
        if !self.alive() {
            self.mode = FrostbiteCombatMode::Idle;
            return FrostbiteAction::None;
        }
        self.mode = Self::select_mode(distance_to_target, has_line_of_sight);
        if self.attack_cooldown_ticks > 0 {
            self.attack_cooldown_ticks -= 1;
            return FrostbiteAction::None;
        }
        match self.mode {
            FrostbiteCombatMode::Idle => FrostbiteAction::None,
            FrostbiteCombatMode::Melee => {
                self.attack_cooldown_ticks = FROSTBITE_MELEE_COOLDOWN_TICKS;
                FrostbiteAction::MeleeStrike {
                    damage: FROSTBITE_MELEE_DAMAGE,
                    freezing_source: FreezingSource::FrostbiteMelee,
                }
            }
            FrostbiteCombatMode::RangedIceBall => {
                self.attack_cooldown_ticks = FROSTBITE_RANGED_COOLDOWN_TICKS;
                // Slightly faster throw at longer range, deterministic.
                let speed = FROSTBITE_DEFAULT_THROW_SPEED
                    + ((distance_to_target - FROSTBITE_MELEE_RANGE).max(0.0) * 0.04);
                FrostbiteAction::ThrowIceBall {
                    speed,
                    damage: ice_ball_damage_for_speed(speed),
                    freezing_source: FreezingSource::IceBallHit,
                }
            }
        }
    }

    /// Apply damage to this Frostbite; returns `true` if this hit killed it.
    pub fn apply_damage(&mut self, amount: f32) -> bool {
        if !self.alive() || amount <= 0.0 {
            return false;
        }
        self.health = (self.health - amount).max(0.0);
        !self.alive()
    }
}

/// Ticks of Powder Snow freezing before a Zombie/Husk begins shaking to convert.
pub const POWDER_SNOW_CONVERSION_START_TICKS: u32 = TICKS_REQUIRED_TO_FREEZE; // 140 ticks (7s)
/// Shaking duration in Powder Snow before conversion completes (matches Skeleton -> Stray).
pub const POWDER_SNOW_CONVERSION_DURATION_TICKS: u32 = 300; // 15s

/// Outcome of ticking a mob's Powder Snow conversion into a Frostbite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrostbiteConversionStep {
    NotConvertible,
    Idle,
    Chilling { ticks_in_powder_snow: u32 },
    Shaking { remaining_ticks: u32 },
    Converted { new_entity_id: &'static str },
}

/// Whether `entity_id` can convert into a Frostbite in Powder Snow (`zombie` or `husk`).
pub fn can_convert_to_frostbite(entity_id: &str) -> bool {
    matches!(strip_minecraft_ns(entity_id), "zombie" | "husk")
}

/// Powder Snow conversion timer for Zombie/Husk -> Frostbite.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowderSnowConversionTimer {
    pub in_powder_snow_ticks: u32,
    pub converting: bool,
    pub conversion_remaining_ticks: u32,
}

impl PowderSnowConversionTimer {
    pub const fn new() -> Self {
        Self {
            in_powder_snow_ticks: 0,
            converting: false,
            conversion_remaining_ticks: 0,
        }
    }

    /// Advance the conversion timer by 1 tick for `entity_id`.
    pub fn tick(&mut self, entity_id: &str, in_powder_snow: bool) -> FrostbiteConversionStep {
        if !can_convert_to_frostbite(entity_id) {
            return FrostbiteConversionStep::NotConvertible;
        }
        if !in_powder_snow {
            self.in_powder_snow_ticks = 0;
            self.converting = false;
            self.conversion_remaining_ticks = 0;
            return FrostbiteConversionStep::Idle;
        }
        if !self.converting {
            self.in_powder_snow_ticks = self.in_powder_snow_ticks.saturating_add(1);
            if self.in_powder_snow_ticks >= POWDER_SNOW_CONVERSION_START_TICKS {
                self.converting = true;
                self.conversion_remaining_ticks = POWDER_SNOW_CONVERSION_DURATION_TICKS;
                return FrostbiteConversionStep::Shaking {
                    remaining_ticks: self.conversion_remaining_ticks,
                };
            }
            return FrostbiteConversionStep::Chilling {
                ticks_in_powder_snow: self.in_powder_snow_ticks,
            };
        }
        if self.conversion_remaining_ticks <= 1 {
            self.conversion_remaining_ticks = 0;
            self.converting = false;
            return FrostbiteConversionStep::Converted {
                new_entity_id: FROSTBITE_ENTITY_ID,
            };
        }
        self.conversion_remaining_ticks -= 1;
        FrostbiteConversionStep::Shaking {
            remaining_ticks: self.conversion_remaining_ticks,
        }
    }
}

/// Evaluate whether the player earns
/// `minecraft:adventure/what_goes_around_comes_around` when a Frostbite is
/// defeated by an `ice_ball`.
pub fn check_what_goes_around_advancement(
    victim_entity_id: &str,
    victim_killed: bool,
    killing_projectile_id: Option<&str>,
    attacker_is_player: bool,
) -> bool {
    victim_killed
        && attacker_is_player
        && strip_minecraft_ns(victim_entity_id) == "frostbite"
        && killing_projectile_id.is_some_and(|p| strip_minecraft_ns(p) == "ice_ball")
}

// ============================================================================
// 6. Sulfur Cube 26.4 Archetypes: Cold (blue_ice -> frosted_ice) & Fast Sliding
// ============================================================================

/// Sulfur Cube archetype spec aligned with `horizon_client::mobs::sulfur_cube::Archetype`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SulfurCube26_4Archetype {
    pub name: &'static str,
    pub buoyant: bool,
    pub knockback_resistance: f64,
    pub explosion_knockback_resistance: f32,
    pub bounciness: f32,
    pub friction_modifier: f32,
    pub air_drag_modifier: f32,
    pub horizontal_power: f32,
    pub vertical_power: f32,
    pub hit_sound: &'static str,
    pub push_sound: &'static str,
    pub push_cooldown: f32,
    pub push_threshold: f32,
    /// Block produced when this archetype contacts water (`Some("minecraft:frosted_ice")` for Cold).
    pub water_contact_conversion: Option<&'static str>,
}

/// Cold Sulfur Cube archetype gained by absorbing `minecraft:blue_ice`.
pub const COLD_SULFUR_CUBE_ARCHETYPE: SulfurCube26_4Archetype = SulfurCube26_4Archetype {
    name: "cold",
    buoyant: false,
    knockback_resistance: 0.5,
    explosion_knockback_resistance: 0.5,
    bounciness: 0.1,
    friction_modifier: 0.05,
    air_drag_modifier: 0.01,
    horizontal_power: 0.6625,
    vertical_power: 0.09,
    hit_sound: "entity.sulfur_cube.cold.hit",
    push_sound: "entity.sulfur_cube.cold.push",
    push_cooldown: 1.0,
    push_threshold: 0.05,
    water_contact_conversion: Some("minecraft:frosted_ice"),
};

/// Fast Sliding Sulfur Cube archetype (matching Horizon's `fast_sliding` physics)
/// extended to 26.4 `packed_ice_bricks` and `chiseled_packed_ice`.
pub const FAST_SLIDING_26_4_ARCHETYPE: SulfurCube26_4Archetype = SulfurCube26_4Archetype {
    name: "fast_sliding",
    buoyant: false,
    knockback_resistance: 0.5,
    explosion_knockback_resistance: 0.5,
    bounciness: 0.1,
    friction_modifier: 0.05,
    air_drag_modifier: 0.01,
    horizontal_power: 0.6625,
    vertical_power: 0.09,
    hit_sound: "entity.sulfur_cube.fast_sliding.hit",
    push_sound: "entity.sulfur_cube.fast_sliding.push",
    push_cooldown: 1.0,
    push_threshold: 0.05,
    water_contact_conversion: None,
};

/// Resolve the 26.4 Sulfur Cube archetype for a swallowed block ID.
/// - `blue_ice` -> [`COLD_SULFUR_CUBE_ARCHETYPE`]
/// - `packed_ice_bricks` | `chiseled_packed_ice` -> [`FAST_SLIDING_26_4_ARCHETYPE`]
pub fn sulfur_cube_archetype_for_block(block_id: &str) -> Option<&'static SulfurCube26_4Archetype> {
    match strip_minecraft_ns(block_id) {
        "blue_ice" => Some(&COLD_SULFUR_CUBE_ARCHETYPE),
        "packed_ice_bricks" | "chiseled_packed_ice" => Some(&FAST_SLIDING_26_4_ARCHETYPE),
        _ => None,
    }
}

/// When a Sulfur Cube with `archetype` contacts `block_id`, return the block
/// it transforms into (Cold Sulfur Cube turns `water` into `minecraft:frosted_ice`).
pub fn sulfur_cube_water_contact(
    archetype: &SulfurCube26_4Archetype,
    contacted_block_id: &str,
) -> Option<&'static str> {
    if strip_minecraft_ns(contacted_block_id) == "water" {
        archetype.water_contact_conversion
    } else {
        None
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn inventory_counts_and_uniqueness_match_mojang_26_4_diff() {
        assert_eq!(DEEP_FREEZE_BLOCKS.len(), 25);
        assert_eq!(DEEP_FREEZE_ITEMS.len(), 28);

        let block_ids: HashSet<&str> = DEEP_FREEZE_BLOCKS.iter().map(|b| b.id).collect();
        assert_eq!(block_ids.len(), 25, "all 25 block IDs must be unique");

        let item_ids: HashSet<&str> = DEEP_FREEZE_ITEMS.iter().map(|i| i.id).collect();
        assert_eq!(item_ids.len(), 28, "all 28 item IDs must be unique");

        // Every block has a matching block item.
        for block in &DEEP_FREEZE_BLOCKS {
            let item = item_spec(block.namespaced_id)
                .unwrap_or_else(|| panic!("missing block item for {}", block.id));
            assert_eq!(item.kind, ItemKind::Block(block.namespaced_id));
            assert_eq!(item.max_stack_size, 64);
        }

        // The 3 non-block items exist with expected metadata.
        let egg = item_spec("minecraft:frostbite_spawn_egg").unwrap();
        assert_eq!(egg.kind, ItemKind::SpawnEgg("minecraft:frostbite"));
        assert_eq!(egg.max_stack_size, 64);

        let ball = item_spec("ice_ball").unwrap();
        assert_eq!(ball.kind, ItemKind::Projectile);
        assert_eq!(ball.max_stack_size, 16);

        let disc = item_spec("minecraft:music_disc_flurry").unwrap();
        assert_eq!(disc.kind, ItemKind::MusicDisc);
        assert_eq!(disc.max_stack_size, 1);
        assert_eq!(disc.rarity, ItemRarity::Rare);

        // New biome.
        assert_eq!(ICE_CAVES_BIOME.id, "ice_caves");
        assert_eq!(ICE_CAVES_BIOME.namespaced_id, "minecraft:ice_caves");
        assert!(ICE_CAVES_BIOME.subterranean);
    }

    #[test]
    fn block_drops_silk_touch_shovel_and_light_levels() {
        let brittle = block_spec("brittle_ice").unwrap();
        assert!(brittle.requires_silk_touch);
        assert_eq!(resolve_block_drop(brittle, ToolKind::Pickaxe, false), None);
        assert_eq!(
            resolve_block_drop(brittle, ToolKind::Pickaxe, true),
            Some("minecraft:brittle_ice")
        );

        for snow_id in [
            "snow_bricks",
            "snow_brick_slab",
            "snow_brick_stairs",
            "snow_brick_wall",
        ] {
            let spec = block_spec(snow_id).unwrap();
            assert_eq!(spec.preferred_tool, ToolKind::Shovel);
            assert!(spec.requires_correct_tool);
            assert_eq!(resolve_block_drop(spec, ToolKind::None, false), None);
            assert_eq!(resolve_block_drop(spec, ToolKind::Pickaxe, false), None);
            assert_eq!(
                resolve_block_drop(spec, ToolKind::Shovel, false),
                Some(spec.namespaced_id)
            );
        }

        let crystal = block_spec("minecraft:ice_crystal").unwrap();
        assert!(crystal.light_level > 0);
        assert_eq!(crystal.light_level, 7);
    }

    #[test]
    fn brittle_ice_cracking_safe_walk_immunity_and_formation() {
        let mut ice = BrittleIceState::new();

        // Frostbite and Stray walk safely without cracking.
        assert!(is_brittle_ice_safe_walker("frostbite"));
        assert!(is_brittle_ice_safe_walker("minecraft:stray"));
        assert!(!is_brittle_ice_safe_walker("minecraft:player"));
        assert_eq!(
            ice.step_entity("minecraft:frostbite", 100),
            BrittleIceOutcome::Unchanged
        );
        assert_eq!(
            ice.step_entity("stray", 100),
            BrittleIceOutcome::Unchanged
        );
        assert_eq!(ice.crack_stage, 0);
        assert!(!ice.shattered);

        // Player weight cracks stage 0 -> 1 -> 2 -> 3 -> Shattered.
        assert_eq!(
            ice.step_entity("minecraft:player", BRITTLE_ICE_TICKS_PER_STAGE),
            BrittleIceOutcome::Cracked { stage: 1 }
        );
        assert_eq!(
            ice.step_entity("minecraft:player", BRITTLE_ICE_TICKS_PER_STAGE),
            BrittleIceOutcome::Cracked { stage: 2 }
        );
        assert_eq!(
            ice.step_entity("minecraft:player", BRITTLE_ICE_TICKS_PER_STAGE),
            BrittleIceOutcome::Cracked { stage: 3 }
        );
        assert_eq!(
            ice.step_entity("minecraft:player", BRITTLE_ICE_TICKS_PER_STAGE),
            BrittleIceOutcome::Shattered
        );
        assert!(ice.shattered);

        // Water touching blue_ice forms brittle_ice.
        assert!(can_form_brittle_ice_from_water(
            "minecraft:water",
            &["minecraft:stone", "minecraft:blue_ice"]
        ));
        assert!(!can_form_brittle_ice_from_water(
            "minecraft:water",
            &["minecraft:packed_ice", "minecraft:ice"]
        ));
        assert!(!can_form_brittle_ice_from_water(
            "minecraft:lava",
            &["minecraft:blue_ice"]
        ));
    }

    #[test]
    fn icicle_thickness_fall_damage_and_melting() {
        assert_eq!(
            compute_icicle_thickness(0, false, false),
            IcicleThickness::Tip
        );
        assert_eq!(
            compute_icicle_thickness(0, true, false),
            IcicleThickness::TipMerge
        );
        assert_eq!(
            compute_icicle_thickness(1, false, false),
            IcicleThickness::Frustum
        );
        assert_eq!(
            compute_icicle_thickness(2, false, false),
            IcicleThickness::Middle
        );
        assert_eq!(
            compute_icicle_thickness(3, false, true),
            IcicleThickness::Base
        );

        // Falling stalactite damage.
        assert_eq!(icicle_stalactite_fall_damage(2.0), 0.0);
        assert_eq!(icicle_stalactite_fall_damage(7.0), 10.0);
        assert_eq!(icicle_stalactite_fall_damage(50.0), ICICLE_MAX_FALL_DAMAGE);

        // Landing on stalagmite.
        assert_eq!(icicle_stalagmite_landing_damage(0.0), 0.0);
        assert_eq!(icicle_stalagmite_landing_damage(3.0), 10.0);

        // Light melting (> 11).
        assert!(!icicle_should_melt(4));
        assert!(icicle_should_melt(5));
        assert_eq!(evaluate_icicle_melt(4, false), IcicleMeltOutcome::Intact);
        assert_eq!(
            evaluate_icicle_melt(12, false),
            IcicleMeltOutcome::MeltedToWaterDrip
        );
        assert_eq!(
            evaluate_icicle_melt(14, true),
            IcicleMeltOutcome::Evaporated
        );
    }

    #[test]
    fn freezing_effect_matches_powder_snow_and_respects_immunity() {
        // Immune entities cannot be frozen by any source.
        for immune in ["frostbite", "minecraft:stray", "polar_bear", "snow_golem", "wither"] {
            let mut state = FreezingState::new();
            assert!(!state.apply_source(immune, FreezingSource::FrostbiteMelee, 0));
            let res = state.tick(immune, true, false);
            assert_eq!(res.ticks_frozen, 0);
            assert_eq!(res.damage, 0.0);
        }

        // All 6 FreezingEffect sources apply to a normal player.
        for source in [
            FreezingSource::FrostbiteMelee,
            FreezingSource::IceBallHit,
            FreezingSource::PotionOfFreezing,
            FreezingSource::SplashPotionOfFreezing,
            FreezingSource::LingeringPotionOfFreezing,
            FreezingSource::ArrowOfFreezing,
        ] {
            let mut state = FreezingState::new();
            assert!(state.apply_source("minecraft:player", source, 0));
            let res = state.tick("minecraft:player", false, false);
            assert_eq!(res.ticks_frozen, 1);
            assert!(res.effect_active);
        }

        // Powder Snow parity: 140 ticks to freeze, then 1.0 damage every 40 ticks.
        let mut state = FreezingState::new();
        assert!(state.apply_source("minecraft:player", FreezingSource::PotionOfFreezing, 0));
        let mut total_damage = 0.0;
        for _ in 0..TICKS_REQUIRED_TO_FREEZE {
            let res = state.tick("minecraft:player", false, false);
            total_damage += res.damage;
        }
        assert_eq!(state.ticks_frozen, TICKS_REQUIRED_TO_FREEZE);
        assert_eq!(total_damage, 0.0);

        for _ in 0..FREEZE_DAMAGE_INTERVAL_TICKS {
            let res = state.tick("minecraft:player", false, false);
            total_damage += res.damage;
        }
        assert_eq!(total_damage, FREEZE_DAMAGE_STANDARD);

        // Extra-vulnerable mob (blaze) takes 5.0 damage per interval.
        let mut blaze = FreezingState::new();
        blaze.apply_source("minecraft:blaze", FreezingSource::PotionOfFreezing, 0);
        let mut blaze_damage = 0.0;
        for _ in 0..(TICKS_REQUIRED_TO_FREEZE + FREEZE_DAMAGE_INTERVAL_TICKS) {
            blaze_damage += blaze.tick("minecraft:blaze", false, false).damage;
        }
        assert_eq!(blaze_damage, FREEZE_DAMAGE_EXTRA);

        // Decay at 2 ticks/tick once effect clears and outside powder snow.
        let mut decaying = FreezingState::new();
        decaying.ticks_frozen = 10;
        let res = decaying.tick("minecraft:player", false, false);
        assert_eq!(res.ticks_frozen, 8);
    }

    #[test]
    fn frostbite_combat_speed_scaled_ice_ball_conversion_and_advancement() {
        // Speed-scaled ice_ball damage.
        let slow = ice_ball_damage_for_speed(0.5);
        let fast = ice_ball_damage_for_speed(2.0);
        assert!(fast > slow);
        assert_eq!(ice_ball_damage_for_speed(100.0), ICE_BALL_MAX_DAMAGE);

        // Melee vs ranged mode switching.
        let mut mob = FrostbiteController::new();
        let melee = mob.tick_combat(2.0, true);
        assert!(matches!(
            melee,
            FrostbiteAction::MeleeStrike {
                damage,
                freezing_source: FreezingSource::FrostbiteMelee
            } if (damage - FROSTBITE_MELEE_DAMAGE).abs() < f32::EPSILON
        ));
        // Cooldown prevents immediate second strike.
        assert_eq!(mob.tick_combat(2.0, true), FrostbiteAction::None);

        // Ranged ice ball throw once cooldown expires.
        mob.attack_cooldown_ticks = 0;
        let ranged = mob.tick_combat(10.0, true);
        assert!(matches!(
            ranged,
            FrostbiteAction::ThrowIceBall {
                speed,
                damage,
                freezing_source: FreezingSource::IceBallHit
            } if speed > FROSTBITE_DEFAULT_THROW_SPEED && damage > ICE_BALL_BASE_DAMAGE
        ));

        // Zombie and Husk convert in Powder Snow after 140 + 300 ticks.
        for convertible in ["minecraft:zombie", "husk"] {
            let mut timer = PowderSnowConversionTimer::new();
            for _ in 0..(POWDER_SNOW_CONVERSION_START_TICKS - 1) {
                assert!(matches!(
                    timer.tick(convertible, true),
                    FrostbiteConversionStep::Chilling { .. }
                ));
            }
            assert_eq!(
                timer.tick(convertible, true),
                FrostbiteConversionStep::Shaking {
                    remaining_ticks: POWDER_SNOW_CONVERSION_DURATION_TICKS
                }
            );
            for _ in 0..(POWDER_SNOW_CONVERSION_DURATION_TICKS - 1) {
                assert!(matches!(
                    timer.tick(convertible, true),
                    FrostbiteConversionStep::Shaking { .. }
                ));
            }
            assert_eq!(
                timer.tick(convertible, true),
                FrostbiteConversionStep::Converted {
                    new_entity_id: FROSTBITE_ENTITY_ID
                }
            );
        }

        // Non-convertible entity never converts; exiting powder snow resets timer.
        let mut other = PowderSnowConversionTimer::new();
        assert_eq!(
            other.tick("minecraft:creeper", true),
            FrostbiteConversionStep::NotConvertible
        );
        let mut reset_timer = PowderSnowConversionTimer::new();
        reset_timer.tick("zombie", true);
        assert_eq!(reset_timer.tick("zombie", false), FrostbiteConversionStep::Idle);
        assert_eq!(reset_timer.in_powder_snow_ticks, 0);

        // Advancement: adventure/what_goes_around_comes_around.
        assert!(check_what_goes_around_advancement(
            "minecraft:frostbite",
            true,
            Some("minecraft:ice_ball"),
            true
        ));
        assert!(!check_what_goes_around_advancement(
            "minecraft:frostbite",
            false,
            Some("minecraft:ice_ball"),
            true
        ));
        assert!(!check_what_goes_around_advancement(
            "minecraft:frostbite",
            true,
            Some("minecraft:arrow"),
            true
        ));
        assert!(!check_what_goes_around_advancement(
            "minecraft:zombie",
            true,
            Some("minecraft:ice_ball"),
            true
        ));
    }

    #[test]
    fn cold_and_fast_sliding_sulfur_cube_archetypes() {
        let cold = sulfur_cube_archetype_for_block("minecraft:blue_ice").unwrap();
        assert_eq!(cold.name, "cold");
        assert_eq!(
            sulfur_cube_water_contact(cold, "minecraft:water"),
            Some("minecraft:frosted_ice")
        );
        assert_eq!(sulfur_cube_water_contact(cold, "minecraft:stone"), None);

        for sliding_block in [
            "packed_ice_bricks",
            "minecraft:packed_ice_bricks",
            "chiseled_packed_ice",
            "minecraft:chiseled_packed_ice",
        ] {
            let arch = sulfur_cube_archetype_for_block(sliding_block).unwrap();
            assert_eq!(arch.name, "fast_sliding");
            assert_eq!(arch.friction_modifier, 0.05);
            assert_eq!(sulfur_cube_water_contact(arch, "minecraft:water"), None);
        }

        assert!(sulfur_cube_archetype_for_block("minecraft:calcite_pillar").is_none());
    }
}
