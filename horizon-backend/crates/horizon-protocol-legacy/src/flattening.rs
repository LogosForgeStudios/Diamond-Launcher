pub const fn legacy_block_state_id(block_id: u16, meta: u8) -> u16 {
    (block_id << 4) | ((meta as u16) & 0x0F)
}

pub const fn split_legacy_block_state_id(state_id: u16) -> (u16, u8) {
    (state_id >> 4, (state_id & 0x0F) as u8)
}

pub const CORE_BLOCK_TABLE: &[(u16, &str)] = &[
    (legacy_block_state_id(0, 0), "minecraft:air"),
    (legacy_block_state_id(1, 0), "minecraft:stone"),
    (legacy_block_state_id(1, 1), "minecraft:granite"),
    (legacy_block_state_id(1, 2), "minecraft:polished_granite"),
    (legacy_block_state_id(1, 3), "minecraft:diorite"),
    (legacy_block_state_id(1, 4), "minecraft:polished_diorite"),
    (legacy_block_state_id(1, 5), "minecraft:andesite"),
    (legacy_block_state_id(1, 6), "minecraft:polished_andesite"),
    (legacy_block_state_id(2, 0), "minecraft:grass_block"),
    (legacy_block_state_id(3, 0), "minecraft:dirt"),
    (legacy_block_state_id(3, 1), "minecraft:coarse_dirt"),
    (legacy_block_state_id(3, 2), "minecraft:podzol"),
    (legacy_block_state_id(4, 0), "minecraft:cobblestone"),
    (legacy_block_state_id(5, 0), "minecraft:oak_planks"),
    (legacy_block_state_id(5, 1), "minecraft:spruce_planks"),
    (legacy_block_state_id(5, 2), "minecraft:birch_planks"),
    (legacy_block_state_id(5, 3), "minecraft:jungle_planks"),
    (legacy_block_state_id(5, 4), "minecraft:acacia_planks"),
    (legacy_block_state_id(5, 5), "minecraft:dark_oak_planks"),
    (legacy_block_state_id(7, 0), "minecraft:bedrock"),
    (legacy_block_state_id(8, 1), "minecraft:water[level=1]"),
    (legacy_block_state_id(8, 2), "minecraft:water[level=2]"),
    (legacy_block_state_id(8, 3), "minecraft:water[level=3]"),
    (legacy_block_state_id(8, 4), "minecraft:water[level=4]"),
    (legacy_block_state_id(8, 5), "minecraft:water[level=5]"),
    (legacy_block_state_id(8, 6), "minecraft:water[level=6]"),
    (legacy_block_state_id(8, 7), "minecraft:water[level=7]"),
    (legacy_block_state_id(9, 0), "minecraft:water"),
    (legacy_block_state_id(10, 1), "minecraft:lava[level=1]"),
    (legacy_block_state_id(10, 2), "minecraft:lava[level=2]"),
    (legacy_block_state_id(10, 3), "minecraft:lava[level=3]"),
    (legacy_block_state_id(10, 4), "minecraft:lava[level=4]"),
    (legacy_block_state_id(10, 5), "minecraft:lava[level=5]"),
    (legacy_block_state_id(10, 6), "minecraft:lava[level=6]"),
    (legacy_block_state_id(10, 7), "minecraft:lava[level=7]"),
    (legacy_block_state_id(11, 0), "minecraft:lava"),
    (legacy_block_state_id(12, 0), "minecraft:sand"),
    (legacy_block_state_id(12, 1), "minecraft:red_sand"),
    (legacy_block_state_id(13, 0), "minecraft:gravel"),
    (legacy_block_state_id(14, 0), "minecraft:gold_ore"),
    (legacy_block_state_id(15, 0), "minecraft:iron_ore"),
    (legacy_block_state_id(16, 0), "minecraft:coal_ore"),
    (legacy_block_state_id(17, 0), "minecraft:oak_log[axis=y]"),
    (legacy_block_state_id(17, 1), "minecraft:spruce_log[axis=y]"),
    (legacy_block_state_id(17, 2), "minecraft:birch_log[axis=y]"),
    (legacy_block_state_id(17, 3), "minecraft:jungle_log[axis=y]"),
    (legacy_block_state_id(17, 4), "minecraft:oak_log[axis=x]"),
    (legacy_block_state_id(17, 5), "minecraft:spruce_log[axis=x]"),
    (legacy_block_state_id(17, 6), "minecraft:birch_log[axis=x]"),
    (legacy_block_state_id(17, 7), "minecraft:jungle_log[axis=x]"),
    (legacy_block_state_id(17, 8), "minecraft:oak_log[axis=z]"),
    (legacy_block_state_id(17, 9), "minecraft:spruce_log[axis=z]"),
    (legacy_block_state_id(17, 10), "minecraft:birch_log[axis=z]"),
    (legacy_block_state_id(17, 11), "minecraft:jungle_log[axis=z]"),
    (legacy_block_state_id(18, 0), "minecraft:oak_leaves"),
    (legacy_block_state_id(18, 1), "minecraft:spruce_leaves"),
    (legacy_block_state_id(18, 2), "minecraft:birch_leaves"),
    (legacy_block_state_id(18, 3), "minecraft:jungle_leaves"),
    (legacy_block_state_id(20, 0), "minecraft:glass"),
    (legacy_block_state_id(21, 0), "minecraft:lapis_ore"),
    (legacy_block_state_id(24, 0), "minecraft:sandstone"),
    (legacy_block_state_id(26, 0), "minecraft:red_bed[facing=south,part=foot]"),
    (legacy_block_state_id(26, 1), "minecraft:red_bed[facing=west,part=foot]"),
    (legacy_block_state_id(26, 2), "minecraft:red_bed[facing=north,part=foot]"),
    (legacy_block_state_id(26, 3), "minecraft:red_bed[facing=east,part=foot]"),
    (legacy_block_state_id(26, 8), "minecraft:red_bed[facing=south,part=head]"),
    (legacy_block_state_id(26, 9), "minecraft:red_bed[facing=west,part=head]"),
    (legacy_block_state_id(26, 10), "minecraft:red_bed[facing=north,part=head]"),
    (legacy_block_state_id(26, 11), "minecraft:red_bed[facing=east,part=head]"),
    (legacy_block_state_id(35, 0), "minecraft:white_wool"),
    (legacy_block_state_id(35, 1), "minecraft:orange_wool"),
    (legacy_block_state_id(35, 2), "minecraft:magenta_wool"),
    (legacy_block_state_id(35, 3), "minecraft:light_blue_wool"),
    (legacy_block_state_id(35, 4), "minecraft:yellow_wool"),
    (legacy_block_state_id(35, 5), "minecraft:lime_wool"),
    (legacy_block_state_id(35, 6), "minecraft:pink_wool"),
    (legacy_block_state_id(35, 7), "minecraft:gray_wool"),
    (legacy_block_state_id(35, 8), "minecraft:light_gray_wool"),
    (legacy_block_state_id(35, 9), "minecraft:cyan_wool"),
    (legacy_block_state_id(35, 10), "minecraft:purple_wool"),
    (legacy_block_state_id(35, 11), "minecraft:blue_wool"),
    (legacy_block_state_id(35, 12), "minecraft:brown_wool"),
    (legacy_block_state_id(35, 13), "minecraft:green_wool"),
    (legacy_block_state_id(35, 14), "minecraft:red_wool"),
    (legacy_block_state_id(35, 15), "minecraft:black_wool"),
    (legacy_block_state_id(44, 0), "minecraft:smooth_stone_slab[type=bottom]"),
    (legacy_block_state_id(44, 1), "minecraft:sandstone_slab[type=bottom]"),
    (legacy_block_state_id(44, 2), "minecraft:petrified_oak_slab[type=bottom]"),
    (legacy_block_state_id(44, 3), "minecraft:cobblestone_slab[type=bottom]"),
    (legacy_block_state_id(44, 4), "minecraft:brick_slab[type=bottom]"),
    (legacy_block_state_id(44, 5), "minecraft:stone_brick_slab[type=bottom]"),
    (legacy_block_state_id(44, 6), "minecraft:nether_brick_slab[type=bottom]"),
    (legacy_block_state_id(44, 7), "minecraft:quartz_slab[type=bottom]"),
    (legacy_block_state_id(44, 8), "minecraft:smooth_stone_slab[type=top]"),
    (legacy_block_state_id(44, 9), "minecraft:sandstone_slab[type=top]"),
    (legacy_block_state_id(44, 10), "minecraft:petrified_oak_slab[type=top]"),
    (legacy_block_state_id(44, 11), "minecraft:cobblestone_slab[type=top]"),
    (legacy_block_state_id(44, 12), "minecraft:brick_slab[type=top]"),
    (legacy_block_state_id(44, 13), "minecraft:stone_brick_slab[type=top]"),
    (legacy_block_state_id(44, 14), "minecraft:nether_brick_slab[type=top]"),
    (legacy_block_state_id(44, 15), "minecraft:quartz_slab[type=top]"),
    (legacy_block_state_id(45, 0), "minecraft:bricks"),
    (legacy_block_state_id(46, 0), "minecraft:tnt"),
    (legacy_block_state_id(47, 0), "minecraft:bookshelf"),
    (legacy_block_state_id(49, 0), "minecraft:obsidian"),
    (legacy_block_state_id(50, 1), "minecraft:wall_torch[facing=east]"),
    (legacy_block_state_id(50, 2), "minecraft:wall_torch[facing=west]"),
    (legacy_block_state_id(50, 3), "minecraft:wall_torch[facing=south]"),
    (legacy_block_state_id(50, 4), "minecraft:wall_torch[facing=north]"),
    (legacy_block_state_id(50, 5), "minecraft:torch"),
    (legacy_block_state_id(53, 0), "minecraft:oak_stairs[facing=east,half=bottom]"),
    (legacy_block_state_id(53, 1), "minecraft:oak_stairs[facing=west,half=bottom]"),
    (legacy_block_state_id(53, 2), "minecraft:oak_stairs[facing=south,half=bottom]"),
    (legacy_block_state_id(53, 3), "minecraft:oak_stairs[facing=north,half=bottom]"),
    (legacy_block_state_id(53, 4), "minecraft:oak_stairs[facing=east,half=top]"),
    (legacy_block_state_id(53, 5), "minecraft:oak_stairs[facing=west,half=top]"),
    (legacy_block_state_id(53, 6), "minecraft:oak_stairs[facing=south,half=top]"),
    (legacy_block_state_id(53, 7), "minecraft:oak_stairs[facing=north,half=top]"),
    (legacy_block_state_id(54, 2), "minecraft:chest[facing=north]"),
    (legacy_block_state_id(54, 3), "minecraft:chest[facing=south]"),
    (legacy_block_state_id(54, 4), "minecraft:chest[facing=west]"),
    (legacy_block_state_id(54, 5), "minecraft:chest[facing=east]"),
    (legacy_block_state_id(56, 0), "minecraft:diamond_ore"),
    (legacy_block_state_id(58, 0), "minecraft:crafting_table"),
    (legacy_block_state_id(61, 2), "minecraft:furnace[facing=north]"),
    (legacy_block_state_id(61, 3), "minecraft:furnace[facing=south]"),
    (legacy_block_state_id(61, 4), "minecraft:furnace[facing=west]"),
    (legacy_block_state_id(61, 5), "minecraft:furnace[facing=east]"),
    (legacy_block_state_id(67, 0), "minecraft:cobblestone_stairs[facing=east,half=bottom]"),
    (legacy_block_state_id(67, 1), "minecraft:cobblestone_stairs[facing=west,half=bottom]"),
    (legacy_block_state_id(67, 2), "minecraft:cobblestone_stairs[facing=south,half=bottom]"),
    (legacy_block_state_id(67, 3), "minecraft:cobblestone_stairs[facing=north,half=bottom]"),
    (legacy_block_state_id(67, 4), "minecraft:cobblestone_stairs[facing=east,half=top]"),
    (legacy_block_state_id(67, 5), "minecraft:cobblestone_stairs[facing=west,half=top]"),
    (legacy_block_state_id(67, 6), "minecraft:cobblestone_stairs[facing=south,half=top]"),
    (legacy_block_state_id(67, 7), "minecraft:cobblestone_stairs[facing=north,half=top]"),
    (legacy_block_state_id(73, 0), "minecraft:redstone_ore"),
    (legacy_block_state_id(79, 0), "minecraft:ice"),
    (legacy_block_state_id(80, 0), "minecraft:snow_block"),
    (legacy_block_state_id(85, 0), "minecraft:oak_fence"),
    (legacy_block_state_id(87, 0), "minecraft:netherrack"),
    (legacy_block_state_id(88, 0), "minecraft:soul_sand"),
    (legacy_block_state_id(89, 0), "minecraft:glowstone"),
    (legacy_block_state_id(90, 1), "minecraft:nether_portal[axis=x]"),
    (legacy_block_state_id(90, 2), "minecraft:nether_portal[axis=z]"),
    (legacy_block_state_id(95, 0), "minecraft:white_stained_glass"),
    (legacy_block_state_id(95, 1), "minecraft:orange_stained_glass"),
    (legacy_block_state_id(95, 2), "minecraft:magenta_stained_glass"),
    (legacy_block_state_id(95, 3), "minecraft:light_blue_stained_glass"),
    (legacy_block_state_id(95, 4), "minecraft:yellow_stained_glass"),
    (legacy_block_state_id(95, 5), "minecraft:lime_stained_glass"),
    (legacy_block_state_id(95, 6), "minecraft:pink_stained_glass"),
    (legacy_block_state_id(95, 7), "minecraft:gray_stained_glass"),
    (legacy_block_state_id(95, 8), "minecraft:light_gray_stained_glass"),
    (legacy_block_state_id(95, 9), "minecraft:cyan_stained_glass"),
    (legacy_block_state_id(95, 10), "minecraft:purple_stained_glass"),
    (legacy_block_state_id(95, 11), "minecraft:blue_stained_glass"),
    (legacy_block_state_id(95, 12), "minecraft:brown_stained_glass"),
    (legacy_block_state_id(95, 13), "minecraft:green_stained_glass"),
    (legacy_block_state_id(95, 14), "minecraft:red_stained_glass"),
    (legacy_block_state_id(95, 15), "minecraft:black_stained_glass"),
    (legacy_block_state_id(98, 0), "minecraft:stone_bricks"),
    (legacy_block_state_id(101, 0), "minecraft:iron_bars"),
    (legacy_block_state_id(102, 0), "minecraft:glass_pane"),
    (legacy_block_state_id(109, 0), "minecraft:stone_brick_stairs[facing=east,half=bottom]"),
    (legacy_block_state_id(109, 1), "minecraft:stone_brick_stairs[facing=west,half=bottom]"),
    (legacy_block_state_id(109, 2), "minecraft:stone_brick_stairs[facing=south,half=bottom]"),
    (legacy_block_state_id(109, 3), "minecraft:stone_brick_stairs[facing=north,half=bottom]"),
    (legacy_block_state_id(109, 4), "minecraft:stone_brick_stairs[facing=east,half=top]"),
    (legacy_block_state_id(109, 5), "minecraft:stone_brick_stairs[facing=west,half=top]"),
    (legacy_block_state_id(109, 6), "minecraft:stone_brick_stairs[facing=south,half=top]"),
    (legacy_block_state_id(109, 7), "minecraft:stone_brick_stairs[facing=north,half=top]"),
    (legacy_block_state_id(113, 0), "minecraft:nether_brick_fence"),
    (legacy_block_state_id(119, 0), "minecraft:end_portal"),
    (legacy_block_state_id(120, 0), "minecraft:end_portal_frame[eye=false]"),
    (legacy_block_state_id(120, 4), "minecraft:end_portal_frame[eye=true]"),
    (legacy_block_state_id(121, 0), "minecraft:end_stone"),
    (legacy_block_state_id(126, 0), "minecraft:oak_slab[type=bottom]"),
    (legacy_block_state_id(126, 1), "minecraft:spruce_slab[type=bottom]"),
    (legacy_block_state_id(126, 2), "minecraft:birch_slab[type=bottom]"),
    (legacy_block_state_id(126, 3), "minecraft:jungle_slab[type=bottom]"),
    (legacy_block_state_id(126, 4), "minecraft:acacia_slab[type=bottom]"),
    (legacy_block_state_id(126, 5), "minecraft:dark_oak_slab[type=bottom]"),
    (legacy_block_state_id(126, 8), "minecraft:oak_slab[type=top]"),
    (legacy_block_state_id(126, 9), "minecraft:spruce_slab[type=top]"),
    (legacy_block_state_id(126, 10), "minecraft:birch_slab[type=top]"),
    (legacy_block_state_id(126, 11), "minecraft:jungle_slab[type=top]"),
    (legacy_block_state_id(126, 12), "minecraft:acacia_slab[type=top]"),
    (legacy_block_state_id(126, 13), "minecraft:dark_oak_slab[type=top]"),
    (legacy_block_state_id(129, 0), "minecraft:emerald_ore"),
    (legacy_block_state_id(130, 2), "minecraft:ender_chest[facing=north]"),
    (legacy_block_state_id(130, 3), "minecraft:ender_chest[facing=south]"),
    (legacy_block_state_id(130, 4), "minecraft:ender_chest[facing=west]"),
    (legacy_block_state_id(130, 5), "minecraft:ender_chest[facing=east]"),
    (legacy_block_state_id(146, 2), "minecraft:trapped_chest[facing=north]"),
    (legacy_block_state_id(146, 3), "minecraft:trapped_chest[facing=south]"),
    (legacy_block_state_id(146, 4), "minecraft:trapped_chest[facing=west]"),
    (legacy_block_state_id(146, 5), "minecraft:trapped_chest[facing=east]"),
    (legacy_block_state_id(153, 0), "minecraft:nether_quartz_ore"),
    (legacy_block_state_id(155, 0), "minecraft:quartz_block"),
    (legacy_block_state_id(160, 0), "minecraft:white_stained_glass_pane"),
    (legacy_block_state_id(160, 1), "minecraft:orange_stained_glass_pane"),
    (legacy_block_state_id(160, 2), "minecraft:magenta_stained_glass_pane"),
    (legacy_block_state_id(160, 3), "minecraft:light_blue_stained_glass_pane"),
    (legacy_block_state_id(160, 4), "minecraft:yellow_stained_glass_pane"),
    (legacy_block_state_id(160, 5), "minecraft:lime_stained_glass_pane"),
    (legacy_block_state_id(160, 6), "minecraft:pink_stained_glass_pane"),
    (legacy_block_state_id(160, 7), "minecraft:gray_stained_glass_pane"),
    (legacy_block_state_id(160, 8), "minecraft:light_gray_stained_glass_pane"),
    (legacy_block_state_id(160, 9), "minecraft:cyan_stained_glass_pane"),
    (legacy_block_state_id(160, 10), "minecraft:purple_stained_glass_pane"),
    (legacy_block_state_id(160, 11), "minecraft:blue_stained_glass_pane"),
    (legacy_block_state_id(160, 12), "minecraft:brown_stained_glass_pane"),
    (legacy_block_state_id(160, 13), "minecraft:green_stained_glass_pane"),
    (legacy_block_state_id(160, 14), "minecraft:red_stained_glass_pane"),
    (legacy_block_state_id(160, 15), "minecraft:black_stained_glass_pane"),
    (legacy_block_state_id(161, 0), "minecraft:acacia_leaves"),
    (legacy_block_state_id(161, 1), "minecraft:dark_oak_leaves"),
    (legacy_block_state_id(162, 0), "minecraft:acacia_log[axis=y]"),
    (legacy_block_state_id(162, 1), "minecraft:dark_oak_log[axis=y]"),
    (legacy_block_state_id(162, 4), "minecraft:acacia_log[axis=x]"),
    (legacy_block_state_id(162, 5), "minecraft:dark_oak_log[axis=x]"),
    (legacy_block_state_id(162, 8), "minecraft:acacia_log[axis=z]"),
    (legacy_block_state_id(162, 9), "minecraft:dark_oak_log[axis=z]"),
    (legacy_block_state_id(188, 0), "minecraft:spruce_fence"),
    (legacy_block_state_id(189, 0), "minecraft:birch_fence"),
    (legacy_block_state_id(190, 0), "minecraft:jungle_fence"),
    (legacy_block_state_id(191, 0), "minecraft:dark_oak_fence"),
    (legacy_block_state_id(192, 0), "minecraft:acacia_fence"),
];

