use crate::nbt::{NbtCompound, NbtTag};
use crate::paletted::{ContainerStrategy, PalettedContainer};
use hashbrown::HashMap;
use mc264_core::WORLD_VERSION;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChunkStatus {
    Empty = 0,
    StructureStarts = 1,
    StructureReferences = 2,
    NoiseBiomes = 3,
    Biomes = 4,
    Terrain = 5,
    Features = 6,
    InitializeLight = 7,
    Light = 8,
    Spawn = 9,
    Full = 10,
}

impl ChunkStatus {
    pub const ALL: [Self; 11] = [
        Self::Empty,
        Self::StructureStarts,
        Self::StructureReferences,
        Self::NoiseBiomes,
        Self::Biomes,
        Self::Terrain,
        Self::Features,
        Self::InitializeLight,
        Self::Light,
        Self::Spawn,
        Self::Full,
    ];

    pub const fn id_str(self) -> &'static str {
        match self {
            Self::Empty => "minecraft:empty",
            Self::StructureStarts => "minecraft:structure_starts",
            Self::StructureReferences => "minecraft:structure_references",
            Self::NoiseBiomes => "minecraft:noise_biomes",
            Self::Biomes => "minecraft:biomes",
            Self::Terrain => "minecraft:terrain",
            Self::Features => "minecraft:features",
            Self::InitializeLight => "minecraft:initialize_light",
            Self::Light => "minecraft:light",
            Self::Spawn => "minecraft:spawn",
            Self::Full => "minecraft:full",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeightmapType {
    WorldSurfaceWg,
    WorldSurface,
    OceanFloorWg,
    OceanFloor,
    MotionBlocking,
    MotionBlockingNoLeaves,
}

#[derive(Debug, Clone)]
pub struct LevelChunkSection {
    pub non_empty_block_count: u16,
    pub fluid_count: u16,
    pub ticking_block_count: u16,
    pub states: PalettedContainer<u32>,
    pub biomes: PalettedContainer<u32>,
    pub noise_biomes: PalettedContainer<u32>,
}

impl LevelChunkSection {
    pub fn new(air_state: u32, default_biome: u32) -> Self {
        Self {
            non_empty_block_count: 0,
            fluid_count: 0,
            ticking_block_count: 0,
            states: PalettedContainer::new_single(ContainerStrategy::BlockStates, air_state),
            biomes: PalettedContainer::new_single(ContainerStrategy::Biomes, default_biome),
            noise_biomes: PalettedContainer::new_single(
                ContainerStrategy::NoiseBiomes,
                default_biome,
            ),
        }
    }

    pub fn set_block_state(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        state: u32,
        is_fluid: bool,
        was_fluid: bool,
    ) -> u32 {
        let prev = self.states.set(x, y, z, state);
        if prev == 0 && state != 0 {
            self.non_empty_block_count += 1;
        } else if prev != 0 && state == 0 {
            self.non_empty_block_count = self.non_empty_block_count.saturating_sub(1);
        }
        if !was_fluid && is_fluid {
            self.fluid_count += 1;
        } else if was_fluid && !is_fluid {
            self.fluid_count = self.fluid_count.saturating_sub(1);
        }
        prev
    }

    pub fn has_only_air(&self) -> bool {
        self.non_empty_block_count == 0
    }
}

#[derive(Debug, Clone)]
pub struct Chunk {
    pub x: i32,
    pub z: i32,
    pub min_section_y: i32,
    pub status: ChunkStatus,
    pub sections: Vec<LevelChunkSection>,
    pub heightmaps: HashMap<HeightmapType, [i16; 256]>,
    pub retrogen: Option<String>,
}

impl Chunk {
    pub fn new(x: i32, z: i32, min_y: i32, height: i32) -> Self {
        let min_section_y = min_y >> 4;
        let section_count = (height >> 4).max(1) as usize;
        let sections = (0..section_count)
            .map(|_| LevelChunkSection::new(0, 0))
            .collect();
        Self {
            x,
            z,
            min_section_y,
            status: ChunkStatus::Empty,
            sections,
            heightmaps: HashMap::new(),
            retrogen: None,
        }
    }


    pub fn set_block(&mut self, x: usize, y: i32, z: usize, block_id: u32) {
        if y < (self.min_section_y * 16) {
            return;
        }
        let sec_idx = ((y - (self.min_section_y * 16)) / 16) as usize;
        if let Some(sec) = self.sections.get_mut(sec_idx) {
            let ly = ((y - (self.min_section_y * 16)) % 16) as usize;
            sec.set_block_state(x, ly, z, block_id, false, false);
        }
    }

    pub fn get_block(&self, x: usize, y: i32, z: usize) -> u32 {
        if y < (self.min_section_y * 16) {
            return 0;
        }
        let sec_idx = ((y - (self.min_section_y * 16)) / 16) as usize;
        if let Some(sec) = self.sections.get(sec_idx) {
            let ly = ((y - (self.min_section_y * 16)) % 16) as usize;
            *sec.states.get(x, ly, z)
        } else {
            0
        }
    }

    pub fn to_nbt(&self) -> NbtCompound {
        let mut root = NbtCompound::new();
        root.insert("DataVersion".into(), NbtTag::Int(WORLD_VERSION as i32));
        root.insert("xPos".into(), NbtTag::Int(self.x));
        root.insert("zPos".into(), NbtTag::Int(self.z));
        root.insert("yPos".into(), NbtTag::Int(self.min_section_y));
        root.insert("Status".into(), NbtTag::String(self.status.id_str().into()));
        if let Some(rg) = &self.retrogen {
            root.insert("retrogen".into(), NbtTag::String(rg.clone()));
        }
        root
    }
}