pub fn legacy_to_canonical_block(state_id: u16) -> Option<&'static str> {
    CORE_BLOCK_TABLE
        .iter()
        .find(|(id, _)| *id == state_id)
        .map(|(_, name)| *name)
}

pub fn legacy_id_meta_to_canonical_block(block_id: u16, meta: u8) -> Option<&'static str> {
    legacy_to_canonical_block(legacy_block_state_id(block_id, meta))
}

pub fn canonical_to_legacy_block(canonical: &str) -> Option<u16> {
    CORE_BLOCK_TABLE
        .iter()
        .find(|(_, name)| *name == canonical)
        .map(|(id, _)| *id)
}

pub const CORE_ITEM_TABLE: &[((u16, u16), &str)] = &[
    ((256, 0), "minecraft:iron_shovel"),
    ((257, 0), "minecraft:iron_pickaxe"),
    ((258, 0), "minecraft:iron_axe"),
    ((259, 0), "minecraft:flint_and_steel"),
    ((260, 0), "minecraft:apple"),
    ((261, 0), "minecraft:bow"),
    ((262, 0), "minecraft:arrow"),
    ((267, 0), "minecraft:iron_sword"),
    ((268, 0), "minecraft:wooden_sword"),
    ((272, 0), "minecraft:stone_sword"),
    ((276, 0), "minecraft:diamond_sword"),
    ((277, 0), "minecraft:diamond_shovel"),
    ((278, 0), "minecraft:diamond_pickaxe"),
    ((279, 0), "minecraft:diamond_axe"),
    ((283, 0), "minecraft:golden_sword"),
    ((297, 0), "minecraft:bread"),
    ((298, 0), "minecraft:leather_helmet"),
    ((299, 0), "minecraft:leather_chestplate"),
    ((300, 0), "minecraft:leather_leggings"),
    ((301, 0), "minecraft:leather_boots"),
    ((302, 0), "minecraft:chainmail_helmet"),
    ((303, 0), "minecraft:chainmail_chestplate"),
    ((304, 0), "minecraft:chainmail_leggings"),
    ((305, 0), "minecraft:chainmail_boots"),
    ((306, 0), "minecraft:iron_helmet"),
    ((307, 0), "minecraft:iron_chestplate"),
    ((308, 0), "minecraft:iron_leggings"),
    ((309, 0), "minecraft:iron_boots"),
    ((310, 0), "minecraft:diamond_helmet"),
    ((311, 0), "minecraft:diamond_chestplate"),
    ((312, 0), "minecraft:diamond_leggings"),
    ((313, 0), "minecraft:diamond_boots"),
    ((314, 0), "minecraft:golden_helmet"),
    ((315, 0), "minecraft:golden_chestplate"),
    ((316, 0), "minecraft:golden_leggings"),
    ((317, 0), "minecraft:golden_boots"),
    ((322, 0), "minecraft:golden_apple"),
    ((322, 1), "minecraft:enchanted_golden_apple"),
    ((326, 0), "minecraft:water_bucket"),
    ((327, 0), "minecraft:lava_bucket"),
    ((332, 0), "minecraft:snowball"),
    ((344, 0), "minecraft:egg"),
    ((346, 0), "minecraft:fishing_rod"),
    ((364, 0), "minecraft:cooked_beef"),
    ((368, 0), "minecraft:ender_pearl"),
    ((373, 0), "minecraft:water_bottle"),
    ((373, 8193), "minecraft:potion[effect=regeneration]"),
    ((373, 8194), "minecraft:potion[effect=swiftness]"),
    ((373, 8195), "minecraft:potion[effect=fire_resistance]"),
    ((373, 8197), "minecraft:potion[effect=healing]"),
    ((373, 8201), "minecraft:potion[effect=strength]"),
    ((373, 16421), "minecraft:splash_potion[effect=instant_health_2]"),
    ((381, 0), "minecraft:ender_eye"),
];

pub fn legacy_item_to_canonical(item_id: u16, damage: u16) -> Option<&'static str> {
    if let Some((_, name)) = CORE_ITEM_TABLE
        .iter()
        .find(|((id, dmg), _)| *id == item_id && *dmg == damage)
    {
        return Some(*name);
    }
    if item_id == 373 {
        if (damage & 0x4000) != 0 {
            return Some("minecraft:splash_potion");
        }
        return Some("minecraft:potion");
    }
    if item_id < 256 && damage <= 15 {
        return legacy_id_meta_to_canonical_block(item_id, damage as u8);
    }
    None
}

pub fn canonical_item_to_legacy(canonical: &str) -> Option<(u16, u16)> {
    if let Some((pair, _)) = CORE_ITEM_TABLE
        .iter()
        .find(|(_, name)| *name == canonical)
    {
        return Some(*pair);
    }
    canonical_to_legacy_block(canonical).map(|state_id| {
        let (block_id, meta) = split_legacy_block_state_id(state_id);
        (block_id, meta as u16)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardinalConnections {
    pub north: bool,
    pub south: bool,
    pub east: bool,
    pub west: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StairFacing {
    North,
    South,
    East,
    West,
}

impl StairFacing {
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub const fn rotate_cw(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    pub const fn rotate_ccw(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StairHalf {
    Bottom,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StairShape {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

fn is_wooden_fence(block_id: u16) -> bool {
    matches!(block_id, 85 | 188 | 189 | 190 | 191 | 192)
}

fn is_nether_fence(block_id: u16) -> bool {
    block_id == 113
}

fn is_pane_block(block_id: u16) -> bool {
    matches!(block_id, 101 | 102 | 160)
}

fn is_solid_full_cube(block_id: u16) -> bool {
    matches!(
        block_id,
        1..=5
            | 7
            | 12..=17
            | 21
            | 24
            | 35
            | 45..=47
            | 49
            | 56
            | 58
            | 61
            | 73
            | 79
            | 80
            | 87..=89
            | 98
            | 121
            | 129
            | 153
            | 155
            | 162
    )
}

fn fence_connects_to(self_block_id: u16, neighbor_state: u16) -> bool {
    let (neighbor_id, _) = split_legacy_block_state_id(neighbor_state);
    if is_solid_full_cube(neighbor_id) {
        return true;
    }
    if is_wooden_fence(self_block_id) && is_wooden_fence(neighbor_id) {
        return true;
    }
    if is_nether_fence(self_block_id) && is_nether_fence(neighbor_id) {
        return true;
    }
    false
}

pub fn resolve_fence_connections(
    self_state: u16,
    north: u16,
    south: u16,
    east: u16,
    west: u16,
) -> CardinalConnections {
    let (self_id, _) = split_legacy_block_state_id(self_state);
    CardinalConnections {
        north: fence_connects_to(self_id, north),
        south: fence_connects_to(self_id, south),
        east: fence_connects_to(self_id, east),
        west: fence_connects_to(self_id, west),
    }
}

fn pane_connects_to(neighbor_state: u16) -> bool {
    let (neighbor_id, _) = split_legacy_block_state_id(neighbor_state);
    is_solid_full_cube(neighbor_id) || is_pane_block(neighbor_id) || matches!(neighbor_id, 20 | 95)
}

pub fn resolve_pane_connections(
    _self_state: u16,
    north: u16,
    south: u16,
    east: u16,
    west: u16,
) -> CardinalConnections {
    CardinalConnections {
        north: pane_connects_to(north),
        south: pane_connects_to(south),
        east: pane_connects_to(east),
        west: pane_connects_to(west),
    }
}

fn parse_stair(state_id: u16) -> Option<(StairFacing, StairHalf)> {
    let (block_id, meta) = split_legacy_block_state_id(state_id);
    if !matches!(block_id, 53 | 67 | 109) {
        return None;
    }
    let facing = match meta & 0x03 {
        0 => StairFacing::East,
        1 => StairFacing::West,
        2 => StairFacing::South,
        _ => StairFacing::North,
    };
    let half = if (meta & 0x04) != 0 {
        StairHalf::Top
    } else {
        StairHalf::Bottom
    };
    Some((facing, half))
}

fn neighbor_for_dir(
    dir: StairFacing,
    north: u16,
    south: u16,
    east: u16,
    west: u16,
) -> u16 {
    match dir {
        StairFacing::North => north,
        StairFacing::South => south,
        StairFacing::East => east,
        StairFacing::West => west,
    }
}

pub fn resolve_stair_shape(
    self_state: u16,
    north: u16,
    south: u16,
    east: u16,
    west: u16,
) -> Option<StairShape> {
    let (facing, half) = parse_stair(self_state)?;

    let front_state = neighbor_for_dir(facing, north, south, east, west);
    if let Some((front_facing, front_half)) = parse_stair(front_state) {
        if front_half == half {
            if front_facing == facing.rotate_ccw() {
                return Some(StairShape::OuterLeft);
            }
            if front_facing == facing.rotate_cw() {
                return Some(StairShape::OuterRight);
            }
        }
    }

    let back_state = neighbor_for_dir(facing.opposite(), north, south, east, west);
    if let Some((back_facing, back_half)) = parse_stair(back_state) {
        if back_half == half {
            if back_facing == facing.rotate_ccw() {
                return Some(StairShape::InnerLeft);
            }
            if back_facing == facing.rotate_cw() {
                return Some(StairShape::InnerRight);
            }
        }
    }

    Some(StairShape::Straight)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_block_table_bidirectional_roundtrip() {
        for &(state_id, canonical) in CORE_BLOCK_TABLE {
            assert_eq!(legacy_to_canonical_block(state_id), Some(canonical));
            assert_eq!(canonical_to_legacy_block(canonical), Some(state_id));
            let (block_id, meta) = split_legacy_block_state_id(state_id);
            assert_eq!(legacy_block_state_id(block_id, meta), state_id);
            assert_eq!(
                legacy_id_meta_to_canonical_block(block_id, meta),
                Some(canonical)
            );
        }
    }

    #[test]
    fn wool_colors_zero_through_fifteen_all_roundtrip() {
        for meta in 0u8..=15 {
            let state_id = legacy_block_state_id(35, meta);
            let name = legacy_to_canonical_block(state_id).unwrap();
            assert!(name.ends_with("_wool"));
            assert_eq!(canonical_to_legacy_block(name), Some(state_id));
        }
    }

    #[test]
    fn core_item_table_bidirectional_roundtrip_and_block_fallback() {
        for &((item_id, damage), canonical) in CORE_ITEM_TABLE {
            assert_eq!(legacy_item_to_canonical(item_id, damage), Some(canonical));
            assert_eq!(canonical_item_to_legacy(canonical), Some((item_id, damage)));
        }
        assert_eq!(
            legacy_item_to_canonical(276, 0),
            Some("minecraft:diamond_sword")
        );
        assert_eq!(
            legacy_item_to_canonical(322, 1),
            Some("minecraft:enchanted_golden_apple")
        );
        assert_eq!(
            legacy_item_to_canonical(368, 0),
            Some("minecraft:ender_pearl")
        );
        assert_eq!(
            legacy_item_to_canonical(346, 0),
            Some("minecraft:fishing_rod")
        );
        assert_eq!(
            legacy_item_to_canonical(373, 16385),
            Some("minecraft:splash_potion")
        );
        assert_eq!(legacy_item_to_canonical(49, 0), Some("minecraft:obsidian"));
        assert_eq!(canonical_item_to_legacy("minecraft:obsidian"), Some((49, 0)));
    }

    #[test]
    fn fence_and_pane_neighbor_resolution() {
        let air = legacy_block_state_id(0, 0);
        let stone = legacy_block_state_id(1, 0);
        let oak_fence = legacy_block_state_id(85, 0);
        let spruce_fence = legacy_block_state_id(188, 0);
        let nether_fence = legacy_block_state_id(113, 0);
        let glass_pane = legacy_block_state_id(102, 0);
        let iron_bars = legacy_block_state_id(101, 0);

        let fence_conn =
            resolve_fence_connections(oak_fence, stone, spruce_fence, nether_fence, air);
        assert_eq!(
            fence_conn,
            CardinalConnections {
                north: true,
                south: true,
                east: false,
                west: false,
            }
        );

        let pane_conn = resolve_pane_connections(glass_pane, air, iron_bars, stone, oak_fence);
        assert_eq!(
            pane_conn,
            CardinalConnections {
                north: false,
                south: true,
                east: true,
                west: false,
            }
        );
    }

    #[test]
    fn stair_shape_corner_resolution() {
        let air = legacy_block_state_id(0, 0);
        let oak_north = legacy_block_state_id(53, 3);
        let oak_west = legacy_block_state_id(53, 1);
        let oak_east = legacy_block_state_id(53, 0);
        let oak_west_top = legacy_block_state_id(53, 5);

        assert_eq!(
            resolve_stair_shape(oak_north, oak_west, air, air, air),
            Some(StairShape::OuterLeft)
        );
        assert_eq!(
            resolve_stair_shape(oak_north, oak_east, air, air, air),
            Some(StairShape::OuterRight)
        );
        assert_eq!(
            resolve_stair_shape(oak_north, air, oak_west, air, air),
            Some(StairShape::InnerLeft)
        );
        assert_eq!(
            resolve_stair_shape(oak_north, oak_west_top, air, air, air),
            Some(StairShape::Straight)
        );
        assert_eq!(resolve_stair_shape(air, air, air, air, air), None);
    }
}
